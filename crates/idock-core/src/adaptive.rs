//! Deterministic host-only adaptive streaming controller and capability-aware profile planner
//! (T07 / T08 / T13 / A05 / A06 / A12 / A13).
//!
//! Design invariant: When a backend's `SourceQualityControl` is `ReadOnly` or `DocumentedUnverified`,
//! the controller strictly restricts itself to `AdaptationScope::ReceiverSideOnly` and NEVER emits
//! undocumented source encoder commands or restarts streams.

use crate::capability::SessionMode;
use crate::session_epoch::{backend_streaming_caps, BackendStreamingCaps, SourceQualityControl};
use crate::telemetry::TelemetrySnapshot;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// User-selected streaming profile persisted in `config.json` (T13 / A12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamingProfile {
    /// Adapts receiver-side pacing and shedding automatically under host pressure.
    Auto,
    /// Minimizes display queue latency (Mailbox when supported, frame latency 1).
    LowLatency,
    /// Default balanced latency and smoothness (Mailbox/Fifo safe fallback).
    #[default]
    Balanced,
    /// Prioritizes steady audio cushion and smooth triple-buffered DWM presentation (latency 2).
    HighQuality,
}

impl StreamingProfile {
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Auto => "Tự động",
            Self::LowLatency => "Độ trễ thấp",
            Self::Balanced => "Cân bằng",
            Self::HighQuality => "Ổn định",
        }
    }

    /// Whether this profile prefers `Mailbox` over `Fifo` when the surface supports both.
    /// On Windows DWM transparent desktop windows, `Mailbox` is always VSync-composited (tear-free)
    /// while avoiding the 60->30 FPS stall cliff when integrated GPUs briefly exceed 16.67 ms.
    pub const fn prefers_mailbox_present(self) -> bool {
        matches!(
            self,
            Self::Auto | Self::LowLatency | Self::Balanced | Self::HighQuality
        )
    }
}

/// Truthful scope of adaptation active for a session (T07 / T08 / A05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdaptationScope {
    None,
    /// Only receiver-side presentation/queue shedding and diagnostics; upstream encoder untouched.
    ReceiverSideOnly,
}

/// Resolved capability-aware plan mapping `RequestedProfile -> EffectiveProfile` (T13 / A12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectiveStreamingPlan {
    pub requested: StreamingProfile,
    pub effective: StreamingProfile,
    pub mode: SessionMode,
    pub prefer_mailbox_present: bool,
    pub requested_fps: u32,
    pub effective_max_fps: u32,
    pub adaptation_scope: AdaptationScope,
    pub source_quality_control: SourceQualityControl,
    pub constraint_reason: Option<String>,
}

/// Resolves a user-requested profile against the honest capability matrix for `mode`.
pub fn resolve_effective_profile(
    requested: StreamingProfile,
    requested_fps: u32,
    mode: SessionMode,
) -> EffectiveStreamingPlan {
    let caps: BackendStreamingCaps = backend_streaming_caps(mode);
    let effective_max_fps = requested_fps.clamp(15, caps.verified_max_fps);
    let adaptation_scope = if requested == StreamingProfile::Auto && caps.host_adaptation_supported
    {
        AdaptationScope::ReceiverSideOnly
    } else {
        AdaptationScope::None
    };

    let mut reasons = Vec::new();
    if requested_fps > caps.verified_max_fps {
        reasons.push(format!(
            "Fallback {} -> {} FPS: iOS khóa nguồn ở {} FPS trên {:?}",
            requested_fps, caps.verified_max_fps, caps.verified_max_fps, mode
        ));
    }
    if requested == StreamingProfile::Auto
        && caps.source_quality_control != SourceQualityControl::VerifiedLive
    {
        reasons.push("Chỉ điều chỉnh phía PC (nguồn iOS chỉ đọc)".to_string());
    }

    let constraint_reason = if reasons.is_empty() {
        None
    } else {
        Some(reasons.join(" · "))
    };

    EffectiveStreamingPlan {
        requested,
        effective: requested,
        mode,
        prefer_mailbox_present: requested.prefers_mailbox_present(),
        requested_fps,
        effective_max_fps,
        adaptation_scope,
        source_quality_control: caps.source_quality_control,
        constraint_reason,
    }
}

/// Classified receiver-side pipeline pressure level (T08 / A06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PressureClass {
    #[default]
    Healthy,
    Elevated,
    High,
    Critical,
}

impl PressureClass {
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Healthy => "Ổn định",
            Self::Elevated => "Tải tăng",
            Self::High => "Tải cao",
            Self::Critical => "Quá tải",
        }
    }
}

/// Bounded receiver-side action selected by `HostAdaptiveController` (T08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostAdaptationAction {
    Hold,
    DropStaleDecoded,
    ShedPreDecodeIntraOnly,
    DiagnosticsAdvisory,
}

