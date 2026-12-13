use super::engine::{compute_lat_stats, open_wasapi_for_state};
use super::{AudioBufferPolicy, CoreDeviceAudioMetricsHandle};
use crate::audio::AudioOutput;
use crate::libavcodec_eld::LibavcodecEldDecoder;
use crate::poc_audio::{
    COREDEVICE_AAC_ELD_48K_ASC, COREDEVICE_AUDIO_CHANNELS, COREDEVICE_AUDIO_RATE_HZ,
};
use idock_core::{
    AudioControlState, AvSyncTracker, ClockAnchor, CoreDeviceAudioPacket, TelemetryTracker,
    TimestampProvenance,
};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// Direct in-process FFmpeg LGPL `libavcodec` AAC-ELD -> lock-free WASAPI pipeline
/// (ZERO Matroska muxer, ZERO external `ffmpeg.exe` subprocess).
pub(super) struct DirectLibavcodecPipeline {
    decoder: LibavcodecEldDecoder,
    wasapi: AudioOutput,
    current_device_pref: Option<String>,
    policy: AudioBufferPolicy,
    av_sync: AvSyncTracker,
    session_epoch: u64,
    telemetry: TelemetryTracker,
    metrics: CoreDeviceAudioMetricsHandle,
    pcm_buf: Vec<f32>,
    latencies_ms: VecDeque<f32>,
    sum_sq: f64,
    total_samples: u64,
    peak_abs: f32,
    clipping: u64,
    pcm_frames: u64,
    drift_trims: u64,
    high_occ_streak: u32,
    chunks_seen: u64,
    started_stream: bool,
    wasapi_recover_attempts: u32,
    last_wasapi_recover_at: Option<Instant>,
}

impl DirectLibavcodecPipeline {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn start(
        ctrl_state: &AudioControlState,
        policy: AudioBufferPolicy,
        av_sync: AvSyncTracker,
        session_epoch: u64,
        telemetry: TelemetryTracker,
        metrics: CoreDeviceAudioMetricsHandle,
    ) -> std::result::Result<Self, String> {
        let decoder = LibavcodecEldDecoder::open(
            &COREDEVICE_AAC_ELD_48K_ASC,
            COREDEVICE_AUDIO_RATE_HZ,
            COREDEVICE_AUDIO_CHANNELS,
        )
        .map_err(|e| e.to_string())?;
        let wasapi = open_wasapi_for_state(ctrl_state, policy)?;
        let st = wasapi.stats();
        let backend_label = format!(
            "AAC-ELD ({}) -> {}",
            decoder.mode().short_label(),
            st.device_name
        );
        info!(
            "Experimental direct in-process AAC-ELD pipeline active: {} (zero Matroska, zero subprocess)",
            backend_label
        );
        telemetry.set_audio_status(
            backend_label.clone(),
            st.sample_rate_hz,
            st.channels,
            st.occupancy_ms,
            st.underruns,
        );
        metrics.update(|m| {
            m.active = true;
            m.backend_label = backend_label;
            m.device_name = st.device_name.clone();
            m.sample_rate_hz = st.sample_rate_hz;
            m.channels = st.channels;
            m.last_error = None;
        });

        Ok(Self {
            decoder,
            wasapi,
            current_device_pref: ctrl_state.device_name.clone(),
            policy,
            av_sync,
            session_epoch,
            telemetry,
            metrics,
            pcm_buf: Vec::with_capacity(2048),
            latencies_ms: VecDeque::with_capacity(256),
            sum_sq: 0.0,
            total_samples: 0,
            peak_abs: 0.0,
            clipping: 0,
            pcm_frames: 0,
            drift_trims: 0,
            high_occ_streak: 0,
            chunks_seen: 0,
            started_stream: false,
            wasapi_recover_attempts: 0,
            last_wasapi_recover_at: None,
        })
    }

