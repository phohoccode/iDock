use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use idock_core::{IdockError, Result};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tracing::{info, warn};

/// Low-latency Windows WASAPI (via `cpal`) stereo 44.1kHz PCM audio output sink
/// for local AirPlay audio mirroring.
pub struct AudioOutput {
    buffer: Arc<Mutex<VecDeque<f32>>>,
    _stream: cpal::Stream,
}

impl AudioOutput {
    pub fn open() -> Result<Self> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| IdockError::Video("No default audio output device found".into()))?;
        let config = device
            .default_output_config()
            .map_err(|e| IdockError::Video(format!("audio config error: {e}")))?;

        let buffer: Arc<Mutex<VecDeque<f32>>> =
            Arc::new(Mutex::new(VecDeque::with_capacity(44100 * 2)));
        let reader = Arc::clone(&buffer);
        let channels = config.channels() as usize;

        let stream = device
            .build_output_stream(
                &config.into(),
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    if let Ok(mut queue) = reader.lock() {
                        for sample in data.iter_mut() {
                            *sample = queue.pop_front().unwrap_or(0.0);
                        }
                    } else {
                        data.fill(0.0);
                    }
                },
                |err| warn!("Audio output stream warning: {err}"),
                None,
            )
            .map_err(|e| IdockError::Video(format!("build_output_stream: {e}")))?;

        stream
            .play()
            .map_err(|e| IdockError::Video(format!("audio stream play: {e}")))?;
        info!("WASAPI audio output active ({channels}ch)");

        Ok(Self {
            buffer,
            _stream: stream,
        })
    }

    /// Pushes interleaved 16-bit signed PCM stereo samples into the low-latency playback ring.
    pub fn push_pcm_i16(&self, samples: &[i16]) {
        if let Ok(mut queue) = self.buffer.lock() {
            // Keep playback latency bounded (~120ms max cushion)
            if queue.len() > 12000 {
                let drop_count = queue.len() - 6000;
                queue.drain(..drop_count);
            }
            for &s in samples {
                queue.push_back(s as f32 / 32768.0);
            }
        }
    }
}
