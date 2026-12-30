mod recorders;
mod snapshot;
mod stats;
#[cfg(test)]
mod tests;

pub use snapshot::{MetricConfidence, SessionState, TelemetrySnapshot};

use crate::video::TimestampProvenance;
use stats::{
    compute_quantile, compute_quantiles, sample_process_cpu_time_100ns, STAGE_SAMPLE_WINDOW,
};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug)]
pub(super) struct InnerTelemetry {
    pub(super) snapshot: TelemetrySnapshot,
    pub(super) session_start: Instant,
    pub(super) window_start: Instant,
    pub(super) window_frames: u32,
    pub(super) window_bytes: u64,
    pub(super) present_window_start: Instant,
    pub(super) present_window_unique: u32,
    pub(super) present_window_redraws: u32,
    pub(super) ingress_window_start: Instant,
    pub(super) ingress_window_count: u32,
    pub(super) last_source_ts: Option<(u32, u32)>,
    pub(super) last_unique_present_at: Option<Instant>,
    pub(super) active_cadence_ms: Option<f32>,
    pub(super) pending_cadence_ms: Option<f32>,
    pub(super) pending_cadence_streak: u8,
    pub(super) last_present_drops: u64,
    pub(super) source_delta_ms_samples: VecDeque<(Instant, f32)>,
    pub(super) frame_time_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) raw_frame_time_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) decode_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) upload_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) queue_wait_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) frame_age_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) present_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) hid_queue_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) hid_worker_queue_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) hid_send_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) hid_move_send_samples_ms: VecDeque<(Instant, f32)>,
    pub(super) last_cpu_sample: Option<(Instant, u64)>,
}

#[derive(Debug, Clone)]
pub struct TelemetryTracker {
    pub(super) inner: Arc<Mutex<InnerTelemetry>>,
    pub(super) session_epoch_atomic: Arc<AtomicU64>,
    pub(super) audio_rtp_packets_atomic: Arc<AtomicU64>,
    pub(super) audio_rtp_pt_atomic: Arc<std::sync::atomic::AtomicU8>,
    pub(super) audio_active_packets_atomic: Arc<AtomicU64>,
    pub(super) audio_channel_drops_atomic: Arc<AtomicU64>,
    pub(super) discontinuities_atomic: Arc<AtomicU64>,
    pub(super) input_pointer_events_atomic: Arc<AtomicU64>,
    pub(super) input_typing_events_atomic: Arc<AtomicU64>,
    pub(super) hid_http2_stalls_atomic: Arc<AtomicU64>,
    pub(super) hid_http2_stall_us_atomic: Arc<AtomicU64>,
    pub(super) hid_reopen_count_atomic: Arc<AtomicU64>,
    pub(super) tunnel_retransmits_atomic: Arc<AtomicU64>,
    pub(super) is_landscape_atomic: Arc<AtomicBool>,
    pub(super) origin: Instant,
    pub(super) last_pointer_ms_atomic: Arc<AtomicU64>,
    pub(super) last_typing_ms_atomic: Arc<AtomicU64>,
    pub(super) last_video_channel_rx_ms_atomic: Arc<AtomicU64>,
}

impl Default for TelemetryTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryTracker {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            inner: Arc::new(Mutex::new(InnerTelemetry {
                snapshot: TelemetrySnapshot::default(),
                session_start: now,
                window_start: now,
                window_frames: 0,
                window_bytes: 0,
                present_window_start: now,
                present_window_unique: 0,
                present_window_redraws: 0,
                ingress_window_start: now,
                ingress_window_count: 0,
                last_source_ts: None,
                last_unique_present_at: None,
                active_cadence_ms: None,
                pending_cadence_ms: None,
                pending_cadence_streak: 0,
                last_present_drops: 0,
                source_delta_ms_samples: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                frame_time_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                raw_frame_time_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                decode_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                upload_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                queue_wait_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                frame_age_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                present_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                hid_queue_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                hid_worker_queue_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                hid_send_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                hid_move_send_samples_ms: VecDeque::with_capacity(STAGE_SAMPLE_WINDOW),
                last_cpu_sample: sample_process_cpu_time_100ns().map(|t| (now, t)),
            })),
            session_epoch_atomic: Arc::new(AtomicU64::new(0)),
            audio_rtp_packets_atomic: Arc::new(AtomicU64::new(0)),
            audio_rtp_pt_atomic: Arc::new(std::sync::atomic::AtomicU8::new(u8::MAX)),
            audio_active_packets_atomic: Arc::new(AtomicU64::new(0)),
            audio_channel_drops_atomic: Arc::new(AtomicU64::new(0)),
            discontinuities_atomic: Arc::new(AtomicU64::new(0)),
            input_pointer_events_atomic: Arc::new(AtomicU64::new(0)),
            input_typing_events_atomic: Arc::new(AtomicU64::new(0)),
            hid_http2_stalls_atomic: Arc::new(AtomicU64::new(0)),
            hid_http2_stall_us_atomic: Arc::new(AtomicU64::new(0)),
            hid_reopen_count_atomic: Arc::new(AtomicU64::new(0)),
            tunnel_retransmits_atomic: Arc::new(AtomicU64::new(0)),
            is_landscape_atomic: Arc::new(AtomicBool::new(false)),
            origin: now,
            last_pointer_ms_atomic: Arc::new(AtomicU64::new(0)),
            last_typing_ms_atomic: Arc::new(AtomicU64::new(0)),
            last_video_channel_rx_ms_atomic: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Lock-free hot-path getter for the current monotonic session epoch.
    #[inline]
    pub fn session_epoch(&self) -> u64 {
        self.session_epoch_atomic.load(Ordering::Relaxed)
    }