    /// Automatically reopens WASAPI if the output endpoint was unplugged or invalidated
    /// (falling back to Windows' default output device if the preferred device disappeared).
    pub(super) fn check_and_recover_wasapi(&mut self, state: &AudioControlState) {
        if self.wasapi.is_healthy() {
            self.wasapi_recover_attempts = 0;
            return;
        }
        if self.wasapi_recover_attempts >= 5 {
            return;
        }
        let backoff = Duration::from_millis(250 * (1u64 << self.wasapi_recover_attempts.min(3)));
        if let Some(last) = self.last_wasapi_recover_at {
            if last.elapsed() < backoff {
                return;
            }
        }
        self.last_wasapi_recover_at = Some(Instant::now());
        self.wasapi_recover_attempts += 1;
        warn!(
            "WASAPI audio endpoint unhealthy/invalidated (direct libavcodec); auto-recovering (attempt {}/5)...",
            self.wasapi_recover_attempts
        );
        match open_wasapi_for_state(state, self.policy) {
            Ok(new_out) => {
                let st = new_out.stats();
                self.wasapi = new_out;
                self.wasapi_recover_attempts = 0;
                info!(
                    "WASAPI audio endpoint auto-recovered on '{}'",
                    st.device_name
                );
                self.flush_metrics(&st);
            }
            Err(e) => {
                warn!("WASAPI auto-recovery failed: {e}");
                self.metrics.update(|m| m.last_error = Some(e));
            }
        }
    }

    /// Conceals a confirmed missing 10ms RTP packet with a soft attenuated frame so ring
    /// occupancy doesn't drop into an audible underrun.
    pub(super) fn push_missing_frame(&mut self) {
        let samples_per_frame = 480 * COREDEVICE_AUDIO_CHANNELS as usize;
        if self.pcm_buf.len() >= samples_per_frame {
            // Smooth exponential fade-out of the previous decoded frame (click-free PLC)
            let tail_start = self.pcm_buf.len() - samples_per_frame;
            let mut plc = Vec::with_capacity(samples_per_frame);
            for (i, &s) in self.pcm_buf[tail_start..].iter().enumerate() {
                let progress = i as f32 / samples_per_frame as f32;
                let env = (1.0 - progress).powi(2) * 0.5;
                plc.push(s * env);
            }
            self.wasapi.push_pcm_f32(
                &plc,
                COREDEVICE_AUDIO_RATE_HZ,
                COREDEVICE_AUDIO_CHANNELS as usize,
            );
        } else {
            let silence = [0.0_f32; 480 * 2];
            self.wasapi.push_pcm_f32(
                &silence,
                COREDEVICE_AUDIO_RATE_HZ,
                COREDEVICE_AUDIO_CHANNELS as usize,
            );
        }
    }

    pub(super) fn set_adaptive_target_ms(&mut self, target_ms: f32) {
        self.policy.target_buffer_ms = target_ms;
        self.wasapi.set_adaptive_target_ms(target_ms);
    }

