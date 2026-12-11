use crate::audio::{AudioOutput, AudioOutputConfig};
use crate::coredevice_audio::{
    build_mkv_cluster_header, build_mkv_header, build_mkv_simple_block, discover_ffmpeg_binary,
};
use crate::libavcodec_eld::{is_experimental_libavcodec_available, LibavcodecEldDecoder};
use crate::wmf::{WmfCodec, WmfVideoDecoder};
use idock_core::{
    AudioControlState, IdockError, LiveAudioController, PixelFormat, Result, SessionState,
    TelemetryTracker, VideoFrame,
};
use sha2::{Digest, Sha512};
use shairplay::{
    AudioCodec, AudioFormat, AudioHandler, AudioSession, PacketKind, RaopServer, VideoHandler,
    VideoPacket, VideoSession,
};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::watch;
use tracing::{debug, info, warn};

#[derive(Debug, Clone)]
pub struct AirPlayConfig {
    pub display_name: String,
    pub device_id: String,
    pub rtsp_port: u16,
    pub mirror_port: u16,
    /// Enables AirPlay PCM audio output via lock-free WASAPI engine (default `true`;
    /// live toggle, mute, volume, and output device switching are driven by `LiveAudioController`).
    pub enable_audio: bool,
}

fn default_host_airplay_mac() -> String {
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "idock-host".to_string());
    let mut h = Sha512::new();
    h.update(b"iDock-AirPlay-Local-MAC-v1:");
    h.update(host.as_bytes());
    let digest = h.finalize();
    // Locally administered unicast MAC (bit 1 = 1, bit 0 = 0)
    let b0 = (digest[0] & 0xFC) | 0x02;
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        b0, digest[1], digest[2], digest[3], digest[4], digest[5]
    )
}

impl Default for AirPlayConfig {
    fn default() -> Self {
        Self {
            display_name: "iDock Desktop".to_string(),
            device_id: default_host_airplay_mac(),
            rtsp_port: 7000,
            mirror_port: 7100,
            enable_audio: true,
        }
    }
}

/// Converts AirPlay AVCC/HVCC 4-byte length-prefixed NAL units (`[u32_be len][nal]...`) into
/// standard Annex-B start-code NAL units (`00 00 00 01 [nal]...`) expected by Windows Media Foundation.
pub fn avcc_to_annex_b(avcc: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(avcc.len() + 16);
    let mut i = 0usize;
    while i + 4 <= avcc.len() {
        let len = u32::from_be_bytes([avcc[i], avcc[i + 1], avcc[i + 2], avcc[i + 3]]) as usize;
        i += 4;
        if len == 0 || i + len > avcc.len() {
            break;
        }
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        out.extend_from_slice(&avcc[i..i + len]);
        i += len;
    }
    out
}

/// Parses an AirPlay AVCDecoderConfigurationRecord (`avcC`) into Annex-B SPS + PPS NAL units.
pub fn parse_avcc_sps_pps(record: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if record.len() < 7 {
        return out;
    }
    let num_sps = (record[5] & 0x1F) as usize;
    let mut pos = 6usize;
    for _ in 0..num_sps {
        if pos + 2 > record.len() {
            return out;
        }
        let sps_len = u16::from_be_bytes([record[pos], record[pos + 1]]) as usize;
        pos += 2;
        if pos + sps_len > record.len() {
            return out;
        }
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        out.extend_from_slice(&record[pos..pos + sps_len]);
        pos += sps_len;
    }
    if pos >= record.len() {
        return out;
    }
    let num_pps = record[pos] as usize;
    pos += 1;
    for _ in 0..num_pps {
        if pos + 2 > record.len() {
            break;
        }
        let pps_len = u16::from_be_bytes([record[pos], record[pos + 1]]) as usize;
        pos += 2;
        if pos + pps_len > record.len() {
            break;
        }
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        out.extend_from_slice(&record[pos..pos + pps_len]);
        pos += pps_len;
    }
    out
}

/// Parses an ISO/IEC 14496-15 HEVCDecoderConfigurationRecord (`hvcC`) into Annex-B VPS/SPS/PPS NALs.
pub fn parse_hvcc_vps_sps_pps(record: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if record.len() < 23 {
        return out;
    }
    let num_arrays = record[22] as usize;
    let mut pos = 23usize;
    for _ in 0..num_arrays {
        if pos + 3 > record.len() {
            break;
        }
        let num_nalus = u16::from_be_bytes([record[pos + 1], record[pos + 2]]) as usize;
        pos += 3;
        for _ in 0..num_nalus {
            if pos + 2 > record.len() {
                return out;
            }
            let len = u16::from_be_bytes([record[pos], record[pos + 1]]) as usize;
            pos += 2;
            if pos + len > record.len() {
                return out;
            }
            out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
            out.extend_from_slice(&record[pos..pos + len]);
            pos += len;
        }
    }
    out
}