/// Rolling host-side telemetry signals evaluated at each controller tick.
#[derive(Debug, Clone, Copy, Default)]
pub struct RollingPressureSignals {
    pub decode_p95_ms: f32,
    pub queue_wait_p95_ms: f32,
    pub frame_age_p95_ms: f32,
    pub compressed_drops_delta: u64,
    pub decoded_drops_delta: u64,
    pub fps: f32,
}

impl RollingPressureSignals {
    pub fn from_snapshot(snap: &TelemetrySnapshot, prev_c_drops: u64, prev_d_drops: u64) -> Self {
        Self {
            decode_p95_ms: snap.decode_p95_ms,
            queue_wait_p95_ms: snap.queue_wait_p95_ms,
            frame_age_p95_ms: snap.frame_age_p95_ms,
            compressed_drops_delta: snap.compressed_drops.saturating_sub(prev_c_drops),
            decoded_drops_delta: snap.decoded_drops.saturating_sub(prev_d_drops),
            fps: snap.fps,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdaptiveDecision {
    pub epoch: u64,
    pub pressure: PressureClass,
    pub scope: AdaptationScope,
    pub action: HostAdaptationAction,
    pub changed: bool,
}

/// Pure, deterministic, hysteresis + dwell-protected host-only adaptive controller (T08 / A06).
#[derive(Debug, Clone)]
pub struct HostAdaptiveController {
    epoch: u64,
    mode: SessionMode,
    current_pressure: PressureClass,
    escalate_streak: u32,
    recover_streak: u32,
    escalate_threshold: u32,
    recover_threshold: u32,
    min_dwell: Duration,
    time_since_change: Duration,
}

impl HostAdaptiveController {
    pub fn new(mode: SessionMode, epoch: u64) -> Self {
        Self {
            epoch,
            mode,
            current_pressure: PressureClass::Healthy,
            escalate_streak: 0,
            recover_streak: 0,
            escalate_threshold: 3,
            recover_threshold: 5,
            min_dwell: Duration::from_secs(4),
            time_since_change: Duration::from_secs(4),
        }
    }

    pub fn current_pressure(&self) -> PressureClass {
        self.current_pressure
    }

    pub fn reset_for_epoch(&mut self, epoch: u64, mode: SessionMode) {
        self.epoch = epoch;
        self.mode = mode;
        self.current_pressure = PressureClass::Healthy;
        self.escalate_streak = 0;
        self.recover_streak = 0;
        self.time_since_change = self.min_dwell;
    }

    /// Evaluates one deterministic sampling interval (`dt`) and returns a bounded host-only decision.
    pub fn evaluate(&mut self, signals: RollingPressureSignals, dt: Duration) -> AdaptiveDecision {
        self.time_since_change = self.time_since_change.saturating_add(dt);
        let instant_level = classify_instant_pressure(signals);
        let mut changed = false;

        if instant_level > self.current_pressure {
            self.recover_streak = 0;
            self.escalate_streak = self.escalate_streak.saturating_add(1);
            if self.escalate_streak >= self.escalate_threshold
                && self.time_since_change >= self.min_dwell
            {
                self.current_pressure = step_up(self.current_pressure);
                self.escalate_streak = 0;
                self.time_since_change = Duration::ZERO;
                changed = true;
            }
        } else if instant_level < self.current_pressure {
            self.escalate_streak = 0;
            self.recover_streak = self.recover_streak.saturating_add(1);
            if self.recover_streak >= self.recover_threshold
                && self.time_since_change >= self.min_dwell
            {
                self.current_pressure = step_down(self.current_pressure);
                self.recover_streak = 0;
                self.time_since_change = Duration::ZERO;
                changed = true;
            }
        } else {
            self.escalate_streak = 0;
            self.recover_streak = 0;
        }

        let is_intra_only = matches!(
            self.mode,
            SessionMode::WdaMjpegUsb | SessionMode::WdaMjpegWifi
        );
        let action = match self.current_pressure {
            PressureClass::Healthy => HostAdaptationAction::Hold,
            PressureClass::Elevated => HostAdaptationAction::DropStaleDecoded,
            PressureClass::High => {
                if is_intra_only {
                    HostAdaptationAction::ShedPreDecodeIntraOnly
                } else {
                    HostAdaptationAction::DropStaleDecoded
                }
            }
            PressureClass::Critical => HostAdaptationAction::DiagnosticsAdvisory,
        };

        AdaptiveDecision {
            epoch: self.epoch,
            pressure: self.current_pressure,
            scope: AdaptationScope::ReceiverSideOnly,
            action,
            changed,
        }
    }
}

/// Pure instant pressure classifier used both by the controller and Control Hub live diagnostics.
pub fn classify_instant_pressure(s: RollingPressureSignals) -> PressureClass {
    if s.compressed_drops_delta >= 5 || s.frame_age_p95_ms >= 120.0 || s.decode_p95_ms >= 30.0 {
        PressureClass::Critical
    } else if s.compressed_drops_delta >= 2
        || s.decoded_drops_delta >= 4
        || s.frame_age_p95_ms >= 55.0
        || s.decode_p95_ms >= 18.0
    {
        PressureClass::High
    } else if s.decoded_drops_delta >= 1
        || s.queue_wait_p95_ms >= 16.0
        || s.frame_age_p95_ms >= 32.0
        || s.decode_p95_ms >= 12.0
    {
        PressureClass::Elevated
    } else {
        PressureClass::Healthy
    }
}

fn step_up(p: PressureClass) -> PressureClass {
    match p {
        PressureClass::Healthy => PressureClass::Elevated,
        PressureClass::Elevated => PressureClass::High,
        PressureClass::High | PressureClass::Critical => PressureClass::Critical,
    }
}

fn step_down(p: PressureClass) -> PressureClass {
    match p {
        PressureClass::Critical => PressureClass::High,
        PressureClass::High => PressureClass::Elevated,
        PressureClass::Elevated | PressureClass::Healthy => PressureClass::Healthy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hysteresis_prevents_oscillation_on_transient_jitter_spikes() {
        let mut ctrl = HostAdaptiveController::new(SessionMode::CoreDeviceWifi, 1);
        let spike = RollingPressureSignals {
            decode_p95_ms: 25.0,
            frame_age_p95_ms: 70.0,
            compressed_drops_delta: 2,
            ..Default::default()
        };
        let calm = RollingPressureSignals {
            decode_p95_ms: 4.5,
            frame_age_p95_ms: 12.0,
            fps: 60.0,
            ..Default::default()
        };

        // Alternating 1-tick spikes and calm ticks MUST NOT escalate
        for _ in 0..10 {
            let d1 = ctrl.evaluate(spike, Duration::from_secs(1));
            let d2 = ctrl.evaluate(calm, Duration::from_secs(1));
            assert_eq!(d1.pressure, PressureClass::Healthy);
            assert_eq!(d2.pressure, PressureClass::Healthy);
            assert_eq!(d1.scope, AdaptationScope::ReceiverSideOnly);
        }
    }

    #[test]
    fn escalates_under_sustained_pressure_respects_dwell_and_recovers_cleanly() {
        let mut ctrl = HostAdaptiveController::new(SessionMode::CoreDeviceWifi, 1);
        let high = RollingPressureSignals {
            decode_p95_ms: 22.0,
            frame_age_p95_ms: 65.0,
            decoded_drops_delta: 5,
            ..Default::default()
        };
        let calm = RollingPressureSignals {
            decode_p95_ms: 4.0,
            frame_age_p95_ms: 10.0,
            fps: 60.0,
            ..Default::default()
        };

        // 3 consecutive ticks -> Healthy -> Elevated
        assert_eq!(
            ctrl.evaluate(high, Duration::from_secs(1)).pressure,
            PressureClass::Healthy
        );
        assert_eq!(
            ctrl.evaluate(high, Duration::from_secs(1)).pressure,
            PressureClass::Healthy
        );
        let d3 = ctrl.evaluate(high, Duration::from_secs(1));
        assert_eq!(d3.pressure, PressureClass::Elevated);
        assert!(d3.changed);

        // Within 4s dwell, even sustained high ticks do not step up immediately
        for _ in 0..3 {
            assert_eq!(
                ctrl.evaluate(high, Duration::from_secs(1)).pressure,
                PressureClass::Elevated
            );
        }
        // Once dwell (>=4s) elapsed, steps up to High
        let d_hi = ctrl.evaluate(high, Duration::from_secs(1));
        assert_eq!(d_hi.pressure, PressureClass::High);
        assert!(d_hi.changed);
        assert_eq!(d_hi.action, HostAdaptationAction::DropStaleDecoded);

        // Recovery requires 5 calm ticks + dwell
        for _ in 0..4 {
            assert_eq!(
                ctrl.evaluate(calm, Duration::from_secs(1)).pressure,
                PressureClass::High
            );
        }
        let d_rec = ctrl.evaluate(calm, Duration::from_secs(1));
        assert_eq!(d_rec.pressure, PressureClass::Elevated);
        assert!(d_rec.changed);

        // Epoch reset immediately restores Healthy
        ctrl.reset_for_epoch(2, SessionMode::CoreDeviceUsb);
        assert_eq!(ctrl.current_pressure(), PressureClass::Healthy);
    }

    #[test]
    fn effective_profile_clamps_unproven_fps_and_marks_receiver_side_only() {
        let plan =
            resolve_effective_profile(StreamingProfile::Auto, 120, SessionMode::CoreDeviceWifi);
        assert_eq!(plan.effective_max_fps, 60);
        assert_eq!(plan.adaptation_scope, AdaptationScope::ReceiverSideOnly);
        assert_eq!(plan.source_quality_control, SourceQualityControl::ReadOnly);
        assert!(plan.constraint_reason.is_some());

        let hq = resolve_effective_profile(
            StreamingProfile::HighQuality,
            60,
            SessionMode::CoreDeviceUsb,
        );
        assert!(hq.prefer_mailbox_present);
        assert!(hq.constraint_reason.is_none());
    }
}
