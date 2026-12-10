use crate::inspect::make_usbmuxd_provider;
use async_trait::async_trait;
use idock_core::{
    HardwareButton, IdockError, InputBackend, Point, Result, ScreenSize, TelemetryTracker,
};
use idevice::services::core_device::display_stream::{
    build_keyframe_request, build_liveness, build_screen_audio_offer, build_screen_video_offer,
    build_start_audio_parameters, build_start_video_parameters, is_rtcp, CallInfoBlob,
    DisplayServiceClient, HevcDepacketizer, ReportBlock, RtpPacket, SenderReport,
};
use idevice::services::core_device::hid::{
    ButtonState, IndigoHidClient, TouchscreenContact, UniversalHidServiceClient,
};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::rsd::RsdHandshake;
use idevice::{IdeviceService, ReadWrite, RsdService};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch, Mutex};
use tracing::{debug, info, warn};

/// Zero-WDA Native CoreDevice Input Backend (`dtuhidd` via `UniversalHidServiceClient` +
/// `IndigoHidClient`). Automatically authenticated by the active `DisplayServiceClient` stream!
pub struct CoreDeviceInputBackend {
    screen_size: ScreenSize,
    uhid: Mutex<UniversalHidServiceClient<Box<dyn ReadWrite>>>,
    indigo: Mutex<Option<IndigoHidClient<Box<dyn ReadWrite>>>>,
    telemetry: TelemetryTracker,
}

impl CoreDeviceInputBackend {
    /// Converts logical screen coordinates `(0..width, 0..height)` into `mainTouchscreen`'s
    /// normalized 16-bit HID digitizer coordinate space `(0..65535, 0..65535)`.
    fn to_hid_xy(&self, point: Point) -> (u16, u16) {
        let nx = (point.x / self.screen_size.width.max(1) as f64).clamp(0.0, 1.0);
        let ny = (point.y / self.screen_size.height.max(1) as f64).clamp(0.0, 1.0);
        ((nx * 65535.0).round() as u16, (ny * 65535.0).round() as u16)
    }
}

