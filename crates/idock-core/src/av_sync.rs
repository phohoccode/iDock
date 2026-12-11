//! Provenance-gated Audio/Video Synchronization & Drift Engine (T12 / P10 / A01 / A11).
//!
//! Non-negotiable invariant:
//! - Cross-clock subtraction is FORBIDDEN when either stream uses `Synthetic` or `Unavailable`
//!   timestamps (`A01` / `A11`).
//! - Only enters `AvSyncState::Locked` when BOTH video and audio supply verified `SourceTicks`
//!   anchors within the same monotonic `SessionEpoch`.
//! - Video hold delay is strictly capped (`MAX_VIDEO_HOLD_MS = 33.0 ms`) so interactive
//!   desktop mirroring never stalls behind audio buffering.

use crate::video::TimestampProvenance;
use serde::{Deserialize, Serialize};

/// Maximum delay (ms) the sync engine may recommend holding a video frame to align with audio.
pub const MAX_VIDEO_HOLD_MS: f32 = 33.0;
/// Discontinuity step threshold (ms) that forces an immediate filter reset.
pub const SYNC_DISCONTINUITY_MS: f32 = 150.0;
/// Maximum drift rate (parts per million) clamped for resampler stability.
pub const MAX_DRIFT_PPM: f32 = 500.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvSyncState {
    /// One or both clocks are `Synthetic` or `Unavailable`; streams run independently without fake sync.
    #[default]
    IndependentUnverified,
    /// Verified source clocks present; accumulating initial anchor pair.
    Acquiring,
    /// Verified shared clock lock active with bounded offset and drift tracking.
    Locked,
    /// A large timestamp step (>150ms) reset the filter; re-acquiring cleanly.
    DiscontinuityReset,
}