/// Derives the AirPlay Mirroring AES-128-CTR key and IV from the FairPlay AES key & stream ID.
pub fn derive_mirror_aes_key_iv(
    fairplay_key: &[u8; 16],
    stream_conn_id: u64,
) -> ([u8; 16], [u8; 16]) {
    let mut h_key = Sha512::new();
    h_key.update(format!("AirPlayStreamKey{stream_conn_id}").as_bytes());
    h_key.update(fairplay_key);
    let key_digest = h_key.finalize();

    let mut h_iv = Sha512::new();
    h_iv.update(format!("AirPlayStreamIV{stream_conn_id}").as_bytes());
    h_iv.update(fairplay_key);
    let iv_digest = h_iv.finalize();

    let mut key = [0u8; 16];
    let mut iv = [0u8; 16];
    key.copy_from_slice(&key_digest[..16]);
    iv.copy_from_slice(&iv_digest[..16]);
    (key, iv)
}

fn parse_mac_bytes(mac: &str) -> [u8; 6] {
    let mut out = [0x58, 0x55, 0xCA, 0x1A, 0xE2, 0x88];
    let parts: Vec<u8> = mac
        .split(':')
        .filter_map(|p| u8::from_str_radix(p.trim(), 16).ok())
        .collect();
    if parts.len() == 6 {
        out.copy_from_slice(&parts);
    }
    out
}

/// Full AirPlay Screen Mirroring Receiver (Zero Developer Mode required).
///
/// Uses pure-Rust `shairplay` (with `video` + `fairplay` + `ap2` features) for:
/// - Complete iOS 17–27+ mDNS `_airplay._tcp` & `_raop._tcp` discovery (`pk`, `pi`, `features`, `flags`, `srcvers`)
/// - Full Ed25519 / X25519 pairing + FairPlay v3 (`/fp-setup`) + AES-128-CTR stream decryption
/// - Hardware-accelerated Windows Media Foundation H.264 / HEVC NV12 decoding onto iDock's GPU pipeline
pub struct AirPlayReceiver {
    config: AirPlayConfig,
    frame_tx: Option<watch::Sender<Option<VideoFrame>>>,
    telemetry: Option<TelemetryTracker>,
    audio_ctrl: Option<LiveAudioController>,
}

impl AirPlayReceiver {
    pub fn new(config: AirPlayConfig) -> Self {
        Self {
            config,
            frame_tx: None,
            telemetry: None,
            audio_ctrl: None,
        }
    }

    pub fn with_video_sink(
        mut self,
        frame_tx: watch::Sender<Option<VideoFrame>>,
        telemetry: TelemetryTracker,
    ) -> Self {
        self.frame_tx = Some(frame_tx);
        self.telemetry = Some(telemetry);
        self
    }

    pub fn with_audio_controller(mut self, ctrl: LiveAudioController) -> Self {
        self.audio_ctrl = Some(ctrl);
        self
    }

    pub async fn run(self, mut shutdown: watch::Receiver<bool>) -> Result<()> {
        let mac = parse_mac_bytes(&self.config.device_id);
        let audio_handler: Arc<dyn AudioHandler> = if self.config.enable_audio
            || self.audio_ctrl.is_some()
        {
            let ctrl = self.audio_ctrl.unwrap_or_else(|| {
                LiveAudioController::new(AudioControlState {
                    enabled: self.config.enable_audio,
                    ..Default::default()
                })
            });
            Arc::new(IdockAirPlayAudioHandler {
                telemetry: self.telemetry.clone(),
                audio_ctrl: ctrl,
                airplay_gain_bits: Arc::new(AtomicU32::new(1.0_f32.to_bits())),
            })
        } else {
            Arc::new(SilentAudioHandler)
        };
        let video_handler = Arc::new(IdockAirPlayVideoHandler {
            frame_tx: self.frame_tx,
            telemetry: self.telemetry,
        });

        let mut server = RaopServer::builder()
            .name(&self.config.display_name)
            .hwaddr(mac)
            .port(self.config.rtsp_port)
            .video_handler(video_handler)
            .build(audio_handler)
            .map_err(|e| IdockError::Video(format!("AirPlay server init failed: {e}")))?;

        server
            .start()
            .await
            .map_err(|e| IdockError::Video(format!("AirPlay server start failed: {e}")))?;

        let svc = server.service_info();
        info!(
            "AirPlay receiver '{}' live on port {} (mDNS _airplay._tcp & _raop._tcp: {})",
            svc.airplay_name, svc.port, svc.raop_name
        );

        loop {
            if *shutdown.borrow() {
                break;
            }
            if shutdown.changed().await.is_err() {
                break;
            }
        }

        info!(
            "Stopping AirPlay receiver '{}'...",
            self.config.display_name
        );
        server.stop().await;
        Ok(())
    }
}