    /// Lock-free hot-path getter for total observed audio RTP packets.
    #[inline]
    pub fn audio_rtp_packets(&self) -> u64 {
        self.audio_rtp_packets_atomic.load(Ordering::Relaxed)
    }

    /// Lock-free hot-path getter for total video stream discontinuities.
    #[inline]
    pub fn discontinuities(&self) -> u64 {
        self.discontinuities_atomic.load(Ordering::Relaxed)
    }

    /// Lock-free hot-path recorder for dropped audio RTP packets when audio channel is full.
    #[inline]
    pub fn record_audio_channel_drop(&self) {
        self.audio_channel_drops_atomic
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Lock-free hot-path recorder for active (non-silence) audio packets.
    #[inline]
    pub fn record_audio_active_packet(&self) {
        self.audio_active_packets_atomic
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Lock-free hot-path recorder for mouse/touch pointer activity.
    #[inline]
    pub fn record_pointer_input(&self) {
        self.input_pointer_events_atomic
            .fetch_add(1, Ordering::Relaxed);
        let ms = self.origin.elapsed().as_millis() as u64;
        self.last_pointer_ms_atomic
            .store(ms.max(1), Ordering::Relaxed);
    }

    /// Lock-free hot-path recorder for keyboard/IME/clipboard typing activity.
    #[inline]
    pub fn record_typing_input(&self) {
        self.input_typing_events_atomic
            .fetch_add(1, Ordering::Relaxed);
        let ms = self.origin.elapsed().as_millis() as u64;
        self.last_typing_ms_atomic
            .store(ms.max(1), Ordering::Relaxed);
    }

    /// Lock-free hot-path recorder for ANY video UDP channel traffic (RTP or RTCP SR).
    #[inline]
    pub fn record_video_channel_rx(&self) {
        let ms = self.origin.elapsed().as_millis() as u64;
        self.last_video_channel_rx_ms_atomic
            .store(ms.max(1), Ordering::Relaxed);
    }

    /// Lock-free hot-path setter for mirrored display landscape state.
    #[inline]
    pub fn set_landscape(&self, landscape: bool) {
        self.is_landscape_atomic.store(landscape, Ordering::Relaxed);
    }

    /// Seconds elapsed since the last pointer/touch event (`999.0` if never observed).
    pub fn secs_since_last_pointer(&self) -> f32 {
        let last = self.last_pointer_ms_atomic.load(Ordering::Relaxed);
        if last == 0 {
            return 999.0;
        }
        let now = self.origin.elapsed().as_millis() as u64;
        now.saturating_sub(last) as f32 / 1000.0
    }

    /// Seconds elapsed since the last keyboard/typing event (`999.0` if never observed).
    pub fn secs_since_last_typing(&self) -> f32 {
        let last = self.last_typing_ms_atomic.load(Ordering::Relaxed);
        if last == 0 {
            return 999.0;
        }
        let now = self.origin.elapsed().as_millis() as u64;
        now.saturating_sub(last) as f32 / 1000.0
    }

    /// Seconds elapsed since the last video UDP channel packet (`0.0` if stream hasn't reported yet).
    pub fn secs_since_video_channel_rx(&self) -> f32 {
        let last = self.last_video_channel_rx_ms_atomic.load(Ordering::Relaxed);
        if last == 0 {
            return 0.0;
        }
        let now = self.origin.elapsed().as_millis() as u64;
        now.saturating_sub(last) as f32 / 1000.0
    }

    pub fn set_network_metrics(&self, jitter_ms: f32, packet_loss_pct: f32, health: &str) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.network_jitter_ms = jitter_ms;
            guard.snapshot.packet_loss_pct = packet_loss_pct;
            guard.snapshot.network_health = health.to_string();
        }
    }

