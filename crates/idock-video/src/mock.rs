use async_trait::async_trait;
use idock_core::{
    FrameMeta, MediaId, PixelFormat, Point, PooledBytes, Result, SessionState, TelemetryTracker,
    TimestampProvenance, VideoFrame, VideoSource,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Synthetic 60fps interactive iPhone frame generator for offline demos, GPU benchmarking,
/// and testing mouse/drag/keyboard coordinate mapping without a physical iPhone attached.
pub struct MockVideoSource {
    width: u32,
    height: u32,
    target_fps: u32,
    last_touch: Arc<Mutex<Option<Point>>>,
    telemetry: TelemetryTracker,
}

impl MockVideoSource {
    pub fn new(
        width: u32,
        height: u32,
        target_fps: u32,
        last_touch: Arc<Mutex<Option<Point>>>,
        telemetry: TelemetryTracker,
    ) -> Self {
        Self {
            width,
            height,
            target_fps: target_fps.clamp(15, 120),
            last_touch,
            telemetry,
        }
    }
}

#[async_trait]
impl VideoSource for MockVideoSource {
    fn backend_name(&self) -> &'static str {
        "Mock 60fps Interactive Simulator"
    }

    async fn run(
        self: Box<Self>,
        tx: watch::Sender<Option<VideoFrame>>,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let frame_interval = Duration::from_secs_f64(1.0 / self.target_fps as f64);
        let started = Instant::now();
        let mut next_deadline = tokio::time::Instant::now();
        let mut seq: u64 = 0;

        self.telemetry
            .set_timestamp_provenance(TimestampProvenance::Synthetic);
        self.telemetry.set_state(SessionState::Streaming);

        loop {
            if *shutdown.borrow() {
                break;
            }

            let t0 = Instant::now();
            self.telemetry.record_ingress();
            let elapsed_sec = started.elapsed().as_secs_f32();
            let touch = self.last_touch.lock().ok().and_then(|g| *g);
            let pixels = render_mock_iphone_frame(self.width, self.height, elapsed_sec, touch);
            let decoded_at = Instant::now();
            let decode_ms = decoded_at.duration_since(t0).as_secs_f32() * 1000.0;

            seq += 1;
            self.telemetry
                .record_frame(self.width, self.height, pixels.len() / 12, decode_ms);

            let frame = VideoFrame {
                width: self.width,
                height: self.height,
                stride: 0,
                format: PixelFormat::Rgba8,
                pts_us: started.elapsed().as_micros() as u64,
                frame_seq: seq,
                meta: FrameMeta {
                    id: MediaId::new(0, seq),
                    pts_provenance: TimestampProvenance::Synthetic,
                    source_timestamp: None,
                    ntp_media_time_us: None,
                    ingress_at: Some(t0),
                    decoded_at: Some(decoded_at),
                    is_keyframe: true,
                    color_range: idock_core::ColorRange::Full,
                },
                data: PooledBytes::from_vec(pixels),
            };
            let _ = tx.send(Some(frame));

            let now = tokio::time::Instant::now();
            next_deadline = advance_monotonic_deadline(next_deadline, now, frame_interval);
            if next_deadline > now {
                tokio::select! {
                    _ = shutdown.changed() => {
                        if *shutdown.borrow() {
                            break;
                        }
                    }
                    _ = tokio::time::sleep_until(next_deadline) => {}
                }
            } else {
                // Yield cooperatively without busy-spinning when catching up a single late tick.
                tokio::task::yield_now().await;
            }
        }

        Ok(())
    }
}

/// Advances a monotonic frame deadline by one exact `frame_interval` without accumulating
/// OS sleep quantization error. If wall time has fallen behind by more than 3 frames (e.g.
/// host suspend or debugger pause), resynchronizes cleanly to `now + frame_interval` so the
/// generator never emits a catch-up burst storm.
#[inline]
fn advance_monotonic_deadline(
    prev_deadline: tokio::time::Instant,
    now: tokio::time::Instant,
    frame_interval: Duration,
) -> tokio::time::Instant {
    let candidate = prev_deadline + frame_interval;
    let max_lag = frame_interval.saturating_mul(3);
    if now.saturating_duration_since(candidate) > max_lag {
        now + frame_interval
    } else {
        candidate
    }
}