struct SilentAudioHandler;

impl AudioHandler for SilentAudioHandler {
    fn audio_init(&self, _format: AudioFormat) -> Box<dyn AudioSession> {
        Box::new(SilentAudioSession)
    }
}

struct SilentAudioSession;

impl AudioSession for SilentAudioSession {
    fn audio_process(&mut self, _samples: &[f32]) {}
}

/// Builds the 4-byte MPEG-4 AudioSpecificConfig (`ASC`) for AirPlay ER AAC-ELD (AOT 39,
/// 480 samples/frame, no SBR): e.g. `[0xF8, 0xE8, 0x50, 0x00]` for 44.1 kHz stereo.
pub fn airplay_aac_eld_asc(sample_rate_hz: u32, channels: u8) -> [u8; 4] {
    let sf_idx: u8 = match sample_rate_hz {
        96_000 => 0,
        88_200 => 1,
        64_000 => 2,
        48_000 => 3,
        44_100 => 4,
        32_000 => 5,
        24_000 => 6,
        22_050 => 7,
        16_000 => 8,
        _ => 4,
    };
    let ch = channels.clamp(1, 2);
    [0xF8, 0xE0 | ((sf_idx & 0x0F) << 1), ((ch & 0x07) << 5) | 0x10, 0x00]
}

fn airplay_db_to_linear(db: f32) -> f32 {
    if db <= -140.0 {
        0.0
    } else {
        10.0_f32.powf(db.clamp(-60.0, 0.0) / 20.0)
    }
}

struct IdockAirPlayAudioHandler {
    telemetry: Option<TelemetryTracker>,
    audio_ctrl: LiveAudioController,
    airplay_gain_bits: Arc<AtomicU32>,
}

impl AudioHandler for IdockAirPlayAudioHandler {
    fn audio_init(&self, format: AudioFormat) -> Box<dyn AudioSession> {
        let state = self.audio_ctrl.snapshot();
        info!(
            "AirPlay audio session started ({}Hz, {}ch, {}bit {:?}, enabled={}, muted={}, vol={:.0}%, device={:?})",
            format.sample_rate,
            format.channels,
            format.bits,
            format.codec,
            state.enabled,
            state.muted,
            state.volume * 100.0,
            state.device_name
        );

        let mut sink = AirPlayPcmSink {
            output: None,
            active_device: state.device_name.clone(),
            ctrl_rx: self.audio_ctrl.subscribe(),
            airplay_gain_bits: Arc::clone(&self.airplay_gain_bits),
            src_rate: format.sample_rate,
            src_channels: format.channels as usize,
            telemetry: self.telemetry.clone(),
            packets: 0,
            logged_first_packet: false,
            logged_first_audible: false,
        };
        sink.apply_control_state(&state);
        let shared_sink = Arc::new(Mutex::new(sink));

        let eld_decoder = if format.codec == AudioCodec::AacEld {
            open_airplay_eld_decoder(
                format.sample_rate,
                format.channels,
                Arc::clone(&shared_sink),
            )
        } else {
            None
        };

        Box::new(IdockAirPlayAudioSession {
            sink: shared_sink,
            eld_decoder: Mutex::new(eld_decoder),
            raw_packets: 0,
        })
    }

    fn on_volume(&self, volume_db: f32) {
        let gain = airplay_db_to_linear(volume_db);
        self.airplay_gain_bits
            .store(gain.to_bits(), Ordering::Relaxed);
        debug!("AirPlay sender volume updated: {volume_db:.1} dB (gain={gain:.3})");
    }

    fn on_client_connected(&self, addr: &str) {
        info!("AirPlay client connected: {addr}");
    }

    fn on_client_disconnected(&self, addr: &str) {
        info!("AirPlay client disconnected: {addr}");
    }

