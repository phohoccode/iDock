pub mod capability;
pub mod config;
pub mod device;
pub mod error;
pub mod input;
pub mod platform_paths;
pub mod telemetry;
pub mod video;

pub use capability::{
    evaluate_feature_decisions, CapabilityEvidence, CapabilityKey, CapabilityKind,
    CapabilityResult, CapabilityScope, CapabilitySnapshot, CapabilityState, FeatureDecision,
    SessionMode,
};
pub use config::{IdockConfig, TransportPreference, VideoBackendPreference};
pub use device::{ConnectionType, DeviceInfo, DeviceState};
pub use error::{IdockError, Result};
pub use input::{HardwareButton, InputBackend, Point, ScreenSize};
pub use telemetry::{SessionState, TelemetrySnapshot, TelemetryTracker};
pub use video::{PixelFormat, VideoFrame, VideoSource};
