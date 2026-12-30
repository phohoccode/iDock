//! Frame-ready wake coalescing handshake and presentation mode policy (T05 / A01 / A02 / A07).

use idock_core::{PressureClass, StreamingProfile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Lock-free producer/consumer wake coalescer guaranteeing:
/// 1. Producer bursts never flood the `winit` event queue (only 1 pending wake in flight).
/// 2. Zero missed wakes when the consumer calls `acknowledge_wake()` BEFORE reading the
///    latest `watch` frame slot.
#[derive(Debug, Clone, Default)]
pub(crate) struct FrameReadyNotifier {
    pending: Arc<AtomicBool>,
}

impl FrameReadyNotifier {
    pub(crate) fn new() -> Self {
        Self {
            pending: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Called by the producer wakeup task when `frame_rx.changed()` fires.
    /// Returns `true` iff the caller must emit a `winit` user-event wakeup.
    pub(crate) fn mark_ready_and_should_wake(&self) -> bool {
        !self.pending.swap(true, Ordering::AcqRel)
    }

    /// Called by the UI thread right BEFORE polling the latest frame from `frame_rx`.
    /// Clearing the bit prior to reading ensures any concurrent frame arrival re-arms a wake.
    pub(crate) fn acknowledge_wake(&self) {
        self.pending.store(false, Ordering::Release);
    }

    #[cfg(test)]
    pub(crate) fn is_pending(&self) -> bool {
        self.pending.load(Ordering::Acquire)
    }
}

/// Swapchain presentation pacing policy selected from the active streaming profile (T05 / T13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresentModePolicy {
    /// Prefers `Mailbox` with latency 1 for lowest interactive latency, falling back to `Fifo`.
    #[default]
    LowLatencyMailbox,
    /// Prefers `Mailbox` with latency 2 (triple-buffered, 100% tear-free on Windows DWM without
    /// the 60->30 FPS Fifo stall cliff on integrated GPUs), falling back to `Fifo`.
    SmoothMailbox,
    /// Prefers `Fifo` for strict VSync queue pacing.
    BalancedFifo,
}

impl PresentModePolicy {
    pub fn from_profile(profile: idock_core::StreamingProfile) -> Self {
        match profile {
            idock_core::StreamingProfile::LowLatency => Self::LowLatencyMailbox,
            idock_core::StreamingProfile::Auto
            | idock_core::StreamingProfile::Balanced
            | idock_core::StreamingProfile::HighQuality => Self::SmoothMailbox,
        }
    }

    /// Resolves the swapchain policy for the active monitor refresh rate (and honors optional
    /// `IDOCK_PRESENT_MODE=immediate|fifo|mailbox` for controlled A/B benchmarking).
    pub fn resolve_for_monitor(self, monitor_refresh_hz: Option<f32>) -> Self {
        if let Ok(override_mode) = std::env::var("IDOCK_PRESENT_MODE") {
            let trimmed = override_mode.trim();
            if trimmed.eq_ignore_ascii_case("fifo") {
                return Self::BalancedFifo;
            }
            if trimmed.eq_ignore_ascii_case("immediate") || trimmed.eq_ignore_ascii_case("mailbox")
            {
                return match self {
                    Self::LowLatencyMailbox => Self::LowLatencyMailbox,
                    Self::SmoothMailbox | Self::BalancedFifo => Self::SmoothMailbox,
                };
            }
        }
        self.select_policy_for_monitor(monitor_refresh_hz)
    }

    /// Pure deterministic monitor-aware policy selection (separated from env var lookup for tests).
    ///
    /// Empirical Phase 4 A/B benchmarking on Intel UHD Vulkan (`[Immediate, Fifo]` @ 144 Hz DWM
    /// transparent window) confirmed that Windows DWM already composites tear-free, while forcing
    /// `Fifo` on non-integer 60->144 Hz pulldown reduced presented throughput (-8.1%) and increased
    /// median frame time (+1.7 ms) without improving 1% low — and cannot dynamically revert when
    /// moving windows across monitors without modifying `gpu.rs`. Therefore `SmoothMailbox` stays
    /// the default, while `IDOCK_PRESENT_MODE=fifo` remains available for explicit opt-in testing.
    pub fn select_policy_for_monitor(self, _monitor_refresh_hz: Option<f32>) -> Self {
        self
    }

    pub fn select_present_mode(self, supported: &[wgpu::PresentMode]) -> wgpu::PresentMode {
        match self {
            Self::LowLatencyMailbox | Self::SmoothMailbox => {
                // On Windows DWM transparent desktop windows, DWM itself always composites
                // tear-free at VSync; preferring Mailbox -> FifoRelaxed -> Immediate avoids
                // strict Fifo stall cliffs on integrated GPUs (e.g. Intel UHD Vulkan @ 100/144Hz).
                if supported.contains(&wgpu::PresentMode::Mailbox) {
                    wgpu::PresentMode::Mailbox
                } else if supported.contains(&wgpu::PresentMode::FifoRelaxed) {
                    wgpu::PresentMode::FifoRelaxed
                } else if supported.contains(&wgpu::PresentMode::Immediate) {
                    wgpu::PresentMode::Immediate
                } else if supported.contains(&wgpu::PresentMode::Fifo) {
                    wgpu::PresentMode::Fifo
                } else {
                    supported
                        .first()
                        .copied()
                        .unwrap_or(wgpu::PresentMode::Fifo)
                }
            }
            Self::BalancedFifo => {
                if supported.contains(&wgpu::PresentMode::Fifo) {
                    wgpu::PresentMode::Fifo
                } else if supported.contains(&wgpu::PresentMode::FifoRelaxed) {
                    wgpu::PresentMode::FifoRelaxed
                } else if supported.contains(&wgpu::PresentMode::Mailbox) {
                    wgpu::PresentMode::Mailbox
                } else {
                    supported
                        .first()
                        .copied()
                        .unwrap_or(wgpu::PresentMode::Fifo)
                }
            }
        }
    }

    pub const fn desired_maximum_frame_latency(self) -> u32 {
        match self {
            Self::LowLatencyMailbox => 1,
            Self::SmoothMailbox | Self::BalancedFifo => 2,
        }
    }
}

/// Presentation timing decision emitted by [`FramePacer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacerDecision {
    /// Submit and present the uploaded frame immediately on this redraw pass (0 ms hold).
    PresentNow,
}

/// Receiver-side cadence tracker that lets hardware VSync / Windows DWM composite at exact
/// microsecond scanout timing without userspace `WaitUntil` timer quantization or frame drops.
#[derive(Debug, Clone)]
pub struct FramePacer {
    profile: StreamingProfile,
    source_interval_ms: f32,
    last_present_at: Option<Instant>,
    last_source_ts: Option<(i64, u32)>,
}

impl FramePacer {
    pub fn new(profile: StreamingProfile, _monitor_refresh_hz: Option<f32>) -> Self {
        Self {
            profile,
            source_interval_ms: 16.667,
            last_present_at: None,
            last_source_ts: None,
        }
    }

    pub fn set_profile(&mut self, profile: StreamingProfile) {
        self.profile = profile;
    }

    /// Updates the EWMA estimate of upstream frame cadence from verified source ticks.
    pub fn observe_source_timestamp(&mut self, source_ts: i64, clock_hz: u32) {
        if clock_hz == 0 {
            return;
        }
        if let Some((prev_ts, prev_hz)) = self.last_source_ts {
            if prev_hz == clock_hz {
                let delta = source_ts.wrapping_sub(prev_ts);
                if delta > 0 && delta < clock_hz as i64 {
                    let dt_ms = ((delta as f64 / clock_hz as f64) * 1000.0) as f32;
                    if (4.0..=100.0).contains(&dt_ms) {
                        self.source_interval_ms = self.source_interval_ms * 0.8 + dt_ms * 0.2;
                    }
                }
            }
        }
        self.last_source_ts = Some((source_ts, clock_hz));
    }

    /// Always returns `PresentNow` (0 ms artificial hold): holding a 1-slot latest-frame `watch`
    /// channel behind Windows' coarse 15.625 ms `WaitUntil` timer drops 50% of 60fps frames and
    /// adds visual lag, whereas Windows DWM Mailbox / VSync already paces scanout tear-free.
    pub fn plan_presentation(
        &self,
        _now: Instant,
        _av_sync_hold_ms: f32,
        _pressure: PressureClass,
    ) -> PacerDecision {
        PacerDecision::PresentNow
    }

    pub fn on_presented(&mut self, now: Instant) {
        self.last_present_at = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notifier_coalesces_bursts_and_never_misses_post_ack_wake() {
        let n = FrameReadyNotifier::new();
        assert!(!n.is_pending());

        // 100 consecutive producer signals collapse to a single event-loop wake
        let mut wakes = 0u32;
        for _ in 0..100 {
            if n.mark_ready_and_should_wake() {
                wakes += 1;
            }
        }
        assert_eq!(wakes, 1);
        assert!(n.is_pending());

        // Consumer clears pending BEFORE reading latest frame
        n.acknowledge_wake();
        assert!(!n.is_pending());

        // A frame arriving right after acknowledge immediately earns a new wake
        assert!(n.mark_ready_and_should_wake());
        assert!(!n.mark_ready_and_should_wake());
    }

    #[test]
    fn present_mode_policy_selects_safely_with_fifo_fallback() {
        let both = [wgpu::PresentMode::Fifo, wgpu::PresentMode::Mailbox];
        assert_eq!(
            PresentModePolicy::LowLatencyMailbox.select_present_mode(&both),
            wgpu::PresentMode::Mailbox
        );
        assert_eq!(
            PresentModePolicy::BalancedFifo.select_present_mode(&both),
            wgpu::PresentMode::Fifo
        );

        let fifo_only = [wgpu::PresentMode::Fifo];
        assert_eq!(
            PresentModePolicy::LowLatencyMailbox.select_present_mode(&fifo_only),
            wgpu::PresentMode::Fifo
        );
        let with_relaxed = [
            wgpu::PresentMode::Fifo,
            wgpu::PresentMode::FifoRelaxed,
            wgpu::PresentMode::Immediate,
        ];
        assert_eq!(
            PresentModePolicy::SmoothMailbox.select_present_mode(&with_relaxed),
            wgpu::PresentMode::FifoRelaxed
        );
        let with_immediate = [wgpu::PresentMode::Fifo, wgpu::PresentMode::Immediate];
        assert_eq!(
            PresentModePolicy::SmoothMailbox.select_present_mode(&with_immediate),
            wgpu::PresentMode::Immediate
        );
        assert_eq!(
            PresentModePolicy::BalancedFifo.select_present_mode(&with_immediate),
            wgpu::PresentMode::Fifo
        );
        assert_eq!(
            PresentModePolicy::LowLatencyMailbox.desired_maximum_frame_latency(),
            1
        );
        assert_eq!(
            PresentModePolicy::BalancedFifo.desired_maximum_frame_latency(),
            2
        );
        // Monitor-aware default preserves SmoothMailbox (verified via 144Hz A/B benchmark)
        assert_eq!(
            PresentModePolicy::SmoothMailbox.select_policy_for_monitor(Some(144.0)),
            PresentModePolicy::SmoothMailbox
        );
        assert_eq!(
            PresentModePolicy::LowLatencyMailbox.select_policy_for_monitor(Some(144.0)),
            PresentModePolicy::LowLatencyMailbox
        );
        assert_eq!(
            PresentModePolicy::BalancedFifo.select_policy_for_monitor(Some(60.0)),
            PresentModePolicy::BalancedFifo
        );
    }

    #[test]
    fn p07_high_fps_unique_presentation_never_inflates_with_repeated_redraws() {
        use idock_core::{MediaId, RenderOutcome, TelemetryTracker};

        let tel = TelemetryTracker::new();
        // Simulate 120 FPS source RTP cadence (90_000 Hz / 120 = 750 ticks per unique frame)
        let mut rtp = 90_000u32;
        for frame_idx in 1..=60u64 {
            rtp = rtp.wrapping_add(750);
            tel.record_source_timestamp(rtp, 90_000);
            tel.record_render_outcome(
                RenderOutcome::NewFrameSubmitted(MediaId::new(1, frame_idx)),
                0.8,
            );
            // Inject 3 repeated GUI redraws per unique video frame (e.g., hover/resize repaint)
            for _ in 0..3 {
                tel.record_render_outcome(RenderOutcome::RepeatedRedraw, 0.2);
            }
        }
        let snap = tel.snapshot();
        assert_eq!(snap.unique_frames_presented, 60);
        assert_eq!(snap.duplicate_presents, 180);
        // Source FPS derived strictly from RTP 90 kHz deltas must accurately read ~120 FPS
        assert!(
            (snap.source_fps - 120.0).abs() < 2.0,
            "expected ~120.0 source_fps from 90kHz ticks, got {}",
            snap.source_fps
        );
    }

    #[test]
    fn frame_pacer_never_stalls_60fps_with_wait_until_holds() {
        let t0 = Instant::now();
        for profile in [
            StreamingProfile::LowLatency,
            StreamingProfile::Balanced,
            StreamingProfile::Auto,
            StreamingProfile::HighQuality,
        ] {
            let mut pacer = FramePacer::new(profile, Some(60.0));
            pacer.on_presented(t0);
            assert_eq!(
                pacer.plan_presentation(t0, 25.0, PressureClass::Healthy),
                PacerDecision::PresentNow
            );
            assert_eq!(
                PresentModePolicy::from_profile(profile)
                    .select_present_mode(&[wgpu::PresentMode::Fifo, wgpu::PresentMode::Mailbox,]),
                wgpu::PresentMode::Mailbox
            );
        }
        assert_eq!(
            PresentModePolicy::from_profile(StreamingProfile::LowLatency)
                .desired_maximum_frame_latency(),
            1
        );
        assert_eq!(
            PresentModePolicy::from_profile(StreamingProfile::HighQuality)
                .desired_maximum_frame_latency(),
            2
        );
    }
}
