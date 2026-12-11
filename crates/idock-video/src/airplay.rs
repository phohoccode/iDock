use crate::audio::AudioOutput;
use crate::wmf::{WmfCodec, WmfVideoDecoder};
use idock_core::{IdockError, PixelFormat, Result, SessionState, TelemetryTracker, VideoFrame};
use sha2::{Digest, Sha512};
use shairplay::{
    AudioFormat, AudioHandler, AudioSession, PacketKind, RaopServer, VideoHandler, VideoPacket,
    VideoSession,
};
use std::sync::mpsc::{self, SyncSender};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::watch;
use tracing::{debug, info, warn};

#[derive(Debug, Clone)]
pub struct AirPlayConfig {
    pub display_name: String,
    pub device_id: String,
    pub rtsp_port: u16,
    pub mirror_port: u16,
    /// Opt-in AirPlay PCM audio output via lock-free WASAPI engine (disabled by default;
    /// public AirPlay redistribution remains under F25 compliance HOLD).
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
            enable_audio: false,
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
}

impl AirPlayReceiver {
    pub fn new(config: AirPlayConfig) -> Self {
        Self {
            config,
            frame_tx: None,
            telemetry: None,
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

    pub async fn run(self, mut shutdown: watch::Receiver<bool>) -> Result<()> {
        let mac = parse_mac_bytes(&self.config.device_id);
        let audio_handler: Arc<dyn AudioHandler> = if self.config.enable_audio {
            Arc::new(IdockAirPlayAudioHandler {
                telemetry: self.telemetry.clone(),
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

struct IdockAirPlayAudioHandler {
    telemetry: Option<TelemetryTracker>,
}

impl AudioHandler for IdockAirPlayAudioHandler {
    fn audio_init(&self, format: AudioFormat) -> Box<dyn AudioSession> {
        info!(
            "AirPlay PCM audio session started ({}Hz, {}ch, {}bit {:?})",
            format.sample_rate, format.channels, format.bits, format.codec
        );
        match AudioOutput::open() {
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
                Box::new(IdockAirPlayAudioSession {
                    output,
                    src_rate: format.sample_rate,
                    src_channels: format.channels as usize,
                    telemetry: self.telemetry.clone(),
                    packets: 0,
                })
            }
            Err(e) => {
                warn!("AirPlay audio output unavailable ({e}); continuing video-only cleanly");
                if let Some(tel) = &self.telemetry {
                    tel.set_audio_status("degraded_video_only", 0, 0, 0.0, 0);
                }
                Box::new(SilentAudioSession)
            }
        }
    }
}

struct IdockAirPlayAudioSession {
    output: AudioOutput,
    src_rate: u32,
    src_channels: usize,
    telemetry: Option<TelemetryTracker>,
    packets: u64,
}

impl AudioSession for IdockAirPlayAudioSession {
    fn audio_process(&mut self, samples: &[f32]) {
        self.output
            .push_pcm_f32(samples, self.src_rate, self.src_channels);
        self.packets = self.packets.wrapping_add(1);
        if self.packets.is_multiple_of(64) {
            if let Some(tel) = &self.telemetry {
                let st = self.output.stats();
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

    fn audio_flush(&mut self) {
        self.output.flush();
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
