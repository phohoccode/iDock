//! Android Auto FPS controller, bitrate policy, and truthful FPS cap resolution.
//!
//! Responsibilities:
//! - Strictly separates `requested_fps`, `configured_fps`, and `effective_fps_cap`.
//! - Respects user-configured bitrate (`android_bitrate_mbps`), `MultiDeviceResourceBudget`,
//!   and USB vs Wi-Fi transport headroom.
//! - Implements capability- and telemetry-driven Auto FPS with asymmetric hysteresis
//!   (3s step-down / 15s step-up), cooldown (`15s`), and reconfigure rate-limiting (`<= 3 / 5 min`)
//!   to prevent oscillation or reconnect storms.

use crate::device::AndroidDisplayModes;
use idock_core::{AndroidTargetFps, IdockConfig, SessionBudgetAllocation, TelemetrySnapshot};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Standard Android target FPS ladder used by Auto FPS.
pub const ANDROID_FPS_LADDER: [u32; 4] = [30, 60, 90, 120];
const DEFAULT_USER_BITRATE_MBPS: u32 = 8;

/// Resolved encoder & telemetry parameters for an Android `scrcpy-server` generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAndroidStreamParams {
    /// User/CLI requested FPS (`0` is never emitted; for Auto, reflects the target ceiling).
    pub requested_fps: u32,
    /// Actual `max_fps` passed to `scrcpy-server` after budget, Auto FPS, and display cap.
    pub configured_fps: u32,
    /// Effective FPS ceiling imposed by device display refresh rate & multi-device budget.
    pub effective_fps_cap: u32,
    /// Resolved `video_bit_rate` in Mbps respecting user preference, budget, and USB/Wi-Fi safety.
    pub bitrate_mbps: u32,
    /// Effective `max_size` long-edge cap passed to `scrcpy-server` (smart Wi-Fi cap when unset).
    pub effective_max_size: Option<u32>,
    /// Honest explanation when `requested_fps > effective_fps_cap` or active Hz < max Hz.
    pub fallback_reason: Option<String>,
}

/// Computes truthful Android FPS & bitrate parameters for a session launch or reconfigure.
pub fn resolve_android_stream_params(
    config: &IdockConfig,
    budget: &SessionBudgetAllocation,
    display_modes: AndroidDisplayModes,
    is_wifi: bool,
    auto_override_fps: Option<u32>,
    monitor_refresh_hz: Option<f32>,
) -> ResolvedAndroidStreamParams {
    let budget_cap = budget.target_fps.clamp(15, 120);
    let device_cap = display_modes.max_refresh_hz.map(|hz| hz.clamp(30, 120));

    let requested_fps = match config.android_target_fps {
        AndroidTargetFps::Auto => auto_override_fps.unwrap_or_else(|| {
            initial_auto_fps(display_modes, monitor_refresh_hz, budget_cap, is_wifi)
        }),
        AndroidTargetFps::Fixed(v) => v.clamp(15, 120),
    };

    // Effective cap is bounded by budget AND device hardware panel max Hz (when known).
    let effective_fps_cap = match device_cap {
        Some(dev_max) => budget_cap.min(dev_max),
        None => budget_cap,
    };

    let configured_fps = requested_fps.min(effective_fps_cap).clamp(15, 120);
    let bitrate_mbps = resolve_android_bitrate_mbps(
        config.android_bitrate_mbps,
        configured_fps,
        budget.android_bitrate_mbps,
        is_wifi,
    );
    // Smart Wi-Fi resolution cap when user leaves `android_max_size = None`:
    // keeps IDR keyframe bursts compact (~1440p single / 1280p multi) so video TCP never starves
    // audio or touch over Wi-Fi while remaining crisp on desktop windows.
    let effective_max_size = match config.android_max_size {
        Some(explicit) => Some(explicit),
        None if is_wifi => Some(if budget.active_sessions >= 2 {
            1280
        } else {
            1440
        }),
        None => None,
    };

    let mut notes = Vec::new();
    if let Some(dev_max) = device_cap {
        if requested_fps > dev_max {
            notes.push(format!(
                "Fallback {} -> {} FPS: màn hình Android hỗ trợ tối đa {} Hz",
                requested_fps, configured_fps, dev_max
            ));
        } else if let Some(active_hz) = display_modes.active_refresh_hz {
            if active_hz + 5 < dev_max && configured_fps > active_hz {
                notes.push(format!(
                    "Màn hình Android đang ở {} Hz (tối đa {} Hz — kiểm tra Tiết kiệm pin / Dynamic Refresh)",
                    active_hz, dev_max
                ));
            }
        }
    }
    if requested_fps > budget_cap && device_cap.is_none_or(|d| budget_cap < d) {
        notes.push(format!(
            "Giới hạn ngân sách đa thiết bị: {} FPS ({} phiên đang mở)",
            budget_cap, budget.active_sessions
        ));
    }
    if let Some(mon_hz) = monitor_refresh_hz {
        let mon_rounded = mon_hz.round() as u32;
        if mon_rounded >= 30 && configured_fps > mon_rounded + 5 {
            notes.push(format!(
                "Màn hình PC đang ở {} Hz (stream {} FPS)",
                mon_rounded, configured_fps
            ));
        }
    }
    if config.android_turn_screen_off && configured_fps > 60 {
        notes.push("Tắt màn hình Android có thể làm hệ thống hạ xuống 60 Hz".to_string());
    }

    let fallback_reason = if notes.is_empty() {
        None
    } else {
        Some(notes.join(" · "))
    };

    ResolvedAndroidStreamParams {
        requested_fps,
        configured_fps,
        effective_fps_cap,
        bitrate_mbps,
        effective_max_size,
        fallback_reason,
    }
}

