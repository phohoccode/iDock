use crate::wmf::{WmfCodec, WmfVideoDecoder};
use async_trait::async_trait;
use idock_core::{
    IdockError, PixelFormat, Result, SessionState, TelemetryTracker, VideoFrame, VideoSource,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, watch};
use tracing::{debug, info, warn};

/// Decodes Zero-WDA CoreDevice Annex-B HEVC NAL bursts via Windows Media Foundation HEVC MFT
/// directly into GPU-ready NV12 `VideoFrame`s on a dedicated OS thread so synchronous WMF COM
/// decoding never stalls Tokio's async Wi-Fi TLS-PSK / TCP / HID threads.
pub struct CoreDeviceHevcVideoSource {
    hevc_rx: mpsc::Receiver<Vec<u8>>,
    telemetry: TelemetryTracker,
    seq_counter: Arc<AtomicU64>,
}

impl CoreDeviceHevcVideoSource {
    pub fn new(hevc_rx: mpsc::Receiver<Vec<u8>>, telemetry: TelemetryTracker) -> Self {
        Self {
            hevc_rx,
            telemetry,
            seq_counter: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Shares a monotonic frame sequence counter across hot-swapped USB/Wi-Fi sessions.
    pub fn with_seq_counter(mut self, seq_counter: Arc<AtomicU64>) -> Self {
        self.seq_counter = seq_counter;
        self
    }
}

#[async_trait]
impl VideoSource for CoreDeviceHevcVideoSource {
    fn backend_name(&self) -> &'static str {
        "CoreDevice Native HEVC (WMF NV12)"
    }

    async fn run(
        self: Box<Self>,
        tx: watch::Sender<Option<VideoFrame>>,
        shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let mut hevc_rx = self.hevc_rx;
        let telemetry = self.telemetry;
        let seq_counter = self.seq_counter;

        tokio::task::spawn_blocking(move || -> Result<()> {
            let (mut decoder, init_info) =
                WmfVideoDecoder::new_codec_detailed(WmfCodec::Hevc, 1179, 2556).map_err(|e| {
                    let msg = format!("[CAPABILITY:{}] {e}", e.reason_code());
                    telemetry.record_error(msg.clone());
                    if e.is_permanent_capability_error() {
                        telemetry.set_state(SessionState::Error);
                    }
                    IdockError::Video(msg)
                })?;
            let started = Instant::now();
            let mut got_first_frame = false;

            info!(
                "CoreDevice HEVC -> WMF NV12 dedicated decoder thread started (candidate #{}/{})",
                init_info.selected_index, init_info.candidate_count
            );

            while let Some(annex_b) = hevc_rx.blocking_recv() {
                if *shutdown.borrow() {
                    break;
                }
                let raw_len = annex_b.len();
                telemetry.record_ingress();
                let t0 = Instant::now();
                let pts_100ns = (started.elapsed().as_nanos() / 100) as i64;
                match decoder.decode_annex_b_typed(&annex_b, pts_100ns) {
                    Ok(Some(decoded)) => {
                        if !got_first_frame {
                            got_first_frame = true;
                            telemetry.set_state(SessionState::Streaming);
                        }
                        let dec_ms = t0.elapsed().as_secs_f32() * 1000.0;
                        let seq = seq_counter.fetch_add(1, Ordering::Relaxed) + 1;
                        telemetry.record_frame(decoded.width, decoded.height, raw_len, dec_ms);
                        let frame = VideoFrame {
                            width: decoded.width,
                            height: decoded.height,
                            format: PixelFormat::Nv12,
                            pts_us: started.elapsed().as_micros() as u64,
                            frame_seq: seq,
                            data: Arc::new(decoded.nv12_data),
                        };
                        let _ = tx.send(Some(frame));
                    }
                    Ok(None) => {}
                    Err(e) => {
                        debug!("HEVC WMF decode waiting for IDR/VPS/SPS/PPS: {e}");
                    }
                }
            }
            warn!("CoreDevice HEVC decoder thread stopped");
            Ok(())
        })
        .await
        .map_err(|e| IdockError::Video(format!("HEVC decoder thread join error: {e}")))?
    }
}
