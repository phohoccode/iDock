use super::stats::STAGE_SAMPLE_MAX_AGE;
use crate::i18n::ResolvedLanguage;
use crate::video::TimestampProvenance;
use serde::{Deserialize, Serialize};

/// Explicit measurement confidence for telemetry metrics (T01 / A01 / A13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricConfidence {
    /// Directly timed by host instrumentation on real pipeline boundaries.
    Measured,
    /// Derived or bounded estimate from host signals (not a direct clock measurement).
    Estimated,
    /// Produced by synthetic/local tick generation rather than upstream source timing.
    Synthetic,
    /// Requires external hardware/instrumentation (e.g., high-speed optical camera) not present.
    #[default]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    Idle,
    Discovering,
    Probing,
    Streaming,
    Recovering,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub state: SessionState,
    pub session_epoch: u64,
    pub active_video_backend: String,
    pub active_input_backend: String,
    pub acceleration_mode: String,
    pub pipeline_transfer_mode: String,
    pub gpu_adapter: String,
    /// Actual `wgpu` rendering adapter name + backend (distinct from WMF DXVA decode `gpu_adapter`).
    #[serde(default)]
    pub renderer_gpu_adapter: String,
    pub monitor_refresh_hz: Option<f32>,
    pub timestamp_provenance: TimestampProvenance,
    /// User/CLI requested target FPS (e.g., 60, 90, 120).
    pub requested_fps: u32,
    /// Actual encoder/session target FPS after Auto FPS & MultiDeviceResourceBudget resolution.
    #[serde(default)]
    pub configured_fps: u32,
    /// Effective FPS ceiling after device display refresh rate & platform capability caps.
    #[serde(default)]
    pub effective_fps_cap: Option<u32>,
    /// Actual negotiated FPS reported by the source protocol (e.g. CoreDevice `streamConfig.Framerate` or Android display Hz cap).
    pub negotiated_fps: Option<u32>,
    /// Rolling wall-clock window in seconds used for fair 60/90/120 FPS latency & frame-time quantiles.
    #[serde(default = "default_telemetry_window_secs")]
    pub telemetry_window_secs: f32,
    /// Explicit fallback explanation when `requested_fps` exceeds what the device/protocol negotiated.
    pub fps_fallback_reason: Option<String>,
    /// Upstream source frame rate derived strictly from real source timestamp deltas (T09 / P06).
    pub source_fps: f32,
    /// Host AU arrival rate on monotonic host clock.
    pub received_fps: f32,
    /// Decoded throughput FPS (existing metric retained for backward compatibility).
    pub fps: f32,
    /// Unique newly decoded video frames presented to the swapchain per second (T01 / S03).
    pub unique_presented_fps: f32,
    /// GPU swapchain render submission rate per second (includes repeated UI redraws; distinct from `unique_presented_fps`).
    pub gpu_render_fps: f32,
    /// Source-adjusted 1% Low FPS (`1000 / frame_time_p99_ms`), excluding intentional iOS idle pauses (`source_dt > 24 ms`).
    pub fps_1pct_low: f32,
    /// Unfiltered raw 1% Low FPS (`1000 / raw_frame_time_p99_ms`), including all source idle pauses.
    pub raw_fps_1pct_low: f32,
    /// Total swapchain redraw rate including repeated UI/chrome redraws.
    pub redraw_rate_hz: f32,
    pub frame_time_ms: f32,
    /// Source-adjusted (active-cadence) inter-present frame time quantiles in ms.
    pub frame_time_p50_ms: f32,
    pub frame_time_p95_ms: f32,
    pub frame_time_p99_ms: f32,
    /// Unfiltered raw inter-present frame time quantiles in ms (includes iOS idle 30/10 FPS pauses).
    pub raw_frame_time_p50_ms: f32,
    pub raw_frame_time_p95_ms: f32,
    pub raw_frame_time_p99_ms: f32,
    pub decode_ms: f32,
    pub decode_p50_ms: f32,
    pub decode_p95_ms: f32,
    pub decode_p99_ms: f32,
    pub decode_max_ms: f32,
    pub gpu_upload_ms: f32,
    pub gpu_upload_p95_ms: f32,
    pub queue_wait_ms: f32,
    pub queue_wait_p95_ms: f32,
    pub frame_age_ms: f32,
    #[serde(default)]
    pub frame_age_p50_ms: f32,
    pub frame_age_p95_ms: f32,
    #[serde(default)]
    pub frame_age_p99_ms: f32,
    pub present_ms: f32,
    pub present_p95_ms: f32,
    pub hid_queue_ms: f32,
    pub hid_queue_p95_ms: f32,
    #[serde(default)]
    pub hid_queue_p99_ms: f32,
    #[serde(default)]
    pub hid_worker_queue_ms: f32,
    #[serde(default)]
    pub hid_worker_queue_p95_ms: f32,
    #[serde(default)]
    pub hid_worker_queue_p99_ms: f32,
    #[serde(default)]
    pub hid_send_ms: f32,
    #[serde(default)]
    pub hid_send_p50_ms: f32,
    #[serde(default)]
    pub hid_send_p95_ms: f32,
    #[serde(default)]
    pub hid_send_p99_ms: f32,
    #[serde(default)]
    pub hid_move_send_p50_ms: f32,
    #[serde(default)]
    pub hid_move_send_p95_ms: f32,
    #[serde(default)]
    pub hid_move_send_p99_ms: f32,
    #[serde(default)]
    pub hid_http2_stalls: u64,
    #[serde(default)]
    pub hid_http2_stall_ms_total: f32,
    #[serde(default)]
    pub hid_reopen_count: u64,
    #[serde(default)]
    pub tunnel_retransmits: u64,
    pub input_rtt_ms: f32,
    /// Software-estimated lower bound for input-to-photon latency (`hid_queue_p50 +
    /// hid_worker_queue_p50 + hid_send_p50 + frame_age_p50`), excluding optical scanout &
    /// remote iOS composition time. `None` until both HID send and video frame age are observed.
    #[serde(default)]
    pub input_to_photon_est_ms: Option<f32>,
    pub bitrate_kbps: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub frames_ingressed: u64,
    pub frames_decoded: u64,
    /// Unique video frames actually presented to the GPU swapchain (excludes surface reconfigures
    /// and duplicate UI redraws — fixes S03).
    pub unique_frames_presented: u64,
    /// Backwards-compatible alias tracking presented frames (unique presents only; surface
    /// reconfigures are never counted).
    pub frames_presented: u64,
    /// Legacy alias retained for existing UI/CLI consumers; tracks presented frames when present
    /// instrumentation runs, falling back to decoded frames in headless probes.
    pub frames_rendered: u64,
    pub duplicate_presents: u64,
    pub surface_reconfigures: u64,
    pub redraw_count: u64,
    pub compressed_drops: u64,
    pub decoded_drops: u64,
    pub discontinuities: u64,
    pub frames_dropped: u64,
    pub reconnect_count: u32,
    pub first_frame_ms: Option<u64>,
    pub last_presented_seq: u64,
    pub audio_backend: String,
    pub audio_sample_rate_hz: u32,
    pub audio_channels: u16,
    pub audio_buffer_ms: f32,
    pub audio_underruns: u64,
    pub audio_overruns: u64,
    pub audio_channel_drops: u64,
    pub audio_rtp_packets: u64,
    pub audio_rtp_payload_type: Option<u8>,
    pub av_sync_state: String,
    pub av_offset_ms: Option<f32>,
    pub av_drift_ppm: Option<f32>,
    /// RFC 3550 inter-arrival jitter measured on active RTP video/audio stream (ms).
    pub network_jitter_ms: f32,
    /// RFC 3550 interval packet loss percentage (0.0..100.0).
    pub packet_loss_pct: f32,
    /// Classified network quality (`good`, `fair`, `weak`, `critical`).
    pub network_health: String,
    /// Active Adaptive Intelligence workload (`balanced`, `gaming`, `video`, `typing`).
    pub adaptive_workload: String,
    /// Plain everyday Vietnamese status badge for Control Hub.
    pub adaptive_status_vi: String,
    /// Plain everyday English status badge for Control Hub.
    #[serde(default)]
    pub adaptive_status_en: String,
    /// Compact one-line adaptive diagnostics summary for `Ctrl+Shift+F` HUD.
    pub adaptive_hud_summary: String,
    /// Active dynamic target audio buffer occupancy (ms).
    pub adaptive_audio_target_ms: f32,
    /// Proactive freeze recovery actions triggered in this session.
    pub freeze_recoveries: u64,
    /// Automatic GPU -> CPU decoder fallbacks performed in this session.
    pub decoder_fallbacks: u32,
    /// Total active (non-silence) audio RTP packets observed.
    pub audio_active_packets: u64,
    /// Monotonic count of mouse/touch pointer events.
    pub input_pointer_events: u64,
    /// Monotonic count of keyboard/IME/clipboard typing events.
    pub input_typing_events: u64,
    /// Whether the mirrored phone display is currently landscape.
    pub is_landscape: bool,
    /// Process CPU utilization percentage (0..100 normalized across logical cores) when available.
    pub cpu_usage_pct: Option<f32>,
    /// GPU utilization percentage when directly instrumented (honest `None` otherwise).
    pub gpu_usage_pct: Option<f32>,
    /// Optical end-to-end capture-to-display latency requires a calibrated optical rig.
    pub capture_to_display_confidence: MetricConfidence,
    /// Optical end-to-end input-to-photon latency requires a calibrated optical rig.
    pub input_to_photon_confidence: MetricConfidence,
    pub last_error: Option<String>,
}

