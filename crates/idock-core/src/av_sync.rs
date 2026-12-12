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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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

/// Parses the first RFC 3550 RTCP Sender Report (`PT = 200`) from a (possibly compound) RTCP
/// datagram, returning `(ntp_time_us, rtp_timestamp)` when a non-zero NTP timestamp is present.
pub fn parse_rtcp_sr_ntp_rtp(buf: &[u8]) -> Option<(i64, u32)> {
    let mut off = 0usize;
    while off + 4 <= buf.len() {
        let pt = buf[off + 1];
        let len_words = u16::from_be_bytes([buf[off + 2], buf[off + 3]]) as usize;
        let pkt_len = (len_words + 1) * 4;
        if pkt_len == 0 || off + pkt_len > buf.len() {
            break;
        }
        // RFC 3550 §6.4.1 SR: header(4) | SSRC(4) | NTP MSW(4) | NTP LSW(4) | RTP TS(4)
        if pt == 200 && pkt_len >= 20 {
            let ntp_msw =
                u32::from_be_bytes([buf[off + 8], buf[off + 9], buf[off + 10], buf[off + 11]]);
            let ntp_lsw =
                u32::from_be_bytes([buf[off + 12], buf[off + 13], buf[off + 14], buf[off + 15]]);
            let rtp_ts =
                u32::from_be_bytes([buf[off + 16], buf[off + 17], buf[off + 18], buf[off + 19]]);
            if ntp_msw == 0 && ntp_lsw == 0 {
                return None;
            }
            let frac_us = ((ntp_lsw as u64) * 1_000_000) >> 32;
            let ntp_us = (ntp_msw as i64)
                .saturating_mul(1_000_000)
                .saturating_add(frac_us as i64);
            return Some((ntp_us, rtp_ts));
        }
        off += pkt_len;
    }
    None
}

/// Maps 32-bit RTP timestamps from a single stream into the sender's shared 64-bit NTP
/// microsecond clock domain once anchored by a real RFC 3550 RTCP Sender Report.
#[derive(Debug, Clone, Copy)]
pub struct RtcpSrClockMapper {
    clock_hz: u32,
    anchor: Option<(i64, u32)>,
}

impl RtcpSrClockMapper {
    pub const fn new(clock_hz: u32) -> Self {
        Self {
            clock_hz,
            anchor: None,
        }
    }

    pub fn update_from_rtcp(&mut self, rtcp_bytes: &[u8]) -> bool {
        if let Some(pair) = parse_rtcp_sr_ntp_rtp(rtcp_bytes) {
            self.anchor = Some(pair);
            true
        } else {
            false
        }
    }

    pub fn has_anchor(&self) -> bool {
        self.anchor.is_some()
    }

    /// Converts an RTP timestamp into the anchored NTP microsecond timeline, handling 32-bit
    /// wraparound via signed tick difference. Returns `None` until a verified SR arrives.
    pub fn rtp_to_ntp_us(&self, rtp_ts: u32) -> Option<i64> {
        let (sr_ntp_us, sr_rtp_ts) = self.anchor?;
        if self.clock_hz == 0 {
            return None;
        }
        let delta_ticks = rtp_ts.wrapping_sub(sr_rtp_ts) as i32 as i128;
        let delta_us = (delta_ticks * 1_000_000i128) / (self.clock_hz as i128);
        Some(sr_ntp_us.saturating_add(delta_us as i64))
    }
}

/// Thread-safe, shared A/V synchronization tracker bridging CoreDevice video RTP ingress
/// and WASAPI audio playback boundaries under a single monotonic host clock origin.
#[derive(Clone, Debug)]
pub struct AvSyncTracker {
    origin: Instant,
    inner: Arc<Mutex<AvSyncEngine>>,
    present_video_clock_active: Arc<AtomicBool>,
}

impl Default for AvSyncTracker {
    fn default() -> Self {
        Self::new(0)
    }
}

impl AvSyncTracker {
    pub fn new(epoch: u64) -> Self {
        Self {
            origin: Instant::now(),
            inner: Arc::new(Mutex::new(AvSyncEngine::new(epoch))),
            present_video_clock_active: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Marks whether a live window renderer is driving `update_video()` at the actual GPU
    /// present boundary, suppressing redundant RTP-ingress video clock updates.
    pub fn set_present_video_clock_active(&self, active: bool) {
        self.present_video_clock_active
            .store(active, Ordering::Release);
    }

    #[inline]
    pub fn is_present_video_clock_active(&self) -> bool {
        self.present_video_clock_active.load(Ordering::Acquire)
    }

    pub fn host_time_us_at(&self, at: Instant) -> i64 {
        at.saturating_duration_since(self.origin).as_micros() as i64
    }

    pub fn now_host_time_us(&self) -> i64 {
        self.origin.elapsed().as_micros() as i64
    }

    pub fn reset_for_epoch(&self, epoch: u64) {
        if let Ok(mut g) = self.inner.lock() {
            g.reset_for_epoch(epoch);
        }
    }

    pub fn update_video(&self, anchor: ClockAnchor) -> AvSyncDecision {
        self.inner
            .lock()
            .map(|mut g| g.update_video(anchor))
            .unwrap_or(AvSyncDecision {
                state: AvSyncState::IndependentUnverified,
                offset_ms: None,
                drift_ppm: 0.0,
                recommended_video_hold_ms: 0.0,
            })
    }

    pub fn update_audio(&self, anchor: ClockAnchor) -> AvSyncDecision {
        self.inner
            .lock()
            .map(|mut g| g.update_audio(anchor))
            .unwrap_or(AvSyncDecision {
                state: AvSyncState::IndependentUnverified,
                offset_ms: None,
                drift_ppm: 0.0,
                recommended_video_hold_ms: 0.0,
            })
    }

    pub fn decision(&self) -> AvSyncDecision {
        self.inner
            .lock()
            .map(|g| g.current_decision())
            .unwrap_or(AvSyncDecision {
                state: AvSyncState::IndependentUnverified,
                offset_ms: None,
                drift_ppm: 0.0,
                recommended_video_hold_ms: 0.0,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rtcp_sr_and_maps_audio_and_video_rtp_to_shared_ntp_domain() {
        // Construct an RFC 3550 Sender Report: V=2, RC=0, PT=200, len=6 words (28 bytes)
        let mut sr = vec![0u8; 28];
        sr[0] = 0x80;
        sr[1] = 200;
        sr[2..4].copy_from_slice(&6u16.to_be_bytes());
        sr[4..8].copy_from_slice(&0x1234_5678u32.to_be_bytes()); // SSRC
        sr[8..12].copy_from_slice(&1000u32.to_be_bytes()); // NTP MSW = 1000s
        sr[12..16].copy_from_slice(&0x8000_0000u32.to_be_bytes()); // NTP LSW = 0.5s
        sr[16..20].copy_from_slice(&48_000u32.to_be_bytes()); // RTP TS

        let mut mapper = RtcpSrClockMapper::new(48_000);
        assert!(!mapper.has_anchor());
        assert_eq!(mapper.rtp_to_ntp_us(48_480), None);
        assert!(mapper.update_from_rtcp(&sr));
        assert!(mapper.has_anchor());

        // +480 ticks @ 48 kHz = +10,000 us -> 1000.510s
        let mapped = mapper.rtp_to_ntp_us(48_480).unwrap();
        assert_eq!(mapped, 1_000_510_000);
    }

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