fn render_mock_iphone_frame(
    width: u32,
    height: u32,
    time_s: f32,
    last_touch: Option<Point>,
) -> Vec<u8> {
    let mut data = vec![0u8; (width * height * 4) as usize];
    let phase = (time_s * 0.9).sin() * 0.5 + 0.5;
    let w_f = width as f32;
    let h_f = height as f32;

    // Animated Dynamic Island pill & glass cards simulating an iOS Home Screen
    let island_x0 = (width as f32 * 0.34) as u32;
    let island_x1 = (width as f32 * 0.66) as u32;
    let island_y0 = 14u32;
    let island_y1 = 40u32;

    // Animated dock bar near bottom
    let dock_y0 = (height as f32 * 0.87) as u32;
    let dock_y1 = (height as f32 * 0.96) as u32;
    let dock_x0 = (width as f32 * 0.06) as u32;
    let dock_x1 = (width as f32 * 0.94) as u32;

    // Moving latency-test bar
    let bar_x = ((time_s * 180.0) as u32) % width.max(1);

    for y in 0..height {
        let ny = y as f32 / h_f;
        for x in 0..width {
            let nx = x as f32 / w_f;
            let idx = ((y * width + x) * 4) as usize;

            // Deep iOS-style animated wallpaper gradient
            let mut r = (22.0 + 48.0 * nx + 55.0 * phase * (1.0 - ny)).min(255.0) as u8;
            let mut g = (30.0 + 95.0 * (1.0 - ny) + 35.0 * (1.0 - phase)).min(255.0) as u8;
            let mut b = (78.0 + 145.0 * (1.0 - nx * 0.4) + 30.0 * ny).min(255.0) as u8;

            // App icon grid (4 columns x 4 rows)
            if y > 90 && y < 440 {
                let gx = (x.saturating_sub(24)) % 88;
                let gy = (y.saturating_sub(90)) % 88;
                if x >= 24 && x < width.saturating_sub(24) && gx < 60 && gy < 60 {
                    let col = (x - 24) / 88;
                    let row = (y - 90) / 88;
                    r = ((col * 55 + 70) % 240) as u8;
                    g = ((row * 45 + 110) % 240) as u8;
                    b = (((col + row) * 40 + 160) % 255) as u8;
                }
            }

            // Frosted Dock background
            if x >= dock_x0 && x <= dock_x1 && y >= dock_y0 && y <= dock_y1 {
                r = r.saturating_add(45);
                g = g.saturating_add(45);
                b = b.saturating_add(55);
            }

            // Dynamic Island
            if x >= island_x0 && x <= island_x1 && y >= island_y0 && y <= island_y1 {
                r = 10;
                g = 12;
                b = 16;
            }

            // Smooth latency sweep indicator band (middle-lower area)
            if y >= 500 && y <= 516 && x.abs_diff(bar_x) < 18 {
                r = 80;
                g = 245;
                b = 185;
            }

            // Interactive touch ripple feedback when user clicks/drags on desktop window
            if let Some(pt) = last_touch {
                let dx = x as f32 - pt.x as f32;
                let dy = y as f32 - pt.y as f32;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 24.0 && dist > 16.0 {
                    r = 255;
                    g = 235;
                    b = 90;
                } else if dist <= 6.0 {
                    r = 255;
                    g = 110;
                    b = 95;
                }
            }

            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = 255;
        }
    }

    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monotonic_deadline_prevents_drift_accumulation_and_resyncs_after_stall() {
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let t0 = tokio::time::Instant::now();
        let mut deadline = t0;
        let mut sim_now = t0;

        // Simulate 600 frames with Windows 15.625ms quantized wakeups (alternating 5ms render +
        // 15.625ms or 31.25ms ticks): deadline must advance strictly monotonically without drift.
        for i in 1..=600u32 {
            sim_now += Duration::from_millis(if i % 2 == 0 { 16 } else { 17 });
            deadline = advance_monotonic_deadline(deadline, sim_now, interval);
        }
        let expected_span = interval * 600;
        let actual_span = deadline.duration_since(t0);
        assert!(
            actual_span.abs_diff(expected_span) < Duration::from_millis(1),
            "monotonic deadline drifted over 600 frames: actual={actual_span:?} expected={expected_span:?}"
        );

        // Simulate a 2-second OS suspend stall -> must resync instead of emitting a 120-frame burst
        let after_stall = deadline + Duration::from_secs(2);
        let resynced = advance_monotonic_deadline(deadline, after_stall, interval);
        assert_eq!(resynced, after_stall + interval);
    }

    #[tokio::test]
    async fn mock_video_source_paces_near_requested_60fps_without_busy_spin() {
        let tel = TelemetryTracker::new();
        let last_touch = Arc::new(Mutex::new(None));
        // Small frame size in debug unit test so CPU rendering never bottlenecks 60 FPS
        let src = Box::new(MockVideoSource::new(64, 64, 60, last_touch, tel.clone()));
        let (frame_tx, _frame_rx) = watch::channel(None);
        let (stop_tx, stop_rx) = watch::channel(false);

        let handle = tokio::spawn(async move { src.run(frame_tx, stop_rx).await });
        tokio::time::sleep(Duration::from_millis(750)).await;
        let _ = stop_tx.send(true);
        let _ = handle.await;

        let snap = tel.snapshot();
        // Over 750 ms at 60 FPS we expect ~45 frames (allow generous CI timer tolerance 35..=55)
        assert!(
            (35..=55).contains(&snap.frames_decoded),
            "expected ~45 frames in 750ms at 60 FPS, got {}",
            snap.frames_decoded
        );
    }
}
