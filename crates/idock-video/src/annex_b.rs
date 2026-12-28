//! Generic Annex-B H.264 / HEVC hardware-accelerated video source backed by
//! Windows Media Foundation (D3D11VA) with pooled NV12 reduced-copy output.
//!
//! Shared across Android (`scrcpy-server` H.264/H.265) and any future Annex-B
//! video producer while reusing 100% of iDock's WMF D3D11VA decoder, buffer pool,
//! and telemetry pipeline.

use crate::coredevice::{
    boost_decode_thread_priority, skip_stale_to_latest_idr, HevcRecoveryGate, RecoveryDecision,
};
use crate::wmf::{WmfCodec, WmfDecoderOptions, WmfVideoDecoder};
use async_trait::async_trait;
use idock_core::{
    CompressedAccessUnit, FrameMeta, IdockError, MediaId, PixelFormat, Result, SessionState,
    TelemetryTracker, TimestampProvenance, VideoFrame, VideoSource,
};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, watch};
use tracing::{debug, info, warn};

/// Configuration for `WmfAnnexBVideoSource`.
#[derive(Debug, Clone)]
pub struct AnnexBVideoConfig {
    pub codec: WmfCodec,
    pub initial_width: u32,
    pub initial_height: u32,
    pub source_clock_hz: u32,
    pub backend_label: &'static str,
    pub max_pending_aus: usize,
}

impl Default for AnnexBVideoConfig {
    fn default() -> Self {
        Self {
            codec: WmfCodec::H264,
            initial_width: 1080,
            initial_height: 2400,
            source_clock_hz: 1_000_000,
            backend_label: "Android Native H.264 (WMF NV12)",
            max_pending_aus: 6,
        }
    }
}

/// Decodes Annex-B H.264 or HEVC access units on a dedicated blocking OS thread via
/// Windows Media Foundation (D3D11VA hardware decode + automatic CPU fallback) directly
/// into GPU-ready NV12 `VideoFrame`s.
pub struct WmfAnnexBVideoSource {
    au_rx: mpsc::Receiver<CompressedAccessUnit>,
    queued_bytes: Option<Arc<AtomicUsize>>,
    max_pending_aus_live: Option<Arc<AtomicUsize>>,
    telemetry: TelemetryTracker,
    seq_counter: Arc<AtomicU64>,
    session_epoch: u64,
    config: AnnexBVideoConfig,
}

impl WmfAnnexBVideoSource {
    pub fn new(
        au_rx: mpsc::Receiver<CompressedAccessUnit>,
        telemetry: TelemetryTracker,
        config: AnnexBVideoConfig,
    ) -> Self {
        Self {
            au_rx,
            queued_bytes: None,
            max_pending_aus_live: None,
            telemetry,
            seq_counter: Arc::new(AtomicU64::new(0)),
            session_epoch: 1,
            config,
        }
    }

    pub fn with_queued_bytes(mut self, queued_bytes: Arc<AtomicUsize>) -> Self {
        self.queued_bytes = Some(queued_bytes);
        self
    }

    /// Attaches a live atomic pending-AU cap updated dynamically by `MultiDeviceResourceBudget`.
    pub fn with_live_pending_cap(mut self, cap: Arc<AtomicUsize>) -> Self {
        self.max_pending_aus_live = Some(cap);
        self
    }

    pub fn with_seq_counter(mut self, seq_counter: Arc<AtomicU64>) -> Self {
        self.seq_counter = seq_counter;
        self
    }

    pub fn with_session_epoch(mut self, session_epoch: u64) -> Self {
        self.session_epoch = session_epoch;
        self
    }
}