#[async_trait]
impl InputBackend for CoreDeviceInputBackend {
    fn backend_name(&self) -> &'static str {
        "CoreDevice Native HID (Zero-WDA)"
    }

    async fn connect(&self) -> Result<()> {
        Ok(())
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(true)
    }

    async fn screen_size(&self) -> Result<ScreenSize> {
        Ok(self.screen_size)
    }

    async fn tap(&self, point: Point) -> Result<()> {
        let t0 = Instant::now();
        let (x, y) = self.to_hid_xy(point);
        debug!(
            "CoreDevice HID tap logical=({:.1},{:.1}) -> hid16=({x},{y})",
            point.x, point.y
        );
        let mut uhid = self.uhid.lock().await;
        uhid.tap(x, y)
            .await
            .map_err(|e| IdockError::Input(format!("CoreDevice HID tap: {e}")))?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()> {
        let t0 = Instant::now();
        let (x1, y1) = self.to_hid_xy(from);
        let (x2, y2) = self.to_hid_xy(to);
        let steps = ((duration_ms / 16).clamp(6, 30)) as u32;
        let delay = (duration_ms / steps as u64).clamp(6, 25);
        debug!(
            "CoreDevice HID drag hid16=({x1},{y1})->({x2},{y2}) steps={steps} delay={delay}ms"
        );

        let mut uhid = self.uhid.lock().await;
        uhid.drag(x1, y1, x2, y2, steps, delay)
            .await
            .map_err(|e| IdockError::Input(format!("CoreDevice HID drag: {e}")))?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    async fn pinch(&self, center: Point, scale: f64, _velocity: f64) -> Result<()> {
        let t0 = Instant::now();
        let start_off = 55.0_f64;
        let end_off = (start_off * scale).clamp(15.0, 180.0);
        let steps = 10u32;

        let mut uhid = self.uhid.lock().await;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let off = start_off + (end_off - start_off) * t;
            let (x1, y1) = self.to_hid_xy(Point::new(center.x - off, center.y));
            let (x2, y2) = self.to_hid_xy(Point::new(center.x + off, center.y));
            let c1 = TouchscreenContact {
                identity: 0,
                touching: true,
                x: x1,
                y: y1,
            };
            let c2 = TouchscreenContact {
                identity: 1,
                touching: true,
                x: x2,
                y: y2,
            };
            uhid.send_multitouch(&[c1, c2], None)
                .await
                .map_err(|e| IdockError::Input(format!("CoreDevice HID pinch: {e}")))?;
            tokio::time::sleep(Duration::from_millis(14)).await;
        }
        let (rx1, ry1) = self.to_hid_xy(Point::new(center.x - end_off, center.y));
        let (rx2, ry2) = self.to_hid_xy(Point::new(center.x + end_off, center.y));
        let release = [
            TouchscreenContact {
                identity: 0,
                touching: false,
                x: rx1,
                y: ry1,
            },
            TouchscreenContact {
                identity: 1,
                touching: false,
                x: rx2,
                y: ry2,
            },
        ];
        uhid.send_multitouch(&release, None)
            .await
            .map_err(|e| IdockError::Input(format!("CoreDevice HID pinch release: {e}")))?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        let mut indigo_guard = self.indigo.lock().await;
        let Some(indigo) = indigo_guard.as_mut() else {
            return Err(IdockError::Input("IndigoHidClient not connected".into()));
        };

        for ch in text.chars() {
            if let Some((usage, shift)) = char_to_hid_usage(ch) {
                if shift {
                    let _ = indigo.send_keyboard(0xE1, ButtonState::Down).await;
                }
                let _ = indigo.send_keyboard(usage as u64, ButtonState::Down).await;
                tokio::time::sleep(Duration::from_millis(8)).await;
                let _ = indigo.send_keyboard(usage as u64, ButtonState::Up).await;
                if shift {
                    let _ = indigo.send_keyboard(0xE1, ButtonState::Up).await;
                }
            }
        }
        Ok(())
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()> {
        let mut indigo_guard = self.indigo.lock().await;
        let Some(indigo) = indigo_guard.as_mut() else {
            return Err(IdockError::Input("IndigoHidClient not connected".into()));
        };
        // Consumer Page 0x0C: Menu/Home = 0x40, VolUp = 0xE9, VolDown = 0xEA, Power = 0x30
        let (page, code) = match button {
            HardwareButton::Home => (0x0Cu64, 0x40u64),
            HardwareButton::VolumeUp => (0x0Cu64, 0xE9u64),
            HardwareButton::VolumeDown => (0x0Cu64, 0xEAu64),
            HardwareButton::Lock => (0x0Cu64, 0x30u64),
        };
        indigo
            .send_button(page, code, ButtonState::Down)
            .await
            .map_err(|e| IdockError::Input(format!("HID button down: {e}")))?;
        tokio::time::sleep(Duration::from_millis(40)).await;
        indigo
            .send_button(page, code, ButtonState::Up)
            .await
            .map_err(|e| IdockError::Input(format!("HID button up: {e}")))?;
        Ok(())
    }

    async fn get_clipboard(&self) -> Result<String> {
        Ok(String::new())
    }

    async fn set_clipboard(&self, _text: &str) -> Result<()> {
        Ok(())
    }
}

/// Active Zero-WDA Native CoreDevice Display + HID session.
pub struct CoreDeviceMirrorSession {
    pub screen_size: ScreenSize,
    pub input: Arc<CoreDeviceInputBackend>,
    pub hevc_rx: mpsc::Receiver<Vec<u8>>,
    pub stop_tx: watch::Sender<bool>,
}

/// Starts a Zero-WDA Native CoreDevice session (`com.apple.coredevice.displayservice` RTP/HEVC
/// stream + `dtuhidd` touchscreen/keyboard/button HID) over the userspace `CoreDeviceProxy` tunnel.
pub async fn start_coredevice_mirror_session(
    usbmuxd_addr: &str,
    udid: &str,
    device_id: u32,
    telemetry: TelemetryTracker,
) -> Result<CoreDeviceMirrorSession> {
    let provider = make_usbmuxd_provider(usbmuxd_addr, udid, device_id)?;
    let cdp = CoreDeviceProxy::connect(provider.as_ref())
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::proxy".into(),
            message: e.to_string(),
        })?;
    let rsd_port = cdp.tunnel_info().server_rsd_port;
    let mut handle = cdp
        .create_software_tunnel()
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::tunnel".into(),
            message: e.to_string(),
        })?
        .to_async_handle();

    let rsd_stream = handle
        .connect(rsd_port)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::rsd_connect".into(),
            message: e.to_string(),
        })?;
    let mut handshake = RsdHandshake::new(rsd_stream)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::rsd_handshake".into(),
            message: e.to_string(),
        })?;

    let mut display_client = DisplayServiceClient::connect_rsd(&mut handle, &mut handshake)
        .await
        .map_err(|e| IdockError::Video(format!("DisplayServiceClient connect failed: {e}")))?;

    // Query display dimensions (logical touch space)
    let support = display_client.get_media_support_info().await.ok();
    let screen_size = support
        .as_ref()
        .and_then(extract_display_logical_size)
        .unwrap_or(ScreenSize::new(393, 852));
    info!(
        "CoreDevice DisplayService connected (logical screen {}x{})",
        screen_size.width, screen_size.height
    );

    // Stop any stale leftover session cleanly
    let _ = display_client.stop_media_stream().await;

    let host_ip = handle.host_ip().to_string();
    let peer_ip = handle.peer_ip().to_string();

    let audio_udp = handle
        .bind_udp(0)
        .await
        .map_err(|e| IdockError::Video(format!("bind audio UDP: {e}")))?;
    let video_udp = handle
        .bind_udp(0)
        .await
        .map_err(|e| IdockError::Video(format!("bind video UDP: {e}")))?;

    let client_session_id = uuid::Uuid::new_v4();
    let call_info = CallInfoBlob {
        call_id: 1,
        client_version: 1,
        device_type: "Mac".into(),
        framework_version: "2200.1".into(),
        os_version: "15.0".into(),
        device_name: Some("iDock Desktop".into()),
        audio_device_uid: None,
    };

    // 1. Start audio session first (required by AVConference to establish CoreDevice screen session)
    let audio_call_id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let audio_offer = build_screen_audio_offer(&audio_call_id, &call_info)
        .map_err(|e| IdockError::Video(format!("audio offer: {e}")))?;
    let audio_params = build_start_audio_parameters(
        &host_ip,
        audio_udp.local_port(),
        &peer_ip,
        0,
        audio_offer,
        0xFFFF,
        client_session_id,
    );
    match display_client.start_media_stream(audio_params).await {
        Ok(resp) => debug!("CoreDevice audio stream started: {resp:?}"),
        Err(e) => warn!("CoreDevice audio stream setup warning (continuing to video): {e}"),
    }

    // 2. Start video stream (HEVC plaintext RTP -> video_udp)
    let our_ssrc: u32 = 0x1D0C_0001;
    let video_call_id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let video_offer = build_screen_video_offer(&video_call_id, &call_info, our_ssrc)
        .map_err(|e| IdockError::Video(format!("video offer: {e}")))?;
    let video_params = build_start_video_parameters(
        &host_ip,
        video_udp.local_port(),
        &peer_ip,
        0,
        video_offer,
        0xFFFF,
        1,
        client_session_id,
    );
    let video_resp = display_client
        .start_media_stream(video_params)
        .await
        .map_err(|e| IdockError::Video(format!("CoreDevice start_media_stream(video) failed: {e}")))?;
    info!(
        "CoreDevice HEVC video stream active on tunnel UDP port {}",
        video_udp.local_port()
    );
    let initial_peer_port = extract_sender_port(&video_resp);

    // 3. Connect authenticated HID channels (`UniversalHidServiceClient` + `IndigoHidClient`)
    let mut uhid = UniversalHidServiceClient::connect_rsd(&mut handle, &mut handshake)
        .await
        .map_err(|e| IdockError::Input(format!("UniversalHidServiceClient connect failed: {e}")))?;

    match uhid.list_connected_services().await {
        Ok(surfaces) => {
            info!("CoreDevice HID connected surfaces ({}): {:?}", surfaces.len(), surfaces);
        }
        Err(e) => {
            warn!("Could not list CoreDevice HID surfaces: {e}");
        }
    }

    let indigo = IndigoHidClient::connect_rsd(&mut handle, &mut handshake)
        .await
        .ok();
    info!(
        "CoreDevice Native HID authenticated (uhid=OK, indigo={})",
        indigo.is_some()
    );

    let input = Arc::new(CoreDeviceInputBackend {
        screen_size,
        uhid: Mutex::new(uhid),
        indigo: Mutex::new(indigo),
        telemetry,
    });

    let (hevc_tx, hevc_rx) = mpsc::channel::<Vec<u8>>(32);
    let (stop_tx, mut stop_rx) = watch::channel(false);

    // Spawn RTP/HEVC depacketizer + RTCP liveness & keyframe request loop
    tokio::spawn(async move {
        let _keep_display_alive = display_client;
        let _keep_audio_udp = audio_udp;
        let _keep_handle = handle;

        let mut depacketizer = HevcDepacketizer::new();
        let mut peer_port: Option<u16> = initial_peer_port;
        let mut media_ssrc: u32 = 0;
        let mut highest_seq: u32 = 0;
        let mut fir_seq: u8 = 1;
        let mut last_rtcp = Instant::now();
        let mut requested_initial_keyframe = false;

        loop {
            tokio::select! {
                changed = stop_rx.changed() => {
                    if changed.is_err() || *stop_rx.borrow() {
                        break;
                    }
                }
                res = video_udp.recv() => {
                    let Ok(dg) = res else { break };
                    if peer_port.is_none() && dg.source_port != 0 {
                        peer_port = Some(dg.source_port);
                    }
                    let data = &dg.data;
                    if is_rtcp(data) {
                        if let Some(sr) = SenderReport::parse_first(data) {
                            media_ssrc = sr.ssrc;
                            if let Some(pp) = peer_port {
                                let blocks = [ReportBlock {
                                    source_ssrc: sr.ssrc,
                                    highest_seq,
                                    lsr: sr.ntp_middle,
                                    ..Default::default()
                                }];
                                let reply = if !requested_initial_keyframe || !depacketizer.has_parameter_sets() {
                                    requested_initial_keyframe = true;
                                    let r = build_keyframe_request(our_ssrc, "idock", sr.ssrc, &blocks, fir_seq);
                                    fir_seq = fir_seq.wrapping_add(1);
                                    r
                                } else {
                                    build_liveness(our_ssrc, "idock", &blocks)
                                };
                                let _ = video_udp.send_to(pp, reply).await;
                                last_rtcp = Instant::now();
                            }
                        }
                        continue;
                    }

                    if let Some(pkt) = RtpPacket::parse(data) {
                        if pkt.ssrc != 0 {
                            media_ssrc = pkt.ssrc;
                        }
                        highest_seq = pkt.sequence_number as u32;
                        depacketizer.push(pkt.sequence_number, pkt.timestamp, pkt.payload);
                        let annex_b = depacketizer.take_output();
                        if !annex_b.is_empty() && hevc_tx.try_send(annex_b).is_err() {
                            // Drop oldest / backpressure
                        }

                        if last_rtcp.elapsed() >= Duration::from_secs(1) {
                            if let Some(pp) = peer_port {
                                let blocks = if media_ssrc != 0 {
                                    vec![ReportBlock {
                                        source_ssrc: media_ssrc,
                                        highest_seq,
                                        ..Default::default()
                                    }]
                                } else {
                                    vec![]
                                };
                                let pkt = if !depacketizer.has_parameter_sets() && media_ssrc != 0 {
                                    let p = build_keyframe_request(our_ssrc, "idock", media_ssrc, &blocks, fir_seq);
                                    fir_seq = fir_seq.wrapping_add(1);
                                    p
                                } else {
                                    build_liveness(our_ssrc, "idock", &blocks)
                                };
                                let _ = video_udp.send_to(pp, pkt).await;
                                last_rtcp = Instant::now();
                            }
                        }
                    }
                }
            }
        }
    });

    Ok(CoreDeviceMirrorSession {
        screen_size,
        input,
        hevc_rx,
        stop_tx,
    })
}

