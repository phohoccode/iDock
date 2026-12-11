//! Production CoreDevice Native Audio Engine (Phase 3 / AAC-ELD PT 101).
//!
//! Architecture:
//! - Receives raw CoreDevice RTP audio packets (`CoreDeviceAudioPacket`, PT 101, 48 kHz stereo
//!   AAC-ELD, 480 samples/frame = 10 ms cadence).
//! - Streams packets via minimal EBML/Matroska (`CodecID = "A_AAC"`, `CodecPrivate = F8 E6 50 00`)
//!   to an external `ffmpeg` process (auto-discovered without console flash, zero GPL/LGPL linking
//!   into MIT `idock.exe`).
//! - Pushes decoded 48 kHz stereo `f32le` PCM into iDock's lock-free WASAPI Shared [`AudioOutput`]
//!   with 30 ms pre-roll priming, bounded steady-state latency trimming, click-free live volume/mute,
//!   live Windows output device switching, hot-swap epoch isolation, and RFC 3550 RTCP-SR verified
//!   A/V clock synchronization (`AvSyncTracker`).
//! - Completely isolated from GPU video decoding and HID input: audio faults or missing FFmpeg
//!   degrade gracefully without ever stalling video or control.

use crate::audio::{AudioOutput, AudioOutputConfig};
use crate::libavcodec_eld::{is_experimental_libavcodec_available, LibavcodecEldDecoder};
use crate::poc_audio::{
    COREDEVICE_AAC_ELD_48K_ASC, COREDEVICE_AUDIO_CHANNELS, COREDEVICE_AUDIO_PT,
    COREDEVICE_AUDIO_RATE_HZ,
};
use idock_core::{
    AudioControlState, AvSyncTracker, ClockAnchor, CoreDeviceAudioPacket, LiveAudioController,
    StreamingProfile, TelemetryTracker, TimestampProvenance,
};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch};
use tracing::{info, warn};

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

    fn update(&self, f: impl FnOnce(&mut CoreDeviceAudioMetrics)) {
        if let Ok(mut g) = self.inner.lock() {
            f(&mut g);
        }
    }
}

/// Auto-discovers an external `ffmpeg` binary without flashing a console window.
/// Search order:
/// 1. `IDOCK_FFMPEG_PATH` environment variable (if set and existing)
/// 2. `ffmpeg.exe` placed next to `idock.exe`
/// 3. `PATH` entries (`ffmpeg.exe` on Windows, `ffmpeg` on Unix)
/// 4. Common Windows user package-manager shims (Scoop, WinGet)
pub fn discover_ffmpeg_binary() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("IDOCK_FFMPEG_PATH") {
        let p = PathBuf::from(explicit.trim());
        if p.is_file() {
            return Some(p);
        }
    }

    let bin_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join(bin_name);
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(bin_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    #[cfg(windows)]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let scoop = PathBuf::from(&profile)
                .join("scoop")
                .join("shims")
                .join("ffmpeg.exe");
            if scoop.is_file() {
                return Some(scoop);
            }
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let winget = PathBuf::from(&local_app)
                .join("Microsoft")
                .join("WinGet")
                .join("Links")
                .join("ffmpeg.exe");
            if winget.is_file() {
                return Some(winget);
            }
        }
    }

    None
}

/// Backend preference for CoreDevice PT 101 AAC-ELD decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioDecoderBackendPreference {
    /// Prefer experimental direct in-process `libavcodec` (zero Matroska, zero subprocess) when
    /// available; automatically fall back to verified external `ffmpeg.exe`.
    #[default]
    Auto,
    /// Require direct in-process `libavcodec` (static embedded or sidecar DLL).
    Libavcodec,
    /// Force verified external `ffmpeg.exe` fallback (Matroska pipe).
    ExternalFfmpeg,
}

impl AudioDecoderBackendPreference {
    pub fn from_env() -> Self {
        match std::env::var("IDOCK_AUDIO_BACKEND")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "ffmpeg" | "external" => Self::ExternalFfmpeg,
            "libavcodec" | "direct" | "embedded" => Self::Libavcodec,
            _ => Self::Auto,
        }
    }
}

/// Returns `true` if an external `ffmpeg` decoder is currently discoverable on this machine.
pub fn is_external_ffmpeg_available() -> bool {
    discover_ffmpeg_binary().is_some()
}

/// Returns `true` if ANY CoreDevice AAC-ELD decoder backend is available (experimental in-process
/// `libavcodec` static/DLL OR external `ffmpeg.exe`).
pub fn is_any_audio_decoder_available() -> bool {
    is_experimental_libavcodec_available() || is_external_ffmpeg_available()
}

/// Direct in-process FFmpeg LGPL `libavcodec` AAC-ELD -> lock-free WASAPI pipeline
/// (ZERO Matroska muxer, ZERO external `ffmpeg.exe` subprocess).
struct DirectLibavcodecPipeline {
    decoder: LibavcodecEldDecoder,
    wasapi: AudioOutput,
    current_device_pref: Option<String>,
    policy: AudioBufferPolicy,
    av_sync: AvSyncTracker,
    session_epoch: u64,
    telemetry: TelemetryTracker,
    metrics: CoreDeviceAudioMetricsHandle,
    pcm_buf: Vec<f32>,
    latencies_ms: VecDeque<f32>,
    sum_sq: f64,
    total_samples: u64,
    peak_abs: f32,
    clipping: u64,
    pcm_frames: u64,
    drift_trims: u64,
    high_occ_streak: u32,
    chunks_seen: u64,
    started_stream: bool,
}

