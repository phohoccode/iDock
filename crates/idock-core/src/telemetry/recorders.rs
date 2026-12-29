use super::stats::{ewma, push_sample};
use super::TelemetryTracker;
use crate::video::{MediaId, RenderOutcome};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

impl TelemetryTracker {
    /// Records a verified upstream source timestamp tick (e.g. 90 kHz RTP) for honest source FPS
    /// cadence calculation (T09 / P06). Ignores duplicates (delta == 0) and huge gaps (>1s).
    pub fn record_source_timestamp(&self, timestamp_ticks: u32, clock_hz: u32) {
        if clock_hz == 0 {
            return;
        }
        if let Ok(mut guard) = self.inner.lock() {
            if let Some((prev_ts, prev_hz)) = guard.last_source_ts {
                if prev_hz == clock_hz {
                    let delta = timestamp_ticks.wrapping_sub(prev_ts);
                    if delta > 0 && delta < clock_hz {
                        let delta_ms = (delta as f64 / clock_hz as f64) * 1000.0;
                        push_sample(&mut guard.source_delta_ms_samples, delta_ms as f32);
                    }
                }
            }
            guard.last_source_ts = Some((timestamp_ticks, clock_hz));
        }
    }

    pub fn record_ingress(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frames_ingressed += 1;
            guard.ingress_window_count += 1;
            let elapsed = guard.ingress_window_start.elapsed().as_secs_f32();
            if elapsed >= 0.5 {
                guard.snapshot.received_fps = guard.ingress_window_count as f32 / elapsed;
                guard.ingress_window_count = 0;
                guard.ingress_window_start = Instant::now();
            }
        }
    }

    /// Records a decoded video frame (O(1) ring append; quantiles computed off-hot-path in `snapshot()`).
    pub fn record_frame(&self, width: u32, height: u32, encoded_bytes: usize, decode_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frame_width = width;
            guard.snapshot.frame_height = height;
            guard.snapshot.frames_decoded += 1;
            if guard.snapshot.frames_presented == 0 {
                guard.snapshot.frames_rendered = guard.snapshot.frames_decoded;
            }
            if guard.snapshot.first_frame_ms.is_none() {
                guard.snapshot.first_frame_ms =
                    Some(guard.session_start.elapsed().as_millis() as u64);
            }
            guard.snapshot.decode_ms = ewma(guard.snapshot.decode_ms, decode_ms, 0.2);
            push_sample(&mut guard.decode_samples_ms, decode_ms);

            guard.window_frames += 1;
            guard.window_bytes += encoded_bytes as u64;

            let elapsed = guard.window_start.elapsed().as_secs_f32();
            if elapsed >= 0.5 {
                guard.snapshot.fps = guard.window_frames as f32 / elapsed;
                guard.snapshot.bitrate_kbps =
                    ((guard.window_bytes as f32 * 8.0) / (elapsed * 1000.0)) as u32;
                guard.window_frames = 0;
                guard.window_bytes = 0;
                guard.window_start = Instant::now();
            }
        }
    }

    pub fn record_gpu_upload(&self, upload_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.gpu_upload_ms = ewma(guard.snapshot.gpu_upload_ms, upload_ms, 0.2);
            push_sample(&mut guard.upload_samples_ms, upload_ms);
        }
    }

    pub fn record_queue_wait(&self, wait_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.queue_wait_ms = ewma(guard.snapshot.queue_wait_ms, wait_ms, 0.2);
            push_sample(&mut guard.queue_wait_samples_ms, wait_ms);
        }
    }

    pub fn record_frame_age(&self, age_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frame_age_ms = ewma(guard.snapshot.frame_age_ms, age_ms, 0.2);
            push_sample(&mut guard.frame_age_samples_ms, age_ms);
        }
    }

    pub fn record_hid_queue_delay(&self, delay_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.hid_queue_ms = ewma(guard.snapshot.hid_queue_ms, delay_ms, 0.25);
            push_sample(&mut guard.hid_queue_samples_ms, delay_ms);
        }
    }

    pub fn record_hid_worker_queue_delay(&self, delay_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.hid_worker_queue_ms =
                ewma(guard.snapshot.hid_worker_queue_ms, delay_ms, 0.25);
            push_sample(&mut guard.hid_worker_queue_samples_ms, delay_ms);
        }
    }

    pub fn record_hid_send(&self, send_ms: f32, is_move: bool) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.hid_send_ms = ewma(guard.snapshot.hid_send_ms, send_ms, 0.25);
            push_sample(&mut guard.hid_send_samples_ms, send_ms);
            if is_move {
                push_sample(&mut guard.hid_move_send_samples_ms, send_ms);
            }
        }
    }

    #[inline]
    pub fn record_hid_http2_stall(&self, stall_us: u64) {
        self.hid_http2_stalls_atomic.fetch_add(1, Ordering::Relaxed);
        self.hid_http2_stall_us_atomic
            .fetch_add(stall_us, Ordering::Relaxed);
    }

    #[inline]
    pub fn record_hid_reopen(&self) {
        self.hid_reopen_count_atomic.fetch_add(1, Ordering::Relaxed);
    }

    #[inline]
    pub fn record_tunnel_retransmit(&self) {
        self.tunnel_retransmits_atomic
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Returns a lock-free atomic handle that transport layers (`jktcp`) can increment on
    /// inner TCP retransmissions without coupling to `TelemetryTracker`.
    #[inline]
    pub fn tunnel_retransmits_counter(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.tunnel_retransmits_atomic)
    }

    /// Records the exact typed GPU render pass outcome (T01 / T05 / S03).
    /// Surface reconfigurations NEVER increment `frames_presented` or `unique_frames_presented`,
    /// and repeated UI redraws NEVER inflate `unique_frames_presented`.
    pub fn record_render_outcome(&self, outcome: RenderOutcome, present_ms: f32) {
        self.record_render_outcome_with_source_dt(outcome, present_ms, None);
    }

    /// Records a GPU render outcome along with the verified upstream source inter-frame interval
    /// (`source_dt_ms`, e.g., from CoreDevice 24 kHz RTP ticks).
    ///
    /// When `source_dt_ms > 24.0 ms`, the iOS device itself intentionally paused or throttled to
    /// <=30 FPS on a static screen; excluding those intentional source pauses from the active
    /// `frame_time_samples_ms` ring prevents idle screen moments from corrupting `1% Low` and
    /// `FT P95`, while still faithfully capturing 100% of real PC/GPU/VSync stutters during
    /// active 60 FPS motion (`source_dt_ms <= 24.0 ms` or unknown).
    pub fn record_render_outcome_with_source_dt(
        &self,
        outcome: RenderOutcome,
        present_ms: f32,
        source_dt_ms: Option<f32>,
    ) {
        if let Ok(mut guard) = self.inner.lock() {
            match outcome {
                RenderOutcome::NewFrameSubmitted(id) => {
                    let now = Instant::now();
                    let is_source_idle_pause = source_dt_ms.is_some_and(|s| s > 24.0);
                    if let Some(prev) = guard.last_unique_present_at {
                        let dt_ms = now.saturating_duration_since(prev).as_secs_f32() * 1000.0;
                        if dt_ms > 0.1 && dt_ms < 2000.0 {
                            // Always record unfiltered raw inter-present frame time for honest telemetry
                            push_sample(&mut guard.raw_frame_time_samples_ms, dt_ms);
                            // Also record source-adjusted active-cadence frame time when source is active
                            if !is_source_idle_pause {
                                guard.snapshot.frame_time_ms =
                                    ewma(guard.snapshot.frame_time_ms, dt_ms, 0.2);
                                push_sample(&mut guard.frame_time_samples_ms, dt_ms);
                            }
                        }
                    }
                    guard.last_unique_present_at = Some(now);
                    guard.snapshot.unique_frames_presented += 1;
                    guard.snapshot.frames_presented += 1;
                    guard.snapshot.frames_rendered = guard.snapshot.unique_frames_presented;
                    guard.snapshot.redraw_count += 1;
                    guard.snapshot.last_presented_seq = id.sequence;
                    guard.snapshot.present_ms = ewma(guard.snapshot.present_ms, present_ms, 0.2);
                    push_sample(&mut guard.present_samples_ms, present_ms);
                    guard.present_window_unique += 1;
                    guard.present_window_redraws += 1;
                }
                RenderOutcome::RepeatedRedraw => {
                    guard.snapshot.duplicate_presents += 1;
                    guard.snapshot.redraw_count += 1;
                    guard.snapshot.present_ms = ewma(guard.snapshot.present_ms, present_ms, 0.2);
                    push_sample(&mut guard.present_samples_ms, present_ms);
                    guard.present_window_redraws += 1;
                }
                RenderOutcome::SurfaceReconfigured => {
                    guard.snapshot.surface_reconfigures += 1;
                }
                RenderOutcome::NoFrame => {
                    guard.snapshot.redraw_count += 1;
                    guard.present_window_redraws += 1;
                }
            }

            let elapsed = guard.present_window_start.elapsed().as_secs_f32();
            if elapsed >= 0.5 {
                let unique_rate = guard.present_window_unique as f32 / elapsed;
                let redraw_rate = guard.present_window_redraws as f32 / elapsed;
                guard.snapshot.unique_presented_fps = unique_rate;
                guard.snapshot.redraw_rate_hz = redraw_rate;
                guard.snapshot.gpu_render_fps = redraw_rate;
                guard.present_window_unique = 0;
                guard.present_window_redraws = 0;
                guard.present_window_start = Instant::now();
            }
        }
    }

    /// Backwards-compatible wrapper for recording a unique GPU swapchain presentation.
    pub fn record_present(&self, present_ms: f32) {
        let next_seq = self
            .inner
            .lock()
            .map(|g| g.snapshot.last_presented_seq + 1)
            .unwrap_or(1);
        self.record_render_outcome(
            RenderOutcome::NewFrameSubmitted(MediaId::new(0, next_seq)),
            present_ms,
        );
    }

    pub fn record_input_rtt(&self, rtt_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.input_rtt_ms = ewma(guard.snapshot.input_rtt_ms, rtt_ms, 0.25);
        }
    }

    pub fn record_compressed_drop(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.compressed_drops += 1;
            guard.snapshot.frames_dropped += 1;
        }
    }

    pub fn record_decoded_drop(&self, count: u64) {
        if count == 0 {
            return;
        }
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.decoded_drops += count;
            guard.snapshot.frames_dropped += count;
        }
    }

    pub fn record_discontinuity(&self) {
        self.discontinuities_atomic.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.discontinuities += 1;
        }
    }

    pub fn record_drop(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frames_dropped += 1;
        }
    }

    pub fn record_reconnect(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.reconnect_count += 1;
        }
    }

    pub fn record_error(&self, err: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.last_error = Some(err.into());
        }
    }
}
