//! Production lock-free SPSC Windows WASAPI (via `cpal`) audio output engine (T11 / P09 / A10).
//!
//! Real-time callback guarantees:
//! - ZERO mutex locks, ZERO heap allocations, ZERO logging inside the audio device callback.
//! - Wait-free single-producer single-consumer (SPSC) power-of-two ring buffer (`AtomicUsize`).
//! - Producer-side sample-rate conversion (linear interpolation) and channel mapping (1ch/2ch/Nch).
//! - Smooth per-sample gain ramping on volume/mute transitions to eliminate pops/clicks.
//! - Supports `F32`, `I16`, and `U16` WASAPI shared output formats cleanly.
//! - Endpoint failures stay completely isolated from video rendering and HID input.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SupportedStreamConfig};
use idock_core::{IdockError, Result};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use tracing::{info, warn};

/// Configuration for opening a Windows WASAPI shared audio output endpoint.
#[derive(Debug, Clone)]
pub struct AudioOutputConfig {
    /// Explicit output device name, or `None` to follow the system default output device.
    pub device_name: Option<String>,
    /// Maximum buffered audio cushion in milliseconds before dropping oldest samples.
    pub max_buffer_ms: u32,
    /// Startup pre-roll cushion in milliseconds before releasing decoded PCM to speakers
    /// (prevents startup clicks and false startup underruns). `0` disables pre-roll.
    pub preroll_ms: u32,
}

impl Default for AudioOutputConfig {
    fn default() -> Self {
        Self {
            device_name: None,
            max_buffer_ms: 160,
            preroll_ms: 30,
        }
    }
}

/// Point-in-time audio endpoint diagnostics snapshot.
#[derive(Debug, Clone)]
pub struct AudioStats {
    pub backend: String,
    pub device_name: String,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub occupancy_ms: f32,
    pub underruns: u64,
    pub overruns: u64,
    pub muted: bool,
    pub volume: f32,
}

/// Enumerates currently available Windows audio output device names without opening any stream.
pub fn list_audio_output_devices() -> Vec<String> {
    let host = cpal::default_host();
    let Ok(devices) = host.output_devices() else {
        return Vec::new();
    };
    devices.filter_map(|d| d.name().ok()).collect()
}

