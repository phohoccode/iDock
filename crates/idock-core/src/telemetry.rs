use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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
    pub fps: f32,
    pub decode_ms: f32,
    pub input_rtt_ms: f32,
    pub bitrate_kbps: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames_rendered: u64,
    pub frames_dropped: u64,
    pub reconnect_count: u32,
    pub last_error: Option<String>,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            state: SessionState::Idle,
            active_video_backend: "none".to_string(),
            active_input_backend: "none".to_string(),
            fps: 0.0,
            decode_ms: 0.0,
            input_rtt_ms: 0.0,
            bitrate_kbps: 0,
            frame_width: 0,
            frame_height: 0,
            frames_rendered: 0,
            frames_dropped: 0,
            reconnect_count: 0,
            last_error: None,
        }
    }
}

#[derive(Debug)]
struct InnerTelemetry {
    snapshot: TelemetrySnapshot,
    window_start: Instant,
    window_frames: u32,
    window_bytes: u64,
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
        Self {
            inner: Arc::new(Mutex::new(InnerTelemetry {
                snapshot: TelemetrySnapshot::default(),
                window_start: Instant::now(),
                window_frames: 0,
                window_bytes: 0,
            })),
        }
    }

    pub fn set_state(&self, state: SessionState) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.state = state;
        }
    }

    pub fn set_backends(&self, video: impl Into<String>, input: impl Into<String>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.active_video_backend = video.into();
            guard.snapshot.active_input_backend = input.into();
        }
    }

    pub fn record_frame(&self, width: u32, height: u32, encoded_bytes: usize, decode_ms: f32) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.snapshot.frame_width = width;
            guard.snapshot.frame_height = height;
            guard.snapshot.frames_rendered += 1;
            guard.snapshot.decode_ms = if guard.snapshot.decode_ms == 0.0 {
                decode_ms
            } else {
                guard.snapshot.decode_ms * 0.8 + decode_ms * 0.2
            };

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