/// Selects the initial Auto FPS rung conservatively from known device & host capabilities.
pub fn initial_auto_fps(
    display_modes: AndroidDisplayModes,
    monitor_refresh_hz: Option<f32>,
    budget_cap: u32,
    is_wifi: bool,
) -> u32 {
    // Stability-first Wi-Fi Auto default: lock ceiling at 60 FPS (6 Mbps, 1440p) so Wi-Fi TCP
    // delivers high 1% low FPS without starving audio or touch. Users can still pick Fixed 90/120.
    if is_wifi {
        let dev_cap = display_modes
            .active_refresh_hz
            .filter(|&a| (30..=65).contains(&a))
            .or(display_modes.max_refresh_hz)
            .unwrap_or(60);
        let monitor_cap = monitor_refresh_hz
            .map(|hz| (hz.round() as u32).clamp(30, 240))
            .unwrap_or(60);
        let raw_target = dev_cap.min(monitor_cap).min(budget_cap).min(60);
        return snap_down_to_ladder(raw_target);
    }

    // Without explicit device display refresh rate proof, Auto defaults safely to 60 FPS.
    let Some(dev_max) = display_modes.max_refresh_hz else {
        return 60u32.min(budget_cap).max(30);
    };
    // Respect the phone's actual active refresh rate on USB too: if the phone is actively running
    // at <= 65 Hz (e.g. Standard 60 Hz or battery saver), stay at 60 FPS instead of pushing
    // 90/120 FPS uselessly; when actively high-Hz (> 65 Hz), allow up to that active/max rate.
    let dev_effective = match display_modes.active_refresh_hz {
        Some(active) if (30..=65).contains(&active) => active.min(dev_max),
        Some(active) if active > 65 && !display_modes.is_dynamic_refresh => active.min(dev_max),
        _ => dev_max,
    };
    let monitor_cap = monitor_refresh_hz
        .map(|hz| (hz.round() as u32).clamp(30, 240))
        .unwrap_or(60);
    let raw_target = dev_effective.min(monitor_cap).min(budget_cap).min(120);
    snap_down_to_ladder(raw_target)
}

/// Snaps `fps` down to the highest rung in `ANDROID_FPS_LADDER` not exceeding `fps`.
pub fn snap_down_to_ladder(fps: u32) -> u32 {
    for &rung in ANDROID_FPS_LADDER.iter().rev() {
        if fps >= rung {
            return rung;
        }
    }
    ANDROID_FPS_LADDER[0]
}