    fn on_error(&self, error: &shairplay::ShairplayError) {
        warn!("AirPlay protocol/audio warning: {error}");
    }
}

struct AirPlayPcmSink {
    output: Option<AudioOutput>,
    active_device: Option<String>,
    ctrl_rx: watch::Receiver<AudioControlState>,
    airplay_gain_bits: Arc<AtomicU32>,
    src_rate: u32,
    src_channels: usize,
    telemetry: Option<TelemetryTracker>,
    packets: u64,
    logged_first_packet: bool,
    logged_first_audible: bool,
}

impl AirPlayPcmSink {
    fn open_output(&mut self, device_name: Option<String>) {
        let cfg = AudioOutputConfig {
            device_name: device_name.clone(),
            ..Default::default()
        };
        match AudioOutput::open_with_config(cfg) {
            Ok(output) => {
                if let Some(tel) = &self.telemetry {
                    let st = output.stats();
                    tel.set_audio_status(
                        st.backend,
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                }
                self.active_device = device_name;
                self.output = Some(output);
            }
            Err(e) => {
                warn!("AirPlay audio output unavailable ({e}); continuing video-only cleanly");
                if let Some(tel) = &self.telemetry {
                    tel.set_audio_status("degraded_video_only", 0, 0, 0.0, 0);
                }
                self.output = None;
            }
        }
    }

    fn apply_control_state(&mut self, state: &AudioControlState) {
        if !state.enabled {
            if self.output.take().is_some() {
                info!("AirPlay PC audio output paused (disabled by user)");
            }
            if let Some(tel) = &self.telemetry {
                tel.set_audio_status("disabled", 0, 0, 0.0, 0);
            }
            return;
        }

        if self.output.is_none() || self.active_device != state.device_name {
            self.output = None;
            self.open_output(state.device_name.clone());
        }

        if let Some(out) = &self.output {
            let ap_gain = f32::from_bits(self.airplay_gain_bits.load(Ordering::Relaxed));
            out.set_muted(state.muted);
            out.set_volume((state.volume * ap_gain).clamp(0.0, 1.0));
        }
    }

    fn push_pcm(&mut self, samples: &[f32], rate_hz: u32, channels: usize) {
        if self.ctrl_rx.has_changed().unwrap_or(false) {
            let state = self.ctrl_rx.borrow_and_update().clone();
            self.apply_control_state(&state);
        } else if let Some(out) = &self.output {
            let state = self.ctrl_rx.borrow();
            let ap_gain = f32::from_bits(self.airplay_gain_bits.load(Ordering::Relaxed));
            out.set_muted(state.muted);
            out.set_volume((state.volume * ap_gain).clamp(0.0, 1.0));
        }

        if !self.logged_first_packet {
            self.logged_first_packet = true;
            let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            info!(
                "AirPlay first PCM audio packet received ({} samples, {}Hz/{}ch, peak={:.4})",
                samples.len(),
                rate_hz,
                channels,
                peak
            );
        }
        if !self.logged_first_audible {
            let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
            if peak > 0.001 {
                self.logged_first_audible = true;
                info!(
                    "AirPlay non-silent PCM audio confirmed (peak={:.4}, packets={})",
                    peak, self.packets
                );
            }
        }

        if let Some(out) = &self.output {
            out.push_pcm_f32(samples, rate_hz, channels);
            self.packets = self.packets.wrapping_add(1);
            if self.packets.is_multiple_of(64) {
                if let Some(tel) = &self.telemetry {
                    let st = out.stats();
                    tel.set_audio_status(
                        st.backend,
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                }
            }
        }
    }

    fn flush(&self) {
        if let Some(out) = &self.output {
            out.flush();
        }
    }
}

enum AirPlayEldDecoder {
    DirectLibavcodec {
        decoder: LibavcodecEldDecoder,
        pcm_buf: Vec<f32>,
    },
    ExternalFfmpeg(AirPlayFfmpegEldPipe),
}

struct AirPlayFfmpegEldPipe {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout_thread: Option<std::thread::JoinHandle<()>>,
    sample_rate_hz: u32,
    channels: u16,
    asc: [u8; 4],
    header_sent: bool,
    frame_index: u64,
    cluster_start_ms: u64,
    cluster_active: bool,
}

impl AirPlayFfmpegEldPipe {
    fn spawn(
        ffmpeg_bin: &Path,
        sample_rate_hz: u32,
        channels: u8,
        asc: [u8; 4],
        sink: Arc<Mutex<AirPlayPcmSink>>,
    ) -> std::result::Result<Self, String> {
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
            &sample_rate_hz.to_string(),
            "-ac",
            &channels.to_string(),
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn FFmpeg for AirPlay AAC-ELD: {e}"))?;
        let stdin = child.stdin.take();
        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Missing FFmpeg stdout pipe".to_string())?;

        let ch_usize = channels as usize;
        let chunk_bytes = 480 * ch_usize * 4;
        let stdout_thread = std::thread::Builder::new()
            .name("idock-airplay-eld-pcm".into())
            .spawn(move || {
                let mut raw = vec![0u8; chunk_bytes];
                let mut pcm = Vec::with_capacity(480 * ch_usize);
                loop {
                    match stdout.read(&mut raw) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            let valid = (n / 4) * 4;
                            if valid == 0 {
                                continue;
                            }
                            pcm.clear();
                            for c in raw[..valid].chunks_exact(4) {
                                pcm.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                            }
                            if let Ok(mut guard) = sink.lock() {
                                guard.push_pcm(&pcm, sample_rate_hz, ch_usize);
                            }
                        }
                    }
                }
            })
            .ok();

        Ok(Self {
            child,
            stdin,
            stdout_thread,
            sample_rate_hz,
            channels: channels as u16,
            asc,
            header_sent: false,
            frame_index: 0,
            cluster_start_ms: 0,
            cluster_active: false,
        })
    }

