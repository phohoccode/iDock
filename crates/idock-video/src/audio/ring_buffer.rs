use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

const MAX_RING_CHANNELS: usize = 8;

/// Consumer-side click-free smoothing state owned exclusively by the real-time audio callback.
#[derive(Debug, Clone)]
pub(crate) struct ConsumerSmoothState {
    pub(crate) current_gain: f32,
    pub(crate) channels: usize,
    pub(crate) last_output: [f32; MAX_RING_CHANNELS],
}

impl ConsumerSmoothState {
    pub(crate) fn new(channels: usize) -> Self {
        Self {
            current_gain: 0.0,
            channels: channels.clamp(1, MAX_RING_CHANNELS),
            last_output: [0.0; MAX_RING_CHANNELS],
        }
    }
}

/// Lock-free, wait-free single-producer single-consumer (SPSC) audio sample ring buffer.
/// Capacity is always a power of two; one slot stays empty to distinguish full from empty.
pub(crate) struct SpscAudioRing {
    buf: Box<[UnsafeCell<f32>]>,
    mask: usize,
    preroll_samples: AtomicUsize,
    primed: AtomicBool,
    read_pos: AtomicUsize,
    write_pos: AtomicUsize,
    underruns: AtomicU64,
    overruns: AtomicU64,
    flush_requested: AtomicBool,
}

// SAFETY: Single producer writes only through `push_slice` (owning `write_pos`);
// single consumer reads only through `pop_into` (owning `read_pos`).
unsafe impl Sync for SpscAudioRing {}
unsafe impl Send for SpscAudioRing {}

impl SpscAudioRing {
    #[allow(dead_code)]
    pub(crate) fn with_min_capacity(min_samples: usize) -> Self {
        Self::with_min_capacity_and_preroll(min_samples, 0)
    }

    pub(crate) fn with_min_capacity_and_preroll(
        min_samples: usize,
        preroll_samples: usize,
    ) -> Self {
        let cap = min_samples.max(1024).next_power_of_two();
        let mut vec = Vec::with_capacity(cap);
        for _ in 0..cap {
            vec.push(UnsafeCell::new(0.0));
        }
        let clamped_preroll = preroll_samples.min(cap / 2);
        Self {
            buf: vec.into_boxed_slice(),
            mask: cap - 1,
            preroll_samples: AtomicUsize::new(clamped_preroll),
            primed: AtomicBool::new(clamped_preroll == 0),
            read_pos: AtomicUsize::new(0),
            write_pos: AtomicUsize::new(0),
            underruns: AtomicU64::new(0),
            overruns: AtomicU64::new(0),
            flush_requested: AtomicBool::new(false),
        }
    }

    /// Updates the adaptive pre-roll target (clamped safely to `<= capacity / 2`).
    pub(crate) fn set_preroll_samples(&self, samples: usize) {
        let clamped = samples.min(self.mask.div_ceil(2));
        self.preroll_samples.store(clamped, Ordering::Release);
    }

