use super::profile::AdaptationScope;
use crate::capability::SessionMode;
use crate::i18n::ResolvedLanguage;
use crate::telemetry::TelemetrySnapshot;
use serde::{Deserialize, Serialize};
use std::time::Duration;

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
    pub const fn label(self, lang: ResolvedLanguage) -> &'static str {
        match (self, lang) {
            (Self::Healthy, ResolvedLanguage::Vi) => "Ổn định",
            (Self::Healthy, ResolvedLanguage::En) => "Healthy",
            (Self::Elevated, ResolvedLanguage::Vi) => "Tải tăng",
            (Self::Elevated, ResolvedLanguage::En) => "Elevated",
            (Self::High, ResolvedLanguage::Vi) => "Tải cao",
            (Self::High, ResolvedLanguage::En) => "High load",
            (Self::Critical, ResolvedLanguage::Vi) => "Quá tải",
            (Self::Critical, ResolvedLanguage::En) => "Overloaded",
        }
    }

    pub fn label_vi(self) -> &'static str {
        self.label(ResolvedLanguage::Vi)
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

/// Detected real-time user activity / workload mode inferred purely from local host signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadMode {
    #[default]
    Balanced,
    Gaming,
    Video,
    Typing,
}

impl WorkloadMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::Gaming => "gaming",
            Self::Video => "video",
            Self::Typing => "typing",
        }
    }

    pub const fn label(self, lang: ResolvedLanguage) -> &'static str {
        match (self, lang) {
            (Self::Balanced, ResolvedLanguage::Vi) => "Cân bằng",
            (Self::Balanced, ResolvedLanguage::En) => "Balanced",
            (Self::Gaming, ResolvedLanguage::Vi) => "Chơi game",
            (Self::Gaming, ResolvedLanguage::En) => "Gaming",
            (Self::Video, ResolvedLanguage::Vi) => "Xem phim",
            (Self::Video, ResolvedLanguage::En) => "Video",
            (Self::Typing, ResolvedLanguage::Vi) => "Nhập văn bản",
            (Self::Typing, ResolvedLanguage::En) => "Typing",
        }
    }

    pub const fn label_vi(self) -> &'static str {
        self.label(ResolvedLanguage::Vi)
    }

    pub const fn hud_tag(self) -> &'static str {
        match self {
            Self::Balanced => "Bal",
            Self::Gaming => "Game",
            Self::Video => "Video",
            Self::Typing => "Type",
        }
    }
}

/// Local zero-overhead activity signals sampled on each adaptive engine tick.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkloadSignals {
    pub pointer_events_delta: u64,
    pub typing_events_delta: u64,
    pub audio_active_packets_delta: u64,
    pub fps: f32,
    pub bitrate_kbps: u32,
    pub is_landscape: bool,
    pub secs_since_last_typing: f32,
    pub secs_since_last_pointer: f32,
}

/// Hysteresis- and dwell-protected workload classifier (Gaming / Video / Typing / Balanced).
#[derive(Debug, Clone)]
pub struct WorkloadClassifier {
    current: WorkloadMode,
    candidate: WorkloadMode,
    candidate_streak: u32,
    time_since_change: Duration,
    min_dwell: Duration,
}

impl Default for WorkloadClassifier {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkloadClassifier {
    pub fn new() -> Self {
        Self {
            current: WorkloadMode::Balanced,
            candidate: WorkloadMode::Balanced,
            candidate_streak: 0,
            time_since_change: Duration::from_secs(10),
            min_dwell: Duration::from_secs(3),
        }
    }

    pub fn current(&self) -> WorkloadMode {
        self.current
    }

    pub fn reset(&mut self) {
        self.current = WorkloadMode::Balanced;
        self.candidate = WorkloadMode::Balanced;
        self.candidate_streak = 0;
        self.time_since_change = self.min_dwell;
    }

    pub fn evaluate(&mut self, sig: WorkloadSignals, dt: Duration) -> WorkloadMode {
        self.time_since_change = self.time_since_change.saturating_add(dt);
        let instant = classify_instant_workload(sig);

        if instant == self.current {
            self.candidate = instant;
            self.candidate_streak = 0;
            return self.current;
        }

        if instant == self.candidate {
            self.candidate_streak = self.candidate_streak.saturating_add(1);
        } else {
            self.candidate = instant;
            self.candidate_streak = 1;
        }

        // Typing & Gaming respond faster (2 ticks) so input feels instant; Video requires 3 calm ticks.
        let required_ticks = match instant {
            WorkloadMode::Typing | WorkloadMode::Gaming => 2,
            WorkloadMode::Video => 3,
            WorkloadMode::Balanced => 4,
        };

        if self.candidate_streak >= required_ticks && self.time_since_change >= self.min_dwell {
            self.current = instant;
            self.candidate_streak = 0;
            self.time_since_change = Duration::ZERO;
        }

        self.current
    }
}

/// Pure instant workload classifier from local signals.
pub fn classify_instant_workload(s: WorkloadSignals) -> WorkloadMode {
    // 1. Active keyboard / Vietnamese IME typing takes top priority for crisp text & zero input lag.
    if s.typing_events_delta >= 1 || s.secs_since_last_typing < 2.5 {
        return WorkloadMode::Typing;
    }

    // 2. Gaming: rapid pointer/touch interaction combined with active motion, OR landscape + active input.
    let rapid_input = s.pointer_events_delta >= 4;
    let active_landscape_play = s.is_landscape && s.secs_since_last_pointer < 3.0 && s.fps >= 20.0;
    let high_motion_play = s.pointer_events_delta >= 2 && s.fps >= 35.0 && s.bitrate_kbps >= 2_500;
    if rapid_input || active_landscape_play || high_motion_play {
        return WorkloadMode::Gaming;
    }

    // 3. Video / Movie watching: continuous audio playback + steady video + hands off mouse/keyboard.
    if s.audio_active_packets_delta >= 15
        && s.fps >= 18.0
        && s.secs_since_last_pointer >= 3.0
        && s.secs_since_last_typing >= 3.0
    {
        return WorkloadMode::Video;
    }

    WorkloadMode::Balanced
}

/// Escalating recovery action emitted by [`VfrFreezeDetector`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreezeAction {
    #[default]
    None,
    /// Level 1: Request an immediate IDR keyframe burst (`FIR`) — zero interruption.
    SendFirBurst,
    /// Level 2: Flush and recreate the local HEVC decoder in place — keeps window open.
    FlushAndResetDecoder,
    /// Level 3: Seamlessly re-establish the CoreDevice session (and step down mode if congested).
    EscalateSessionRecovery,
}