/// Bitrate policy respecting explicit user settings, multi-device budget, and USB vs Wi-Fi safety.
pub fn resolve_android_bitrate_mbps(
    user_bitrate_mbps: u32,
    configured_fps: u32,
    budget_bitrate_mbps: u32,
    is_wifi: bool,
) -> u32 {
    let transport_cap = if is_wifi { 16 } else { 24 };
    let effective_budget = budget_bitrate_mbps.clamp(2, transport_cap);

    // Respect explicit custom user bitrate (anything other than default 8 Mbps) within budget/transport caps.
    if user_bitrate_mbps != DEFAULT_USER_BITRATE_MBPS {
        return user_bitrate_mbps.clamp(2, effective_budget);
    }

    // Default 8 Mbps auto-scales cleanly with FPS & transport while staying within budget.
    // Wi-Fi uses 6 / 8 / 10 Mbps to prevent ADB single-socket TCP head-of-line blocking with touch & audio.
    let recommended = if is_wifi {
        match configured_fps {
            0..=65 => 6,
            66..=95 => 8,
            _ => 10,
        }
    } else {
        match configured_fps {
            0..=65 => 8,
            66..=95 => 12,
            _ => 16,
        }
    };
    recommended.min(effective_budget).max(2)
}

/// Reason an encoder reconfigure was requested by `AndroidAutoFpsController`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconfigureReason {
    AutoFpsStepDown {
        from: u32,
        to: u32,
        trigger: String,
    },
    AutoFpsStepUp {
        from: u32,
        to: u32,
    },
    /// Immediate multi-device resource protection downscale (never blocked by Auto-FPS cooldown/rate limit).
    EmergencyBudgetDownscale {
        from_fps: u32,
        to_fps: u32,
        to_bitrate_mbps: u32,
    },
    BudgetChanged {
        from_fps: u32,
        to_fps: u32,
        to_bitrate_mbps: u32,
    },
}

/// Runtime Auto FPS & live-budget reconfigure guard with hysteresis, cooldown, and rate limit.
#[derive(Debug)]
pub struct AndroidAutoFpsController {
    auto_mode: bool,
    current_fps: u32,
    current_bitrate_mbps: u32,
    ceiling_fps: u32,
    bad_streak: u32,
    good_streak: u32,
    emergency_downscale_streak: u32,
    budget_restore_streak: u32,
    prev_compressed_drops: u64,
    prev_decoded_drops: u64,
    started_at: Instant,
    last_reconfigure_at: Option<Instant>,
    last_emergency_at: Option<Instant>,
    reconfigure_history: VecDeque<Instant>,
}

impl AndroidAutoFpsController {
    const INITIAL_SETTLE: Duration = Duration::from_secs(8);
    const COOLDOWN: Duration = Duration::from_secs(15);
    const EMERGENCY_MIN_INTERVAL: Duration = Duration::from_secs(2);
    const EMERGENCY_DEBOUNCE_TICKS: u32 = 2;
    const BUDGET_RESTORE_DEBOUNCE_TICKS: u32 = 3;
    const STEP_DOWN_HYSTERESIS_TICKS: u32 = 3;
    const STEP_UP_HYSTERESIS_TICKS: u32 = 15;
    const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(300);
    const MAX_RECONFIGURES_PER_WINDOW: usize = 3;

    pub fn new(
        auto_mode: bool,
        initial_fps: u32,
        initial_bitrate_mbps: u32,
        ceiling_fps: u32,
        now: Instant,
    ) -> Self {
        Self {
            auto_mode,
            current_fps: initial_fps.clamp(30, 120),
            current_bitrate_mbps: initial_bitrate_mbps.clamp(2, 24),
            ceiling_fps: ceiling_fps.clamp(30, 120),
            bad_streak: 0,
            good_streak: 0,
            emergency_downscale_streak: 0,
            budget_restore_streak: 0,
            prev_compressed_drops: 0,
            prev_decoded_drops: 0,
            started_at: now,
            last_reconfigure_at: None,
            last_emergency_at: None,
            reconfigure_history: VecDeque::with_capacity(Self::MAX_RECONFIGURES_PER_WINDOW + 1),
        }
    }

    pub fn current_fps(&self) -> u32 {
        self.current_fps
    }