#[async_trait]
impl VideoSource for WmfAnnexBVideoSource {
    fn backend_name(&self) -> &'static str {
        self.config.backend_label
    }

    async fn run(
        self: Box<Self>,
        tx: watch::Sender<Option<VideoFrame>>,
        shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let mut au_rx = self.au_rx;
        let queued_bytes = self.queued_bytes;
        let max_pending_aus_live = self.max_pending_aus_live;
        let telemetry = self.telemetry;
        let seq_counter = self.seq_counter;
        let session_epoch = self.session_epoch;
        let cfg = self.config;

        telemetry.set_session_epoch(session_epoch);
        telemetry.set_timestamp_provenance(TimestampProvenance::SourceTicks {
            clock_hz: cfg.source_clock_hz,
        });

        tokio::task::spawn_blocking(move || -> Result<()> {
            boost_decode_thread_priority();
            let (mut decoder, init_info) = WmfVideoDecoder::new_codec_with_options(
                cfg.codec,
                cfg.initial_width.max(64),
                cfg.initial_height.max(64),
                WmfDecoderOptions {
                    enable_d3d11_dxva: true,
                    enable_buffer_pool: true,
                    preserve_gpu_stride: true,
                },
            )
            .map_err(|e| {
                let msg = format!("[CAPABILITY:{}] {e}", e.reason_code());
                telemetry.record_error(msg.clone());
                if e.is_permanent_capability_error() {
                    telemetry.set_state(SessionState::Error);
                }
                IdockError::Video(msg)
            })?;

            let started = Instant::now();
            let mut got_first_frame = false;
            let mut recovery_gate = HevcRecoveryGate::default();
            let mut dxva_active = init_info.dxva_manager_bound;
            let mut consecutive_decode_errors: u32 = 0;

            if let Some(ref adapter) = init_info.adapter_name {
                telemetry.set_gpu_adapter(adapter.clone());
            }
            telemetry.set_pipeline_transfer_mode(init_info.transfer_mode.as_str());
            telemetry.set_acceleration_mode(if init_info.dxva_manager_bound {
                "WMF D3D11 DXVA (Pending GPU surface proof)"
            } else {
                "WMF Sync NV12 (Pooled)"
            });

            info!(
                "WmfAnnexBVideoSource started (codec={:?}, epoch={}, dxva={}, mode={:?})",
                cfg.codec, session_epoch, init_info.dxva_manager_bound, init_info.transfer_mode
            );

            let cap = cfg.max_pending_aus.clamp(2, 12);
            let mut pending_aus: VecDeque<CompressedAccessUnit> = VecDeque::with_capacity(cap);
            let mut last_pts_100ns: i64 = 0;

            loop {
                if *shutdown.borrow() {
                    break;
                }
                let live_cap = max_pending_aus_live
                    .as_ref()
                    .map(|a| a.load(Ordering::Relaxed).clamp(2, 12))
                    .unwrap_or(cap);
                if pending_aus.is_empty() {
                    let Some(first) = au_rx.blocking_recv() else {
                        break;
                    };
                    pending_aus.push_back(first);
                }
                while pending_aus.len() < live_cap {
                    match au_rx.try_recv() {
                        Ok(next) => pending_aus.push_back(next),
                        Err(_) => break,
                    }
                }
                let (skipped, skipped_bytes) = skip_stale_to_latest_idr(&mut pending_aus);
                if skipped > 0 {
                    if let Some(qb) = &queued_bytes {
                        qb.fetch_sub(
                            skipped_bytes.min(qb.load(Ordering::Acquire)),
                            Ordering::AcqRel,
                        );
                    }
                    for _ in 0..skipped {
                        telemetry.record_compressed_drop();
                    }
                    decoder.flush();
                }

                let Some(au) = pending_aus.pop_front() else {
                    continue;
                };
                let raw_len = au.data.len();
                if let Some(qb) = &queued_bytes {
                    qb.fetch_sub(raw_len.min(qb.load(Ordering::Acquire)), Ordering::AcqRel);
                }
                if *shutdown.borrow() {
                    break;
                }

                if dxva_active && (consecutive_decode_errors >= 5 || decoder.is_device_lost()) {
                    warn!(
                        "WMF {:?} DXVA fallback to synchronous CPU decode (epoch={})",
                        cfg.codec, session_epoch
                    );
                    if let Ok((new_dec, new_info)) = WmfVideoDecoder::new_codec_with_options(
                        cfg.codec,
                        cfg.initial_width.max(64),
                        cfg.initial_height.max(64),
                        WmfDecoderOptions {
                            enable_d3d11_dxva: false,
                            enable_buffer_pool: true,
                            preserve_gpu_stride: true,
                        },
                    ) {
                        decoder = new_dec;
                        dxva_active = new_info.dxva_manager_bound;
                        consecutive_decode_errors = 0;
                        recovery_gate.require_keyframe();
                        telemetry.set_pipeline_transfer_mode(new_info.transfer_mode.as_str());
                        telemetry.record_decoder_fallback();
                        telemetry.set_acceleration_mode("WMF Sync NV12 (Auto CPU Fallback)");
                    }
                }

                telemetry.record_ingress();
                if let Some(src_ts) = au.rtp_timestamp {
                    telemetry.record_source_timestamp(src_ts, cfg.source_clock_hz);
                }

                match recovery_gate.on_access_unit(&au) {
                    RecoveryDecision::DropUntilKeyframe { flush_first } => {
                        if flush_first {
                            decoder.flush();
                        }
                        telemetry.record_compressed_drop();
                        continue;
                    }
                    RecoveryDecision::Decode { flush_first } => {
                        if flush_first {
                            decoder.flush();
                        }
                    }
                }

                let t0 = Instant::now();
                let raw_pts_100ns = (started.elapsed().as_nanos() / 100) as i64;
                let pts_100ns = raw_pts_100ns.max(last_pts_100ns.saturating_add(1));
                last_pts_100ns = pts_100ns;
                match decoder.decode_annex_b_typed(&au.data, pts_100ns) {
                    Ok(Some(decoded)) => {
                        consecutive_decode_errors = 0;
                        if !got_first_frame {
                            got_first_frame = true;
                            telemetry.set_state(SessionState::Streaming);
                            telemetry.set_pipeline_transfer_mode(decoder.transfer_mode().as_str());
                            telemetry.set_acceleration_mode(if decoded.from_gpu_surface {
                                "WMF D3D11 DXVA Hardware (Reduced-Copy Pool)"
                            } else {
                                "WMF Sync NV12 (Pooled Reduced-Copy)"
                            });
                        }
                        let decoded_at = Instant::now();
                        let dec_ms = decoded_at.duration_since(t0).as_secs_f32() * 1000.0;
                        let seq = seq_counter.fetch_add(1, Ordering::Relaxed) + 1;
                        telemetry.record_frame(decoded.width, decoded.height, raw_len, dec_ms);
                        let provenance = if au.rtp_timestamp.is_some() {
                            TimestampProvenance::SourceTicks {
                                clock_hz: cfg.source_clock_hz,
                            }
                        } else {
                            TimestampProvenance::HostMonotonic
                        };
                        let frame = VideoFrame {
                            width: decoded.width,
                            height: decoded.height,
                            stride: decoded.stride,
                            format: PixelFormat::Nv12,
                            pts_us: started.elapsed().as_micros() as u64,
                            frame_seq: seq,
                            meta: FrameMeta {
                                id: MediaId::new(session_epoch, seq),
                                pts_provenance: provenance,
                                source_timestamp: au.rtp_timestamp.map(|t| t as i64),
                                ntp_media_time_us: au.ntp_media_time_us,
                                ingress_at: Some(au.ingress_at),
                                decoded_at: Some(decoded_at),
                                is_keyframe: au.is_keyframe,
                                color_range: decoded.color_range,
                            },
                            data: decoded.nv12_data,
                        };
                        let _ = tx.send(Some(frame));
                    }
                    Ok(None) => {}
                    Err(e) => {
                        consecutive_decode_errors = consecutive_decode_errors.saturating_add(1);
                        if au.is_keyframe {
                            recovery_gate.require_keyframe();
                        }
                        debug!(
                            "WMF {:?} decode waiting for keyframe/config: {e}",
                            cfg.codec
                        );
                    }
                }
            }
            info!(
                "WmfAnnexBVideoSource stopped cleanly (codec={:?}, epoch={})",
                cfg.codec, session_epoch
            );
            Ok(())
        })
        .await
        .map_err(|e| IdockError::Video(format!("Annex-B decoder thread join error: {e}")))?
    }
}