impl DirectLibavcodecPipeline {
    #[allow(clippy::too_many_arguments)]
    fn start(
        ctrl_state: &AudioControlState,
        policy: AudioBufferPolicy,
        av_sync: AvSyncTracker,
        session_epoch: u64,
        telemetry: TelemetryTracker,
        metrics: CoreDeviceAudioMetricsHandle,
    ) -> std::result::Result<Self, String> {
        let decoder = LibavcodecEldDecoder::open(
            &COREDEVICE_AAC_ELD_48K_ASC,
            COREDEVICE_AUDIO_RATE_HZ,
            COREDEVICE_AUDIO_CHANNELS,
        )
        .map_err(|e| e.to_string())?;
        let wasapi = open_wasapi_for_state(ctrl_state, policy)?;
        let st = wasapi.stats();
        let backend_label = format!(
            "AAC-ELD ({}) -> {}",
            decoder.mode().short_label(),
            st.device_name
        );
        info!(
            "Experimental direct in-process AAC-ELD pipeline active: {} (zero Matroska, zero subprocess)",
            backend_label
        );
        telemetry.set_audio_status(
            backend_label.clone(),
            st.sample_rate_hz,
            st.channels,
            st.occupancy_ms,
            st.underruns,
        );
        metrics.update(|m| {
            m.active = true;
            m.backend_label = backend_label;
            m.device_name = st.device_name.clone();
            m.sample_rate_hz = st.sample_rate_hz;
            m.channels = st.channels;
            m.last_error = None;
        });

        Ok(Self {
            decoder,
            wasapi,
            current_device_pref: ctrl_state.device_name.clone(),
            policy,
            av_sync,
            session_epoch,
            telemetry,
            metrics,
            pcm_buf: Vec::with_capacity(2048),
            latencies_ms: VecDeque::with_capacity(256),
            sum_sq: 0.0,
            total_samples: 0,
            peak_abs: 0.0,
            clipping: 0,
            pcm_frames: 0,
            drift_trims: 0,
            high_occ_streak: 0,
            chunks_seen: 0,
            started_stream: false,
        })
    }