/// Lock-free, wait-free single-producer single-consumer (SPSC) audio sample ring buffer.
/// Capacity is always a power of two; one slot stays empty to distinguish full from empty.
pub(crate) struct SpscAudioRing {
    buf: Box<[UnsafeCell<f32>]>,
    mask: usize,
    preroll_samples: usize,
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
            preroll_samples: clamped_preroll,
            primed: AtomicBool::new(clamped_preroll == 0),
            read_pos: AtomicUsize::new(0),
            write_pos: AtomicUsize::new(0),
            underruns: AtomicU64::new(0),
            overruns: AtomicU64::new(0),
            flush_requested: AtomicBool::new(false),
        }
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

    /// Consumer-only real-time pull: fills `out` with buffered samples (or silence on underrun),
    /// applying smooth click-free gain ramping. Never locks, allocates, or logs.
    pub(crate) fn pop_with_gain(
        &self,
        out: &mut [f32],
        target_gain: f32,
        current_gain: &mut f32,
    ) -> usize {
        if self.flush_requested.swap(false, Ordering::AcqRel) {
            let w = self.write_pos.load(Ordering::Acquire);
            self.read_pos.store(w, Ordering::Release);
            self.primed
                .store(self.preroll_samples == 0, Ordering::Release);
        }

        let mut r = self.read_pos.load(Ordering::Relaxed);
        let w = self.write_pos.load(Ordering::Acquire);
        let avail = w.wrapping_sub(r) & self.mask;
        let ramp_step = 0.002_f32; // ~10ms smooth ramp at 48kHz to prevent audible pops

        // Wait cleanly for initial pre-roll cushion without reporting a false startup underrun.
        if !self.primed.load(Ordering::Acquire) {
            if avail < self.preroll_samples {
                for slot in out.iter_mut() {
                    *current_gain = approach(*current_gain, 0.0, ramp_step);
                    *slot = 0.0;
                }
                return 0;
            }
            self.primed.store(true, Ordering::Release);
        }

        let to_read = out.len().min(avail);

        for slot in &mut out[..to_read] {
            // SAFETY: Single consumer exclusively reads `[r, r + to_read)` published with Release.
            let raw = unsafe { *self.buf[r & self.mask].get() };
            r = r.wrapping_add(1);
            *current_gain = approach(*current_gain, target_gain, ramp_step);
            *slot = (raw * *current_gain).clamp(-1.0, 1.0);
        }
        self.read_pos.store(r, Ordering::Release);

        if to_read < out.len() {
            for slot in &mut out[to_read..] {
                *current_gain = approach(*current_gain, 0.0, ramp_step);
                *slot = 0.0;
            }
            self.underruns.fetch_add(1, Ordering::Relaxed);
        }
        to_read
    }

    pub(crate) fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }

    pub(crate) fn overruns(&self) -> u64 {
        self.overruns.load(Ordering::Relaxed)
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

/// Low-latency Windows WASAPI shared audio output engine (lock-free callback + format/rate adapter).
///
/// The underlying `cpal::Stream` is hosted on a dedicated OS owner thread so WASAPI COM affinity
/// is respected and `AudioOutput` is safely `Send + Sync` without any `unsafe` impls.
pub struct AudioOutput {
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
    device_name: String,
    sample_rate_hz: u32,
    channels: u16,
    max_occupancy_samples: usize,
    stop_tx: std::sync::Mutex<Option<std::sync::mpsc::Sender<()>>>,
    owner_thread: std::sync::Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        if let Ok(mut tx_guard) = self.stop_tx.lock() {
            if let Some(tx) = tx_guard.take() {
                let _ = tx.send(());
            }
        }
        if let Ok(mut join_guard) = self.owner_thread.lock() {
            if let Some(handle) = join_guard.take() {
                let _ = handle.join();
            }
        }
    }
}

struct OpenedAudioMeta {
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
    device_name: String,
    sample_rate_hz: u32,
    channels: u16,
    max_occupancy_samples: usize,
}

impl AudioOutput {
    pub fn open() -> Result<Self> {
        Self::open_with_config(AudioOutputConfig::default())
    }

    pub fn open_with_config(cfg: AudioOutputConfig) -> Result<Self> {
        let (init_tx, init_rx) = std::sync::mpsc::sync_channel::<Result<OpenedAudioMeta>>(1);
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();

        let owner = std::thread::Builder::new()
            .name("idock-wasapi-owner".to_string())
            .spawn(move || {
                let opened = (|| -> Result<(OpenedAudioMeta, cpal::Stream)> {
                    let host = cpal::default_host();
                    let device = if let Some(ref target_name) = cfg.device_name {
                        host.output_devices()
                            .ok()
                            .and_then(|mut iter| {
                                iter.find(|d| {
                                    d.name()
                                        .map(|n| n.eq_ignore_ascii_case(target_name))
                                        .unwrap_or(false)
                                })
                            })
                            .or_else(|| host.default_output_device())
                    } else {
                        host.default_output_device()
                    }
                    .ok_or_else(|| IdockError::Video("No audio output device available".into()))?;

                    let device_name = device
                        .name()
                        .unwrap_or_else(|_| "Default Output".to_string());
                    let supported: SupportedStreamConfig = device
                        .default_output_config()
                        .map_err(|e| IdockError::Video(format!("audio config error: {e}")))?;

                    let sample_rate_hz = supported.sample_rate().0;
                    let channels = supported.channels();
                    let sample_format = supported.sample_format();
                    let max_ms = cfg.max_buffer_ms.clamp(30, 500);
                    let max_occupancy_samples =
                        ((sample_rate_hz as usize * max_ms as usize) / 1000).max(512)
                            * channels as usize;
                    let preroll_ms = cfg.preroll_ms.min(max_ms / 2);
                    let preroll_samples = ((sample_rate_hz as usize * preroll_ms as usize) / 1000)
                        * channels as usize;
                    let ring = Arc::new(SpscAudioRing::with_min_capacity_and_preroll(
                        max_occupancy_samples * 2,
                        preroll_samples,
                    ));
                    let volume_bits = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
                    let muted = Arc::new(AtomicBool::new(false));

                    let stream_config: cpal::StreamConfig = supported.into();
                    let stream = match sample_format {
                        SampleFormat::F32 => build_f32_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                        )?,
                        SampleFormat::I16 => build_i16_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                        )?,
                        SampleFormat::U16 => build_u16_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                        )?,
                        other => {
                            return Err(IdockError::Video(format!(
                                "Unsupported WASAPI sample format: {other:?}"
                            )));
                        }
                    };

                    stream
                        .play()
                        .map_err(|e| IdockError::Video(format!("audio stream play: {e}")))?;
                    info!(
                        "WASAPI lock-free audio output active: '{}' ({}Hz, {}ch, {:?}, cap={}ms)",
                        device_name, sample_rate_hz, channels, sample_format, max_ms
                    );

                    Ok((
                        OpenedAudioMeta {
                            ring,
                            volume_bits,
                            muted,
                            device_name,
                            sample_rate_hz,
                            channels,
                            max_occupancy_samples,
                        },
                        stream,
                    ))
                })();

