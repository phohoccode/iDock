//! Frame-ready wake coalescing handshake and presentation mode policy (T05 / A01 / A02 / A07).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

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
    /// Prefers `Mailbox` when supported for lowest presentation latency, falling back to `Fifo`.
    #[default]
    LowLatencyMailbox,
    /// Prefers `Fifo` for tear-free steady pacing and lower GPU power draw.
    BalancedFifo,
}

impl PresentModePolicy {
    pub fn from_profile(profile: idock_core::StreamingProfile) -> Self {
        if profile.prefers_mailbox_present() {
            Self::LowLatencyMailbox
        } else {
            Self::BalancedFifo
        }
    }

    pub fn select_present_mode(self, supported: &[wgpu::PresentMode]) -> wgpu::PresentMode {
        match self {
            Self::LowLatencyMailbox => {
                if supported.contains(&wgpu::PresentMode::Mailbox) {
                    wgpu::PresentMode::Mailbox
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
            Self::BalancedFifo => 2,
        }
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
        assert_eq!(
            PresentModePolicy::LowLatencyMailbox.desired_maximum_frame_latency(),
            1
        );
        assert_eq!(
            PresentModePolicy::BalancedFifo.desired_maximum_frame_latency(),
            2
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
}
