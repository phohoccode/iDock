//! Production CoreDevice Native Audio Engine (Phase 3 / AAC-ELD PT 101).

mod engine;
mod ffmpeg_discovery;
mod ffmpeg_pipeline;
mod libav_pipeline;
mod mkv_mux;

pub use engine::spawn_coredevice_audio_engine;
pub use ffmpeg_discovery::{
    discover_ffmpeg_binary, is_any_audio_decoder_available, is_external_ffmpeg_available,
    AudioDecoderBackendPreference,
};
pub(crate) use mkv_mux::{build_mkv_cluster_header, build_mkv_header, build_mkv_simple_block};

use ffmpeg_pipeline::ActiveAudioPipeline;
use idock_core::{AudioControlState, CoreDeviceAudioPacket, StreamingProfile, TelemetryTracker};
use libav_pipeline::DirectLibavcodecPipeline;
use std::sync::{Arc, Mutex};

/// Audio buffer targets tuned by [`StreamingProfile`].
#[derive(Debug, Clone, Copy)]
pub struct AudioBufferPolicy {
    pub max_buffer_ms: u32,
    pub preroll_ms: u32,
    /// Soft steady-state ceiling (ms): if WASAPI occupancy stays above this threshold due to
    /// long-duration clock drift, gently drop one 10ms frame on a low-energy boundary.
    pub drift_trim_threshold_ms: f32,
}

impl AudioBufferPolicy {
    pub fn from_profile(profile: StreamingProfile) -> Self {
        match profile {
            StreamingProfile::LowLatency => Self {
                max_buffer_ms: 120,
                preroll_ms: 20,
                drift_trim_threshold_ms: 60.0,
            },
            StreamingProfile::Balanced | StreamingProfile::Auto => Self {
                max_buffer_ms: 160,
                preroll_ms: 30,
                drift_trim_threshold_ms: 75.0,
            },
            StreamingProfile::HighQuality => Self {
                max_buffer_ms: 200,
                preroll_ms: 35,
                drift_trim_threshold_ms: 95.0,
            },
        }
    }
}

/// Live verifiable metrics snapshot for production diagnostics & 30-minute soak validation.
#[derive(Debug, Clone, Default)]
pub struct CoreDeviceAudioMetrics {
    pub active: bool,
    pub backend_label: String,
    pub device_name: String,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub rtp_packets_in: u64,
    pub rtp_pt101_packets: u64,
    pub rtp_active_packets: u64,
    pub rtp_silence_4b_packets: u64,
    pub rtp_seq_gaps: u64,
    pub pcm_frames_decoded: u64,
    pub drift_trims: u64,
    pub peak_abs: f32,
    pub rms_dbfs: f32,
    pub clipping_samples: u64,
    pub occupancy_ms: f32,
    pub underruns: u64,
    pub overruns: u64,
    pub pipeline_latency_ms_avg: f32,
    pub pipeline_latency_ms_p95: f32,
    pub av_sync_state: String,
    pub av_sync_offset_ms: Option<f32>,
    pub av_sync_drift_ppm: f32,
    pub restarts: u32,
    pub last_error: Option<String>,
}

/// Shared handle exposing real-time audio metrics to CLI/soak runners without blocking playback.
#[derive(Clone, Default)]
pub struct CoreDeviceAudioMetricsHandle {
    inner: Arc<Mutex<CoreDeviceAudioMetrics>>,
}

impl CoreDeviceAudioMetricsHandle {
    pub fn snapshot(&self) -> CoreDeviceAudioMetrics {
        self.inner.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub(super) fn update(&self, f: impl FnOnce(&mut CoreDeviceAudioMetrics)) {
        if let Ok(mut g) = self.inner.lock() {
            f(&mut g);
        }
    }
}


enum ActiveDecoderBackend {
    DirectLibavcodec(Box<DirectLibavcodecPipeline>),
    ExternalFfmpeg(Box<ActiveAudioPipeline>),
}

impl ActiveDecoderBackend {
    fn apply_live_controls(
        &mut self,
        state: &AudioControlState,
        policy: AudioBufferPolicy,
        telemetry: &TelemetryTracker,
        metrics: &CoreDeviceAudioMetricsHandle,
    ) {
        match self {
            Self::DirectLibavcodec(p) => p.apply_live_controls(state),
            Self::ExternalFfmpeg(p) => p.apply_live_controls(state, policy, telemetry, metrics),
        }
    }

    pub(super) fn push_packet(&mut self, pkt: &CoreDeviceAudioPacket) -> bool {
        match self {
            Self::DirectLibavcodec(p) => p.push_packet(pkt),
            Self::ExternalFfmpeg(p) => p.push_packet(pkt),
        }
    }

    pub(super) fn stop(self) {
        match self {
            Self::DirectLibavcodec(p) => p.stop(),
            Self::ExternalFfmpeg(p) => p.stop(),
        }
    }
}

/// Handle for a running generation-scoped CoreDevice Native Audio engine task.
pub struct CoreDeviceAudioEngineHandle {
    pub metrics: CoreDeviceAudioMetricsHandle,
}