fn extract_sender_port(resp: &plist::Value) -> Option<u16> {
    let dict = resp.as_dictionary()?;
    dict.get("senderPort")
        .or_else(|| dict.get("port"))
        .and_then(|v| v.as_unsigned_integer())
        .map(|p| p as u16)
}

fn extract_display_logical_size(val: &plist::Value) -> Option<ScreenSize> {
    let dict = val.as_dictionary()?;
    // Search common displayInfo / displays structures if present
    let displays = dict
        .get("displays")
        .or_else(|| dict.get("displayInfo"))
        .and_then(|v| v.as_array())?;
    let first = displays.first()?.as_dictionary()?;
    let w = first.get("width").and_then(|v| v.as_unsigned_integer())? as u32;
    let h = first.get("height").and_then(|v| v.as_unsigned_integer())? as u32;
    let scale = first
        .get("scale")
        .and_then(|v| v.as_real().or_else(|| v.as_unsigned_integer().map(|n| n as f64)))
        .unwrap_or(3.0);
    if w > 600 && scale > 1.0 {
        Some(ScreenSize::new(
            (w as f64 / scale).round() as u32,
            (h as f64 / scale).round() as u32,
        ))
    } else if w > 0 && h > 0 {
        Some(ScreenSize::new(w, h))
    } else {
        None
    }
}