                match opened {
                    Ok((meta, stream)) => {
                        let _ = init_tx.send(Ok(meta));
                        // Keep `stream` alive on its owning WASAPI thread until `AudioOutput` drops.
                        let _ = stop_rx.recv();
                        drop(stream);
                    }
                    Err(err) => {
                        let _ = init_tx.send(Err(err));
                    }
                }
            })
            .map_err(|e| IdockError::Video(format!("spawn audio owner thread: {e}")))?;

        let meta = match init_rx.recv() {
            Ok(Ok(meta)) => meta,
            Ok(Err(err)) => {
                let _ = owner.join();
                return Err(err);
            }
            Err(_) => {
                let _ = owner.join();
                return Err(IdockError::Video(
                    "Audio owner thread exited unexpectedly during init".into(),
                ));
            }
        };

        Ok(Self {
            ring: meta.ring,
            volume_bits: meta.volume_bits,
            muted: meta.muted,
            device_name: meta.device_name,
            sample_rate_hz: meta.sample_rate_hz,
            channels: meta.channels,
            max_occupancy_samples: meta.max_occupancy_samples,
            stop_tx: std::sync::Mutex::new(Some(stop_tx)),
            owner_thread: std::sync::Mutex::new(Some(owner)),
        })
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume_bits
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Converts AirPlay dB volume (`0.0 = max`, `-144.0 = mute`) into linear gain `0.0..=1.0`.
    pub fn set_volume_db(&self, db: f32) {
        if db <= -140.0 {
            self.set_volume(0.0);
        } else {
            let linear = 10.0_f32.powf(db.clamp(-60.0, 0.0) / 20.0);
            self.set_volume(linear);
        }
    }

    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn flush(&self) {
        self.ring.request_flush();
    }

    /// Pushes interleaved `f32` PCM samples from any source rate/channel layout into the lock-free ring.
    pub fn push_pcm_f32(&self, samples: &[f32], src_rate_hz: u32, src_channels: usize) {
        if src_rate_hz == self.sample_rate_hz && src_channels == self.channels as usize {
            self.ring.push_slice(samples, self.max_occupancy_samples);
            return;
        }
        let mut scratch = Vec::with_capacity(samples.len() + 256);
        convert_and_resample_f32_interleaved(
            samples,
            src_rate_hz,
            src_channels,
            self.sample_rate_hz,
            self.channels as usize,
            &mut scratch,
        );
        self.ring.push_slice(&scratch, self.max_occupancy_samples);
    }

    /// Backwards-compatible helper: pushes interleaved 16-bit signed PCM stereo 44.1 kHz samples.
    pub fn push_pcm_i16(&self, samples: &[i16]) {
        let converted: Vec<f32> = samples.iter().map(|&s| s as f32 / 32768.0).collect();
        self.push_pcm_f32(&converted, 44_100, 2);
    }

    pub fn stats(&self) -> AudioStats {
        let frames_buffered = self.ring.len() as f32 / self.channels.max(1) as f32;
        let occupancy_ms = (frames_buffered / self.sample_rate_hz.max(1) as f32) * 1000.0;
        AudioStats {
            backend: "WASAPI Shared (cpal SPSC)".to_string(),
            device_name: self.device_name.clone(),
            sample_rate_hz: self.sample_rate_hz,
            channels: self.channels,
            occupancy_ms,
            underruns: self.ring.underruns(),
            overruns: self.ring.overruns(),
            muted: self.muted.load(Ordering::Relaxed),
            volume: f32::from_bits(self.volume_bits.load(Ordering::Relaxed)),
        }
    }
}