impl TelemetrySnapshot {
    pub fn adaptive_status(&self, lang: ResolvedLanguage) -> &str {
        match lang {
            ResolvedLanguage::Vi => &self.adaptive_status_vi,
            ResolvedLanguage::En => {
                if self.adaptive_status_en.is_empty() {
                    &self.adaptive_status_vi
                } else {
                    &self.adaptive_status_en
                }
            }
        }
    }
}

fn default_telemetry_window_secs() -> f32 {
    STAGE_SAMPLE_MAX_AGE.as_secs_f32()
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            state: SessionState::Idle,
            session_epoch: 0,
            active_video_backend: "none".to_string(),
            active_input_backend: "none".to_string(),
            acceleration_mode: "unknown".to_string(),
            pipeline_transfer_mode: "unknown".to_string(),
            gpu_adapter: "unknown".to_string(),
            renderer_gpu_adapter: "unknown".to_string(),
            monitor_refresh_hz: None,
            timestamp_provenance: TimestampProvenance::Unavailable,
            requested_fps: 60,
            configured_fps: 60,
            effective_fps_cap: None,
            negotiated_fps: None,
            telemetry_window_secs: STAGE_SAMPLE_MAX_AGE.as_secs_f32(),
            fps_fallback_reason: None,
            source_fps: 0.0,
            received_fps: 0.0,
            fps: 0.0,
            unique_presented_fps: 0.0,
            gpu_render_fps: 0.0,
            fps_1pct_low: 0.0,
            raw_fps_1pct_low: 0.0,
            redraw_rate_hz: 0.0,
            frame_time_ms: 0.0,
            frame_time_p50_ms: 0.0,
            frame_time_p95_ms: 0.0,
            frame_time_p99_ms: 0.0,
            raw_frame_time_p50_ms: 0.0,
            raw_frame_time_p95_ms: 0.0,
            raw_frame_time_p99_ms: 0.0,
            decode_ms: 0.0,
            decode_p50_ms: 0.0,
            decode_p95_ms: 0.0,
            decode_p99_ms: 0.0,
            decode_max_ms: 0.0,
            gpu_upload_ms: 0.0,
            gpu_upload_p95_ms: 0.0,
            queue_wait_ms: 0.0,
            queue_wait_p95_ms: 0.0,
            frame_age_ms: 0.0,
            frame_age_p50_ms: 0.0,
            frame_age_p95_ms: 0.0,
            frame_age_p99_ms: 0.0,
            present_ms: 0.0,
            present_p95_ms: 0.0,
            hid_queue_ms: 0.0,
            hid_queue_p95_ms: 0.0,
            hid_queue_p99_ms: 0.0,
            hid_worker_queue_ms: 0.0,
            hid_worker_queue_p95_ms: 0.0,
            hid_worker_queue_p99_ms: 0.0,
            hid_send_ms: 0.0,
            hid_send_p50_ms: 0.0,
            hid_send_p95_ms: 0.0,
            hid_send_p99_ms: 0.0,
            hid_move_send_p50_ms: 0.0,
            hid_move_send_p95_ms: 0.0,
            hid_move_send_p99_ms: 0.0,
            hid_http2_stalls: 0,
            hid_http2_stall_ms_total: 0.0,
            hid_reopen_count: 0,
            tunnel_retransmits: 0,
            input_rtt_ms: 0.0,
            input_to_photon_est_ms: None,
            bitrate_kbps: 0,
            frame_width: 0,
            frame_height: 0,
            frames_ingressed: 0,
            frames_decoded: 0,
            unique_frames_presented: 0,
            frames_presented: 0,
            frames_rendered: 0,
            duplicate_presents: 0,
            surface_reconfigures: 0,
            redraw_count: 0,
            compressed_drops: 0,
            decoded_drops: 0,
            discontinuities: 0,
            frames_dropped: 0,
            reconnect_count: 0,
            first_frame_ms: None,
            last_presented_seq: 0,
            audio_backend: "disabled".to_string(),
            audio_sample_rate_hz: 0,
            audio_channels: 0,
            audio_buffer_ms: 0.0,
            audio_underruns: 0,
            audio_overruns: 0,
            audio_channel_drops: 0,
            audio_rtp_packets: 0,
            audio_rtp_payload_type: None,
            av_sync_state: "independent_unverified".to_string(),
            av_offset_ms: None,
            av_drift_ppm: None,
            network_jitter_ms: 0.0,
            packet_loss_pct: 0.0,
            network_health: "good".to_string(),
            adaptive_workload: "balanced".to_string(),
            adaptive_status_vi: "Tự động · Cân bằng".to_string(),
            adaptive_status_en: "Auto · Balanced".to_string(),
            adaptive_hud_summary: String::new(),
            adaptive_audio_target_ms: 32.0,
            freeze_recoveries: 0,
            decoder_fallbacks: 0,
            audio_active_packets: 0,
            input_pointer_events: 0,
            input_typing_events: 0,
            is_landscape: false,
            cpu_usage_pct: None,
            gpu_usage_pct: None,
            capture_to_display_confidence: MetricConfidence::Unavailable,
            input_to_photon_confidence: MetricConfidence::Unavailable,
            last_error: None,
        }
    }
}