    fn write_au(&mut self, au: &[u8]) {
        let Some(stdin) = self.stdin.as_mut() else {
            return;
        };
        if !self.header_sent {
            let hdr = build_mkv_header(self.sample_rate_hz, self.channels, &self.asc);
            if stdin.write_all(&hdr).is_err() {
                self.stdin = None;
                return;
            }
            self.header_sent = true;
        }
        let ts_ms = (self.frame_index * 480 * 1000) / self.sample_rate_hz.max(1) as u64;
        self.frame_index = self.frame_index.wrapping_add(1);
        if !self.cluster_active || ts_ms.saturating_sub(self.cluster_start_ms) >= 5_000 {
            let cluster = build_mkv_cluster_header(ts_ms);
            if stdin.write_all(&cluster).is_err() {
                self.stdin = None;
                return;
            }
            self.cluster_start_ms = ts_ms;
            self.cluster_active = true;
        }
        let rel = ts_ms.saturating_sub(self.cluster_start_ms).min(30_000) as i16;
        let block = build_mkv_simple_block(1, rel, au);
        if stdin.write_all(&block).is_err() || stdin.flush().is_err() {
            self.stdin = None;
        }
    }
}

impl Drop for AirPlayFfmpegEldPipe {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(handle) = self.stdout_thread.take() {
            let _ = handle.join();
        }
    }
}

fn open_airplay_eld_decoder(
    sample_rate_hz: u32,
    channels: u8,
    sink: Arc<Mutex<AirPlayPcmSink>>,
) -> Option<AirPlayEldDecoder> {
    let asc = airplay_aac_eld_asc(sample_rate_hz, channels);
    let force_ffmpeg = std::env::var("IDOCK_AUDIO_BACKEND")
        .map(|v| v.trim().eq_ignore_ascii_case("ffmpeg"))
        .unwrap_or(false);

    if !force_ffmpeg && is_experimental_libavcodec_available() {
        match LibavcodecEldDecoder::open(&asc, sample_rate_hz, channels as u16) {
            Ok(decoder) => {
                info!(
                    "AirPlay AAC-ELD decoder active: {} ({}Hz, {}ch, ASC={:02X?})",
                    decoder.mode().short_label(),
                    sample_rate_hz,
                    channels,
                    asc
                );
                return Some(AirPlayEldDecoder::DirectLibavcodec {
                    decoder,
                    pcm_buf: Vec::with_capacity(2048),
                });
            }
            Err(e) => {
                warn!("AirPlay direct libavcodec AAC-ELD init failed ({e}); falling back to FFmpeg");
            }
        }
    }

    if let Some(ffmpeg_bin) = discover_ffmpeg_binary() {
        match AirPlayFfmpegEldPipe::spawn(&ffmpeg_bin, sample_rate_hz, channels, asc, sink) {
            Ok(pipe) => {
                info!(
                    "AirPlay AAC-ELD decoder active: external FFmpeg '{}' ({}Hz, {}ch, ASC={:02X?})",
                    ffmpeg_bin.display(),
                    sample_rate_hz,
                    channels,
                    asc
                );
                return Some(AirPlayEldDecoder::ExternalFfmpeg(pipe));
            }
            Err(e) => warn!("{e}"),
        }
    } else {
        warn!(
            "AirPlay AAC-ELD audio received ({}Hz, {}ch) but neither libavcodec nor ffmpeg.exe was found; install FFmpeg for AirPlay PC audio",
            sample_rate_hz, channels
        );
    }

    None
}

