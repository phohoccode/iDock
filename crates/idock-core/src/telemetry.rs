use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;

const DECODE_SAMPLE_WINDOW: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    Idle,
    Discovering,
    Probing,
    Streaming,
    Recovering,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub state: SessionState,
    pub active_video_backend: String,
    pub active_input_backend: String,
    pub acceleration_mode: String,
    pub fps: f32,
    pub decode_ms: f32,
    pub decode_p95_ms: f32,
    pub present_ms: f32,
    pub input_rtt_ms: f32,
    pub bitrate_kbps: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames_ingressed: u64,
    pub frames_decoded: u64,
    pub frames_presented: u64,
    /// Legacy alias retained for existing UI/CLI consumers; tracks presented frames when present
    /// instrumentation runs, falling back to decoded frames in headless probes.
    pub frames_rendered: u64,
    pub frames_dropped: u64,
    pub reconnect_count: u32,
    pub first_frame_ms: Option<u64>,
    pub last_error: Option<String>,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            state: SessionState::Idle,
            active_video_backend: "none".to_string(),
            active_input_backend: "none".to_string(),
            acceleration_mode: "unknown".to_string(),
            fps: 0.0,
            decode_ms: 0.0,
            decode_p95_ms: 0.0,
            present_ms: 0.0,
            input_rtt_ms: 0.0,
            bitrate_kbps: 0,
            frame_width: 0,
            frame_height: 0,
            frames_ingressed: 0,
            frames_decoded: 0,
            frames_presented: 0,
            frames_rendered: 0,
            frames_dropped: 0,
            reconnect_count: 0,
            first_frame_ms: None,
            last_error: None,
        }
    }
}

#[derive(Debug)]
struct InnerTelemetry {
    snapshot: TelemetrySnapshot,
    session_start: Instant,
    window_start: Instant,
    window_frames: u32,
    window_bytes: u64,
    decode_samples_ms: VecDeque<f32>,
}

#[derive(Debug, Clone)]
pub struct TelemetryTracker {
    inner: Arc<Mutex<InnerTelemetry>>,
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
                decode_samples_ms: VecDeque::with_capacity(DECODE_SAMPLE_WINDOW),
            })),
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
            guard.snapshot.fps = 0.0;
            guard.snapshot.decode_ms = 0.0;
            guard.snapshot.bitrate_kbps = 0;
            guard.window_frames = 0;
            guard.window_bytes = 0;
            guard.window_start = Instant::now();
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

    pub fn record_ingress(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frames_ingressed += 1;
        }
    }

    /// Records a decoded video frame (T12: separates decode counters from GPU present counters).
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
            guard.snapshot.decode_ms = if guard.snapshot.decode_ms == 0.0 {
                decode_ms
            } else {
                guard.snapshot.decode_ms * 0.8 + decode_ms * 0.2
            };

            if guard.decode_samples_ms.len() >= DECODE_SAMPLE_WINDOW {
                guard.decode_samples_ms.pop_front();
            }
            guard.decode_samples_ms.push_back(decode_ms);
            guard.snapshot.decode_p95_ms = compute_p95(&guard.decode_samples_ms);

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

    /// Records an actual GPU swapchain presentation (T12 / F29).
    pub fn record_present(&self, present_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frames_presented += 1;
            guard.snapshot.frames_rendered = guard.snapshot.frames_presented;
            guard.snapshot.present_ms = if guard.snapshot.present_ms == 0.0 {
                present_ms
            } else {
                guard.snapshot.present_ms * 0.8 + present_ms * 0.2
            };
        }
    }

    pub fn record_input_rtt(&self, rtt_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.input_rtt_ms = if guard.snapshot.input_rtt_ms == 0.0 {
                rtt_ms
            } else {
                guard.snapshot.input_rtt_ms * 0.75 + rtt_ms * 0.25
            };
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

    pub fn snapshot(&self) -> TelemetrySnapshot {
        self.inner
            .lock()
            .map(|g| g.snapshot.clone())
            .unwrap_or_default()
    }
}

fn compute_p95(samples: &VecDeque<f32>) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f32> = samples.iter().copied().collect();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let idx = ((sorted.len() as f32 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_decode_and_present_counters_and_computes_p95() {
        let tel = TelemetryTracker::new();
        for i in 1..=20 {
            tel.record_ingress();
            tel.record_frame(1179, 2556, 8000, i as f32);
        }
        tel.record_drop();
        tel.record_reconnect();
        let snap1 = tel.snapshot();
        assert_eq!(snap1.frames_ingressed, 20);
        assert_eq!(snap1.frames_decoded, 20);
        assert_eq!(snap1.frames_presented, 0);
        assert_eq!(snap1.frames_dropped, 1);
        assert_eq!(snap1.reconnect_count, 1);
        assert!(snap1.first_frame_ms.is_some());
        assert!((snap1.decode_p95_ms - 19.0).abs() < 0.01);

        tel.record_present(1.8);
        tel.record_present(2.2);
        let snap2 = tel.snapshot();
        assert_eq!(snap2.frames_presented, 2);
        assert_eq!(snap2.frames_rendered, 2);
        assert!(snap2.present_ms > 0.0);
    }
}
