use super::classifiers::{
    FreezeAction, FreezeSignals, HostAdaptiveController, PressureClass, RollingPressureSignals,
    VfrFreezeDetector, WorkloadClassifier, WorkloadMode, WorkloadSignals,
};
use super::profile::StreamingProfile;
use crate::capability::SessionMode;
use crate::i18n::ResolvedLanguage;
use crate::network_stats::{classify_network_health, NetworkHealthClass};
use std::time::Duration;

/// Complete real-time inputs fed to [`AdaptiveStreamingEngine`] on each evaluation tick.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdaptiveTickInput {
    pub pressure: RollingPressureSignals,
    pub workload: WorkloadSignals,
    pub freeze: FreezeSignals,
    pub network_jitter_ms: f32,
    pub packet_loss_pct: f32,
    pub discontinuities_delta: u64,
    pub audio_underruns_delta: u64,
    pub is_wifi: bool,
    pub is_high_bitrate_mode: bool,
}

/// Concrete live tuning targets emitted by [`AdaptiveStreamingEngine`].
#[derive(Debug, Clone, PartialEq)]
pub struct AdaptiveTargets {
    pub epoch: u64,
    pub profile: StreamingProfile,
    pub workload: WorkloadMode,
    pub network: NetworkHealthClass,
    pub pressure: PressureClass,
    /// Dynamic target WASAPI buffer occupancy (ms) applied smoothly via PI micro-resampling.
    pub audio_target_buffer_ms: f32,
    /// Dynamic RTP audio reorder window (ms) for `AudioRtpJitterBuffer`.
    pub audio_reorder_wait_ms: u32,
    /// Dynamic GPU swapchain latency (`1` = lowest latency, `2` = triple-buffered smoothness).
    pub video_max_frame_latency: u32,
    /// Requests hot-fallback from DXVA to WMF Sync/CPU NV12 if GPU decode stalls persistently.
    pub prefer_software_decode: bool,
    /// Requests stepping down CoreDevice mode (e.g., Mode 9 -> Mode 5) ONLY after sustained
    /// severe congestion/loss (> 8s) with cooldown protection.
    pub request_mode_stepdown: bool,
    /// Proactive VFR-safe freeze recovery action.
    pub freeze_action: FreezeAction,
    /// Plain, everyday Vietnamese status text for the main UI badge.
    pub status_label_vi: String,
    /// Plain, everyday English status text for the main UI badge.
    pub status_label_en: String,
    /// Compact one-line technical summary for the `Ctrl+Shift+F` HUD.
    pub hud_summary: String,
}

impl AdaptiveTargets {
    pub fn status_label(&self, lang: ResolvedLanguage) -> &str {
        match lang {
            ResolvedLanguage::Vi => &self.status_label_vi,
            ResolvedLanguage::En => &self.status_label_en,
        }
    }
}

/// Unified real-time Adaptive Intelligence Streaming Engine coordinating:
/// - Network health analysis (RFC 3550 jitter + packet loss + discontinuities)
/// - Host decode/render pressure hysteresis (`HostAdaptiveController`)
/// - Workload intent classification (`Gaming` / `Video` / `Typing` / `Balanced`)
/// - Dynamic audio & video buffer sizing
/// - Proactive VFR-safe video freeze detection & escalation
/// - Guarded GPU->CPU decoder fallback & sustained-congestion mode step-down
#[derive(Debug, Clone)]
pub struct AdaptiveStreamingEngine {
    epoch: u64,
    profile: StreamingProfile,
    host_ctrl: HostAdaptiveController,
    workload_clf: WorkloadClassifier,
    freeze_det: VfrFreezeDetector,
    severe_congestion_duration: Duration,
    mode_stepdown_cooldown: Duration,
    gpu_stall_duration: Duration,
    prefer_software_decode: bool,
    underrun_cushion_bonus_ms: f32,
}

impl AdaptiveStreamingEngine {
    pub fn new(mode: SessionMode, profile: StreamingProfile, epoch: u64) -> Self {
        Self {
            epoch,
            profile,
            host_ctrl: HostAdaptiveController::new(mode, epoch),
            workload_clf: WorkloadClassifier::new(),
            freeze_det: VfrFreezeDetector::new(),
            severe_congestion_duration: Duration::ZERO,
            mode_stepdown_cooldown: Duration::from_secs(20),
            gpu_stall_duration: Duration::ZERO,
            prefer_software_decode: false,
            underrun_cushion_bonus_ms: 0.0,
        }
    }

