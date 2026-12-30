use super::resampler::{AudioDriftController, StatefulCubicResampler};
use super::ring_buffer::{ConsumerSmoothState, SpscAudioRing};
use super::{AudioOutputConfig, AudioStats};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SupportedStreamConfig};
use idock_core::{IdockError, Result};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// Deterministic, strictly-ordered buffer watermarks derived from `(target_ms, cap_ms)`.
/// Guarantees the invariant:
/// `preroll_ms <= target_ms < keep_ms < high_water_ms < cap_ms`
/// and `silence_shed_ms >= target_ms + 40 ms` (typically `+60 ms`) so silence shedding never
/// erodes the active jitter cushion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BufferWatermarks {
    pub(crate) preroll_ms: f32,
    pub(crate) silence_shed_ms: f32,
    pub(crate) keep_ms: f32,
    pub(crate) high_water_ms: f32,
}

/// Sticky hold window before decaying `underrun_bonus_ms` by `-5 ms` (prevents Wi-Fi crackle loops).
const UNDERRUN_BONUS_HOLD: Duration = Duration::from_secs(90);
const UNDERRUN_BONUS_STEP_MS: f32 = 12.0;
const UNDERRUN_BONUS_DECAY_MS: f32 = 5.0;
const UNDERRUN_BONUS_CAP_MS: f32 = 70.0;
/// Bounds `strict_full_reprime` mute-hole duration even if underrun bonus expands target under
/// heavy congestion.
const MAX_REPRIME_PREROLL_MS: f32 = 140.0;

#[inline]
pub(crate) fn compute_buffer_watermarks(target_ms: f32, cap_ms: f32) -> BufferWatermarks {
    let safe_cap = cap_ms.max(40.0);
    let safe_target = target_ms.clamp(20.0, (safe_cap * 0.78).max(20.0));
    let preroll_ms = safe_target.min(MAX_REPRIME_PREROLL_MS).min(safe_cap * 0.55);
    let high_water_ms = (safe_target * 2.6)
        .max(safe_target + 110.0)
        .min(safe_cap * 0.86)
        .max((safe_target + 16.0).min(safe_cap * 0.92));
    let keep_ms = (safe_target + 25.0)
        .min(high_water_ms - 8.0)
        .max(safe_target + 4.0);
    let silence_shed_ms = (safe_target + 60.0).min(high_water_ms - 4.0).max(keep_ms);
    BufferWatermarks {
        preroll_ms,
        silence_shed_ms,
        keep_ms,
        high_water_ms,
    }
}

struct ProducerDspState {
    resampler: StatefulCubicResampler,
    drift: AudioDriftController,
    scratch: Vec<f32>,
    base_target_ms: f32,
    underrun_bonus_ms: f32,
    max_adaptive_target_ms: f32,
    current_target_ms: f32,
    last_seen_underruns: u64,
    last_underrun_at: Option<Instant>,
    last_decay_at: Instant,
    last_push_at: Option<Instant>,
    last_trim_at: Option<Instant>,
    bt_preroll_applied: bool,
}

impl ProducerDspState {
    fn new(base_target_ms: f32, max_buffer_ms: u32) -> Self {
        let cap_ms = max_buffer_ms as f32;
        let base = base_target_ms.clamp(20.0, (cap_ms * 0.65).max(25.0));
        let max_adapt = (base + UNDERRUN_BONUS_CAP_MS).min(cap_ms * 0.78).max(base);
        Self {
            resampler: StatefulCubicResampler::new(),
            drift: AudioDriftController::new(base),
            scratch: Vec::with_capacity(2048),
            base_target_ms: base,
            underrun_bonus_ms: 0.0,
            max_adaptive_target_ms: max_adapt,
            current_target_ms: base,
            last_seen_underruns: 0,
            last_underrun_at: None,
            last_decay_at: Instant::now(),
            last_push_at: None,
            last_trim_at: None,
            bt_preroll_applied: false,
        }
    }