    pub fn record_generation_reconfigured(&mut self, fps: u32, bitrate_mbps: u32, now: Instant) {
        self.current_fps = fps.clamp(30, 120);
        self.current_bitrate_mbps = bitrate_mbps.clamp(2, 24);
        self.bad_streak = 0;
        self.good_streak = 0;
        self.emergency_downscale_streak = 0;
        self.budget_restore_streak = 0;
        self.last_reconfigure_at = Some(now);
        self.reconfigure_history.push_back(now);
        self.prune_history(now);
    }

    fn record_emergency_downscale(&mut self, fps: u32, bitrate_mbps: u32, now: Instant) {
        self.current_fps = fps.clamp(30, 120);
        self.current_bitrate_mbps = bitrate_mbps.clamp(2, 24);
        self.bad_streak = 0;
        self.good_streak = 0;
        self.emergency_downscale_streak = 0;
        self.budget_restore_streak = 0;
        self.last_emergency_at = Some(now);
        // Deliberately does NOT consume Auto-FPS rate-limit quota or get blocked by it.
    }

    fn prune_history(&mut self, now: Instant) {
        while let Some(&ts) = self.reconfigure_history.front() {
            if now.saturating_duration_since(ts) > Self::RATE_LIMIT_WINDOW {
                self.reconfigure_history.pop_front();
            } else {
                break;
            }
        }
    }

    fn can_reconfigure(&mut self, now: Instant) -> bool {
        if now.saturating_duration_since(self.started_at) < Self::INITIAL_SETTLE {
            return false;
        }
        if let Some(last) = self.last_reconfigure_at {
            if now.saturating_duration_since(last) < Self::COOLDOWN {
                return false;
            }
        }
        self.prune_history(now);
        self.reconfigure_history.len() < Self::MAX_RECONFIGURES_PER_WINDOW
    }

    fn can_emergency_downscale(&self, now: Instant) -> bool {
        match self.last_emergency_at {
            Some(last) => now.saturating_duration_since(last) >= Self::EMERGENCY_MIN_INTERVAL,
            None => true,
        }
    }

