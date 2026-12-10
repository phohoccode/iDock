use crate::wmf::WmfH264Decoder;
use aes::cipher::{KeyIvInit, StreamCipher};
use idock_core::{
    IdockError, PixelFormat, Result, SessionState, TelemetryTracker, VideoFrame,
};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use sha2::{Digest, Sha512};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{debug, info, warn};

type Aes128Ctr = ctr::Ctr128BE<aes::Aes128>;

#[derive(Debug, Clone)]
pub struct AirPlayConfig {
    pub display_name: String,
    pub device_id: String,
    pub rtsp_port: u16,
    pub mirror_port: u16,
}

impl Default for AirPlayConfig {
    fn default() -> Self {
        Self {
            display_name: "iDock Desktop".to_string(),
            device_id: "58:55:CA:1A:E2:88".to_string(),
            rtsp_port: 7000,
            mirror_port: 7100,
        }
    }
}

/// Converts AirPlay AVCC length-prefixed NAL units (`[u32_be len][nal]...`) into standard
/// Annex-B start-code NAL units (`00 00 00 01 [nal]...`) expected by Windows Media Foundation.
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

/// Parses an AirPlay AVCDecoderConfigurationRecord (payload type 1) into Annex-B SPS + PPS NAL units.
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

/// Derives the AirPlay Mirroring AES-128-CTR key and IV from the FairPlay AES key & stream ID.
pub fn derive_mirror_aes_key_iv(fairplay_key: &[u8; 16], stream_conn_id: u64) -> ([u8; 16], [u8; 16]) {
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

/// Local AirPlay Mirroring Receiver (`_airplay._tcp` + `_raop._tcp` mDNS advertiser,
/// RTSP control server, and TCP port-7100 H.264 Mirroring Stream receiver wired to
/// Windows Media Foundation hardware NV12 decoding).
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
        let mdns = ServiceDaemon::new()
            .map_err(|e| IdockError::Video(format!("mDNS daemon failed: {e}")))?;

        let hostname = format!(
            "{}.local.",
            self.config
                .display_name
                .replace(' ', "-")
                .to_ascii_lowercase()
        );

        // 1. Advertise _airplay._tcp
        let mut airplay_props = HashMap::new();
        airplay_props.insert("deviceid".to_string(), self.config.device_id.clone());
        airplay_props.insert("features".to_string(), "0x5A7FFFF7,0x1E".to_string());
        airplay_props.insert("flags".to_string(), "0x244".to_string());
        airplay_props.insert("model".to_string(), "AppleTV3,2".to_string());
        airplay_props.insert("srcvers".to_string(), "220.68".to_string());
        airplay_props.insert("vv".to_string(), "2".to_string());

        let airplay_svc = ServiceInfo::new(
            "_airplay._tcp.local.",
            &self.config.display_name,
            &hostname,
            "",
            self.config.rtsp_port,
            Some(airplay_props),
        )
        .map_err(|e| IdockError::Video(format!("mDNS _airplay._tcp build failed: {e}")))?
        .enable_addr_auto();
        mdns.register(airplay_svc)
            .map_err(|e| IdockError::Video(format!("mDNS register _airplay failed: {e}")))?;

        // 2. Advertise _raop._tcp (required by iOS Screen Mirroring discovery)
        let mac_clean = self.config.device_id.replace(':', "");
        let raop_name = format!("{mac_clean}@{}", self.config.display_name);
        let mut raop_props = HashMap::new();
        raop_props.insert("ch".into(), "2".into());
        raop_props.insert("cn".into(), "0,1,2,3".into());
        raop_props.insert("et".into(), "0,3,5".into());
        raop_props.insert("md".into(), "0,1,2".into());
        raop_props.insert("sr".into(), "44100".into());
        raop_props.insert("ss".into(), "16".into());
        raop_props.insert("tp".into(), "UDP".into());
        raop_props.insert("vs".into(), "220.68".into());
        raop_props.insert("am".into(), "AppleTV3,2".into());

        if let Ok(raop_svc) = ServiceInfo::new(
            "_raop._tcp.local.",
            &raop_name,
            &hostname,
            "",
            self.config.rtsp_port,
            Some(raop_props),
        ) {
            let _ = mdns.register(raop_svc.enable_addr_auto());
        }

        let rtsp_listener = TcpListener::bind(("0.0.0.0", self.config.rtsp_port)).await?;
        let mirror_listener = TcpListener::bind(("0.0.0.0", self.config.mirror_port)).await?;

        info!(
            "AirPlay receiver '{}' live on RTSP:{} & Mirror-H264:{}",
            self.config.display_name, self.config.rtsp_port, self.config.mirror_port
        );

        let mirror_port = self.config.mirror_port;
        let device_id = self.config.device_id.clone();

        loop {
            tokio::select! {
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        break;
                    }
                }
                accepted = rtsp_listener.accept() => {
                    if let Ok((stream, peer)) = accepted {
                        let _ = stream.set_nodelay(true);
                        let dev_id = device_id.clone();
                        info!("AirPlay RTSP client connected from {peer}");
                        tokio::spawn(handle_rtsp_client(stream, dev_id, mirror_port));
                    }
                }
                mirror_conn = mirror_listener.accept() => {
                    if let Ok((stream, peer)) = mirror_conn {
                        let _ = stream.set_nodelay(true);
                        info!("AirPlay H.264 mirror stream connected from {peer}");
                        if let Some(tx) = self.frame_tx.clone() {
                            let tel = self.telemetry.clone();
                            tokio::spawn(handle_mirror_h264_stream(stream, tx, tel, None));
                        }
                    }
                }
            }
        }

        let _ = mdns.shutdown();
        Ok(())
    }
}