/// Signals observed by [`VfrFreezeDetector`] on each tick (typically every 500 ms–1000 ms).
#[derive(Debug, Clone, Copy, Default)]
pub struct FreezeSignals {
    pub awaiting_keyframe: bool,
    pub video_rtp_frames_delta: u64,
    pub decoded_frames_delta: u64,
    pub audio_active_packets_delta: u64,
    pub recent_input_active: bool,
    pub channel_silent_secs: f32,
    pub has_received_first_frame: bool,
}

/// VFR-safe proactive video freeze detector.
///
/// Crucially distinguishes a genuine stall from an intentional static iPhone VFR screen:
/// when the iPhone screen is idle, iOS stops sending video RTP frames while RTCP stays alive
/// (`awaiting_keyframe == false && video_rtp_frames_delta == 0 && channel_silent_secs < 4.5`),
/// which MUST NEVER trigger a false recovery.
#[derive(Debug, Clone)]
pub struct VfrFreezeDetector {
    frozen_duration: Duration,
    level1_fired: bool,
    level2_fired: bool,
    level3_fired: bool,
    recovery_count: u64,
}

impl Default for VfrFreezeDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl VfrFreezeDetector {
    pub fn new() -> Self {
        Self {
            frozen_duration: Duration::ZERO,
            level1_fired: false,
            level2_fired: false,
            level3_fired: false,
            recovery_count: 0,
        }
    }

    pub fn recovery_count(&self) -> u64 {
        self.recovery_count
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen_duration >= Duration::from_millis(1500)
    }

    pub fn reset(&mut self) {
        self.frozen_duration = Duration::ZERO;
        self.level1_fired = false;
        self.level2_fired = false;
        self.level3_fired = false;
    }

    pub fn evaluate(&mut self, sig: FreezeSignals, dt: Duration) -> FreezeAction {
        // Fresh decoded frame proves pipeline is healthy -> clear freeze state immediately.
        if sig.decoded_frames_delta > 0 && !sig.awaiting_keyframe {
            self.reset();
            return FreezeAction::None;
        }

        // Complete UDP channel silence (neither RTP nor RTCP SR) after stream started = dead link.
        if sig.has_received_first_frame && sig.channel_silent_secs >= 4.5 {
            self.frozen_duration = self.frozen_duration.saturating_add(dt);
            if !self.level3_fired {
                self.level3_fired = true;
                self.recovery_count = self.recovery_count.saturating_add(1);
                return FreezeAction::EscalateSessionRecovery;
            }
            return FreezeAction::None;
        }

        // Genuine freeze conditions (VFR-safe):
        // A) Decoder is stuck awaiting an IDR keyframe.
        // B) Video RTP packets are actively arriving, yet zero frames are coming out of the decoder.
        // C) Audio is actively playing AND user interacted, yet zero frames decoded despite incoming RTP.
        let genuine_stall = sig.awaiting_keyframe
            || (sig.video_rtp_frames_delta > 0 && sig.decoded_frames_delta == 0)
            || (sig.recent_input_active
                && sig.audio_active_packets_delta >= 15
                && sig.video_rtp_frames_delta > 0
                && sig.decoded_frames_delta == 0);

        if !genuine_stall {
            self.reset();
            return FreezeAction::None;
        }

        self.frozen_duration = self.frozen_duration.saturating_add(dt);

        if self.frozen_duration >= Duration::from_millis(6500) && !self.level3_fired {
            self.level3_fired = true;
            self.recovery_count = self.recovery_count.saturating_add(1);
            FreezeAction::EscalateSessionRecovery
        } else if self.frozen_duration >= Duration::from_millis(3500) && !self.level2_fired {
            self.level2_fired = true;
            self.recovery_count = self.recovery_count.saturating_add(1);
            FreezeAction::FlushAndResetDecoder
        } else if self.frozen_duration >= Duration::from_millis(1500) && !self.level1_fired {
            self.level1_fired = true;
            self.recovery_count = self.recovery_count.saturating_add(1);
            FreezeAction::SendFirBurst
        } else {
            FreezeAction::None
        }
    }
}