    pub(super) fn apply_live_controls(&mut self, state: &AudioControlState) {
        if self.current_device_pref != state.device_name {
            info!(
                "Switching CoreDevice audio output device (direct libavcodec): {:?} -> {:?}",
                self.current_device_pref, state.device_name
            );
            match open_wasapi_for_state(state, self.policy) {
                Ok(new_out) => {
                    let st = new_out.stats();
                    self.wasapi = new_out;
                    self.current_device_pref = state.device_name.clone();
                    let label = format!(
                        "AAC-ELD ({}) -> {}",
                        self.decoder.mode().short_label(),
                        st.device_name
                    );
                    self.telemetry.set_audio_status(
                        label.clone(),
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                    self.metrics.update(|m| {
                        m.backend_label = label;
                        m.device_name = st.device_name;
                        m.sample_rate_hz = st.sample_rate_hz;
                        m.channels = st.channels;
                    });
                }
                Err(e) => {
                    warn!("Failed to switch Windows audio device: {e}");
                    self.metrics.update(|m| m.last_error = Some(e));
                }
            }
            return;
        }
        self.wasapi.set_volume(state.volume.clamp(0.0, 1.0));
        self.wasapi.set_muted(state.muted);
    }

    pub(super) fn push_packet(&mut self, pkt: &CoreDeviceAudioPacket) -> bool {
        if !self.started_stream {
            if pkt.received_at.elapsed() > Duration::from_millis(60) {
                return true;
            }
            self.started_stream = true;
        }

        let (sr, ch) = match self.decoder.decode_au_f32(&pkt.payload, &mut self.pcm_buf) {
            Ok(v) => v,
            Err(e) => {
                warn!("Direct libavcodec AAC-ELD frame decode error (skipping AU): {e}");
                self.metrics.update(|m| m.last_error = Some(e.to_string()));
                return true;
            }
        };
        if self.pcm_buf.is_empty() || ch == 0 {
            return true;
        }

        let mut chunk_peak = 0.0_f32;
        for &s in &self.pcm_buf {
            let a = s.abs();
            if a > chunk_peak {
                chunk_peak = a;
            }
            if a > self.peak_abs {
                self.peak_abs = a;
            }
            if a >= 0.999 {
                self.clipping += 1;
            }
            self.sum_sq += (s as f64) * (s as f64);
            self.total_samples += 1;
        }
        self.pcm_frames += (self.pcm_buf.len() / ch as usize) as u64;

        let lat_ms = pkt.received_at.elapsed().as_secs_f32() * 1000.0;
        if self.latencies_ms.len() >= 256 {
            self.latencies_ms.pop_front();
        }
        self.latencies_ms.push_back(lat_ms);

        let pre_stats = self.wasapi.stats();
        // Smooth PI drift compensation inside `AudioOutput::push_pcm_f32` handles steady-state
        // clock drift with zero hard drops; only trigger emergency ceiling trim under extreme bursts.
        let mut trimmed = false;
        if pre_stats.occupancy_ms > self.policy.drift_trim_threshold_ms {
            self.high_occ_streak = self.high_occ_streak.saturating_add(1);
            if self.high_occ_streak >= 10 && (chunk_peak < 0.02 || self.high_occ_streak >= 30) {
                self.drift_trims += 1;
                self.high_occ_streak = 0;
                trimmed = true;
            }
        } else {
            self.high_occ_streak = 0;
        }

        if !trimmed {
            self.wasapi.push_pcm_f32(&self.pcm_buf, sr, ch as usize);
        }

        let st = self.wasapi.stats();
        if let Some(a_ntp_us) = pkt.ntp_media_time_us {
            let playback_host_us = self
                .av_sync
                .now_host_time_us()
                .saturating_add((st.occupancy_ms * 1000.0) as i64);
            let dec = self.av_sync.update_audio(ClockAnchor {
                epoch: self.session_epoch,
                provenance: TimestampProvenance::SourceTicks {
                    clock_hz: COREDEVICE_AUDIO_RATE_HZ,
                },
                media_time_us: a_ntp_us,
                host_time_us: playback_host_us,
            });
            self.telemetry
                .set_av_sync_full(dec.state.as_str(), dec.offset_ms, Some(dec.drift_ppm));
        }

        self.chunks_seen += 1;
        if self.chunks_seen.is_multiple_of(20) {
            self.flush_metrics(&st);
        }
        true
    }

    fn flush_metrics(&self, st: &crate::audio::AudioStats) {
        let rms_dbfs = if self.total_samples > 0 {
            let rms = (self.sum_sq / self.total_samples as f64).sqrt();
            if rms > 1e-9 {
                (20.0 * rms.log10()) as f32
            } else {
                -120.0
            }
        } else {
            -120.0
        };
        let (lat_avg, lat_p95) = compute_lat_stats(&self.latencies_ms);
        let sync_dec = self.av_sync.decision();
        let label = format!(
            "AAC-ELD ({}) -> {}",
            self.decoder.mode().short_label(),
            st.device_name
        );
        self.telemetry.set_audio_status(
            label.clone(),
            st.sample_rate_hz,
            st.channels,
            st.occupancy_ms,
            st.underruns,
        );
        self.telemetry.set_audio_overruns(st.overruns);
        self.metrics.update(|m| {
            m.backend_label = label;
            m.device_name = st.device_name.clone();
            m.sample_rate_hz = st.sample_rate_hz;
            m.channels = st.channels;
            m.pcm_frames_decoded = self.pcm_frames;
            m.drift_trims = self.drift_trims;
            m.peak_abs = self.peak_abs;
            m.rms_dbfs = rms_dbfs;
            m.clipping_samples = self.clipping;
            m.occupancy_ms = st.occupancy_ms;
            m.underruns = st.underruns;
            m.overruns = st.overruns;
            m.pipeline_latency_ms_avg = lat_avg;
            m.pipeline_latency_ms_p95 = lat_p95;
            m.av_sync_state = sync_dec.state.as_str().to_string();
            m.av_sync_offset_ms = sync_dec.offset_ms;
            m.av_sync_drift_ppm = sync_dec.drift_ppm;
        });
    }

    pub(super) fn stop(self) {
        let st = self.wasapi.stats();
        self.flush_metrics(&st);
        self.wasapi.flush();
    }
}