async fn handle_rtsp_client(mut stream: TcpStream, device_id: String, mirror_port: u16) {
    let mut buf = [0u8; 8192];
    loop {
        match stream.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let cseq = extract_header(&req, "CSeq").unwrap_or("1");
                debug!("AirPlay RTSP <- {first_line} (CSeq {cseq})");

                let resp_bytes = if first_line.starts_with("GET /info") {
                    let bplist = build_airplay_info_bplist(&device_id);
                    let mut out = format!(
                        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nContent-Type: application/x-apple-binary-plist\r\nContent-Length: {}\r\nServer: AirTunes/220.68\r\n\r\n",
                        bplist.len()
                    )
                    .into_bytes();
                    out.extend_from_slice(&bplist);
                    out
                } else if first_line.starts_with("SETUP") {
                    let bplist = build_setup_response_bplist(mirror_port);
                    let mut out = format!(
                        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nContent-Type: application/x-apple-binary-plist\r\nContent-Length: {}\r\nServer: AirTunes/220.68\r\n\r\n",
                        bplist.len()
                    )
                    .into_bytes();
                    out.extend_from_slice(&bplist);
                    out
                } else if first_line.starts_with("OPTIONS") {
                    format!(
                        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nPublic: ANNOUNCE, SETUP, RECORD, PAUSE, FLUSH, TEARDOWN, OPTIONS, GET_PARAMETER, SET_PARAMETER\r\nServer: AirTunes/220.68\r\n\r\n"
                    )
                    .into_bytes()
                } else if first_line.starts_with("TEARDOWN") {
                    let _ = stream
                        .write_all(format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\n\r\n").as_bytes())
                        .await;
                    break;
                } else {
                    format!(
                        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nServer: AirTunes/220.68\r\n\r\n"
                    )
                    .into_bytes()
                };

                if stream.write_all(&resp_bytes).await.is_err() {
                    break;
                }
            }
            Err(e) => {
                warn!("AirPlay RTSP read error: {e}");
                break;
            }
        }
    }
}