    #[cfg(test)]
    pub(crate) fn is_primed(&self) -> bool {
        self.primed.load(Ordering::Acquire)
    }

    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.mask
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        let w = self.write_pos.load(Ordering::Acquire);
        let r = self.read_pos.load(Ordering::Acquire);
        w.wrapping_sub(r) & self.mask
    }

    /// Requests the consumer callback to discard buffered audio cleanly on its next pull.
    pub(crate) fn request_flush(&self) {
        self.flush_requested.store(true, Ordering::Release);
    }

    /// Producer-only push: writes interleaved `f32` samples without locking.
    /// If the ring exceeds `max_occupancy_samples`, drops excess tail samples and increments `overruns`.
    pub(crate) fn push_slice(&self, samples: &[f32], max_occupancy_samples: usize) {
        let cap = self.capacity();
        let limit = max_occupancy_samples.min(cap).max(64);
        let mut w = self.write_pos.load(Ordering::Relaxed);
        let r = self.read_pos.load(Ordering::Acquire);
        let used = w.wrapping_sub(r) & self.mask;
        let free = limit.saturating_sub(used);

        let to_write = samples.len().min(free);
        if to_write < samples.len() {
            self.overruns
                .fetch_add((samples.len() - to_write) as u64, Ordering::Relaxed);
        }

        for &s in &samples[..to_write] {
            // SAFETY: Single producer exclusively writes slots in `[w, w + to_write)` which
            // do not overlap `[r, w)` read by the consumer.
            unsafe {
                *self.buf[w & self.mask].get() = s;
            }
            w = w.wrapping_add(1);
        }
        self.write_pos.store(w, Ordering::Release);
    }

    /// Consumer-only real-time pull: fills `out` with buffered samples, performing click-free
    /// exponential fade-out on underrun and automatic re-priming to prevent cascading underruns.
    /// Never locks, allocates, or logs.
    pub(crate) fn pop_with_smooth(
        &self,
        out: &mut [f32],
        target_gain: f32,
        smooth: &mut ConsumerSmoothState,
    ) -> usize {
        let preroll = self.preroll_samples.load(Ordering::Acquire);
        if self.flush_requested.swap(false, Ordering::AcqRel) {
            let w = self.write_pos.load(Ordering::Acquire);
            self.read_pos.store(w, Ordering::Release);
            self.primed.store(preroll == 0, Ordering::Release);
            smooth.current_gain = 0.0;
        }

        let mut r = self.read_pos.load(Ordering::Relaxed);
        let w = self.write_pos.load(Ordering::Acquire);
        let avail = w.wrapping_sub(r) & self.mask;
        let ramp_step = 0.002_f32; // ~10ms smooth ramp at 48kHz to prevent audible pops
        let ch_count = smooth.channels.clamp(1, MAX_RING_CHANNELS);

        // Wait cleanly for initial or post-underrun pre-roll cushion without false underruns.
        if !self.primed.load(Ordering::Acquire) {
            if avail < preroll {
                decay_tail_to_silence(out, smooth, ch_count);
                smooth.current_gain = 0.0;
                return 0;
            }
            self.primed.store(true, Ordering::Release);
            // Fade smoothly in from 0 after re-priming so playback resumes click-free
            smooth.current_gain = 0.0;
        }

        let to_read = out.len().min(avail);

        for (i, slot) in out[..to_read].iter_mut().enumerate() {
            // SAFETY: Single consumer exclusively reads `[r, r + to_read)` published with Release.
            let raw = unsafe { *self.buf[r & self.mask].get() };
            r = r.wrapping_add(1);
            smooth.current_gain = approach(smooth.current_gain, target_gain, ramp_step);
            let sample = (raw * smooth.current_gain).clamp(-1.0, 1.0);
            *slot = sample;
            smooth.last_output[i % ch_count] = sample;
        }
        self.read_pos.store(r, Ordering::Release);

        if to_read < out.len() {
            // Click-free exponential fade-out from `last_output` instead of hard jump to 0.0
            decay_tail_to_silence(&mut out[to_read..], smooth, ch_count);
            smooth.current_gain = 0.0;
            // Automatically re-prime if pre-roll is configured so the next callback doesn't
            // suffer cascading underruns on a single 10ms packet.
            if preroll > 0 {
                self.primed.store(false, Ordering::Release);
            }
            self.underruns.fetch_add(1, Ordering::Relaxed);
        }
        to_read
    }

    /// Backwards-compatible wrapper used by existing tests.
    #[cfg(test)]
    pub(crate) fn pop_with_gain(
        &self,
        out: &mut [f32],
        target_gain: f32,
        current_gain: &mut f32,
    ) -> usize {
        let mut smooth = ConsumerSmoothState {
            current_gain: *current_gain,
            channels: 2,
            last_output: [0.0; MAX_RING_CHANNELS],
        };
        let n = self.pop_with_smooth(out, target_gain, &mut smooth);
        *current_gain = smooth.current_gain;
        n
    }

    pub(crate) fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }

    pub(crate) fn overruns(&self) -> u64 {
        self.overruns.load(Ordering::Relaxed)
    }
}

/// Smoothly decays the last played sample per channel down to 0.0 (~2-3 ms @ 48 kHz)
/// to eliminate audible pops/clicks on underrun or pre-roll transitions.
#[inline]
fn decay_tail_to_silence(tail: &mut [f32], smooth: &mut ConsumerSmoothState, ch_count: usize) {
    const DECAY_PER_FRAME: f32 = 0.96_f32;
    let mut i = 0;
    while i < tail.len() {
        let ch = i % ch_count;
        let v = smooth.last_output[ch] * DECAY_PER_FRAME;
        let clamped = if v.abs() < 1e-5 { 0.0 } else { v };
        smooth.last_output[ch] = clamped;
        tail[i] = clamped;
        i += 1;
    }
}

#[inline]
fn approach(cur: f32, target: f32, step: f32) -> f32 {
    if (target - cur).abs() <= step {
        target
    } else if target > cur {
        cur + step
    } else {
        cur - step
    }
}

