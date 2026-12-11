pub mod adaptive;
pub mod audio_control;
pub mod av_sync;
pub mod capability;
pub mod config;
pub mod device;
pub mod error;
pub mod error_vi;
pub mod input;
pub mod platform_paths;
pub mod pool;
pub mod session_epoch;
pub mod telemetry;
pub mod video;

pub use adaptive::{
    classify_instant_pressure, resolve_effective_profile, AdaptationScope, AdaptiveDecision,
    EffectiveStreamingPlan, HostAdaptationAction, HostAdaptiveController, PressureClass,
    RollingPressureSignals, StreamingProfile,
};
pub use audio_control::{AudioControlState, LiveAudioController};
pub use av_sync::{
    parse_rtcp_sr_ntp_rtp, AvSyncDecision, AvSyncEngine, AvSyncState, AvSyncTracker, ClockAnchor,
    RtcpSrClockMapper,
};
pub use capability::{
    evaluate_feature_decisions, CapabilityEvidence, CapabilityKey, CapabilityKind,
    CapabilityResult, CapabilityScope, CapabilitySnapshot, CapabilityState, FeatureDecision,
    SessionMode,
};
pub use config::{IdockConfig, TransportPreference, VideoBackendPreference};
pub use device::{ConnectionType, DeviceInfo, DeviceState};
pub use error::{IdockError, Result};
pub use error_vi::{localize_error, localize_error_str, ErrorAction, LocalizedError};
pub use input::{HardwareButton, InputBackend, Point, ScreenSize};
pub use pool::{FrameBufferPool, PooledBytes};
pub use session_epoch::{
    backend_streaming_caps, BackendStreamingCaps, SessionEpochGuard, SourceQualityControl,
};
pub use telemetry::{MetricConfidence, SessionState, TelemetrySnapshot, TelemetryTracker};
pub use video::{
    inspect_hevc_annex_b, CompressedAccessUnit, CoreDeviceAudioPacket, FrameMeta, HevcAuFlags,
    MediaId, PixelFormat, RenderOutcome, TimestampProvenance, VideoFrame, VideoSource,
};