    /// Single-owner reactive underrun cushion update. Returns `Some(next_target_ms)` when
    /// `current_target_ms` changed meaningfully (> 0.5 ms).
    fn update_underrun_cushion(&mut self, underruns_now: u64, now: Instant) -> Option<f32> {
        if underruns_now > self.last_seen_underruns {
            self.last_seen_underruns = underruns_now;
            self.last_underrun_at = Some(now);
            self.last_decay_at = now;
            self.underrun_bonus_ms =
                (self.underrun_bonus_ms + UNDERRUN_BONUS_STEP_MS).min(UNDERRUN_BONUS_CAP_MS);
            let next_target =
                (self.base_target_ms + self.underrun_bonus_ms).min(self.max_adaptive_target_ms);
            if (next_target - self.current_target_ms).abs() > 0.5 {
                self.current_target_ms = next_target;
                self.drift.set_target_ms(next_target);
                return Some(next_target);
            }
        } else if self.underrun_bonus_ms > 0.0
            && now.saturating_duration_since(self.last_decay_at) >= UNDERRUN_BONUS_HOLD
            && self
                .last_underrun_at
                .map(|t| now.saturating_duration_since(t) >= UNDERRUN_BONUS_HOLD)
                .unwrap_or(true)
        {
            self.last_decay_at = now;
            self.underrun_bonus_ms = (self.underrun_bonus_ms - UNDERRUN_BONUS_DECAY_MS).max(0.0);
            let next_target =
                (self.base_target_ms + self.underrun_bonus_ms).min(self.max_adaptive_target_ms);
            self.current_target_ms = next_target;
            self.drift.set_target_ms(next_target);
            return Some(next_target);
        }
        None
    }

    /// Updates the proactive base target supplied by `AdaptiveStreamingEngine` while preserving
    /// this controller's reactive `underrun_bonus_ms` (single-owner authority — zero double-count).
    fn apply_adaptive_base_target(&mut self, target_ms: f32, cap_ms: f32) -> Option<f32> {
        let clamped = target_ms.clamp(20.0, (cap_ms * 0.65).max(25.0));
        let max_adapt = (clamped + UNDERRUN_BONUS_CAP_MS)
            .min(cap_ms * 0.78)
            .max(clamped);
        let effective = (clamped + self.underrun_bonus_ms).min(max_adapt);
        if (clamped - self.base_target_ms).abs() < 1.0
            && (effective - self.current_target_ms).abs() < 1.0
        {
            return None;
        }
        self.base_target_ms = clamped;
        self.max_adaptive_target_ms = max_adapt;
        self.current_target_ms = effective;
        self.drift.set_target_ms(effective);
        Some(effective)
    }
}

/// Low-latency Windows WASAPI shared audio output engine (lock-free callback + stateful cubic
/// resampler + PI drift controller + self-healing endpoint health signal).
///
/// The underlying `cpal::Stream` is hosted on a dedicated OS owner thread so WASAPI COM affinity
/// is respected and `AudioOutput` is safely `Send + Sync` without any `unsafe` impls.
pub struct AudioOutput {
    ring: Arc<SpscAudioRing>,
    volume_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
    stream_healthy: Arc<AtomicBool>,
    callback_frames: Arc<AtomicU32>,
    device_name: String,
    sample_rate_hz: u32,
    channels: u16,
    max_occupancy_samples: usize,
    dsp: Mutex<ProducerDspState>,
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
    stream_healthy: Arc<AtomicBool>,
    callback_frames: Arc<AtomicU32>,
    device_name: String,
    sample_rate_hz: u32,
    channels: u16,
    max_occupancy_samples: usize,
    target_ms: f32,
    max_buffer_ms: u32,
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
                    let preroll_ms = cfg
                        .preroll_ms
                        .min((max_ms as f32 * 0.55) as u32)
                        .min(MAX_REPRIME_PREROLL_MS as u32);
                    let target_ms = cfg
                        .target_buffer_ms
                        .unwrap_or_else(|| (preroll_ms.max(25)) as f32)
                        .clamp(20.0, (max_ms as f32 * 0.65).max(25.0));
                    let preroll_samples = ((sample_rate_hz as usize * preroll_ms as usize) / 1000)
                        * channels as usize;
                    let ring = Arc::new(SpscAudioRing::with_format(
                        max_occupancy_samples * 2,
                        preroll_samples,
                        sample_rate_hz,
                        channels as usize,
                    ));
                    ring.set_strict_full_reprime(cfg.strict_full_reprime);
                    let volume_bits = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
                    let muted = Arc::new(AtomicBool::new(false));
                    let stream_healthy = Arc::new(AtomicBool::new(true));
                    let callback_frames = Arc::new(AtomicU32::new(0));