struct IdockAirPlayAudioSession {
    sink: Arc<Mutex<AirPlayPcmSink>>,
    eld_decoder: Mutex<Option<AirPlayEldDecoder>>,
    raw_packets: u64,
}

impl AudioSession for IdockAirPlayAudioSession {
    fn audio_process(&mut self, samples: &[f32]) {
        if let Ok(mut sink) = self.sink.lock() {
            let rate = sink.src_rate;
            let ch = sink.src_channels;
            sink.push_pcm(samples, rate, ch);
        }
    }

    fn audio_process_raw(&mut self, au: &[u8]) {
        if self.raw_packets == 0 {
            let preview_len = au.len().min(12);
            info!(
                "AirPlay first decrypted AAC-ELD AU received ({} bytes, head={:02X?})",
                au.len(),
                &au[..preview_len]
            );
        }
        self.raw_packets = self.raw_packets.wrapping_add(1);

        let Ok(mut guard) = self.eld_decoder.lock() else {
            return;
        };
        let Some(dec) = guard.as_mut() else {
            return;
        };

        match dec {
            AirPlayEldDecoder::DirectLibavcodec { decoder, pcm_buf } => {
                match decoder.decode_au_f32(au, pcm_buf) {
                    Ok((out_rate, out_ch)) if !pcm_buf.is_empty() => {
                        if let Ok(mut sink) = self.sink.lock() {
                            sink.push_pcm(pcm_buf, out_rate, out_ch as usize);
                        }
                    }
                    Ok(_) => {}
                    Err(e) => {
                        if self.raw_packets <= 5 {
                            warn!(
                                "AirPlay AAC-ELD decode warning on packet #{}: {e}",
                                self.raw_packets
                            );
                        }
                    }
                }
            }
            AirPlayEldDecoder::ExternalFfmpeg(pipe) => {
                pipe.write_au(au);
            }
        }
    }

    fn audio_flush(&mut self) {
        if let Ok(sink) = self.sink.lock() {
            sink.flush();
        }
    }
}

enum DecodeMsg {
    AvcC(Vec<u8>),
    HvcC(Vec<u8>),
    Payload { raw: Vec<u8>, timestamp: u64 },
}

struct IdockAirPlayVideoHandler {
    frame_tx: Option<watch::Sender<Option<VideoFrame>>>,
    telemetry: Option<TelemetryTracker>,
}

impl VideoHandler for IdockAirPlayVideoHandler {
    fn video_init(&self) -> Box<dyn VideoSession> {
        info!("AirPlay screen mirroring video session started");
        let (tx, rx) = mpsc::sync_channel::<DecodeMsg>(24);
        let frame_tx = self.frame_tx.clone();
        let telemetry = self.telemetry.clone();

        std::thread::Builder::new()
            .name("idock-airplay-wmf".into())
            .spawn(move || {
                run_airplay_decoder_loop(rx, frame_tx, telemetry);
            })
            .ok();

        Box::new(IdockAirPlayVideoSession { tx })
    }
}

struct IdockAirPlayVideoSession {
    tx: SyncSender<DecodeMsg>,
}

impl VideoSession for IdockAirPlayVideoSession {
    fn on_video(&mut self, packet: VideoPacket) {
        let msg = match packet.kind {
            PacketKind::AvcC => DecodeMsg::AvcC(packet.payload.to_vec()),
            PacketKind::HvcC => DecodeMsg::HvcC(packet.payload.to_vec()),
            PacketKind::Payload => DecodeMsg::Payload {
                raw: packet.payload.to_vec(),
                timestamp: packet.timestamp,
            },
            _ => return,
        };
        if let Err(mpsc::TrySendError::Full(_)) = self.tx.try_send(msg) {
            debug!("AirPlay decode queue full; dropping frame to preserve low latency");
        }
    }

    fn on_video_end(&mut self) {
        info!("AirPlay screen mirroring video session ended");
    }
}

enum ActiveDecoder {
    H264(WmfVideoDecoder),
    Hevc(WmfVideoDecoder),
}