impl AvSyncState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IndependentUnverified => "independent_unverified",
            Self::Acquiring => "acquiring",
            Self::Locked => "locked",
            Self::DiscontinuityReset => "discontinuity_reset",
        }
    }

    pub fn label_vi(self) -> &'static str {
        match self {
            Self::IndependentUnverified => "Độc lập (Chưa có clock chung)",
            Self::Acquiring => "Đang đồng bộ clock...",
            Self::Locked => "Đã đồng bộ A/V",
            Self::DiscontinuityReset => "Đang tái đồng bộ A/V",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockAnchor {
    pub epoch: u64,
    pub provenance: TimestampProvenance,
    /// Media timestamp converted to microseconds in the source clock domain.
    pub media_time_us: i64,
    /// Host monotonic timestamp in microseconds when this sample reached the playback boundary.
    pub host_time_us: i64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvSyncDecision {
    pub state: AvSyncState,
    /// Signed offset `video_media_time - audio_media_time` in milliseconds (positive = video ahead).
    pub offset_ms: Option<f32>,
    /// Estimated relative clock drift in PPM (clamped to `±500 ppm`).
    pub drift_ppm: f32,
    /// Bounded delay (0..=33ms) to hold video presentation if video is slightly ahead of audio.
    pub recommended_video_hold_ms: f32,
}

/// Pure, deterministic A/V clock synchronization state machine (T12 / P10).
#[derive(Debug, Clone)]
pub struct AvSyncEngine {
    epoch: u64,
    state: AvSyncState,
    last_audio: Option<ClockAnchor>,
    last_video: Option<ClockAnchor>,
    smoothed_offset_ms: Option<f32>,
    prev_offset_ms: Option<f32>,
    prev_update_host_us: Option<i64>,
    drift_ppm: f32,
    discontinuities: u64,
}

impl Default for AvSyncEngine {
    fn default() -> Self {
        Self::new(0)
    }
}

impl AvSyncEngine {
    pub fn new(epoch: u64) -> Self {
        Self {
            epoch,
            state: AvSyncState::IndependentUnverified,
            last_audio: None,
            last_video: None,
            smoothed_offset_ms: None,
            prev_offset_ms: None,
            prev_update_host_us: None,
            drift_ppm: 0.0,
            discontinuities: 0,
        }
    }

    pub fn reset_for_epoch(&mut self, epoch: u64) {
        self.epoch = epoch;
        self.state = AvSyncState::IndependentUnverified;
        self.last_audio = None;
        self.last_video = None;
        self.smoothed_offset_ms = None;
        self.prev_offset_ms = None;
        self.prev_update_host_us = None;
        self.drift_ppm = 0.0;
    }

    pub fn state(&self) -> AvSyncState {
        self.state
    }

    pub fn discontinuities(&self) -> u64 {
        self.discontinuities
    }

    pub fn update_audio(&mut self, anchor: ClockAnchor) -> AvSyncDecision {
        if anchor.epoch < self.epoch {
            return self.current_decision();
        }
        if anchor.epoch > self.epoch {
            self.reset_for_epoch(anchor.epoch);
        }
        self.last_audio = Some(anchor);
        self.recompute()
    }

    pub fn update_video(&mut self, anchor: ClockAnchor) -> AvSyncDecision {
        if anchor.epoch < self.epoch {
            return self.current_decision();
        }
        if anchor.epoch > self.epoch {
            self.reset_for_epoch(anchor.epoch);
        }
        self.last_video = Some(anchor);
        self.recompute()
    }

    fn recompute(&mut self) -> AvSyncDecision {
        let (Some(a), Some(v)) = (self.last_audio, self.last_video) else {
            let any_verified = self
                .last_audio
                .map(|x| is_verified_clock(x.provenance))
                .unwrap_or(false)
                || self
                    .last_video
                    .map(|x| is_verified_clock(x.provenance))
                    .unwrap_or(false);
            self.state = if any_verified {
                AvSyncState::Acquiring
            } else {
                AvSyncState::IndependentUnverified
            };
            return self.current_decision();
        };

        // Strict A01/A11 gate: NEVER compute A/V sync offset from Synthetic or Unavailable clocks!
        if !is_verified_clock(a.provenance)
            || !is_verified_clock(v.provenance)
            || a.epoch != v.epoch
        {
            self.state = AvSyncState::IndependentUnverified;
            self.smoothed_offset_ms = None;
            self.drift_ppm = 0.0;
            return self.current_decision();
        }

        // Compare relative media positions adjusted to the same host instant:
        // extrapolated_audio_media_at_v = a.media_time_us + (v.host_time_us - a.host_time_us)
        let host_delta_us = v.host_time_us.saturating_sub(a.host_time_us);
        let expected_audio_at_v = a.media_time_us.saturating_add(host_delta_us);
        let raw_offset_ms = (v.media_time_us.saturating_sub(expected_audio_at_v)) as f32 / 1000.0;

        if let Some(prev) = self.smoothed_offset_ms {
            if (raw_offset_ms - prev).abs() > SYNC_DISCONTINUITY_MS {
                self.discontinuities = self.discontinuities.saturating_add(1);
                self.smoothed_offset_ms = Some(raw_offset_ms);
                self.prev_offset_ms = Some(raw_offset_ms);
                self.prev_update_host_us = Some(v.host_time_us);
                self.drift_ppm = 0.0;
                self.state = AvSyncState::DiscontinuityReset;
                return self.current_decision();
            }

            // Estimate relative drift in PPM over elapsed host span >= 200ms
            if let (Some(prev_off), Some(prev_t)) = (self.prev_offset_ms, self.prev_update_host_us)
            {
                let dt_us = v.host_time_us.saturating_sub(prev_t);
                if dt_us >= 200_000 {
                    let delta_ms = raw_offset_ms - prev_off;
                    let inst_ppm = ((delta_ms * 1000.0) / dt_us as f32) * 1_000_000.0;
                    let clamped = inst_ppm.clamp(-MAX_DRIFT_PPM, MAX_DRIFT_PPM);
                    self.drift_ppm = self.drift_ppm * 0.8 + clamped * 0.2;
                    self.prev_offset_ms = Some(raw_offset_ms);
                    self.prev_update_host_us = Some(v.host_time_us);
                }
            }

            self.smoothed_offset_ms = Some(prev * 0.85 + raw_offset_ms * 0.15);
            self.state = AvSyncState::Locked;
        } else {
            self.smoothed_offset_ms = Some(raw_offset_ms);
            self.prev_offset_ms = Some(raw_offset_ms);
            self.prev_update_host_us = Some(v.host_time_us);
            self.state = AvSyncState::Locked;
        }

        self.current_decision()
    }

    pub fn current_decision(&self) -> AvSyncDecision {
        let hold = match (self.state, self.smoothed_offset_ms) {
            (AvSyncState::Locked, Some(off)) if off > 4.0 => off.clamp(0.0, MAX_VIDEO_HOLD_MS),
            _ => 0.0,
        };
        AvSyncDecision {
            state: self.state,
            offset_ms: if matches!(
                self.state,
                AvSyncState::Locked | AvSyncState::DiscontinuityReset
            ) {
                self.smoothed_offset_ms
            } else {
                None
            },
            drift_ppm: self.drift_ppm,
            recommended_video_hold_ms: hold,
        }
    }
}

fn is_verified_clock(prov: TimestampProvenance) -> bool {
    matches!(prov, TimestampProvenance::SourceTicks { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_sync_lock_when_either_clock_is_synthetic_or_unavailable() {
        let mut sync = AvSyncEngine::new(1);
        sync.update_audio(ClockAnchor {
            epoch: 1,
            provenance: TimestampProvenance::SourceTicks { clock_hz: 44_100 },
            media_time_us: 1_000_000,
            host_time_us: 1_000_000,
        });
        let dec = sync.update_video(ClockAnchor {
            epoch: 1,
            provenance: TimestampProvenance::Synthetic,
            media_time_us: 1_020_000,
            host_time_us: 1_000_000,
        });
        assert_eq!(dec.state, AvSyncState::IndependentUnverified);
        assert_eq!(dec.offset_ms, None);
        assert_eq!(dec.recommended_video_hold_ms, 0.0);
    }

    #[test]
    fn locks_verified_clocks_caps_video_hold_and_resets_on_discontinuity_or_epoch() {
        let mut sync = AvSyncEngine::new(1);
        let src_v = TimestampProvenance::SourceTicks { clock_hz: 90_000 };
        let src_a = TimestampProvenance::SourceTicks { clock_hz: 48_000 };

        // Video 15ms ahead of audio -> recommends ~15ms hold
        sync.update_audio(ClockAnchor {
            epoch: 1,
            provenance: src_a,
            media_time_us: 1_000_000,
            host_time_us: 10_000_000,
        });
        let d1 = sync.update_video(ClockAnchor {
            epoch: 1,
            provenance: src_v,
            media_time_us: 1_015_000,
            host_time_us: 10_000_000,
        });
        assert_eq!(d1.state, AvSyncState::Locked);
        assert!((d1.offset_ms.unwrap() - 15.0).abs() < 0.01);
        assert!((d1.recommended_video_hold_ms - 15.0).abs() < 0.01);

        // Video 90ms ahead (within discontinuity limit) -> hold MUST stay capped at 33ms
        sync.update_audio(ClockAnchor {
            epoch: 1,
            provenance: src_a,
            media_time_us: 1_500_000,
            host_time_us: 10_500_000,
        });
        let mut d_cap = d1;
        for step in 1..=20 {
            d_cap = sync.update_video(ClockAnchor {
                epoch: 1,
                provenance: src_v,
                media_time_us: 1_590_000 + step * 16_000,
                host_time_us: 10_500_000 + step * 16_000,
            });
        }
        assert!(d_cap.recommended_video_hold_ms <= MAX_VIDEO_HOLD_MS);

        // 500ms discontinuity step -> DiscontinuityReset
        let d_jump = sync.update_video(ClockAnchor {
            epoch: 1,
            provenance: src_v,
            media_time_us: 2_500_000,
            host_time_us: 10_850_000,
        });
        assert_eq!(d_jump.state, AvSyncState::DiscontinuityReset);
        assert_eq!(sync.discontinuities(), 1);

        // Epoch bump resets cleanly
        sync.reset_for_epoch(2);
        assert_eq!(sync.state(), AvSyncState::IndependentUnverified);
    }
}
