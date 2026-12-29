use crate::capability::SessionMode;
use crate::i18n::ResolvedLanguage;
use crate::session_epoch::{backend_streaming_caps, BackendStreamingCaps, SourceQualityControl};
use serde::{Deserialize, Serialize};

/// User-selected streaming profile persisted in `config.json` (T13 / A12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamingProfile {
    /// Adaptive Intelligence Engine: automatically adapts to network health, GPU load, and
    /// active workload (Gaming / Video / Typing). Default for new installs.
    #[default]
    Auto,
    /// Minimizes display queue latency (Mailbox when supported, frame latency 1).
    LowLatency,
    /// Balanced latency and smoothness (Mailbox/Fifo safe fallback).
    Balanced,
    /// Prioritizes steady audio cushion and smooth triple-buffered DWM presentation (latency 2).
    HighQuality,
}

impl StreamingProfile {
    pub const fn label(self, lang: ResolvedLanguage) -> &'static str {
        match (self, lang) {
            (Self::Auto, ResolvedLanguage::Vi) => "Tự động",
            (Self::Auto, ResolvedLanguage::En) => "Auto",
            (Self::LowLatency, ResolvedLanguage::Vi) => "Nhanh",
            (Self::LowLatency, ResolvedLanguage::En) => "Low Latency",
            (Self::Balanced, ResolvedLanguage::Vi) => "Cân bằng",
            (Self::Balanced, ResolvedLanguage::En) => "Balanced",
            (Self::HighQuality, ResolvedLanguage::Vi) => "Êm",
            (Self::HighQuality, ResolvedLanguage::En) => "Smooth",
        }
    }

    pub fn label_vi(self) -> &'static str {
        self.label(ResolvedLanguage::Vi)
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
    let max_cap = caps.max_configurable_fps.max(caps.verified_max_fps);
    let effective_max_fps = requested_fps.clamp(15, max_cap);
    let adaptation_scope = if requested == StreamingProfile::Auto && caps.host_adaptation_supported
    {
        AdaptationScope::ReceiverSideOnly
    } else {
        AdaptationScope::None
    };

    let mut reasons = Vec::new();
    let is_android = matches!(mode, SessionMode::AndroidUsb | SessionMode::AndroidWifi);
    if requested_fps > max_cap {
        if is_android {
            reasons.push(format!(
                "Giới hạn {} -> {} FPS trên {:?}",
                requested_fps, max_cap, mode
            ));
        } else {
            reasons.push(format!(
                "Fallback {} -> {} FPS: iOS khóa nguồn ở {} FPS trên {:?}",
                requested_fps, max_cap, max_cap, mode
            ));
        }
    } else if is_android && requested_fps > caps.verified_max_fps && !caps.high_refresh_proven {
        reasons.push(format!(
            "High-refresh {} FPS trên Android phụ thuộc tần số màn hình thiết bị và decoder PC",
            requested_fps
        ));
    }
    if requested == StreamingProfile::Auto
        && !is_android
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