fn target_gain(volume_bits: &AtomicU32, muted: &AtomicBool) -> f32 {
    if muted.load(Ordering::Relaxed) {
        0.0
    } else {
        f32::from_bits(volume_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }
}

fn build_f32_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
) -> Result<cpal::Stream> {
    let mut current_gain = 0.0_f32;
    device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let g = target_gain(&volume_bits, &muted);
                ring.pop_with_gain(data, g, &mut current_gain);
            },
            |err| warn!("WASAPI f32 audio stream error: {err}"),
            None,
        )
        .map_err(|e| IdockError::Video(format!("build_output_stream(f32): {e}")))
}

fn build_i16_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
) -> Result<cpal::Stream> {
    let mut current_gain = 0.0_f32;
    let mut scratch = vec![0.0_f32; 4096];
    device
        .build_output_stream(
            config,
            move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                let g = target_gain(&volume_bits, &muted);
                let mut offset = 0;
                while offset < data.len() {
                    let chunk = (data.len() - offset).min(scratch.len());
                    ring.pop_with_gain(&mut scratch[..chunk], g, &mut current_gain);
                    for i in 0..chunk {
                        data[offset + i] = (scratch[i] * 32767.0).round() as i16;
                    }
                    offset += chunk;
                }
            },
            |err| warn!("WASAPI i16 audio stream error: {err}"),
            None,
        )
        .map_err(|e| IdockError::Video(format!("build_output_stream(i16): {e}")))
}

fn build_u16_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
) -> Result<cpal::Stream> {
    let mut current_gain = 0.0_f32;
    let mut scratch = vec![0.0_f32; 4096];
    device
        .build_output_stream(
            config,
            move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                let g = target_gain(&volume_bits, &muted);
                let mut offset = 0;
                while offset < data.len() {
                    let chunk = (data.len() - offset).min(scratch.len());
                    ring.pop_with_gain(&mut scratch[..chunk], g, &mut current_gain);
                    for i in 0..chunk {
                        data[offset + i] = ((scratch[i] * 0.5 + 0.5) * 65535.0).round() as u16;
                    }
                    offset += chunk;
                }
            },
            |err| warn!("WASAPI u16 audio stream error: {err}"),
            None,
        )
        .map_err(|e| IdockError::Video(format!("build_output_stream(u16): {e}")))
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
    #[ignore = "native Windows WASAPI endpoint test (P09)"]
    fn native_wasapi_shared_endpoint_opens_plays_silence_and_closes_cleanly() {
        let devices = list_audio_output_devices();
        println!("WASAPI output devices ({}): {:?}", devices.len(), devices);
        let output = AudioOutput::open().expect("default WASAPI output endpoint should open");
        output.set_muted(true);
        output.set_volume(0.0);
        output.push_pcm_f32(&vec![0.0_f32; 4410 * 2], 44_100, 2);
        std::thread::sleep(std::time::Duration::from_millis(80));
        let st = output.stats();
        println!("P09 WASAPI stats: {st:?}");
        assert!(st.sample_rate_hz >= 8_000);
        assert!(st.channels >= 1);
        output.flush();
    }
}