    /// Evaluates 1-second runtime telemetry + latest `MultiDeviceResourceBudget` and returns
    /// `Some((next_fps, reason))` when either:
    /// - Emergency multi-device resource downscale is required (debounced 2s, bypasses Auto-FPS
    ///   settle/cooldown/rate-limit so N-device shedding is never blocked), OR
    /// - Hysteresis, cooldown, and rate limits permit an Auto-FPS or upward budget adjustment.
    pub fn evaluate_tick(
        &mut self,
        snap: &TelemetrySnapshot,
        budget_target_fps: u32,
        budget_bitrate_mbps: u32,
        device_cap_fps: u32,
        now: Instant,
    ) -> Option<(u32, ReconfigureReason)> {
        let mut effective_ceiling = budget_target_fps.min(device_cap_fps).clamp(30, 120);
        if self.auto_mode {
            if let Some(mon_hz) = snap.monitor_refresh_hz {
                if mon_hz.is_finite() && mon_hz >= 30.0 {
                    let mon_cap = (mon_hz.round() as u32).saturating_add(2).clamp(30, 120);
                    effective_ceiling = effective_ceiling.min(mon_cap);
                }
            }
        }
        self.ceiling_fps = effective_ceiling;

        let c_delta = snap
            .compressed_drops
            .saturating_sub(self.prev_compressed_drops);
        let d_delta = snap.decoded_drops.saturating_sub(self.prev_decoded_drops);
        self.prev_compressed_drops = snap.compressed_drops;
        self.prev_decoded_drops = snap.decoded_drops;

        // 1A. Emergency multi-device resource DOWNSCALE (bypasses initial settle, 15s cooldown,
        //     and 3-per-5min Auto-FPS rate limit; uses only a 2s debounce against rapid alt-tabbing).
        let budget_requires_lower_fps = self.current_fps > effective_ceiling;
        let budget_requires_lower_bitrate =
            self.current_bitrate_mbps > budget_bitrate_mbps.saturating_add(2);
        if budget_requires_lower_fps || budget_requires_lower_bitrate {
            self.emergency_downscale_streak = self.emergency_downscale_streak.saturating_add(1);
            self.budget_restore_streak = 0;
            if self.emergency_downscale_streak >= Self::EMERGENCY_DEBOUNCE_TICKS
                && self.can_emergency_downscale(now)
            {
                let next_fps = if budget_requires_lower_fps {
                    effective_ceiling
                } else {
                    self.current_fps
                };
                let next_br = self.current_bitrate_mbps.min(budget_bitrate_mbps).max(2);
                let reason = ReconfigureReason::EmergencyBudgetDownscale {
                    from_fps: self.current_fps,
                    to_fps: next_fps,
                    to_bitrate_mbps: next_br,
                };
                self.record_emergency_downscale(next_fps, next_br, now);
                return Some((next_fps, reason));
            }
            return None;
        }
        self.emergency_downscale_streak = 0;

        // 1B. Non-emergency upward budget restore (Fixed mode only; honors settle/cooldown/rate limit).
        let fixed_can_restore_higher = !self.auto_mode && self.current_fps < effective_ceiling;
        if fixed_can_restore_higher {
            self.budget_restore_streak = self.budget_restore_streak.saturating_add(1);
            if self.budget_restore_streak >= Self::BUDGET_RESTORE_DEBOUNCE_TICKS
                && self.can_reconfigure(now)
            {
                let next_fps = effective_ceiling;
                let next_br = budget_bitrate_mbps.clamp(2, 24);
                let reason = ReconfigureReason::BudgetChanged {
                    from_fps: self.current_fps,
                    to_fps: next_fps,
                    to_bitrate_mbps: next_br,
                };
                self.record_generation_reconfigured(next_fps, next_br, now);
                return Some((next_fps, reason));
            }
        } else {
            self.budget_restore_streak = 0;
        }

        if !self.auto_mode {
            return None;
        }

        // 2. Auto FPS telemetry evaluation (only when actively streaming frames).
        if snap.frames_decoded == 0 {
            return None;
        }

        let frame_budget_ms = 1000.0 / (self.current_fps.max(30) as f32);
        let decode_overloaded = snap.decode_p95_ms > frame_budget_ms * 0.90;
        let drops_high = c_delta >= 4 || d_delta >= 4;
        let age_high = self.current_fps > 60 && snap.frame_age_p95_ms > 45.0;

        if decode_overloaded || drops_high || age_high {
            self.bad_streak = self.bad_streak.saturating_add(1);
            self.good_streak = 0;
            if self.bad_streak >= Self::STEP_DOWN_HYSTERESIS_TICKS && self.can_reconfigure(now) {
                if let Some(lower) = next_lower_rung(self.current_fps) {
                    let trigger = if decode_overloaded {
                        format!(
                            "decode_p95={:.1}ms > {:.1}ms",
                            snap.decode_p95_ms,
                            frame_budget_ms * 0.90
                        )
                    } else if drops_high {
                        format!("drops(c={c_delta}, d={d_delta})")
                    } else {
                        format!("frame_age_p95={:.1}ms", snap.frame_age_p95_ms)
                    };
                    let prev = self.current_fps;
                    let reason = ReconfigureReason::AutoFpsStepDown {
                        from: prev,
                        to: lower,
                        trigger,
                    };
                    self.record_generation_reconfigured(lower, self.current_bitrate_mbps, now);
                    return Some((lower, reason));
                }
            }
            return None;
        }

        self.bad_streak = 0;

        // 3. Upward step-up requires sustained headroom for 15 consecutive seconds.
        if let Some(higher) = next_higher_rung(self.current_fps) {
            if higher <= self.ceiling_fps {
                let next_budget_ms = 1000.0 / (higher as f32);
                let healthy = snap.decode_p95_ms > 0.0
                    && snap.decode_p95_ms < next_budget_ms * 0.65
                    && c_delta == 0
                    && d_delta == 0
                    && snap.frame_age_p95_ms < 25.0;
                if healthy {
                    self.good_streak = self.good_streak.saturating_add(1);
                    if self.good_streak >= Self::STEP_UP_HYSTERESIS_TICKS
                        && self.can_reconfigure(now)
                    {
                        let prev = self.current_fps;
                        let reason = ReconfigureReason::AutoFpsStepUp {
                            from: prev,
                            to: higher,
                        };
                        self.record_generation_reconfigured(higher, self.current_bitrate_mbps, now);
                        return Some((higher, reason));
                    }
                } else {
                    self.good_streak = 0;
                }
            } else {
                self.good_streak = 0;
            }
        }
        None
    }
}