/// Converts interleaved `f32` PCM (`src_rate`, `src_channels`) to the target WASAPI device's
/// `(dst_rate, dst_channels)` on the producer thread (off the real-time audio callback).
pub fn convert_and_resample_f32_interleaved(
    src: &[f32],
    src_rate: u32,
    src_channels: usize,
    dst_rate: u32,
    dst_channels: usize,
    out: &mut Vec<f32>,
) {
    out.clear();
    if src.is_empty() || src_channels == 0 || dst_channels == 0 || src_rate == 0 || dst_rate == 0 {
        return;
    }
    let src_frames = src.len() / src_channels;
    if src_frames == 0 {
        return;
    }

    let sample_at = |frame: usize, ch: usize| -> f32 {
        let f = frame.min(src_frames - 1);
        let base = f * src_channels;
        if src_channels == 1 {
            src[base]
        } else if dst_channels == 1 {
            // Stereo/multi -> mono downmix
            let mut sum = 0.0f32;
            for c in 0..src_channels {
                sum += src[base + c];
            }
            sum / src_channels as f32
        } else if ch < src_channels {
            src[base + ch]
        } else if ch < 2 {
            src[base]
        } else {
            // Silence rear/LFE channels on 5.1/7.1 endpoints when source is stereo
            0.0
        }
    };

    if src_rate == dst_rate {
        out.reserve(src_frames * dst_channels);
        for f in 0..src_frames {
            for ch in 0..dst_channels {
                out.push(sample_at(f, ch));
            }
        }
        return;
    }

    let ratio = src_rate as f64 / dst_rate as f64;
    let dst_frames = ((src_frames as f64 / ratio).round() as usize).max(1);
    out.reserve(dst_frames * dst_channels);

    for df in 0..dst_frames {
        let pos = df as f64 * ratio;
        let idx0 = (pos.floor() as usize).min(src_frames - 1);
        let idx1 = (idx0 + 1).min(src_frames - 1);
        let frac = (pos - idx0 as f64) as f32;
        for ch in 0..dst_channels {
            let s0 = sample_at(idx0, ch);
            let s1 = sample_at(idx1, ch);
            out.push(s0 + (s1 - s0) * frac);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_free_spsc_ring_handles_push_pull_overrun_underrun_and_flush() {
        let ring = SpscAudioRing::with_min_capacity(2048);
        let mut gain = 1.0_f32;

        // Push 400 samples under 512 limit
        let input = vec![0.5_f32; 400];
        ring.push_slice(&input, 512);
        assert_eq!(ring.len(), 400);
        assert_eq!(ring.overruns(), 0);

        // Overrun past 512 drops tail cleanly
        ring.push_slice(&[0.25_f32; 300], 512);
        assert_eq!(ring.len(), 512);
        assert_eq!(ring.overruns(), 188);

        // Pull 512 samples
        let mut out = vec![0.0_f32; 512];
        let read = ring.pop_with_gain(&mut out, 1.0, &mut gain);
        assert_eq!(read, 512);
        assert!((out[0] - 0.5).abs() < 1e-4);
        assert_eq!(ring.underruns(), 0);

        // Pull on empty ring fills silence and increments underruns
        let read2 = ring.pop_with_gain(&mut out[..64], 1.0, &mut gain);
        assert_eq!(read2, 0);
        assert!(out[..64].iter().all(|&v| v == 0.0));
        assert_eq!(ring.underruns(), 1);

        // Flush discards queued samples without race
        ring.push_slice(&[0.8_f32; 256], 512);
        ring.request_flush();
        let read3 = ring.pop_with_gain(&mut out[..64], 1.0, &mut gain);
        assert_eq!(read3, 0);
        assert_eq!(ring.len(), 0);
    }

    #[test]
    fn converts_sample_rate_and_channels_accurately() {
        // 441 frames stereo @ 44.1kHz -> ~480 frames stereo @ 48kHz
        let mut src = Vec::with_capacity(441 * 2);
        for _ in 0..441 {
            src.push(0.5);
            src.push(-0.5);
        }
        let mut out = Vec::new();
        convert_and_resample_f32_interleaved(&src, 44_100, 2, 48_000, 2, &mut out);
        assert_eq!(out.len(), 480 * 2);
        assert!((out[0] - 0.5).abs() < 1e-4);
        assert!((out[1] + 0.5).abs() < 1e-4);

        // Stereo -> Mono downmix cancels +0.5 and -0.5 to 0.0
        convert_and_resample_f32_interleaved(&src, 44_100, 2, 44_100, 1, &mut out);
        assert_eq!(out.len(), 441);
        assert!(out.iter().all(|&v| v.abs() < 1e-4));
    }

    #[test]
    fn underrun_fades_out_smoothly_and_triggers_automatic_reprime() {
        let ring = SpscAudioRing::with_min_capacity_and_preroll(4096, 256);
        let mut smooth = ConsumerSmoothState::new(2);
        smooth.current_gain = 1.0;

        // Fill exactly preroll (256 samples) -> primes cleanly
        ring.push_slice(&vec![0.8_f32; 256], 2048);
        let mut out = vec![0.0_f32; 384];
        let read = ring.pop_with_smooth(&mut out, 1.0, &mut smooth);
        assert_eq!(read, 256);
        assert_eq!(ring.underruns(), 1);
        // Must automatically reset primed=false to prevent cascading underruns!
        assert!(!ring.is_primed());
        // Tail immediately after `to_read` must decay smoothly from ~0.8 instead of hard-snapping to 0.0
        let last_real = out[255];
        let first_tail = out[256];
        assert!(
            (last_real - first_tail).abs() < 0.08,
            "hard click detected at underrun boundary: {last_real} -> {first_tail}"
        );
        // And tail must decay close to 0 by the end of 64 frames (128 interleaved samples)
        assert!(out[383].abs() < 0.1);
    }
}