    pub fn set_profile(&mut self, profile: StreamingProfile) {
        self.profile = profile;
    }

    pub fn reset_for_epoch(&mut self, epoch: u64, mode: SessionMode) {
        self.epoch = epoch;
        self.host_ctrl.reset_for_epoch(epoch, mode);
        self.workload_clf.reset();
        self.freeze_det.reset();
        self.severe_congestion_duration = Duration::ZERO;
        self.mode_stepdown_cooldown = Duration::from_secs(20);
        self.gpu_stall_duration = Duration::ZERO;
        self.prefer_software_decode = false;
        self.underrun_cushion_bonus_ms = 0.0;
    }

    pub fn evaluate(&mut self, input: AdaptiveTickInput, dt: Duration) -> AdaptiveTargets {
        let host_dec = self.host_ctrl.evaluate(input.pressure, dt);
        let network = classify_network_health(
            input.network_jitter_ms,
            input.packet_loss_pct,
            input.discontinuities_delta,
        );
        let workload = if self.profile == StreamingProfile::Auto {
            self.workload_clf.evaluate(input.workload, dt)
        } else {
            WorkloadMode::Balanced
        };
        let freeze_action = self.freeze_det.evaluate(input.freeze, dt);

        // Smooth underrun cushion bonus: bump +12ms on underrun, decay -1ms/sec when clean.
        if input.audio_underruns_delta > 0 {
            self.underrun_cushion_bonus_ms = (self.underrun_cushion_bonus_ms
                + 12.0 * input.audio_underruns_delta as f32)
                .min(45.0);
        } else {
            self.underrun_cushion_bonus_ms =
                (self.underrun_cushion_bonus_ms - 1.0 * dt.as_secs_f32()).max(0.0);
        }

        // Guarded GPU -> CPU decoder fallback: require >= 6s of sustained severe decode stall (>= 35ms P95).
        if input.pressure.decode_p95_ms >= 35.0 {
            self.gpu_stall_duration = self.gpu_stall_duration.saturating_add(dt);
            if self.gpu_stall_duration >= Duration::from_secs(6) {
                self.prefer_software_decode = true;
            }
        } else {
            self.gpu_stall_duration = Duration::ZERO;
        }

        // Guarded coredevice mode step-down: ONLY if severe congestion persists >= 8s on high-bitrate mode.
        self.mode_stepdown_cooldown = self.mode_stepdown_cooldown.saturating_add(dt);
        let severe_net = matches!(
            network,
            NetworkHealthClass::Weak | NetworkHealthClass::Critical
        ) || host_dec.pressure == PressureClass::Critical;
        let mut request_mode_stepdown = false;
        if self.profile == StreamingProfile::Auto && input.is_high_bitrate_mode && severe_net {
            self.severe_congestion_duration = self.severe_congestion_duration.saturating_add(dt);
            if self.severe_congestion_duration >= Duration::from_secs(8)
                && self.mode_stepdown_cooldown >= Duration::from_secs(20)
            {
                request_mode_stepdown = true;
                self.severe_congestion_duration = Duration::ZERO;
                self.mode_stepdown_cooldown = Duration::ZERO;
            }
        } else {
            self.severe_congestion_duration = Duration::ZERO;
        }

        // Compute dynamic audio target buffer (ms) & RTP reorder wait (ms)
        let base_audio_ms: f32 = match self.profile {
            StreamingProfile::LowLatency => {
                if input.is_wifi {
                    60.0
                } else {
                    22.0
                }
            }
            StreamingProfile::HighQuality => {
                // Match empirically validated AudioBufferPolicy burst-safe floors
                // (absorbs iOS AVConference 50-100.4 ms USB coalescing & Wi-Fi CdTunnel bursts).
                if input.is_wifi {
                    140.0
                } else {
                    110.0
                }
            }
            StreamingProfile::Balanced => {
                if input.is_wifi {
                    85.0
                } else {
                    32.0
                }
            }
            StreamingProfile::Auto => match workload {
                WorkloadMode::Gaming => {
                    if input.is_wifi {
                        65.0
                    } else {
                        22.0
                    }
                }
                WorkloadMode::Typing => {
                    if input.is_wifi {
                        75.0
                    } else {
                        28.0
                    }
                }
                WorkloadMode::Video => {
                    if input.is_wifi {
                        105.0
                    } else {
                        55.0
                    }
                }
                WorkloadMode::Balanced => {
                    if input.is_wifi {
                        85.0
                    } else {
                        32.0
                    }
                }
            },
        };

        let network_audio_add_ms: f32 = match network {
            NetworkHealthClass::Good => 0.0,
            NetworkHealthClass::Fair => 12.0,
            NetworkHealthClass::Weak => 30.0,
            NetworkHealthClass::Critical => 55.0,
        };
        let audio_target_buffer_ms =
            (base_audio_ms + network_audio_add_ms + self.underrun_cushion_bonus_ms)
                .clamp(20.0, if input.is_wifi { 220.0 } else { 160.0 });

        let audio_reorder_wait_ms: u32 = match (input.is_wifi, network, workload) {
            (_, NetworkHealthClass::Critical, _) => 45,
            (_, NetworkHealthClass::Weak, _) => 35,
            (_, NetworkHealthClass::Fair, _) => 24,
            (false, NetworkHealthClass::Good, WorkloadMode::Gaming) => 10,
            (false, NetworkHealthClass::Good, _) => 14,
            (true, NetworkHealthClass::Good, WorkloadMode::Gaming) => 16,
            (true, NetworkHealthClass::Good, _) => 20,
        };

        let video_max_frame_latency: u32 = match self.profile {
            StreamingProfile::LowLatency => 1,
            StreamingProfile::HighQuality => 2,
            StreamingProfile::Balanced => 2,
            StreamingProfile::Auto => {
                if matches!(
                    network,
                    NetworkHealthClass::Weak | NetworkHealthClass::Critical
                ) {
                    2
                } else {
                    match workload {
                        WorkloadMode::Gaming | WorkloadMode::Typing => 1,
                        WorkloadMode::Video | WorkloadMode::Balanced => 2,
                    }
                }
            }
        };

        let (status_label_vi, status_label_en) =
            if self.freeze_det.is_frozen() || freeze_action != FreezeAction::None {
                (
                    "Đang tự khôi phục hình ảnh".to_string(),
                    "Recovering video stream".to_string(),
                )
            } else if matches!(
                network,
                NetworkHealthClass::Weak | NetworkHealthClass::Critical
            ) {
                (
                    "Mạng yếu · Đang tự tối ưu".to_string(),
                    "Weak network · Auto-optimizing".to_string(),
                )
            } else if self.profile == StreamingProfile::Auto {
                (
                    format!("Tự động · {}", workload.label(ResolvedLanguage::Vi)),
                    format!("Auto · {}", workload.label(ResolvedLanguage::En)),
                )
            } else {
                (
                    self.profile.label(ResolvedLanguage::Vi).to_string(),
                    self.profile.label(ResolvedLanguage::En).to_string(),
                )
            };

        let hud_summary = format!(
            "ADP {}/{} | net {:.1}ms {:.1}% ({}) | abuf {:.0}ms r{}ms | rec {}",
            match self.profile {
                StreamingProfile::Auto => "Auto",
                StreamingProfile::LowLatency => "LowLat",
                StreamingProfile::Balanced => "Bal",
                StreamingProfile::HighQuality => "HQ",
            },
            workload.hud_tag(),
            input.network_jitter_ms,
            input.packet_loss_pct,
            network.as_str(),
            audio_target_buffer_ms,
            audio_reorder_wait_ms,
            self.freeze_det.recovery_count(),
        );

        AdaptiveTargets {
            epoch: self.epoch,
            profile: self.profile,
            workload,
            network,
            pressure: host_dec.pressure,
            audio_target_buffer_ms,
            audio_reorder_wait_ms,
            video_max_frame_latency,
            prefer_software_decode: self.prefer_software_decode,
            request_mode_stepdown,
            freeze_action,
            status_label_vi,
            status_label_en,
            hud_summary,
        }
    }
}