/// Reads AirPlay 128-byte-framed H.264 mirror packets, optionally decrypts AES-128-CTR,
/// converts AVCC -> Annex-B, decodes via Windows Media Foundation H.264 MFT into NV12,
/// and pushes frames directly to the GPU renderer.
async fn handle_mirror_h264_stream(
    mut stream: TcpStream,
    tx: watch::Sender<Option<VideoFrame>>,
    telemetry: Option<TelemetryTracker>,
    aes_key_iv: Option<([u8; 16], [u8; 16])>,
) {
    let mut decoder = match WmfH264Decoder::new(1170, 2532) {
        Ok(d) => d,
        Err(e) => {
            warn!("Could not initialize WMF H.264 decoder for AirPlay stream: {e}");
            return;
        }
    };

    let mut cipher = aes_key_iv.map(|(k, iv)| Aes128Ctr::new((&k).into(), (&iv).into()));
    let mut header = [0u8; 128];
    let mut seq: u64 = 0;
    let started = Instant::now();

    if let Some(t) = &telemetry {
        t.set_state(SessionState::Streaming);
    }

    loop {
        if stream.read_exact(&mut header).await.is_err() {
            break;
        }
        let payload_len =
            u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let payload_type = u16::from_le_bytes([header[4], header[5]]);
        if payload_len == 0 || payload_len > 16 * 1024 * 1024 {
            continue;
        }

        let mut payload = vec![0u8; payload_len];
        if stream.read_exact(&mut payload).await.is_err() {
            break;
        }

        let annex_b = match payload_type {
            1 => parse_avcc_sps_pps(&payload),
            0 => {
                if let Some(c) = cipher.as_mut() {
                    c.apply_keystream(&mut payload);
                }
                avcc_to_annex_b(&payload)
            }
            _ => continue,
        };

        let t0 = Instant::now();
        let pts_100ns = (started.elapsed().as_nanos() / 100) as i64;
        match decoder.decode_annex_b(&annex_b, pts_100ns) {
            Ok(Some(decoded)) => {
                let dec_ms = t0.elapsed().as_secs_f32() * 1000.0;
                seq += 1;
                if let Some(t) = &telemetry {
                    t.record_frame(decoded.width, decoded.height, payload_len, dec_ms);
                }
                let frame = VideoFrame {
                    width: decoded.width,
                    height: decoded.height,
                    format: PixelFormat::Nv12,
                    pts_us: started.elapsed().as_micros() as u64,
                    frame_seq: seq,
                    data: Arc::new(decoded.nv12_data),
                };
                let _ = tx.send(Some(frame));
            }
            Ok(None) => {}
            Err(e) => {
                debug!("WMF decode packet skipped: {e}");
            }
        }
    }
}

fn build_airplay_info_bplist(device_id: &str) -> Vec<u8> {
    let mut dict = plist::Dictionary::new();
    dict.insert("deviceID".into(), plist::Value::String(device_id.into()));
    dict.insert("features".into(), plist::Value::Integer(0x5A7FFFF7u64.into()));
    dict.insert("model".into(), plist::Value::String("AppleTV3,2".into()));
    dict.insert("sourceVersion".into(), plist::Value::String("220.68".into()));
    dict.insert("statusFlags".into(), plist::Value::Integer(0x244u64.into()));

    let mut display = plist::Dictionary::new();
    display.insert("width".into(), plist::Value::Integer(1920u64.into()));
    display.insert("height".into(), plist::Value::Integer(1080u64.into()));
    display.insert("refreshRate".into(), plist::Value::Real(60.0));
    display.insert("maxFPS".into(), plist::Value::Integer(60u64.into()));
    dict.insert(
        "displays".into(),
        plist::Value::Array(vec![plist::Value::Dictionary(display)]),
    );

    let mut out = Vec::new();
    let _ = plist::to_writer_binary(&mut out, &plist::Value::Dictionary(dict));
    out
}

fn build_setup_response_bplist(mirror_port: u16) -> Vec<u8> {
    let mut stream_dict = plist::Dictionary::new();
    stream_dict.insert("type".into(), plist::Value::Integer(110u64.into()));
    stream_dict.insert("dataPort".into(), plist::Value::Integer((mirror_port as u64).into()));

    let mut root = plist::Dictionary::new();
    root.insert(
        "streams".into(),
        plist::Value::Array(vec![plist::Value::Dictionary(stream_dict)]),
    );
    let mut out = Vec::new();
    let _ = plist::to_writer_binary(&mut out, &plist::Value::Dictionary(root));
    out
}

fn extract_header<'a>(req: &'a str, name: &str) -> Option<&'a str> {
    for line in req.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case(name) {
                return Some(v.trim());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_avcc_nals_to_annex_b() {
        let avcc = [0, 0, 0, 3, 0x65, 0x88, 0x84, 0, 0, 0, 2, 0x61, 0x9A];
        let annex = avcc_to_annex_b(&avcc);
        assert_eq!(
            annex,
            vec![0, 0, 0, 1, 0x65, 0x88, 0x84, 0, 0, 0, 1, 0x61, 0x9A]
        );
    }

    #[test]
    fn derives_deterministic_aes_mirror_key() {
        let fp = [0x42u8; 16];
        let (k1, iv1) = derive_mirror_aes_key_iv(&fp, 123456);
        let (k2, iv2) = derive_mirror_aes_key_iv(&fp, 123456);
        assert_eq!(k1, k2);
        assert_eq!(iv1, iv2);
        assert_ne!(k1, iv1);
    }
}