    pub fn set_adaptive_state(
        &self,
        workload: &str,
        status_vi: String,
        hud_summary: String,
        audio_target_ms: f32,
    ) {
        self.set_adaptive_state_bilingual(
            workload,
            status_vi,
            String::new(),
            hud_summary,
            audio_target_ms,
        );
    }

    pub fn set_adaptive_state_bilingual(
        &self,
        workload: &str,
        status_vi: String,
        status_en: String,
        hud_summary: String,
        audio_target_ms: f32,
    ) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.adaptive_workload = workload.to_string();
            guard.snapshot.adaptive_status_vi = status_vi;
            guard.snapshot.adaptive_status_en = status_en;
            guard.snapshot.adaptive_hud_summary = hud_summary;
            guard.snapshot.adaptive_audio_target_ms = audio_target_ms;
        }
    }

    pub fn record_freeze_recovery(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.freeze_recoveries = guard.snapshot.freeze_recoveries.saturating_add(1);
        }
    }

    pub fn record_decoder_fallback(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.decoder_fallbacks = guard.snapshot.decoder_fallbacks.saturating_add(1);
        }
    }

    pub fn reset_session_clock(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.session_start = Instant::now();
            guard.snapshot.first_frame_ms = None;
        }
    }

    /// Resets live streaming counters (FPS/decode/bitrate) when entering Recovering/Disconnected
    /// so UI overlays never display stale frozen USB throughput numbers during hot-swap.
    pub fn reset_live_metrics(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            let now = Instant::now();
            guard.snapshot.source_fps = 0.0;
            guard.snapshot.received_fps = 0.0;
            guard.snapshot.fps = 0.0;
            guard.snapshot.unique_presented_fps = 0.0;
            guard.snapshot.gpu_render_fps = 0.0;
            guard.snapshot.fps_1pct_low = 0.0;
            guard.snapshot.raw_fps_1pct_low = 0.0;
            guard.snapshot.redraw_rate_hz = 0.0;
            guard.snapshot.decode_ms = 0.0;
            guard.snapshot.bitrate_kbps = 0;
            guard.window_frames = 0;
            guard.window_bytes = 0;
            guard.window_start = now;
            guard.present_window_unique = 0;
            guard.present_window_redraws = 0;
            guard.present_window_start = now;
            guard.ingress_window_count = 0;
            guard.ingress_window_start = now;
            guard.last_source_ts = None;
            guard.last_unique_present_at = None;
            guard.active_cadence_ms = None;
            guard.pending_cadence_ms = None;
            guard.pending_cadence_streak = 0;
            guard.last_present_drops =
                guard.snapshot.compressed_drops + guard.snapshot.decoded_drops;
            guard.source_delta_ms_samples.clear();
            guard.frame_time_samples_ms.clear();
            guard.raw_frame_time_samples_ms.clear();
            guard.snapshot.frame_time_ms = 0.0;
        }
    }

    pub fn set_session_epoch(&self, epoch: u64) {
        self.session_epoch_atomic.store(epoch, Ordering::Relaxed);
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.session_epoch = epoch;
        }
    }

    pub fn set_timestamp_provenance(&self, provenance: TimestampProvenance) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.timestamp_provenance = provenance;
        }
    }

    pub fn set_state(&self, state: SessionState) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.state = state;
            if state == SessionState::Streaming {
                guard.snapshot.last_error = None;
            }
        }
    }

    pub fn set_backends(&self, video: impl Into<String>, input: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.active_video_backend = video.into();
            guard.snapshot.active_input_backend = input.into();
        }
    }

    pub fn set_acceleration_mode(&self, mode: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.acceleration_mode = mode.into();
        }
    }

    pub fn set_pipeline_transfer_mode(&self, mode: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.pipeline_transfer_mode = mode.into();
        }
    }

    pub fn set_gpu_adapter(&self, adapter: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.gpu_adapter = adapter.into();
        }
    }

    pub fn set_renderer_gpu_adapter(&self, adapter: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.renderer_gpu_adapter = adapter.into();
        }
    }

    pub fn set_monitor_refresh_hz(&self, hz: Option<f32>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.monitor_refresh_hz = hz;
        }
    }

    pub fn set_requested_fps(&self, fps: u32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.requested_fps = fps;
        }
    }

    pub fn set_configured_fps(&self, fps: u32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.configured_fps = fps;
        }
    }

    pub fn set_effective_fps_cap(&self, cap: Option<u32>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.effective_fps_cap = cap;
        }
    }

    pub fn set_negotiated_fps(&self, negotiated: Option<u32>, fallback_reason: Option<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.negotiated_fps = negotiated;
            guard.snapshot.fps_fallback_reason = fallback_reason;
        }
    }

    pub fn set_audio_overruns(&self, overruns: u64) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.audio_overruns = overruns;
        }
    }

    pub fn set_av_sync_full(&self, state: &str, offset_ms: Option<f32>, drift_ppm: Option<f32>) {
        if let Ok(mut guard) = self.inner.lock() {
            if guard.snapshot.av_sync_state != state {
                guard.snapshot.av_sync_state.clear();
                guard.snapshot.av_sync_state.push_str(state);
            }
            guard.snapshot.av_offset_ms = offset_ms;
            guard.snapshot.av_drift_ppm = drift_ppm;
        }
    }

    pub fn set_cpu_gpu_usage(&self, cpu_pct: Option<f32>, gpu_pct: Option<f32>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.cpu_usage_pct = cpu_pct;
            guard.snapshot.gpu_usage_pct = gpu_pct;
        }
    }

    pub fn set_audio_status(
        &self,
        backend: impl Into<String>,
        sample_rate_hz: u32,
        channels: u16,
        buffer_ms: f32,
        underruns: u64,
    ) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.audio_backend = backend.into();
            guard.snapshot.audio_sample_rate_hz = sample_rate_hz;
            guard.snapshot.audio_channels = channels;
            guard.snapshot.audio_buffer_ms = buffer_ms;
            guard.snapshot.audio_underruns = underruns;
        }
    }

    #[inline]
    pub fn record_audio_rtp_packet(&self, payload_type: u8) {
        self.audio_rtp_packets_atomic
            .fetch_add(1, Ordering::Relaxed);
        self.audio_rtp_pt_atomic
            .store(payload_type, Ordering::Relaxed);
    }

    pub fn set_av_sync(&self, state: &str, offset_ms: Option<f32>) {
        if let Ok(mut guard) = self.inner.lock() {
            if guard.snapshot.av_sync_state != state {
                guard.snapshot.av_sync_state.clear();
                guard.snapshot.av_sync_state.push_str(state);
            }
            guard.snapshot.av_offset_ms = offset_ms;
        }
    }

    /// Produces a point-in-time snapshot, computing stage quantiles off the frame hot path (A01).
    pub fn snapshot(&self) -> TelemetrySnapshot {
        self.snapshot_at(Instant::now())
    }

    pub(super) fn snapshot_at(&self, now: Instant) -> TelemetrySnapshot {
        let Ok(mut guard) = self.inner.lock() else {
            return TelemetrySnapshot::default();
        };
        if let Some(cur_cpu_100ns) = sample_process_cpu_time_100ns() {
            if let Some((prev_t, prev_cpu)) = guard.last_cpu_sample {
                let wall_100ns = now.saturating_duration_since(prev_t).as_nanos() / 100;
                if wall_100ns >= 2_500_000 {
                    let cpu_delta = cur_cpu_100ns.saturating_sub(prev_cpu) as f64;
                    let cores = std::thread::available_parallelism()
                        .map(|n| n.get() as f64)
                        .unwrap_or(1.0)
                        .max(1.0);
                    let pct = ((cpu_delta / (wall_100ns as f64 * cores)) * 100.0).clamp(0.0, 100.0);
                    guard.snapshot.cpu_usage_pct = Some(pct as f32);
                    guard.last_cpu_sample = Some((now, cur_cpu_100ns));
                }
            } else {
                guard.last_cpu_sample = Some((now, cur_cpu_100ns));
            }
        }
        let mut snap = guard.snapshot.clone();
        let (d50, d95, d99, dmax) = compute_quantiles(&guard.decode_samples_ms, now);
        snap.decode_p50_ms = d50;
        snap.decode_p95_ms = d95;
        snap.decode_p99_ms = d99;
        snap.decode_max_ms = dmax;
        snap.gpu_upload_p95_ms = compute_quantile(&guard.upload_samples_ms, 0.95, now);
        snap.queue_wait_p95_ms = compute_quantile(&guard.queue_wait_samples_ms, 0.95, now);
        let (fa50, fa95, fa99, _) = compute_quantiles(&guard.frame_age_samples_ms, now);
        snap.frame_age_p50_ms = fa50;
        snap.frame_age_p95_ms = fa95;
        snap.frame_age_p99_ms = fa99;
        snap.present_p95_ms = compute_quantile(&guard.present_samples_ms, 0.95, now);
        let (hq50, hq95, hq99, _) = compute_quantiles(&guard.hid_queue_samples_ms, now);
        snap.hid_queue_p95_ms = hq95;
        snap.hid_queue_p99_ms = hq99;
        let (hwq50, hwq95, hwq99, _) = compute_quantiles(&guard.hid_worker_queue_samples_ms, now);
        snap.hid_worker_queue_p95_ms = hwq95;
        snap.hid_worker_queue_p99_ms = hwq99;
        let (hs50, hs95, hs99, _) = compute_quantiles(&guard.hid_send_samples_ms, now);
        snap.hid_send_p50_ms = hs50;
        snap.hid_send_p95_ms = hs95;
        snap.hid_send_p99_ms = hs99;
        let (hm50, hm95, hm99, _) = compute_quantiles(&guard.hid_move_send_samples_ms, now);
        snap.hid_move_send_p50_ms = hm50;
        snap.hid_move_send_p95_ms = hm95;
        snap.hid_move_send_p99_ms = hm99;
        snap.hid_http2_stalls = self.hid_http2_stalls_atomic.load(Ordering::Relaxed);
        snap.hid_http2_stall_ms_total =
            self.hid_http2_stall_us_atomic.load(Ordering::Relaxed) as f32 / 1000.0;
        snap.hid_reopen_count = self.hid_reopen_count_atomic.load(Ordering::Relaxed);
        snap.tunnel_retransmits = self.tunnel_retransmits_atomic.load(Ordering::Relaxed);
        if !guard.hid_send_samples_ms.is_empty() && !guard.frame_age_samples_ms.is_empty() {
            snap.input_to_photon_est_ms = Some(hq50 + hwq50 + hs50 + fa50);
            snap.input_to_photon_confidence = MetricConfidence::Estimated;
        }
        let (ft50, ft95, ft99, _) = compute_quantiles(&guard.frame_time_samples_ms, now);
        snap.frame_time_p50_ms = ft50;
        snap.frame_time_p95_ms = ft95;
        snap.frame_time_p99_ms = ft99;
        snap.fps_1pct_low = if ft99 > 0.1 { 1000.0 / ft99 } else { 0.0 };
        let (rft50, rft95, rft99, _) = compute_quantiles(&guard.raw_frame_time_samples_ms, now);
        snap.raw_frame_time_p50_ms = rft50;
        snap.raw_frame_time_p95_ms = rft95;
        snap.raw_frame_time_p99_ms = rft99;
        snap.raw_fps_1pct_low = if rft99 > 0.1 { 1000.0 / rft99 } else { 0.0 };
        if !guard.source_delta_ms_samples.is_empty() {
            let median_dt_ms = compute_quantile(&guard.source_delta_ms_samples, 0.50, now);
            if median_dt_ms > 0.1 {
                snap.source_fps = 1000.0 / median_dt_ms;
            }
        }
        snap.audio_rtp_packets = self.audio_rtp_packets_atomic.load(Ordering::Relaxed);
        let pt = self.audio_rtp_pt_atomic.load(Ordering::Relaxed);
        if pt != u8::MAX {
            snap.audio_rtp_payload_type = Some(pt);
        }
        snap.audio_active_packets = self.audio_active_packets_atomic.load(Ordering::Relaxed);
        snap.audio_channel_drops = self.audio_channel_drops_atomic.load(Ordering::Relaxed);
        snap.discontinuities = self
            .discontinuities_atomic
            .load(Ordering::Relaxed)
            .max(snap.discontinuities);
        snap.input_pointer_events = self.input_pointer_events_atomic.load(Ordering::Relaxed);
        snap.input_typing_events = self.input_typing_events_atomic.load(Ordering::Relaxed);
        snap.is_landscape = self.is_landscape_atomic.load(Ordering::Relaxed);
        snap
    }
}