fn next_lower_rung(current: u32) -> Option<u32> {
    ANDROID_FPS_LADDER
        .iter()
        .rev()
        .copied()
        .find(|&r| r < current)
}

fn next_higher_rung(current: u32) -> Option<u32> {
    ANDROID_FPS_LADDER.iter().copied().find(|&r| r > current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use idock_core::{DevicePlatform, MultiDeviceResourceBudget};

    #[test]
    fn truthful_fallback_caps_120fps_request_on_90hz_android_device() {
        let cfg = IdockConfig {
            android_target_fps: AndroidTargetFps::Fixed(120),
            ..Default::default()
        };
        let budget = MultiDeviceResourceBudget::compute_allocation_for_platform(
            DevicePlatform::Android,
            1,
            true,
            120,
            24,
        );
        let oppo_90hz = AndroidDisplayModes {
            active_refresh_hz: Some(90),
            max_refresh_hz: Some(90),
            min_refresh_hz: Some(60),
            is_dynamic_refresh: true,
        };
        let resolved =
            resolve_android_stream_params(&cfg, &budget, oppo_90hz, false, None, Some(144.0));
        assert_eq!(resolved.requested_fps, 120);
        assert_eq!(resolved.effective_fps_cap, 90);
        assert_eq!(resolved.configured_fps, 90);
        assert_eq!(resolved.bitrate_mbps, 12); // USB default auto-scales 90 FPS -> 12 Mbps
        assert!(resolved
            .fallback_reason
            .as_deref()
            .unwrap_or("")
            .contains("90 Hz"));
    }

    #[test]
    fn bitrate_respects_custom_user_setting_and_budget_caps() {
        // Explicit custom 20 Mbps respected on USB (budget 24), capped at 16 on Wi-Fi
        assert_eq!(resolve_android_bitrate_mbps(20, 120, 24, false), 20);
        assert_eq!(resolve_android_bitrate_mbps(20, 120, 24, true), 16);
        // Budget cap of 8 Mbps always wins
        assert_eq!(resolve_android_bitrate_mbps(20, 120, 8, false), 8);
        // Default 8 Mbps auto-scales conservatively for USB (8/12/16) vs Wi-Fi (6/8/10)
        assert_eq!(resolve_android_bitrate_mbps(8, 60, 24, false), 8);
        assert_eq!(resolve_android_bitrate_mbps(8, 90, 24, false), 12);
        assert_eq!(resolve_android_bitrate_mbps(8, 120, 24, false), 16);
        assert_eq!(resolve_android_bitrate_mbps(8, 60, 24, true), 6);
        assert_eq!(resolve_android_bitrate_mbps(8, 90, 24, true), 8);
        assert_eq!(resolve_android_bitrate_mbps(8, 120, 24, true), 10);
    }

    #[test]
    fn auto_fps_enforces_hysteresis_cooldown_and_rate_limit() {
        let t0 = Instant::now();
        let mut ctrl = AndroidAutoFpsController::new(true, 120, 16, 120, t0);
        let mut overloaded = TelemetrySnapshot {
            frames_decoded: 100,
            decode_p95_ms: 10.5, // > 8.33 * 0.9 = 7.5 ms
            ..Default::default()
        };

        // Inside 8s settle window -> must NOT step down
        for sec in 1..=7 {
            assert!(ctrl
                .evaluate_tick(&overloaded, 120, 16, 120, t0 + Duration::from_secs(sec))
                .is_none());
        }
        // After settle, requires 3 consecutive ticks -> steps 120 -> 90
        let dec = ctrl.evaluate_tick(&overloaded, 120, 16, 120, t0 + Duration::from_secs(9));
        assert!(matches!(
            dec,
            Some((
                90,
                ReconfigureReason::AutoFpsStepDown {
                    from: 120,
                    to: 90,
                    ..
                }
            ))
        ));

        // During 15s cooldown -> even sustained overload must NOT reconfigure
        overloaded.decode_p95_ms = 12.0; // > 11.11 * 0.9 = 10.0 ms
        for sec in 10..=22 {
            assert!(ctrl
                .evaluate_tick(&overloaded, 120, 16, 120, t0 + Duration::from_secs(sec))
                .is_none());
        }
        // After cooldown (9 + 15 = 24s) -> steps 90 -> 60
        let dec2 = ctrl.evaluate_tick(&overloaded, 120, 16, 120, t0 + Duration::from_secs(25));
        assert!(matches!(
            dec2,
            Some((
                60,
                ReconfigureReason::AutoFpsStepDown {
                    from: 90,
                    to: 60,
                    ..
                }
            ))
        ));

        // Healthy headroom for 15 ticks after cooldown -> steps back up 60 -> 90 (3rd reconfigure)
        let healthy = TelemetrySnapshot {
            frames_decoded: 500,
            decode_p95_ms: 4.0, // < 11.11 * 0.65 = 7.22 ms
            frame_age_p95_ms: 12.0,
            ..Default::default()
        };
        let mut stepped_up = false;
        for sec in 26..=55 {
            if let Some((90, ReconfigureReason::AutoFpsStepUp { from: 60, to: 90 })) =
                ctrl.evaluate_tick(&healthy, 120, 16, 120, t0 + Duration::from_secs(sec))
            {
                stepped_up = true;
                break;
            }
        }
        assert!(
            stepped_up,
            "must step up 60 -> 90 after 15s healthy hysteresis"
        );

        // 4th reconfigure inside 5-minute window MUST be blocked by rate limit!
        for sec in 60..=100 {
            assert!(
                ctrl.evaluate_tick(&overloaded, 120, 16, 120, t0 + Duration::from_secs(sec))
                    .is_none(),
                "rate limit must block >3 reconfigures in 5 minutes"
            );
        }
    }

    #[test]
    fn live_budget_reduction_triggers_debounced_encoder_reconfigure() {
        let t0 = Instant::now();
        let mut ctrl = AndroidAutoFpsController::new(false, 120, 16, 120, t0);
        let snap = TelemetrySnapshot::default();

        // Even inside INITIAL_SETTLE (t+1s, t+2s), emergency multi-device downscale must NOT be blocked!
        assert!(ctrl
            .evaluate_tick(&snap, 60, 8, 120, t0 + Duration::from_secs(1))
            .is_none());
        let res = ctrl.evaluate_tick(&snap, 60, 8, 120, t0 + Duration::from_secs(2));
        assert!(matches!(
            res,
            Some((
                60,
                ReconfigureReason::EmergencyBudgetDownscale {
                    from_fps: 120,
                    to_fps: 60,
                    to_bitrate_mbps: 8
                }
            ))
        ));

        // Exhaust Auto-FPS rate limit (3 reconfigures), then verify emergency downscale STILL succeeds!
        let mut auto_ctrl = AndroidAutoFpsController::new(true, 120, 16, 120, t0);
        auto_ctrl.record_generation_reconfigured(90, 12, t0 + Duration::from_secs(10));
        auto_ctrl.record_generation_reconfigured(120, 16, t0 + Duration::from_secs(30));
        auto_ctrl.record_generation_reconfigured(90, 12, t0 + Duration::from_secs(50));
        // Even immediately inside cooldown + at max rate-limit, emergency N-device drop to 30 FPS works!
        assert!(auto_ctrl
            .evaluate_tick(&snap, 30, 4, 120, t0 + Duration::from_secs(51))
            .is_none());
        let em = auto_ctrl.evaluate_tick(&snap, 30, 4, 120, t0 + Duration::from_secs(52));
        assert!(matches!(
            em,
            Some((
                30,
                ReconfigureReason::EmergencyBudgetDownscale {
                    from_fps: 90,
                    to_fps: 30,
                    to_bitrate_mbps: 4
                }
            ))
        ));
    }

    #[test]
    fn auto_fps_never_steps_above_pc_monitor_refresh_rate() {
        let t0 = Instant::now();
        let mut ctrl = AndroidAutoFpsController::new(true, 60, 8, 120, t0);
        let snap_60hz_pc = TelemetrySnapshot {
            frames_decoded: 600,
            decode_p95_ms: 2.0,
            frame_age_p95_ms: 8.0,
            monitor_refresh_hz: Some(60.0),
            ..Default::default()
        };
        for sec in 1..=40 {
            assert!(
                ctrl.evaluate_tick(&snap_60hz_pc, 120, 16, 120, t0 + Duration::from_secs(sec))
                    .is_none(),
                "Auto FPS must not waste encoder/GPU stepping 60 -> 90 on a 60 Hz PC monitor"
            );
        }
    }

    #[test]
    fn wifi_auto_defaults_to_stable_60fps_6mbps_1440p_while_preserving_fixed_and_custom() {
        let samsung_120hz = AndroidDisplayModes {
            active_refresh_hz: Some(120),
            max_refresh_hz: Some(120),
            min_refresh_hz: Some(24),
            is_dynamic_refresh: true,
        };
        let budget = MultiDeviceResourceBudget::compute_allocation_for_platform(
            DevicePlatform::Android,
            1,
            true,
            120,
            24,
        );

        // 1. Wi-Fi Auto (default settings) -> 60 FPS / 6 Mbps / max_size 1440
        let auto_cfg = IdockConfig {
            android_target_fps: AndroidTargetFps::Auto,
            ..Default::default()
        };
        let wifi_auto = resolve_android_stream_params(
            &auto_cfg,
            &budget,
            samsung_120hz,
            true,
            None,
            Some(144.0),
        );
        assert_eq!(wifi_auto.requested_fps, 60);
        assert_eq!(wifi_auto.configured_fps, 60);
        assert_eq!(wifi_auto.bitrate_mbps, 6);
        assert_eq!(wifi_auto.effective_max_size, Some(1440));

        // 2. Wi-Fi Fixed(90) & Fixed(120) + explicit max_size/bitrate MUST be strictly preserved!
        let fixed_90_cfg = IdockConfig {
            android_target_fps: AndroidTargetFps::Fixed(90),
            android_bitrate_mbps: 12,
            android_max_size: Some(1600),
            ..Default::default()
        };
        let wifi_90 = resolve_android_stream_params(
            &fixed_90_cfg,
            &budget,
            samsung_120hz,
            true,
            None,
            Some(144.0),
        );
        assert_eq!(wifi_90.requested_fps, 90);
        assert_eq!(wifi_90.configured_fps, 90);
        assert_eq!(wifi_90.bitrate_mbps, 12);
        assert_eq!(wifi_90.effective_max_size, Some(1600));

        let fixed_120_cfg = IdockConfig {
            android_target_fps: AndroidTargetFps::Fixed(120),
            ..Default::default()
        };
        let wifi_120 = resolve_android_stream_params(
            &fixed_120_cfg,
            &budget,
            samsung_120hz,
            true,
            None,
            Some(144.0),
        );
        assert_eq!(wifi_120.configured_fps, 120);

        // 3. USB Auto respects phone's active refresh rate:
        //    - Active 60 Hz (even on 120 Hz LTPO panel) -> stays at 60 FPS
        //    - Active 120 Hz on 144 Hz PC monitor -> allows 120 FPS
        let samsung_active_60 = AndroidDisplayModes {
            active_refresh_hz: Some(60),
            max_refresh_hz: Some(120),
            min_refresh_hz: Some(24),
            is_dynamic_refresh: true,
        };
        let usb_60 = resolve_android_stream_params(
            &auto_cfg,
            &budget,
            samsung_active_60,
            false,
            None,
            Some(144.0),
        );
        assert_eq!(usb_60.configured_fps, 60);

        let usb_120 = resolve_android_stream_params(
            &auto_cfg,
            &budget,
            samsung_120hz,
            false,
            None,
            Some(144.0),
        );
        assert_eq!(usb_120.configured_fps, 120);
        assert_eq!(usb_120.effective_max_size, None);
    }
}