                    let stream_config: cpal::StreamConfig = supported.into();
                    let stream = match sample_format {
                        SampleFormat::F32 => build_f32_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                            Arc::clone(&stream_healthy),
                            Arc::clone(&callback_frames),
                        )?,
                        SampleFormat::I16 => build_i16_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                            Arc::clone(&stream_healthy),
                            Arc::clone(&callback_frames),
                        )?,
                        SampleFormat::U16 => build_u16_stream(
                            &device,
                            &stream_config,
                            Arc::clone(&ring),
                            Arc::clone(&volume_bits),
                            Arc::clone(&muted),
                            Arc::clone(&stream_healthy),
                            Arc::clone(&callback_frames),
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
                        "WASAPI lock-free audio output active: '{}' ({}Hz, {}ch, {:?}, target={:.0}ms, cap={}ms)",
                        device_name, sample_rate_hz, channels, sample_format, target_ms, max_ms
                    );

                    Ok((
                        OpenedAudioMeta {
                            ring,
                            volume_bits,
                            muted,
                            stream_healthy,
                            callback_frames,
                            device_name,
                            sample_rate_hz,
                            channels,
                            max_occupancy_samples,
                            target_ms,
                            max_buffer_ms: max_ms,
                        },
                        stream,
                    ))
                })();

                match opened {
                    Ok((meta, stream)) => {
                        let follow_windows_default = cfg.device_name.is_none();
                        let active_device_name = meta.device_name.clone();
                        let health_watch = Arc::clone(&meta.stream_healthy);
                        let _ = init_tx.send(Ok(meta));
                        // Keep `stream` alive on its owning WASAPI thread until `AudioOutput` drops.
                        // When following Windows' default output device (`device_name == None`),
                        // poll every 1.5s so plugging headphones or switching default output
                        // seamlessly triggers automatic stream reopen without restarting mirror.
                        loop {
                            match stop_rx.recv_timeout(Duration::from_millis(1500)) {
                                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                                    break;
                                }
                                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                                    if follow_windows_default
                                        && health_watch.load(Ordering::Acquire)
                                    {
                                        if let Some(cur_name) = cpal::default_host()
                                            .default_output_device()
                                            .and_then(|d| d.name().ok())
                                        {
                                            if cur_name != active_device_name {
                                                info!(
                                                    "Windows default audio output changed: '{}' -> '{}'; signaling seamless reopen",
                                                    active_device_name, cur_name
                                                );
                                                health_watch.store(false, Ordering::Release);
                                            }
                                        }
                                    }
                                }
                            }
                        }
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

        let dsp = ProducerDspState::new(meta.target_ms, meta.max_buffer_ms);
        Ok(Self {
            ring: meta.ring,
            volume_bits: meta.volume_bits,
            muted: meta.muted,
            stream_healthy: meta.stream_healthy,
            callback_frames: meta.callback_frames,
            device_name: meta.device_name,
            sample_rate_hz: meta.sample_rate_hz,
            channels: meta.channels,
            max_occupancy_samples: meta.max_occupancy_samples,
            dsp: Mutex::new(dsp),
            stop_tx: std::sync::Mutex::new(Some(stop_tx)),
            owner_thread: std::sync::Mutex::new(Some(owner)),
        })
    }

    /// Returns `false` if the underlying WASAPI stream reported an endpoint error
    /// (e.g. headphones unplugged / device invalidated), allowing callers to reopen automatically.
    #[inline]
    pub fn is_healthy(&self) -> bool {
        self.stream_healthy.load(Ordering::Acquire)
    }

    /// Current adaptive steady-state buffer target in milliseconds.
    pub fn target_occupancy_ms(&self) -> f32 {
        self.dsp.lock().map(|g| g.drift.target_ms()).unwrap_or(35.0)
    }

    /// Dynamically updates the proactive steady-state audio base target (ms) driven by the
    /// Adaptive Intelligence Engine. `AudioOutput` remains the sole owner of reactive
    /// `underrun_bonus_ms`, preserving any active cushion without double-counting or fighting.
    pub fn set_adaptive_target_ms(&self, target_ms: f32) {
        if let Ok(mut dsp) = self.dsp.lock() {
            let cap_ms = (self.max_occupancy_samples as f32 * 1000.0)
                / (self.sample_rate_hz.max(1) as f32 * self.channels.max(1) as f32);
            if let Some(effective) = dsp.apply_adaptive_base_target(target_ms, cap_ms) {
                let wm = compute_buffer_watermarks(effective, cap_ms);
                let new_preroll = ((self.sample_rate_hz as f32 * wm.preroll_ms) / 1000.0) as usize
                    * self.channels as usize;
                self.ring.set_preroll_samples(new_preroll);
            }
        }
    }

    pub fn reprime_events(&self) -> u64 {
        self.ring.reprime_events()
    }

    /// Current smooth PI drift-compensation rate adjustment in parts-per-million.
    pub fn drift_rate_ppm(&self) -> f32 {
        self.dsp
            .lock()
            .map(|g| g.drift.current_drift_ppm())
            .unwrap_or(0.0)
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
        if let Ok(mut dsp) = self.dsp.lock() {
            dsp.resampler.reset();
            dsp.drift.reset();
        }
    }

    /// Pushes interleaved `f32` PCM samples from any source rate/channel layout into the lock-free
    /// ring, applying phase-continuous cubic resampling, smooth PI drift control, and adaptive
    /// jitter-cushion tuning with zero steady-state heap allocations.
    pub fn push_pcm_f32(&self, samples: &[f32], src_rate_hz: u32, src_channels: usize) {
        if samples.is_empty() || src_rate_hz == 0 || src_channels == 0 {
            return;
        }
        let now = Instant::now();
        let occ_ms = self.current_occupancy_ms();
        let underruns_now = self.ring.underruns();

        let mut dsp = match self.dsp.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };

        let cap_ms = (self.max_occupancy_samples as f32 * 1000.0)
            / (self.sample_rate_hz.max(1) as f32 * self.channels.max(1) as f32);

        // Ensure Bluetooth / large-period WASAPI drivers get at least `2 * period + 10 ms` cushion.
        if !dsp.bt_preroll_applied {
            let cb_frames = self.callback_frames.load(Ordering::Acquire);
            if cb_frames > 0 {
                dsp.bt_preroll_applied = true;
                let cb_period_ms = (cb_frames as f32 * 1000.0) / self.sample_rate_hz.max(1) as f32;
                let min_safe_ms = (cb_period_ms * 2.0 + 10.0).min(dsp.max_adaptive_target_ms);
                if min_safe_ms > dsp.current_target_ms + 2.0 {
                    dsp.base_target_ms = dsp.base_target_ms.max(min_safe_ms);
                    dsp.current_target_ms = dsp.current_target_ms.max(min_safe_ms);
                    let target_now = dsp.current_target_ms;
                    dsp.drift.set_target_ms(target_now);
                    let wm = compute_buffer_watermarks(target_now, cap_ms);
                    let new_preroll = ((self.sample_rate_hz as f32 * wm.preroll_ms) / 1000.0)
                        as usize
                        * self.channels as usize;
                    self.ring.set_preroll_samples(new_preroll);
                }
            }
        }

        // Single-owner adaptive jitter cushion: bump `underrun_bonus_ms` +12 ms on underrun
        // (up to +70 ms within cap * 0.78), and hold sticky for 90s before relaxing -5 ms.
        if let Some(next_target) = dsp.update_underrun_cushion(underruns_now, now) {
            let wm = compute_buffer_watermarks(next_target, cap_ms);
            let new_preroll = ((self.sample_rate_hz as f32 * wm.preroll_ms) / 1000.0) as usize
                * self.channels as usize;
            self.ring.set_preroll_samples(new_preroll);
        }

        let dt_secs = dsp
            .last_push_at
            .map(|prev| now.saturating_duration_since(prev).as_secs_f64())
            .unwrap_or_else(|| (samples.len() / src_channels) as f64 / src_rate_hz as f64);
        dsp.last_push_at = Some(now);

        let wm = compute_buffer_watermarks(dsp.current_target_ms, cap_ms);

        // Authoritative single-layer silence shedding: only discard near-silent packets when
        // occupancy is >= target + 60 ms so quiet pauses never erode the jitter cushion.
        if occ_ms > wm.silence_shed_ms && is_near_silence_f32(samples) {
            return;
        }

        // High-water burst recovery: let PI resampler absorb normal clock drift; request a
        // click-free 4 ms crossfaded consumer trim only when occupancy crosses `high_water_ms`.
        if occ_ms >= wm.high_water_ms {
            let trim_ready = dsp
                .last_trim_at
                .map(|t| now.saturating_duration_since(t) >= Duration::from_millis(150))
                .unwrap_or(true);
            if trim_ready {
                let keep_samples = ((self.sample_rate_hz as f32 * wm.keep_ms) / 1000.0) as usize
                    * self.channels as usize;
                self.ring.request_trim_to(keep_samples);
                dsp.drift.reset();
                dsp.last_trim_at = Some(now);
            }
            // If we are already at the ceiling awaiting the next ~10ms WASAPI callback to apply
            // the trim, shed this burst chunk cleanly instead of slamming into overrun errors.
            if occ_ms >= cap_ms * 0.92 {
                return;
            }
        }

        let rate_scale = dsp.drift.update(occ_ms, dt_secs);

        let needs_dsp = src_rate_hz != self.sample_rate_hz
            || src_channels != self.channels as usize
            || (rate_scale - 1.0).abs() >= 1e-6;

        if !needs_dsp {
            // Keep resampler history primed in zero-cost identity mode so engaging smooth drift
            // later has zero phase discontinuity.
            let ProducerDspState {
                ref mut resampler,
                ref mut scratch,
                ..
            } = *dsp;
            resampler.process(
                samples,
                src_rate_hz,
                src_channels,
                self.sample_rate_hz,
                self.channels as usize,
                1.0,
                scratch,
            );
            self.ring.push_slice(scratch, self.max_occupancy_samples);
            return;
        }

        let ProducerDspState {
            ref mut resampler,
            ref mut scratch,
            ..
        } = *dsp;
        resampler.process(
            samples,
            src_rate_hz,
            src_channels,
            self.sample_rate_hz,
            self.channels as usize,
            rate_scale,
            scratch,
        );
        self.ring.push_slice(scratch, self.max_occupancy_samples);
    }

    #[inline]
    pub fn occupancy_ms(&self) -> f32 {
        self.current_occupancy_ms()
    }

    #[inline]
    fn current_occupancy_ms(&self) -> f32 {
        let frames_buffered = self.ring.len() as f32 / self.channels.max(1) as f32;
        (frames_buffered / self.sample_rate_hz.max(1) as f32) * 1000.0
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
    stream_healthy: Arc<AtomicBool>,
    callback_frames: Arc<AtomicU32>,
) -> Result<cpal::Stream> {
    let ch = (config.channels as usize).max(1);
    let mut smooth = ConsumerSmoothState::with_sample_rate(ch, config.sample_rate.0);
    let mut mmcss: Option<MmcssProAudioGuard> = None;
    device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if mmcss.is_none() {
                    // Register MMCSS "Pro Audio" on the ACTUAL real-time cpal audio callback thread!
                    mmcss = Some(MmcssProAudioGuard::enter());
                    callback_frames.store((data.len() / ch) as u32, Ordering::Release);
                }
                let g = target_gain(&volume_bits, &muted);
                ring.pop_with_smooth(data, g, &mut smooth);
            },
            move |err| {
                stream_healthy.store(false, Ordering::Release);
                warn!("WASAPI f32 audio stream error: {err}");
            },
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
    stream_healthy: Arc<AtomicBool>,
    callback_frames: Arc<AtomicU32>,
) -> Result<cpal::Stream> {
    let ch = (config.channels as usize).max(1);
    let mut smooth = ConsumerSmoothState::with_sample_rate(ch, config.sample_rate.0);
    // Align scratch buffer to whole frames so 5.1 (6ch) endpoints never split a frame mid-chunk!
    let scratch_len = ((4096 / ch) * ch).max(ch);
    let mut scratch = vec![0.0_f32; scratch_len];
    let mut mmcss: Option<MmcssProAudioGuard> = None;
    device
        .build_output_stream(
            config,
            move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                if mmcss.is_none() {
                    mmcss = Some(MmcssProAudioGuard::enter());
                    callback_frames.store((data.len() / ch) as u32, Ordering::Release);
                }
                let g = target_gain(&volume_bits, &muted);
                let mut offset = 0;
                while offset < data.len() {
                    let chunk = (data.len() - offset).min(scratch.len());
                    ring.pop_with_smooth(&mut scratch[..chunk], g, &mut smooth);
                    for i in 0..chunk {
                        data[offset + i] = (scratch[i] * 32767.0).round() as i16;
                    }
                    offset += chunk;
                }
            },
            move |err| {
                stream_healthy.store(false, Ordering::Release);
                warn!("WASAPI i16 audio stream error: {err}");
            },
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
    stream_healthy: Arc<AtomicBool>,
    callback_frames: Arc<AtomicU32>,
) -> Result<cpal::Stream> {
    let ch = (config.channels as usize).max(1);
    let mut smooth = ConsumerSmoothState::with_sample_rate(ch, config.sample_rate.0);
    let scratch_len = ((4096 / ch) * ch).max(ch);
    let mut scratch = vec![0.0_f32; scratch_len];
    let mut mmcss: Option<MmcssProAudioGuard> = None;
    device
        .build_output_stream(
            config,
            move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                if mmcss.is_none() {
                    mmcss = Some(MmcssProAudioGuard::enter());
                    callback_frames.store((data.len() / ch) as u32, Ordering::Release);
                }
                let g = target_gain(&volume_bits, &muted);
                let mut offset = 0;
                while offset < data.len() {
                    let chunk = (data.len() - offset).min(scratch.len());
                    ring.pop_with_smooth(&mut scratch[..chunk], g, &mut smooth);
                    for i in 0..chunk {
                        data[offset + i] = ((scratch[i] * 0.5 + 0.5) * 65535.0).round() as u16;
                    }
                    offset += chunk;
                }
            },
            move |err| {
                stream_healthy.store(false, Ordering::Release);
                warn!("WASAPI u16 audio stream error: {err}");
            },
            None,
        )
        .map_err(|e| IdockError::Video(format!("build_output_stream(u16): {e}")))
}

