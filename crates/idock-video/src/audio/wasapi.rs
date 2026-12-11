use super::ring_buffer::{convert_and_resample_f32_interleaved, SpscAudioRing};
use super::{AudioOutputConfig, AudioStats};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SupportedStreamConfig};
use idock_core::{IdockError, Result};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use tracing::{info, warn};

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
    use crate::audio::list_audio_output_devices;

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