/// Maps printable ASCII & control keys to USB HID Keyboard/Keypad usage codes (page 0x07).
fn char_to_hid_usage(ch: char) -> Option<(u8, bool)> {
    match ch {
        'a'..='z' => Some((0x04 + (ch as u8 - b'a'), false)),
        'A'..='Z' => Some((0x04 + (ch as u8 - b'A'), true)),
        '1'..='9' => Some((0x1E + (ch as u8 - b'1'), false)),
        '0' => Some((0x27, false)),
        '\n' | '\r' => Some((0x28, false)),
        '\u{0008}' => Some((0x2A, false)),
        '\t' => Some((0x2B, false)),
        ' ' => Some((0x2C, false)),
        '-' => Some((0x2D, false)),
        '_' => Some((0x2D, true)),
        '=' => Some((0x2E, false)),
        '+' => Some((0x2E, true)),
        '[' => Some((0x2F, false)),
        '{' => Some((0x2F, true)),
        ']' => Some((0x30, false)),
        '}' => Some((0x30, true)),
        '\\' => Some((0x31, false)),
        '|' => Some((0x31, true)),
        ';' => Some((0x33, false)),
        ':' => Some((0x33, true)),
        '\'' => Some((0x34, false)),
        '"' => Some((0x34, true)),
        '`' => Some((0x35, false)),
        '~' => Some((0x35, true)),
        ',' => Some((0x36, false)),
        '<' => Some((0x36, true)),
        '.' => Some((0x37, false)),
        '>' => Some((0x37, true)),
        '/' => Some((0x38, false)),
        '?' => Some((0x38, true)),
        '!' => Some((0x1E, true)),
        '@' => Some((0x1F, true)),
        '#' => Some((0x20, true)),
        '$' => Some((0x21, true)),
        '%' => Some((0x22, true)),
        '^' => Some((0x23, true)),
        '&' => Some((0x24, true)),
        '*' => Some((0x25, true)),
        '(' => Some((0x26, true)),
        ')' => Some((0x27, true)),
        _ => None,
    }
}