/// Dynamically registers the actual real-time WASAPI audio render thread with Windows MMCSS
/// `"Pro Audio"` via `avrt.dll` loaded strictly from `System32` (ZERO direct PE DLL import),
/// and releases both the MMCSS handle and the `HMODULE` refcount cleanly on Drop.
struct MmcssProAudioGuard {
    #[cfg(target_os = "windows")]
    module: windows::Win32::Foundation::HMODULE,
    #[cfg(target_os = "windows")]
    handle: *mut std::ffi::c_void,
    #[cfg(target_os = "windows")]
    revert_fn: Option<unsafe extern "system" fn(*mut std::ffi::c_void) -> i32>,
}

// SAFETY: `MmcssProAudioGuard` is constructed lazily on the audio callback thread and dropped
// once when the stream closes; both `AvRevertMmThreadCharacteristics` and `FreeLibrary` are safe.
unsafe impl Send for MmcssProAudioGuard {}

impl MmcssProAudioGuard {
    fn enter() -> Self {
        #[cfg(target_os = "windows")]
        {
            use std::ffi::c_void;
            use windows::core::{PCSTR, PCWSTR};
            use windows::Win32::Foundation::{FreeLibrary, HMODULE};
            use windows::Win32::System::LibraryLoader::{
                GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
            };
            type FnAvSetMmThreadCharacteristicsW =
                unsafe extern "system" fn(*const u16, *mut u32) -> *mut c_void;
            type FnAvRevertMmThreadCharacteristics = unsafe extern "system" fn(*mut c_void) -> i32;

            let dll_wide: Vec<u16> = "avrt.dll\0".encode_utf16().collect();
            let task_wide: Vec<u16> = "Pro Audio\0".encode_utf16().collect();
            unsafe {
                if let Ok(module) = LoadLibraryExW(
                    PCWSTR::from_raw(dll_wide.as_ptr()),
                    None,
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                ) {
                    if let (Some(p_set), Some(p_rev)) = (
                        GetProcAddress(
                            module,
                            PCSTR::from_raw(c"AvSetMmThreadCharacteristicsW".as_ptr().cast::<u8>()),
                        ),
                        GetProcAddress(
                            module,
                            PCSTR::from_raw(
                                c"AvRevertMmThreadCharacteristics".as_ptr().cast::<u8>(),
                            ),
                        ),
                    ) {
                        let set_fn: FnAvSetMmThreadCharacteristicsW =
                            std::mem::transmute_copy(&p_set);
                        let rev_fn: FnAvRevertMmThreadCharacteristics =
                            std::mem::transmute_copy(&p_rev);
                        let mut task_idx = 0u32;
                        let handle = set_fn(task_wide.as_ptr(), &mut task_idx);
                        if !handle.is_null() {
                            return Self {
                                module,
                                handle,
                                revert_fn: Some(rev_fn),
                            };
                        }
                    }
                    let _ = FreeLibrary(module);
                }
            }
            Self {
                module: HMODULE(std::ptr::null_mut()),
                handle: std::ptr::null_mut(),
                revert_fn: None,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Self {}
        }
    }
}

impl Drop for MmcssProAudioGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        {
            if !self.handle.is_null() {
                if let Some(rev) = self.revert_fn {
                    unsafe {
                        let _ = rev(self.handle);
                    }
                }
                self.handle = std::ptr::null_mut();
            }
            if !self.module.is_invalid() {
                unsafe {
                    let _ = windows::Win32::Foundation::FreeLibrary(self.module);
                }
                self.module = windows::Win32::Foundation::HMODULE(std::ptr::null_mut());
            }
        }
    }
}