fn run_airplay_decoder_loop(
    rx: mpsc::Receiver<DecodeMsg>,
    frame_tx: Option<watch::Sender<Option<VideoFrame>>>,
    telemetry: Option<TelemetryTracker>,
) {
    let mut decoder: Option<ActiveDecoder> = None;
    let mut param_sets: Vec<u8> = Vec::new();
    let mut seq = 0u64;
    let mut pts_100ns: i64 = 0;
    let mut logged_first = false;

    if let Some(tel) = &telemetry {
        tel.set_state(SessionState::Streaming);
    }

    while let Ok(msg) = rx.recv() {
        match msg {
            DecodeMsg::AvcC(cfg) => {
                let sps_pps = parse_avcc_sps_pps(&cfg);
                info!(
                    "AirPlay received H.264 AvcC config ({} bytes -> {} bytes Annex-B)",
                    cfg.len(),
                    sps_pps.len()
                );
                if !sps_pps.is_empty() {
                    param_sets = sps_pps;
                }
                match WmfVideoDecoder::new_codec_detailed(WmfCodec::H264, 1170, 2532) {
                    Ok((mut d, _)) => {
                        if !param_sets.is_empty() {
                            let _ = d.decode_annex_b(&param_sets, pts_100ns);
                        }
                        decoder = Some(ActiveDecoder::H264(d));
                    }
                    Err(e) => {
                        let msg = format!(
                            "[CAPABILITY:{}] AirPlay H.264 decoder init failed: {e}",
                            e.reason_code()
                        );
                        warn!("{msg}");
                        if let Some(tel) = &telemetry {
                            tel.record_error(msg);
                            tel.set_state(SessionState::Error);
                        }
                    }
                }
            }
            DecodeMsg::HvcC(cfg) => {
                let vps_sps_pps = parse_hvcc_vps_sps_pps(&cfg);
                info!(
                    "AirPlay received HEVC HvcC config ({} bytes -> {} bytes Annex-B)",
                    cfg.len(),
                    vps_sps_pps.len()
                );
                if !vps_sps_pps.is_empty() {
                    param_sets = vps_sps_pps;
                }
                match WmfVideoDecoder::new_codec_detailed(WmfCodec::Hevc, 1170, 2532) {
                    Ok((mut d, _)) => {
                        if !param_sets.is_empty() {
                            let _ = d.decode_annex_b(&param_sets, pts_100ns);
                        }
                        decoder = Some(ActiveDecoder::Hevc(d));
                    }
                    Err(e) => {
                        let msg = format!(
                            "[CAPABILITY:{}] AirPlay HEVC decoder init failed: {e}",
                            e.reason_code()
                        );
                        warn!("{msg}");
                        if let Some(tel) = &telemetry {
                            tel.record_error(msg);
                            tel.set_state(SessionState::Error);
                        }
                    }
                }
            }
            DecodeMsg::Payload { raw, timestamp } => {
                // Only decode once codec config (AvcC/HvcC) has established the active decoder (ADR-02 / F10)
                let Some(active) = decoder.as_mut() else {
                    debug!("AirPlay payload received before AvcC/HvcC codec config; waiting for parameter sets");
                    continue;
                };

                let annex_b = avcc_to_annex_b(&raw);
                if annex_b.is_empty() {
                    continue;
                }

                // Prepend SPS/PPS before IDR keyframes so WMF always locks cleanly
                let is_idr = match active {
                    ActiveDecoder::H264(_) => {
                        annex_b.get(4).map(|b| (b & 0x1F) == 5).unwrap_or(false)
                    }
                    ActiveDecoder::Hevc(_) => annex_b
                        .get(4)
                        .map(|b| {
                            let t = (b >> 1) & 0x3F;
                            t == 19 || t == 20 || t == 21
                        })
                        .unwrap_or(false),
                };

                let input_buf = if is_idr && !param_sets.is_empty() {
                    let mut buf = Vec::with_capacity(param_sets.len() + annex_b.len());
                    buf.extend_from_slice(&param_sets);
                    buf.extend_from_slice(&annex_b);
                    buf
                } else {
                    annex_b
                };

                pts_100ns += 166_667;
                let (provenance, src_ts_opt) = if timestamp != 0 {
                    (
                        idock_core::TimestampProvenance::SourceTicks {
                            clock_hz: 1_000_000_000,
                        },
                        Some(timestamp as i64),
                    )
                } else {
                    (idock_core::TimestampProvenance::Synthetic, None)
                };
                if let Some(tel) = &telemetry {
                    tel.set_timestamp_provenance(provenance);
                    tel.record_ingress();
                }
                let t0 = Instant::now();
                let decoded = match active {
                    ActiveDecoder::H264(d) => d.decode_annex_b(&input_buf, pts_100ns),
                    ActiveDecoder::Hevc(d) => d.decode_annex_b(&input_buf, pts_100ns),
                };

                match decoded {
                    Ok(Some(nv12)) => {
                        seq += 1;
                        let decoded_at = Instant::now();
                        let dec_ms = decoded_at.duration_since(t0).as_secs_f32() * 1000.0;
                        if !logged_first {
                            logged_first = true;
                            info!(
                                "AirPlay first live frame decoded: {}x{} ({:.1}ms, gpu_surface={})",
                                nv12.width, nv12.height, dec_ms, nv12.from_gpu_surface
                            );
                        }
                        if let Some(tel) = &telemetry {
                            tel.record_frame(nv12.width, nv12.height, raw.len(), dec_ms);
                        }
                        if let Some(tx) = &frame_tx {
                            let _ = tx.send(Some(VideoFrame {
                                width: nv12.width,
                                height: nv12.height,
                                format: PixelFormat::Nv12,
                                data: nv12.nv12_data,
                                pts_us: if timestamp != 0 {
                                    timestamp / 1000
                                } else {
                                    (pts_100ns / 10) as u64
                                },
                                frame_seq: seq,
                                meta: idock_core::FrameMeta {
                                    id: idock_core::MediaId::new(0, seq),
                                    pts_provenance: provenance,
                                    source_timestamp: src_ts_opt,
                                    ingress_at: Some(t0),
                                    decoded_at: Some(decoded_at),
                                    is_keyframe: is_idr,
                                },
                            }));
                        }
                    }
                    Ok(None) => {}
                    Err(e) => debug!("AirPlay WMF decode warning: {e}"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_standard_airplay_aac_eld_asc() {
        assert_eq!(airplay_aac_eld_asc(44_100, 2), [0xF8, 0xE8, 0x50, 0x00]);
        assert_eq!(airplay_aac_eld_asc(48_000, 2), [0xF8, 0xE6, 0x50, 0x00]);
    }

    #[test]
    fn converts_avcc_nals_to_annex_b() {
        let avcc = [
            0x00, 0x00, 0x00, 0x03, 0x67, 0x42, 0x00, 0x00, 0x00, 0x00, 0x02, 0x68, 0xCE,
        ];
        let annex = avcc_to_annex_b(&avcc);
        assert_eq!(
            annex,
            vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0, 0, 0, 1, 0x68, 0xCE]
        );
    }

    #[test]
    fn derives_deterministic_aes_mirror_key() {
        let fp_key = [0x11u8; 16];
        let (k1, iv1) = derive_mirror_aes_key_iv(&fp_key, 12345);
        let (k2, iv2) = derive_mirror_aes_key_iv(&fp_key, 12345);
        assert_eq!(k1, k2);
        assert_eq!(iv1, iv2);
        assert_ne!(k1, iv1);
    }

    #[test]
    fn airplay_mdns_advertises_ios27_video_txt_records() {
        let server = RaopServer::builder()
            .name("iDock Desktop")
            .hwaddr(parse_mac_bytes("58:55:CA:1A:E2:88"))
            .port(7000)
            .video_handler(Arc::new(IdockAirPlayVideoHandler {
                frame_tx: None,
                telemetry: None,
            }))
            .build(Arc::new(SilentAudioHandler))
            .expect("shairplay server should build cleanly");
        let svc = server.service_info();
        assert_eq!(svc.airplay_name, "iDock Desktop");
        let has_ap = |k: &str| {
            svc.airplay_txt
                .iter()
                .any(|(key, val)| key == k && !val.is_empty())
        };
        let has_raop = |k: &str| {
            svc.raop_txt
                .iter()
                .any(|(key, val)| key == k && !val.is_empty())
        };
        assert!(has_ap("pk"), "missing Ed25519 pk in _airplay._tcp TXT");
        assert!(has_ap("pi"), "missing pairing UUID pi in _airplay._tcp TXT");
        assert!(has_ap("features"), "missing features in _airplay._tcp TXT");
        assert!(has_ap("flags"), "missing flags in _airplay._tcp TXT");
        assert!(has_ap("srcvers"), "missing srcvers in _airplay._tcp TXT");
        assert!(has_raop("ft"), "missing ft in _raop._tcp TXT");
        assert!(has_raop("sf"), "missing sf in _raop._tcp TXT");
        assert!(has_raop("pk"), "missing pk in _raop._tcp TXT");
    }
}
