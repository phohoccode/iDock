//! Deterministic host-only adaptive streaming controller and capability-aware profile planner
//! (T07 / T08 / T13 / A05 / A06 / A12 / A13).
//!
//! Design invariant: When a backend's `SourceQualityControl` is `ReadOnly` or `DocumentedUnverified`,
//! the controller strictly restricts itself to `AdaptationScope::ReceiverSideOnly` and NEVER emits
//! undocumented source encoder commands or restarts streams.

mod classifiers;
mod engine;
mod profile;
#[cfg(test)]
mod tests;

pub use classifiers::{
    classify_instant_pressure, classify_instant_workload, AdaptiveDecision, FreezeAction,
    FreezeSignals, HostAdaptationAction, HostAdaptiveController, PressureClass,
    RollingPressureSignals, VfrFreezeDetector, WorkloadClassifier, WorkloadMode, WorkloadSignals,
};
pub use engine::{AdaptiveStreamingEngine, AdaptiveTargets, AdaptiveTickInput};
pub use profile::{
    resolve_effective_profile, AdaptationScope, EffectiveStreamingPlan, StreamingProfile,
};