    fn apply_live_controls(&mut self, state: &AudioControlState) {
        if self.current_device_pref != state.device_name {
            info!(
                "Switching CoreDevice audio output device (direct libavcodec): {:?} -> {:?}",
                self.current_device_pref, state.device_name
            );
            match open_wasapi_for_state(state, self.policy) {
                Ok(new_out) => {
                    let st = new_out.stats();
                    self.wasapi = new_out;
                    self.current_device_pref = state.device_name.clone();
                    let label = format!(
                        "AAC-ELD ({}) -> {}",
                        self.decoder.mode().short_label(),
                        st.device_name
                    );
                    self.telemetry.set_audio_status(
                        label.clone(),
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                    self.metrics.update(|m| {
                        m.backend_label = label;
                        m.device_name = st.device_name;
                        m.sample_rate_hz = st.sample_rate_hz;
                        m.channels = st.channels;
                    });
                }
                Err(e) => {
                    warn!("Failed to switch Windows audio device: {e}");
                    self.metrics.update(|m| m.last_error = Some(e));
                }
            }
            return;
        }
        self.wasapi.set_volume(state.volume.clamp(0.0, 1.0));
        self.wasapi.set_muted(state.muted);
    }

    fn push_packet(&mut self, pkt: &CoreDeviceAudioPacket) -> bool {
        if !self.started_stream {
            if pkt.received_at.elapsed() > Duration::from_millis(60) {
                return true;
            }
            self.started_stream = true;
        }

        let (sr, ch) = match self.decoder.decode_au_f32(&pkt.payload, &mut self.pcm_buf) {
            Ok(v) => v,
            Err(e) => {
                warn!("Direct libavcodec AAC-ELD frame decode error (skipping AU): {e}");
                self.metrics.update(|m| m.last_error = Some(e.to_string()));
                return true;
            }
        };
        if self.pcm_buf.is_empty() || ch == 0 {
            return true;
        }

        let mut chunk_peak = 0.0_f32;
        for &s in &self.pcm_buf {
            let a = s.abs();
            if a > chunk_peak {
                chunk_peak = a;
            }
            if a > self.peak_abs {
                self.peak_abs = a;
            }
            if a >= 0.999 {
                self.clipping += 1;
            }
            self.sum_sq += (s as f64) * (s as f64);
            self.total_samples += 1;
        }
        self.pcm_frames += (self.pcm_buf.len() / ch as usize) as u64;

        let lat_ms = pkt.received_at.elapsed().as_secs_f32() * 1000.0;
        if self.latencies_ms.len() >= 256 {
            self.latencies_ms.pop_front();
        }
        self.latencies_ms.push_back(lat_ms);

        let pre_stats = self.wasapi.stats();
        let mut trimmed = false;
        if pre_stats.occupancy_ms > self.policy.drift_trim_threshold_ms {
            self.high_occ_streak = self.high_occ_streak.saturating_add(1);
            if self.high_occ_streak >= 50 && (chunk_peak < 0.02 || self.high_occ_streak >= 120) {
                self.drift_trims += 1;
                self.high_occ_streak = 0;
                trimmed = true;
            }
        } else {
            self.high_occ_streak = 0;
        }

        if !trimmed {
            self.wasapi.push_pcm_f32(&self.pcm_buf, sr, ch as usize);
        }

        let st = self.wasapi.stats();
        if let Some(a_ntp_us) = pkt.ntp_media_time_us {
            let playback_host_us = self
                .av_sync
                .now_host_time_us()
                .saturating_add((st.occupancy_ms * 1000.0) as i64);
            let dec = self.av_sync.update_audio(ClockAnchor {
                epoch: self.session_epoch,
                provenance: TimestampProvenance::SourceTicks {
                    clock_hz: COREDEVICE_AUDIO_RATE_HZ,
                },
                media_time_us: a_ntp_us,
                host_time_us: playback_host_us,
            });
            self.telemetry
                .set_av_sync(dec.state.as_str(), dec.offset_ms);
        }

        self.chunks_seen += 1;
        if self.chunks_seen.is_multiple_of(20) {
            self.flush_metrics(&st);
        }
        true
    }

    fn flush_metrics(&self, st: &crate::audio::AudioStats) {
        let rms_dbfs = if self.total_samples > 0 {
            let rms = (self.sum_sq / self.total_samples as f64).sqrt();
            if rms > 1e-9 {
                (20.0 * rms.log10()) as f32
            } else {
                -120.0
            }
        } else {
            -120.0
        };
        let (lat_avg, lat_p95) = compute_lat_stats(&self.latencies_ms);
        let sync_dec = self.av_sync.decision();
        let label = format!(
            "AAC-ELD ({}) -> {}",
            self.decoder.mode().short_label(),
            st.device_name
        );
        self.telemetry.set_audio_status(
            label.clone(),
            st.sample_rate_hz,
            st.channels,
            st.occupancy_ms,
            st.underruns,
        );
        self.metrics.update(|m| {
            m.backend_label = label;
            m.device_name = st.device_name.clone();
            m.sample_rate_hz = st.sample_rate_hz;
            m.channels = st.channels;
            m.pcm_frames_decoded = self.pcm_frames;
            m.drift_trims = self.drift_trims;
            m.peak_abs = self.peak_abs;
            m.rms_dbfs = rms_dbfs;
            m.clipping_samples = self.clipping;
            m.occupancy_ms = st.occupancy_ms;
            m.underruns = st.underruns;
            m.overruns = st.overruns;
            m.pipeline_latency_ms_avg = lat_avg;
            m.pipeline_latency_ms_p95 = lat_p95;
            m.av_sync_state = sync_dec.state.as_str().to_string();
            m.av_sync_offset_ms = sync_dec.offset_ms;
            m.av_sync_drift_ppm = sync_dec.drift_ppm;
        });
    }

    fn stop(self) {
        let st = self.wasapi.stats();
        self.flush_metrics(&st);
        self.wasapi.flush();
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

    fn push_packet(&mut self, pkt: &CoreDeviceAudioPacket) -> bool {
        match self {
            Self::DirectLibavcodec(p) => p.push_packet(pkt),
            Self::ExternalFfmpeg(p) => p.push_packet(pkt),
        }
    }

    fn stop(self) {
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

#[derive(Debug, Clone, Copy)]
struct PacketTimingAnchor {
    received_at: Instant,
    ntp_media_time_us: Option<i64>,
}

struct ActiveAudioPipeline {
    child: Child,
    stdin: Option<std::process::ChildStdin>,
    wasapi_slot: Arc<RwLock<Option<Arc<AudioOutput>>>>,
    current_device_pref: Option<String>,
    timing_queue: Arc<Mutex<VecDeque<PacketTimingAnchor>>>,
    reader_alive: Arc<AtomicBool>,
    stdout_thread: Option<std::thread::JoinHandle<()>>,
    stderr_thread: Option<std::thread::JoinHandle<()>>,
    mkv_header_sent: bool,
    base_rtp_ts: Option<u32>,
    last_cluster_ms: i64,
    cluster_active: bool,
}

impl ActiveAudioPipeline {
    #[allow(clippy::too_many_arguments)]
    fn start(
        ffmpeg_bin: &PathBuf,
        ctrl_state: &AudioControlState,
        policy: AudioBufferPolicy,
        av_sync: AvSyncTracker,
        session_epoch: u64,
        telemetry: TelemetryTracker,
        metrics: CoreDeviceAudioMetricsHandle,
    ) -> std::result::Result<Self, String> {
        let wasapi = open_wasapi_for_state(ctrl_state, policy)?;
        let st = wasapi.stats();
        let backend_label = format!("AAC-ELD (FFmpeg) -> {}", st.device_name);
        telemetry.set_audio_status(
            backend_label.clone(),
            st.sample_rate_hz,
            st.channels,
            st.occupancy_ms,
            st.underruns,
        );
        metrics.update(|m| {
            m.active = true;
            m.backend_label = backend_label;
            m.device_name = st.device_name.clone();
            m.sample_rate_hz = st.sample_rate_hz;
            m.channels = st.channels;
            m.last_error = None;
        });

        let mut cmd = Command::new(ffmpeg_bin);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-probesize",
            "32",
            "-analyzeduration",
            "0",
            "-fflags",
            "+nobuffer",
            "-flags",
            "low_delay",
            "-f",
            "matroska",
            "-i",
            "pipe:0",
            "-f",
            "f32le",
            "-ar",
            "48000",
            "-ac",
            "2",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|e| {
            format!(
                "Không khởi chạy được FFmpeg ({}): {e}",
                ffmpeg_bin.display()
            )
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "FFmpeg stdin pipe unavailable".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "FFmpeg stdout pipe unavailable".to_string())?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "FFmpeg stderr pipe unavailable".to_string())?;

        let wasapi_slot = Arc::new(RwLock::new(Some(Arc::new(wasapi))));
        let timing_queue = Arc::new(Mutex::new(VecDeque::<PacketTimingAnchor>::with_capacity(
            64,
        )));
        let reader_alive = Arc::new(AtomicBool::new(true));

        let stderr_metrics = metrics.clone();
        let stderr_thread = std::thread::Builder::new()
            .name("idock-audio-ffmpeg-err".to_string())
            .spawn(move || {
                let mut reader = stderr;
                let mut text = String::new();
                let _ = reader.read_to_string(&mut text);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    warn!("CoreDevice audio FFmpeg stderr: {trimmed}");
                    stderr_metrics.update(|m| {
                        m.last_error = Some(trimmed.chars().take(240).collect());
                    });
                }
            })
            .ok();

        let slot_r = Arc::clone(&wasapi_slot);
        let q_r = Arc::clone(&timing_queue);
        let alive_r = Arc::clone(&reader_alive);
        let metrics_r = metrics.clone();
        let tel_r = telemetry.clone();
        let sync_r = av_sync;
        let stdout_thread = std::thread::Builder::new()
            .name("idock-audio-pcm-out".to_string())
            .spawn(move || {
                let mut reader = stdout;
                // 480 stereo f32 frames = 960 floats = 3,840 bytes = exact 10 ms frame cadence
                let mut raw_buf = [0u8; 3840];
                let mut leftover = Vec::<u8>::with_capacity(8);
                let mut samples = Vec::<f32>::with_capacity(1024);
                let mut latencies_ms = VecDeque::<f32>::with_capacity(256);
                let mut sum_sq: f64 = 0.0;
                let mut total_samples: u64 = 0;
                let mut peak_abs: f32 = 0.0;
                let mut clipping: u64 = 0;
                let mut pcm_frames: u64 = 0;
                let mut drift_trims: u64 = 0;
                let mut high_occ_streak: u32 = 0;
                let mut chunks_seen: u64 = 0;

                loop {
                    match reader.read(&mut raw_buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            samples.clear();
                            let mut body_start = 0usize;
                            if !leftover.is_empty() {
                                let need = 4 - leftover.len();
                                if n >= need {
                                    leftover.extend_from_slice(&raw_buf[..need]);
                                    let f = f32::from_le_bytes([
                                        leftover[0],
                                        leftover[1],
                                        leftover[2],
                                        leftover[3],
                                    ]);
                                    samples.push(if f.is_finite() { f } else { 0.0 });
                                    leftover.clear();
                                    body_start = need;
                                } else {
                                    leftover.extend_from_slice(&raw_buf[..n]);
                                    continue;
                                }
                            }
                            let body = &raw_buf[body_start..n];
                            let (chunks, rem) = body.as_chunks::<4>();
                            for c in chunks {
                                let f = f32::from_le_bytes(*c);
                                samples.push(if f.is_finite() { f } else { 0.0 });
                            }
                            if !rem.is_empty() {
                                leftover.extend_from_slice(rem);
                            }
                            if samples.is_empty() {
                                continue;
                            }

                            let mut chunk_peak = 0.0_f32;
                            for &s in &samples {
                                let a = s.abs();
                                if a > chunk_peak {
                                    chunk_peak = a;
                                }
                                if a > peak_abs {
                                    peak_abs = a;
                                }
                                if a >= 0.999 {
                                    clipping += 1;
                                }
                                sum_sq += (s as f64) * (s as f64);
                                total_samples += 1;
                            }
                            pcm_frames +=
                                (samples.len() / COREDEVICE_AUDIO_CHANNELS as usize) as u64;

                            let anchor = q_r.lock().ok().and_then(|mut q| q.pop_front());
                            if let Some(ref a) = anchor {
                                let lat_ms = a.received_at.elapsed().as_secs_f32() * 1000.0;
                                if latencies_ms.len() >= 256 {
                                    latencies_ms.pop_front();
                                }
                                latencies_ms.push_back(lat_ms);
                            }

                            let out_opt = slot_r.read().ok().and_then(|g| g.clone());
                            if let Some(out) = out_opt {
                                let pre_stats = out.stats();
                                // Long-duration steady-state drift protection: if occupancy stays
                                // above threshold for > 500ms (~50 chunks), trim one 10ms frame
                                // preferentially on low-energy audio to keep latency bounded.
                                let mut trimmed = false;
                                if pre_stats.occupancy_ms > policy.drift_trim_threshold_ms {
                                    high_occ_streak = high_occ_streak.saturating_add(1);
                                    if high_occ_streak >= 50
                                        && (chunk_peak < 0.02 || high_occ_streak >= 120)
                                    {
                                        drift_trims += 1;
                                        high_occ_streak = 0;
                                        trimmed = true;
                                    }
                                } else {
                                    high_occ_streak = 0;
                                }

                                if !trimmed {
                                    out.push_pcm_f32(
                                        &samples,
                                        COREDEVICE_AUDIO_RATE_HZ,
                                        COREDEVICE_AUDIO_CHANNELS as usize,
                                    );
                                }

                                let st = out.stats();
                                if let Some(a) = anchor {
                                    if let Some(a_ntp_us) = a.ntp_media_time_us {
                                        let playback_host_us = sync_r
                                            .now_host_time_us()
                                            .saturating_add((st.occupancy_ms * 1000.0) as i64);
                                        let dec = sync_r.update_audio(ClockAnchor {
                                            epoch: session_epoch,
                                            provenance: TimestampProvenance::SourceTicks {
                                                clock_hz: COREDEVICE_AUDIO_RATE_HZ,
                                            },
                                            media_time_us: a_ntp_us,
                                            host_time_us: playback_host_us,
                                        });
                                        tel_r.set_av_sync(dec.state.as_str(), dec.offset_ms);
                                    }
                                }

                                chunks_seen += 1;
                                if chunks_seen.is_multiple_of(20) {
                                    let rms_dbfs = if total_samples > 0 {
                                        let rms = (sum_sq / total_samples as f64).sqrt();
                                        if rms > 1e-9 {
                                            (20.0 * rms.log10()) as f32
                                        } else {
                                            -120.0
                                        }
                                    } else {
                                        -120.0
                                    };
                                    let (lat_avg, lat_p95) = compute_lat_stats(&latencies_ms);
                                    let sync_dec = sync_r.decision();
                                    let backend_label =
                                        format!("AAC-ELD (FFmpeg) -> {}", st.device_name);
                                    tel_r.set_audio_status(
                                        backend_label.clone(),
                                        st.sample_rate_hz,
                                        st.channels,
                                        st.occupancy_ms,
                                        st.underruns,
                                    );
                                    metrics_r.update(|m| {
                                        m.backend_label = backend_label;
                                        m.device_name = st.device_name.clone();
                                        m.sample_rate_hz = st.sample_rate_hz;
                                        m.channels = st.channels;
                                        m.pcm_frames_decoded = pcm_frames;
                                        m.drift_trims = drift_trims;
                                        m.peak_abs = peak_abs;
                                        m.rms_dbfs = rms_dbfs;
                                        m.clipping_samples = clipping;
                                        m.occupancy_ms = st.occupancy_ms;
                                        m.underruns = st.underruns;
                                        m.overruns = st.overruns;
                                        m.pipeline_latency_ms_avg = lat_avg;
                                        m.pipeline_latency_ms_p95 = lat_p95;
                                        m.av_sync_state = sync_dec.state.as_str().to_string();
                                        m.av_sync_offset_ms = sync_dec.offset_ms;
                                        m.av_sync_drift_ppm = sync_dec.drift_ppm;
                                    });
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }

                // Final stats flush on teardown
                let rms_dbfs = if total_samples > 0 {
                    let rms = (sum_sq / total_samples as f64).sqrt();
                    if rms > 1e-9 {
                        (20.0 * rms.log10()) as f32
                    } else {
                        -120.0
                    }
                } else {
                    -120.0
                };
                let (lat_avg, lat_p95) = compute_lat_stats(&latencies_ms);
                let out_stats = slot_r
                    .read()
                    .ok()
                    .and_then(|g| g.clone())
                    .map(|o| o.stats());
                let sync_dec = sync_r.decision();
                metrics_r.update(|m| {
                    m.pcm_frames_decoded = pcm_frames;
                    m.drift_trims = drift_trims;
                    m.peak_abs = peak_abs;
                    m.rms_dbfs = rms_dbfs;
                    m.clipping_samples = clipping;
                    m.pipeline_latency_ms_avg = lat_avg;
                    m.pipeline_latency_ms_p95 = lat_p95;
                    m.av_sync_state = sync_dec.state.as_str().to_string();
                    m.av_sync_offset_ms = sync_dec.offset_ms;
                    m.av_sync_drift_ppm = sync_dec.drift_ppm;
                    if let Some(st) = out_stats {
                        m.occupancy_ms = st.occupancy_ms;
                        m.underruns = st.underruns;
                        m.overruns = st.overruns;
                    }
                });
                alive_r.store(false, Ordering::Release);
            })
            .ok();

        Ok(Self {
            child,
            stdin: Some(stdin),
            wasapi_slot,
            current_device_pref: ctrl_state.device_name.clone(),
            timing_queue,
            reader_alive,
            stdout_thread,
            stderr_thread,
            mkv_header_sent: false,
            base_rtp_ts: None,
            last_cluster_ms: 0,
            cluster_active: false,
        })
    }

    fn apply_live_controls(
        &mut self,
        state: &AudioControlState,
        policy: AudioBufferPolicy,
        telemetry: &TelemetryTracker,
        metrics: &CoreDeviceAudioMetricsHandle,
    ) {
        if self.current_device_pref != state.device_name {
            info!(
                "Switching CoreDevice audio output device: {:?} -> {:?}",
                self.current_device_pref, state.device_name
            );
            match open_wasapi_for_state(state, policy) {
                Ok(new_out) => {
                    let st = new_out.stats();
                    if let Ok(mut guard) = self.wasapi_slot.write() {
                        *guard = Some(Arc::new(new_out));
                    }
                    self.current_device_pref = state.device_name.clone();
                    let label = format!("AAC-ELD (FFmpeg) -> {}", st.device_name);
                    telemetry.set_audio_status(
                        label.clone(),
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                    metrics.update(|m| {
                        m.backend_label = label;
                        m.device_name = st.device_name;
                        m.sample_rate_hz = st.sample_rate_hz;
                        m.channels = st.channels;
                    });
                }
                Err(e) => {
                    warn!("Failed to switch Windows audio device: {e}");
                    metrics.update(|m| m.last_error = Some(e));
                }
            }
            return;
        }

        if let Ok(guard) = self.wasapi_slot.read() {
            if let Some(ref out) = *guard {
                out.set_volume(state.volume.clamp(0.0, 1.0));
                out.set_muted(state.muted);
            }
        }
    }

    fn push_packet(&mut self, pkt: &CoreDeviceAudioPacket) -> bool {
        if !self.reader_alive.load(Ordering::Acquire) {
            return false;
        }
        let Some(ref mut stdin) = self.stdin else {
            return false;
        };

        if !self.mkv_header_sent {
            // Drop any stale RTP packets queued during handshake/FFmpeg launch so we never
            // burst hundreds of milliseconds of old audio into the WASAPI ring on startup.
            if pkt.received_at.elapsed() > Duration::from_millis(60) {
                return true;
            }
            let hdr = build_mkv_header(
                COREDEVICE_AUDIO_RATE_HZ,
                COREDEVICE_AUDIO_CHANNELS,
                &COREDEVICE_AAC_ELD_48K_ASC,
            );
            if stdin.write_all(&hdr).is_err() {
                return false;
            }
            self.mkv_header_sent = true;
        }

        let base = *self.base_rtp_ts.get_or_insert(pkt.timestamp);
        let rel_ticks = pkt.timestamp.wrapping_sub(base) as u64;
        let ts_ms = (rel_ticks * 1000 / COREDEVICE_AUDIO_RATE_HZ as u64) as i64;

        if !self.cluster_active
            || (ts_ms - self.last_cluster_ms) >= 1000
            || ts_ms < self.last_cluster_ms
        {
            self.last_cluster_ms = ts_ms.max(0);
            let cluster = build_mkv_cluster_header(self.last_cluster_ms as u64);
            if stdin.write_all(&cluster).is_err() {
                return false;
            }
            self.cluster_active = true;
        }

        let rel_ms = (ts_ms - self.last_cluster_ms).clamp(-32768, 32767) as i16;
        let block = build_mkv_simple_block(1, rel_ms, &pkt.payload);
        if stdin.write_all(&block).is_err() || stdin.flush().is_err() {
            return false;
        }

        if let Ok(mut q) = self.timing_queue.lock() {
            if q.len() >= 64 {
                q.pop_front();
            }
            q.push_back(PacketTimingAnchor {
                received_at: pkt.received_at,
                ntp_media_time_us: pkt.ntp_media_time_us,
            });
        }
        true
    }

    fn stop(mut self) {
        // Drop stdin first so FFmpeg exits cleanly on EOF
        drop(self.stdin.take());
        // Flush WASAPI ring immediately so no tail sound lingers on stop/hot-swap
        if let Ok(guard) = self.wasapi_slot.read() {
            if let Some(ref out) = *guard {
                out.flush();
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(t) = self.stdout_thread.take() {
            let _ = t.join();
        }
        if let Some(t) = self.stderr_thread.take() {
            let _ = t.join();
        }
        if let Ok(mut guard) = self.wasapi_slot.write() {
            *guard = None;
        }
    }
}

fn open_wasapi_for_state(
    state: &AudioControlState,
    policy: AudioBufferPolicy,
) -> std::result::Result<AudioOutput, String> {
    let out = AudioOutput::open_with_config(AudioOutputConfig {
        device_name: state.device_name.clone(),
        max_buffer_ms: policy.max_buffer_ms,
        preroll_ms: policy.preroll_ms,
    })
    .map_err(|e| format!("Không mở được thiết bị âm thanh Windows (WASAPI): {e}"))?;
    out.set_volume(state.volume.clamp(0.0, 1.0));
    out.set_muted(state.muted);
    Ok(out)
}

fn compute_lat_stats(samples: &VecDeque<f32>) -> (f32, f32) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let mut sorted: Vec<f32> = samples.iter().copied().collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let avg = sorted.iter().sum::<f32>() / sorted.len() as f32;
    let idx95 = ((sorted.len() as f32 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    (avg, sorted[idx95])
}

/// Spawns the production CoreDevice Native Audio Engine for a single session epoch.
/// Automatically handles:
/// - Live enable/disable toggle, volume, mute, and Windows output device hot-switching.
/// - Clean startup backlog drainage (eliminating startup overrun bursts).
/// - Clean shutdown & WASAPI flush on USB <-> Wi-Fi hot-swap (`shutdown_rx`).
/// - Graceful degradation when external FFmpeg is absent (never impacts video/HID).
#[allow(clippy::too_many_arguments)]
pub fn spawn_coredevice_audio_engine(
    mut audio_rx: mpsc::Receiver<CoreDeviceAudioPacket>,
    mut shutdown_rx: watch::Receiver<bool>,
    audio_ctrl: LiveAudioController,
    av_sync: AvSyncTracker,
    session_epoch: u64,
    profile: StreamingProfile,
    telemetry: TelemetryTracker,
) -> CoreDeviceAudioEngineHandle {
    let metrics = CoreDeviceAudioMetricsHandle::default();
    let metrics_task = metrics.clone();
    let policy = AudioBufferPolicy::from_profile(profile);

    tokio::spawn(async move {
        let mut ctrl_rx = audio_ctrl.subscribe();
        let mut ctrl_state = ctrl_rx.borrow().clone();
        let mut last_seq: Option<u16> = None;
        let mut missing_ffmpeg_warned = false;
        let mut restart_count: u32 = 0;
        let rtp_in = AtomicU64::new(0);
        let pt101 = AtomicU64::new(0);
        let active_au = AtomicU64::new(0);
        let silence_4b = AtomicU64::new(0);
        let seq_gaps = AtomicU64::new(0);

        let sync_counters = |m: &CoreDeviceAudioMetricsHandle, restarts: u32| {
            let r_in = rtp_in.load(Ordering::Relaxed);
            let p101 = pt101.load(Ordering::Relaxed);
            let act = active_au.load(Ordering::Relaxed);
            let sil = silence_4b.load(Ordering::Relaxed);
            let gaps = seq_gaps.load(Ordering::Relaxed);
            m.update(|st| {
                st.rtp_packets_in = r_in;
                st.rtp_pt101_packets = p101;
                st.rtp_active_packets = act;
                st.rtp_silence_4b_packets = sil;
                st.rtp_seq_gaps = gaps;
                st.restarts = restarts;
            });
        };

        let pref = AudioDecoderBackendPreference::from_env();
        let start_if_enabled = |state: &AudioControlState,
                                warned: &mut bool,
                                metrics_ref: &CoreDeviceAudioMetricsHandle|
         -> Option<ActiveDecoderBackend> {
            if !state.enabled {
                telemetry.set_audio_status("Âm thanh đang tắt", 0, 0, 0.0, 0);
                metrics_ref.update(|m| {
                    m.active = false;
                    m.backend_label = "Đã tắt".to_string();
                });
                return None;
            }

            // 1. Try experimental direct in-process `libavcodec` first when preferred/auto
            if matches!(
                pref,
                AudioDecoderBackendPreference::Auto | AudioDecoderBackendPreference::Libavcodec
            ) && is_experimental_libavcodec_available()
            {
                match DirectLibavcodecPipeline::start(
                    state,
                    policy,
                    av_sync.clone(),
                    session_epoch,
                    telemetry.clone(),
                    metrics_ref.clone(),
                ) {
                    Ok(p) => return Some(ActiveDecoderBackend::DirectLibavcodec(Box::new(p))),
                    Err(err) => {
                        warn!(
                            "Experimental direct libavcodec start failed ({err}); falling back to external FFmpeg if available"
                        );
                        if pref == AudioDecoderBackendPreference::Libavcodec {
                            telemetry.set_audio_status("Lỗi libavcodec AAC-ELD", 0, 0, 0.0, 0);
                            metrics_ref.update(|m| {
                                m.active = false;
                                m.last_error = Some(err);
                            });
                            return None;
                        }
                    }
                }
            } else if pref == AudioDecoderBackendPreference::Libavcodec {
                let msg = "Không tìm thấy backend libavcodec AAC-ELD";
                telemetry.set_audio_status(msg, 0, 0, 0.0, 0);
                metrics_ref.update(|m| {
                    m.active = false;
                    m.backend_label = msg.to_string();
                    m.last_error = Some(msg.to_string());
                });
                return None;
            }

            // 2. Fallback to verified external `ffmpeg.exe` subprocess
            let Some(ffmpeg_bin) = discover_ffmpeg_binary() else {
                if !*warned {
                    *warned = true;
                    warn!(
                        "CoreDevice audio enabled but neither experimental libavcodec nor external `ffmpeg` found; video & HID continue normally"
                    );
                }
                let msg = "Cần FFmpeg ngoài (winget install Gyan.FFmpeg)";
                telemetry.set_audio_status(msg, 0, 0, 0.0, 0);
                metrics_ref.update(|m| {
                    m.active = false;
                    m.backend_label = msg.to_string();
                    m.last_error = Some(msg.to_string());
                });
                return None;
            };

            match ActiveAudioPipeline::start(
                &ffmpeg_bin,
                state,
                policy,
                av_sync.clone(),
                session_epoch,
                telemetry.clone(),
                metrics_ref.clone(),
            ) {
                Ok(p) => Some(ActiveDecoderBackend::ExternalFfmpeg(Box::new(p))),
                Err(err) => {
                    warn!("CoreDevice audio start failed (non-fatal): {err}");
                    telemetry.set_audio_status("Lỗi khởi tạo âm thanh", 0, 0, 0.0, 0);
                    metrics_ref.update(|m| {
                        m.active = false;
                        m.last_error = Some(err);
                    });
                    None
                }
            }
        };

        // Start pipeline first, THEN drain any RTP packets accumulated while WASAPI/decoder booted
        let mut active: Option<ActiveDecoderBackend> =
            start_if_enabled(&ctrl_state, &mut missing_ffmpeg_warned, &metrics_task);
        while audio_rx.try_recv().is_ok() {}

        loop {
            tokio::select! {
                biased;
                changed = shutdown_rx.changed() => {
                    if changed.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                }
                ctrl_changed = ctrl_rx.changed() => {
                    if ctrl_changed.is_err() {
                        break;
                    }
                    let next_state = ctrl_rx.borrow().clone();
                    let was_enabled = ctrl_state.enabled;
                    ctrl_state = next_state;

                    if !ctrl_state.enabled {
                        if let Some(old) = active.take() {
                            tokio::task::spawn_blocking(move || old.stop()).await.ok();
                        }
                        telemetry.set_audio_status("Âm thanh đang tắt", 0, 0, 0.0, 0);
                        metrics_task.update(|m| {
                            m.active = false;
                            m.backend_label = "Đã tắt".to_string();
                        });
                    } else if !was_enabled || active.is_none() {
                        missing_ffmpeg_warned = false;
                        active = start_if_enabled(&ctrl_state, &mut missing_ffmpeg_warned, &metrics_task);
                        // Drain stale RTP packets accumulated while disabled or while FFmpeg booted
                        while audio_rx.try_recv().is_ok() {}
                    } else if let Some(ref mut pipe) = active {
                        pipe.apply_live_controls(&ctrl_state, policy, &telemetry, &metrics_task);
                    }
                }
                maybe_pkt = audio_rx.recv() => {
                    let Some(pkt) = maybe_pkt else {
                        break;
                    };
                    let n_in = rtp_in.fetch_add(1, Ordering::Relaxed) + 1;
                    if pkt.payload_type != COREDEVICE_AUDIO_PT || pkt.payload.is_empty() {
                        continue;
                    }
                    pt101.fetch_add(1, Ordering::Relaxed);
                    if pkt.payload.len() <= 4 {
                        silence_4b.fetch_add(1, Ordering::Relaxed);
                    } else {
                        active_au.fetch_add(1, Ordering::Relaxed);
                    }
                    if let Some(prev) = last_seq {
                        let expected = prev.wrapping_add(1);
                        if pkt.sequence_number != expected {
                            seq_gaps.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    last_seq = Some(pkt.sequence_number);

                    if n_in.is_multiple_of(50) {
                        sync_counters(&metrics_task, restart_count);
                    }

                    if !ctrl_state.enabled {
                        continue;
                    }

                    if let Some(ref mut pipe) = active {
                        if !pipe.push_packet(&pkt) {
                            warn!("CoreDevice audio FFmpeg pipe closed unexpectedly; attempting bounded recovery...");
                            if let Some(old) = active.take() {
                                tokio::task::spawn_blocking(move || old.stop()).await.ok();
                            }
                            if restart_count < 3 {
                                restart_count += 1;
                                tokio::time::sleep(Duration::from_millis(150)).await;
                                while audio_rx.try_recv().is_ok() {}
                                active = start_if_enabled(&ctrl_state, &mut missing_ffmpeg_warned, &metrics_task);
                            } else {
                                telemetry.set_audio_status("Âm thanh tạm dừng (FFmpeg lỗi)", 0, 0, 0.0, 0);
                                metrics_task.update(|m| {
                                    m.active = false;
                                    m.last_error = Some("FFmpeg exited repeatedly; stopped auto-restart".into());
                                });
                            }
                        }
                    }
                }
            }
        }

        if let Some(old) = active.take() {
            tokio::task::spawn_blocking(move || old.stop()).await.ok();
        }
        sync_counters(&metrics_task, restart_count);
    });

    CoreDeviceAudioEngineHandle { metrics }
}

// =============================================================================
// Minimal Streaming Matroska (EBML) Writer (same proven wire format as PoC)
// =============================================================================

fn ebml_vint_size(val: usize) -> Vec<u8> {
    if val < 0x7F {
        vec![0x80 | (val as u8)]
    } else if val < 0x3FFF {
        vec![0x40 | ((val >> 8) as u8), (val & 0xFF) as u8]
    } else if val < 0x1F_FFFF {
        vec![
            0x20 | ((val >> 16) as u8),
            ((val >> 8) & 0xFF) as u8,
            (val & 0xFF) as u8,
        ]
    } else {
        vec![
            0x10 | ((val >> 24) as u8),
            ((val >> 16) & 0xFF) as u8,
            ((val >> 8) & 0xFF) as u8,
            (val & 0xFF) as u8,
        ]
    }
}

fn ebml_element(id: &[u8], payload: &[u8]) -> Vec<u8> {
    let sz = ebml_vint_size(payload.len());
    let mut out = Vec::with_capacity(id.len() + sz.len() + payload.len());
    out.extend_from_slice(id);
    out.extend_from_slice(&sz);
    out.extend_from_slice(payload);
    out
}

fn ebml_uint_bytes(val: u64) -> Vec<u8> {
    if val == 0 {
        return vec![0];
    }
    let be = val.to_be_bytes();
    let first = be.iter().position(|&b| b != 0).unwrap_or(7);
    be[first..].to_vec()
}

pub(crate) fn build_mkv_header(
    sample_rate_hz: u32,
    channels: u16,
    codec_private: &[u8],
) -> Vec<u8> {
    let mut ebml_body = Vec::new();
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0x86], &[1]));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0xF7], &[1]));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0xF2], &[4]));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0xF3], &[8]));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0x82], b"matroska"));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0x87], &[4]));
    ebml_body.extend_from_slice(&ebml_element(&[0x42, 0x85], &[2]));
    let ebml_hdr = ebml_element(&[0x1A, 0x45, 0xDF, 0xA3], &ebml_body);

    let mut info_body = Vec::new();
    info_body.extend_from_slice(&ebml_element(
        &[0x2A, 0xD7, 0xB1],
        &ebml_uint_bytes(1_000_000),
    ));
    info_body.extend_from_slice(&ebml_element(&[0x4D, 0x80], b"idock-audio"));
    let info = ebml_element(&[0x15, 0x49, 0xA9, 0x66], &info_body);

    let mut audio_body = Vec::new();
    audio_body.extend_from_slice(&ebml_element(
        &[0xB5],
        &(sample_rate_hz as f64).to_be_bytes(),
    ));
    audio_body.extend_from_slice(&ebml_element(&[0x9F], &ebml_uint_bytes(channels as u64)));
    let audio = ebml_element(&[0xE1], &audio_body);

    let mut track_entry_body = Vec::new();
    track_entry_body.extend_from_slice(&ebml_element(&[0xD7], &[1]));
    track_entry_body.extend_from_slice(&ebml_element(&[0x73, 0xC5], &[1]));
    track_entry_body.extend_from_slice(&ebml_element(&[0x83], &[2]));
    track_entry_body.extend_from_slice(&ebml_element(&[0x86], b"A_AAC"));
    track_entry_body.extend_from_slice(&ebml_element(&[0x63, 0xA2], codec_private));
    track_entry_body.extend_from_slice(&audio);
    let track_entry = ebml_element(&[0xAE], &track_entry_body);
    let tracks = ebml_element(&[0x16, 0x54, 0xAE, 0x6B], &track_entry);

    let mut out = Vec::with_capacity(ebml_hdr.len() + 12 + info.len() + tracks.len());
    out.extend_from_slice(&ebml_hdr);
    out.extend_from_slice(&[0x18, 0x53, 0x80, 0x67]);
    out.extend_from_slice(&[0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    out.extend_from_slice(&info);
    out.extend_from_slice(&tracks);
    out
}

pub(crate) fn build_mkv_cluster_header(timestamp_ms: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    out.extend_from_slice(&[0x1F, 0x43, 0xB6, 0x75]);
    out.extend_from_slice(&[0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    out.extend_from_slice(&ebml_element(&[0xE7], &ebml_uint_bytes(timestamp_ms)));
    out
}

pub(crate) fn build_mkv_simple_block(track_num: u8, rel_ts_ms: i16, payload: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + payload.len());
    body.push(0x80 | (track_num & 0x7F));
    body.extend_from_slice(&rel_ts_ms.to_be_bytes());
    body.push(0x80);
    body.extend_from_slice(payload);
    ebml_element(&[0xA3], &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_policy_respects_streaming_profile_ordering() {
        let low = AudioBufferPolicy::from_profile(StreamingProfile::LowLatency);
        let bal = AudioBufferPolicy::from_profile(StreamingProfile::Balanced);
        let hq = AudioBufferPolicy::from_profile(StreamingProfile::HighQuality);
        assert!(low.preroll_ms < bal.preroll_ms && bal.preroll_ms < hq.preroll_ms);
        assert!(low.max_buffer_ms < bal.max_buffer_ms && bal.max_buffer_ms < hq.max_buffer_ms);
    }

    #[test]
    fn compute_lat_stats_calculates_avg_and_p95_accurately() {
        let mut q = VecDeque::new();
        for i in 1..=100 {
            q.push_back(i as f32);
        }
        let (avg, p95) = compute_lat_stats(&q);
        assert!((avg - 50.5).abs() < 0.01);
        assert!((p95 - 95.0).abs() < 0.01);
    }
}