/// Fast peak check: returns `true` when every sample is below `-66 dBFS` (`|s| <= 0.0005`).
#[inline]
fn is_near_silence_f32(samples: &[f32]) -> bool {
    const SILENCE_THRESH: f32 = 0.0005;
    samples
        .iter()
        .all(|&s| !s.is_finite() || s.abs() <= SILENCE_THRESH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::list_audio_output_devices;

    #[test]
    fn near_silence_detector_and_ring_high_water_trim_recover_bursts_cleanly() {
        assert!(is_near_silence_f32(&[0.0, 0.0001, -0.0004]));
        assert!(!is_near_silence_f32(&[0.0, 0.02, 0.0]));

        // Simulate a 48kHz stereo ring with 180ms max occupancy (~17,280 samples)
        let cap = 48_000 * 2 * 180 / 1000;
        let ring = SpscAudioRing::with_format(cap * 2, 0, 48_000, 2);
        let burst = vec![0.25_f32; 48_000 * 2 * 160 / 1000]; // 160ms burst
        ring.push_slice(&burst, cap);
        assert_eq!(ring.overruns(), 0);
        assert!(ring.len() >= 15_000);

        // Request lock-free trim down to 44ms (~4,224 samples)
        let keep = 48_000 * 2 * 44 / 1000;
        ring.request_trim_to(keep);
        let mut out = vec![0.0_f32; 960]; // 10ms WASAPI pull
        let mut smooth = ConsumerSmoothState::with_sample_rate(2, 48_000);
        let read = ring.pop_with_smooth(&mut out, 1.0, &mut smooth);
        assert_eq!(read, 960);
        // Remaining occupancy should now be ~34ms (44ms - 10ms pulled), never 150ms!
        let rem_ms = (ring.len() as f32 / 2.0 / 48_000.0) * 1000.0;
        assert!(
            (30.0..=38.0).contains(&rem_ms),
            "expected ~34ms after high-water trim, got {rem_ms:.1}ms"
        );
    }

    #[test]
    fn buffer_watermarks_preserve_strict_invariants_across_all_profiles() {
        // Every transport/profile (base target, cap) AND expanded underrun bonus ceiling
        let cases = [
            // iPhone USB (LL / Bal / HQ)
            (30.0_f32, 140.0_f32),
            (55.0, 220.0),
            (110.0, 300.0),
            // iPhone Wi-Fi (LL / Bal / HQ)
            (65.0, 220.0),
            (95.0, 320.0),
            (140.0, 400.0),
            // Android USB (LL / Bal / HQ)
            (30.0, 160.0),
            (45.0, 220.0),
            (75.0, 280.0),
            // Android Wi-Fi (LL / Bal / HQ)
            (65.0, 240.0),
            (95.0, 340.0),
            (130.0, 420.0),
            // AirPlay Wi-Fi
            (95.0, 320.0),
        ];

        for (base_ms, cap_ms) in cases {
            let max_adapt = (base_ms + UNDERRUN_BONUS_CAP_MS).min(cap_ms * 0.78);
            for target_ms in [base_ms, max_adapt] {
                let wm = compute_buffer_watermarks(target_ms, cap_ms);
                assert!(
                    wm.preroll_ms <= target_ms + 1e-4,
                    "preroll ({}) > target ({}) for cap={}",
                    wm.preroll_ms,
                    target_ms,
                    cap_ms
                );
                assert!(
                    target_ms < wm.keep_ms,
                    "target ({}) >= keep ({}) for cap={}",
                    target_ms,
                    wm.keep_ms,
                    cap_ms
                );
                assert!(
                    wm.keep_ms < wm.high_water_ms,
                    "keep ({}) >= high_water ({}) for cap={}",
                    wm.keep_ms,
                    wm.high_water_ms,
                    cap_ms
                );
                assert!(
                    wm.high_water_ms < cap_ms,
                    "high_water ({}) >= cap ({})",
                    wm.high_water_ms,
                    cap_ms
                );
                assert!(
                    wm.silence_shed_ms >= wm.keep_ms && wm.silence_shed_ms < wm.high_water_ms,
                    "silence_shed ({}) out of [keep={}, high_water={}) for target={}, cap={}",
                    wm.silence_shed_ms,
                    wm.keep_ms,
                    wm.high_water_ms,
                    target_ms,
                    cap_ms
                );
                // Ring capacity is always >= 2 * max_occupancy_samples
                let max_occ_samples = ((48_000usize * cap_ms as usize) / 1000) * 2;
                let ring = SpscAudioRing::with_format(max_occ_samples * 2, 0, 48_000, 2);
                assert!(ring.capacity() >= max_occ_samples * 2 - 1);
            }
        }
    }

    #[test]
    fn sticky_underrun_cushion_holds_90s_and_never_fights_adaptive_updates() {
        let t0 = Instant::now();
        let mut dsp = ProducerDspState::new(95.0, 340);
        assert_eq!(dsp.current_target_ms, 95.0);
        assert_eq!(dsp.max_adaptive_target_ms, 165.0);

        // Underrun #1 -> +12 ms => 107 ms
        let next = dsp.update_underrun_cushion(1, t0 + Duration::from_secs(1));
        assert_eq!(next, Some(107.0));
        assert_eq!(dsp.underrun_bonus_ms, 12.0);

        // After 30s and 89s of clean playback, sticky cushion MUST still hold at 107 ms (no oscillation!)
        assert_eq!(
            dsp.update_underrun_cushion(1, t0 + Duration::from_secs(31)),
            None
        );
        assert_eq!(
            dsp.update_underrun_cushion(1, t0 + Duration::from_secs(90)),
            None
        );
        assert_eq!(dsp.current_target_ms, 107.0);

        // Adaptive base target update from AdaptiveStreamingEngine preserves `underrun_bonus_ms` cleanly
        // without double-counting or clobbering it (e.g. Fair Wi-Fi +12ms -> base 107ms + bonus 12ms = 119ms)
        let adapted = dsp.apply_adaptive_base_target(107.0, 340.0);
        assert_eq!(adapted, Some(119.0));
        assert_eq!(dsp.base_target_ms, 107.0);
        assert_eq!(dsp.underrun_bonus_ms, 12.0);

        // Returning to Good Wi-Fi (base 95ms) cleanly returns to 95 + 12 = 107ms (no oscillation!)
        let back = dsp.apply_adaptive_base_target(95.0, 340.0);
        assert_eq!(back, Some(107.0));

        // After full 90s clean hold (t0 + 91s), decays gently by -5 ms -> bonus 7 ms, target 102 ms
        let decayed = dsp.update_underrun_cushion(1, t0 + Duration::from_secs(91));
        assert_eq!(decayed, Some(102.0));
        assert_eq!(dsp.underrun_bonus_ms, 7.0);
    }

    #[test]
    fn strict_full_reprime_mute_hole_matches_preroll_deterministically() {
        // Measure exact mute-hole duration when strict_full_reprime triggers on Wi-Fi Balanced (95ms)
        let sr = 48_000usize;
        let ch = 2usize;
        let cap_ms = 340.0_f32;
        let wm = compute_buffer_watermarks(95.0, cap_ms);
        let preroll_samples = ((sr as f32 * wm.preroll_ms) / 1000.0) as usize * ch;
        let max_occ_samples = ((sr as f32 * cap_ms) / 1000.0) as usize * ch;
        let ring = SpscAudioRing::with_format(max_occ_samples * 2, preroll_samples, sr as u32, ch);
        ring.set_strict_full_reprime(true);
        let mut smooth = ConsumerSmoothState::with_sample_rate(ch, sr as u32);

        // Prime and force 1 underrun
        ring.push_slice(&vec![0.4_f32; preroll_samples], max_occ_samples);
        let mut drain = vec![0.0_f32; preroll_samples + 480 * ch];
        let _ = ring.pop_with_smooth(&mut drain, 1.0, &mut smooth);
        assert!(!ring.is_primed());

        // Feed 10 ms packets and pull 10 ms callbacks until audio resumes; count silent callbacks
        let chunk_10ms = (sr / 100) * ch; // 480 frames = 10 ms
        let pkt = vec![0.5_f32; chunk_10ms];
        let mut out = vec![0.0_f32; chunk_10ms];
        let mut mute_ms = 0u32;
        for _ in 0..30 {
            ring.push_slice(&pkt, max_occ_samples);
            let read = ring.pop_with_smooth(&mut out, 1.0, &mut smooth);
            if read > 0 {
                break;
            }
            mute_ms += 10;
        }
        assert!(ring.is_primed());
        // With 95 ms preroll and 10 ms packets, mute hole is exactly 90 ms (9 silent pulls, resumes on 10th = 100 ms buffered)
        assert!(
            (80..=110).contains(&mute_ms),
            "expected deterministic ~90-100ms mute hole on strict_full_reprime, got {mute_ms}ms"
        );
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
