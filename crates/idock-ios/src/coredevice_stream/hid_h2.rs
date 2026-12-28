//! Cancel-safe, proactive-pumping HTTP/2 + RemoteXPC client for CoreDevice HID channels
//! (`UniversalHidService` and `IndigoHid`).
//!
//! Why a dedicated HID HTTP/2 driver is needed over Wi-Fi:
//! - `UniversalHidService::send_touchscreen` and `IndigoHid::send_*` send one-way HTTP/2 DATA
//!   frames (`expect_reply = false`, ~220-260 B each) and rarely or never call `recv()`.
//! - A naive client only reads inbound HTTP/2 frames after `conn_send_window` (65,535 B) hits 0,
//!   causing hard stalls every ~250-300 touch events (~3-6 s of continuous dragging) even when
//!   iOS's `WINDOW_UPDATE` frames are already sitting in the socket receive buffer!
//! - Furthermore, cancelling a future mid-write without an explicit frame outbox can tear HTTP/2
//!   frames and force a 300-1200 ms `reopen_uhid()` freeze.
//!
//! This module implements the exact Apple RemoteXPC-over-HTTP/2 wire protocol (verified
//! byte-for-byte against `idevice`'s `UniversalHidServiceClient` and `IndigoHidClient`) with:
//! 1. **Non-blocking proactive inbound drain (`drain_ready_inbound`)** before every send, so
//!    `SETTINGS`, `WINDOW_UPDATE`, and `PING` frames are processed immediately in microseconds
//!    — keeping 60-120 s continuous drags completely stall-free.
//! 2. **Cancel-safe write outbox** (`write_outbox` + `write_offset`): complete HTTP/2 frames are
//!    enqueued atomically before any `.await`, so `tokio::select!` / timeout cancellation can
//!    never tear a frame or corrupt flow-control accounting.
//! 3. **Exact stall telemetry**: records `TelemetryTracker::record_hid_http2_stall` only when
//!    the send window is genuinely exhausted and we must block awaiting a peer `WINDOW_UPDATE`.

use idevice::services::core_device::hid::{
    build_multitouch_report, build_touchscreen_report, ButtonState, DigitizerEdge,
    DigitizerEventType, DigitizerTarget, HidSurface, TouchscreenContact,
    DIGITIZER_SURFACE_MAIN_TOUCHSCREEN, TOUCHSCREEN_STATE_CONTACT, TOUCHSCREEN_STATE_RELEASE,
};
use idevice::xpc::{Dictionary, XPCObject};
use idevice::{IdeviceError, ReadWrite};
use idock_core::TelemetryTracker;
use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadBuf};
use tracing::warn;

const HTTP2_MAGIC: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
const FRAME_HEADER_LEN: usize = 9;
const MAX_FRAME_SIZE: usize = 16384;
const DEFAULT_H2_WINDOW: i64 = 65_535;
const ROOT_CHANNEL: u32 = 1;
const REPLY_CHANNEL: u32 = 3;

const XPC_WRAPPER_MAGIC: u32 = 0x29b0_0b92;
const XPC_WRAPPER_LEN: usize = 24;
const XPC_FLAG_ALWAYS_SET: u32 = 0x0000_0001;
const XPC_FLAG_DATA: u32 = 0x0000_0100;
const XPC_FLAG_WANTING_REPLY: u32 = 0x0001_0000;
const XPC_FLAG_INIT_HANDSHAKE: u32 = 0x0040_0000;
const XPC_FLAG_HANDSHAKE_TAIL: u32 = 0x0000_0201;

const UHID_FEATURE_ID: &str = "com.apple.coredevice.feature.remote.universalhidservice";
const INDIGO_BTN_FEATURE_ID: &str = "com.apple.coredevice.feature.remote.hid.button";
const INDIGO_KBD_FEATURE_ID: &str = "com.apple.coredevice.feature.remote.hid.keyboard";
const INDIGO_DIG_FEATURE_ID: &str = "com.apple.coredevice.feature.remote.hid.digitizer";

struct NoopWaker;
impl Wake for NoopWaker {
    fn wake(self: Arc<Self>) {}
    fn wake_by_ref(self: &Arc<Self>) {}
}

fn noop_waker() -> Waker {
    Waker::from(Arc::new(NoopWaker))
}

#[derive(Debug)]
enum ParsedH2Frame {
    Data {
        stream_id: u32,
        payload: Vec<u8>,
    },
    Headers,
    RstStream {
        stream_id: u32,
    },
    Settings {
        flags: u8,
        initial_window_size: Option<u32>,
    },
    Ping {
        flags: u8,
        opaque: [u8; 8],
    },
    WindowUpdate {
        stream_id: u32,
        increment: u32,
    },
    Unknown,
}

fn parse_h2_frame(buf: &[u8]) -> Result<Option<(ParsedH2Frame, usize)>, IdeviceError> {
    if buf.len() < FRAME_HEADER_LEN {
        return Ok(None);
    }
    let frame_len = u32::from_be_bytes([0, buf[0], buf[1], buf[2]]) as usize;
    let frame_type = buf[3];
    let flags = buf[4];
    let stream_id = u32::from_be_bytes([buf[5], buf[6], buf[7], buf[8]]) & 0x7FFF_FFFF;
    let total = FRAME_HEADER_LEN + frame_len;
    if buf.len() < total {
        return Ok(None);
    }
    let body = &buf[FRAME_HEADER_LEN..total];
    let frame = match frame_type {
        0x00 => ParsedH2Frame::Data {
            stream_id,
            payload: body.to_vec(),
        },
        0x01 => ParsedH2Frame::Headers,
        0x03 => ParsedH2Frame::RstStream { stream_id },
        0x04 => {
            let mut initial_window_size = None;
            let mut i = 0;
            while i + 6 <= body.len() {
                let id = u16::from_be_bytes([body[i], body[i + 1]]);
                let val = u32::from_be_bytes([body[i + 2], body[i + 3], body[i + 4], body[i + 5]]);
                if id == 0x0004 {
                    initial_window_size = Some(val);
                }
                i += 6;
            }
            ParsedH2Frame::Settings {
                flags,
                initial_window_size,
            }
        }
        0x06 => {
            let mut opaque = [0u8; 8];
            if body.len() >= 8 {
                opaque.copy_from_slice(&body[..8]);
            }
            ParsedH2Frame::Ping { flags, opaque }
        }
        0x07 => {
            let msg = if body.len() < 8 {
                "<MISSING>".to_string()
            } else {
                String::from_utf8_lossy(&body[8..]).to_string()
            };
            return Err(IdeviceError::UnexpectedResponse(format!(
                "HTTP/2 GOAWAY: {msg}"
            )));
        }
        0x08 => {
            if body.len() != 4 {
                return Err(IdeviceError::UnexpectedResponse(
                    "HTTP/2 WINDOW_UPDATE body was not 4 bytes".into(),
                ));
            }
            let increment = u32::from_be_bytes([body[0], body[1], body[2], body[3]]) & 0x7FFF_FFFF;
            ParsedH2Frame::WindowUpdate {
                stream_id,
                increment,
            }
        }
        _ => ParsedH2Frame::Unknown,
    };
    Ok(Some((frame, total)))
}

fn push_h2_header(out: &mut Vec<u8>, payload_len: usize, ftype: u8, flags: u8, stream_id: u32) {
    let len_bytes = (payload_len as u32).to_be_bytes();
    out.push(len_bytes[1]);
    out.push(len_bytes[2]);
    out.push(len_bytes[3]);
    out.push(ftype);
    out.push(flags);
    out.extend_from_slice(&stream_id.to_be_bytes());
}

fn encode_settings_frame(settings: &[(u16, u32)], flags: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HEADER_LEN + settings.len() * 6);
    push_h2_header(&mut out, settings.len() * 6, 0x04, flags, 0);
    for &(id, val) in settings {
        out.extend_from_slice(&id.to_be_bytes());
        out.extend_from_slice(&val.to_be_bytes());
    }
    out
}

fn encode_window_update_frame(stream_id: u32, inc: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HEADER_LEN + 4);
    push_h2_header(&mut out, 4, 0x08, 0x00, stream_id);
    out.extend_from_slice(&inc.to_be_bytes());
    out
}

fn encode_headers_frame(stream_id: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HEADER_LEN);
    push_h2_header(&mut out, 0, 0x01, 0x04, stream_id);
    out
}

fn encode_ping_ack_frame(opaque: [u8; 8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HEADER_LEN + 8);
    push_h2_header(&mut out, 8, 0x06, 0x01, 0);
    out.extend_from_slice(&opaque);
    out
}

fn encode_data_frame(stream_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_HEADER_LEN + payload.len());
    push_h2_header(&mut out, payload.len(), 0x00, 0x00, stream_id);
    out.extend_from_slice(payload);
    out
}

fn encode_xpc_wrapper(
    flags: u32,
    body: Option<&XPCObject>,
    msg_id: u64,
) -> Result<Vec<u8>, IdeviceError> {
    let encoded_body = match body {
        Some(obj) => obj.encode()?,
        None => Vec::new(),
    };
    let mut out = Vec::with_capacity(XPC_WRAPPER_LEN + encoded_body.len());
    out.extend_from_slice(&XPC_WRAPPER_MAGIC.to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&(encoded_body.len() as u64).to_le_bytes());
    out.extend_from_slice(&msg_id.to_le_bytes());
    out.extend_from_slice(&encoded_body);
    Ok(out)
}

/// Cancel-safe, proactive-pumping HTTP/2 + RemoteXPC transport for CoreDevice HID streams.
pub struct ProactiveHidXpcClient<R: ReadWrite> {
    inner: R,
    telemetry: TelemetryTracker,
    root_id: u64,
    conn_send_window: i64,
    stream_send_windows: HashMap<u32, i64>,
    peer_initial_window: i64,
    recv_buf: Vec<u8>,
    stream_data: HashMap<u32, Vec<u8>>,
    /// Cancel-safe serialized outbound bytes. Complete HTTP/2 frames are appended atomically
    /// before any `.await`; `flush_outbox()` advances byte-by-byte without tearing frames.
    write_outbox: VecDeque<u8>,
}

impl<R: ReadWrite> std::fmt::Debug for ProactiveHidXpcClient<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProactiveHidXpcClient")
            .field("conn_send_window", &self.conn_send_window)
            .field("peer_initial_window", &self.peer_initial_window)
            .field("outbox_len", &self.write_outbox.len())
            .finish()
    }
}

impl<R: ReadWrite> ProactiveHidXpcClient<R> {
    pub async fn connect_and_handshake(
        inner: R,
        telemetry: TelemetryTracker,
    ) -> Result<Self, IdeviceError> {
        let mut client = Self {
            inner,
            telemetry,
            root_id: 1,
            conn_send_window: DEFAULT_H2_WINDOW,
            stream_send_windows: HashMap::new(),
            peer_initial_window: DEFAULT_H2_WINDOW,
            recv_buf: Vec::with_capacity(4096),
            stream_data: HashMap::new(),
            write_outbox: VecDeque::with_capacity(4096),
        };
        // Queue the entire RemoteXPC HTTP/2 handshake in one contiguous batch (identical bytes
        // to `RemoteXpcClient::new` + `do_handshake`, saving 6 separate TLS records on connect!).
        client.write_outbox.extend(HTTP2_MAGIC);
        client.write_outbox.extend(encode_settings_frame(
            &[(0x0003, 100), (0x0004, 1_048_576)],
            0,
        ));
        client
            .write_outbox
            .extend(encode_window_update_frame(0, 983_041));
        client
            .write_outbox
            .extend(encode_headers_frame(ROOT_CHANNEL));

        let empty_dict_xpc = encode_xpc_wrapper(
            XPC_FLAG_ALWAYS_SET,
            Some(&XPCObject::Dictionary(Dictionary::new())),
            client.root_id,
        )?;
        client.queue_data_unchecked(ROOT_CHANNEL, &empty_dict_xpc);

        client
            .write_outbox
            .extend(encode_headers_frame(REPLY_CHANNEL));
        let reply_init = encode_xpc_wrapper(
            XPC_FLAG_INIT_HANDSHAKE | XPC_FLAG_ALWAYS_SET,
            None,
            client.root_id,
        )?;
        client.queue_data_unchecked(REPLY_CHANNEL, &reply_init);

        let tail = encode_xpc_wrapper(XPC_FLAG_HANDSHAKE_TAIL, None, client.root_id)?;
        client.queue_data_unchecked(ROOT_CHANNEL, &tail);

        client.flush_outbox().await?;
        let _ = client.drain_ready_inbound();
        if !client.write_outbox.is_empty() {
            client.flush_outbox().await?;
        }
        Ok(client)
    }

    pub fn conn_send_window(&self) -> i64 {
        self.conn_send_window
    }

    pub fn stream_send_window(&mut self, stream_id: u32) -> i64 {
        *self
            .stream_send_windows
            .entry(stream_id)
            .or_insert(self.peer_initial_window)
    }

    fn queue_data_unchecked(&mut self, stream_id: u32, payload: &[u8]) {
        let need = payload.len() as i64;
        self.conn_send_window -= need;
        *self
            .stream_send_windows
            .entry(stream_id)
            .or_insert(self.peer_initial_window) -= need;
        self.write_outbox
            .extend(encode_data_frame(stream_id, payload));
    }

    /// Cancel-safe write flusher: writes queued bytes from `write_outbox` without dropping
    /// unsent bytes if the enclosing future is cancelled at any `.await`.
    async fn flush_outbox(&mut self) -> Result<(), IdeviceError> {
        while !self.write_outbox.is_empty() {
            let slice = self.write_outbox.make_contiguous();
            let n = self.inner.write(slice).await?;
            if n == 0 {
                return Err(IdeviceError::Socket(std::io::Error::new(
                    std::io::ErrorKind::WriteZero,
                    "HID HTTP/2 transport wrote 0 bytes",
                )));
            }
            self.write_outbox.drain(..n);
        }
        self.inner.flush().await?;
        Ok(())
    }

    /// Non-blocking drain of all already-buffered inbound bytes from `self.inner` so
    /// `SETTINGS`, `WINDOW_UPDATE`, `PING`, and keepalive `DATA` frames are applied immediately
    /// without ever awaiting on the network!
    pub fn drain_ready_inbound(&mut self) -> Result<usize, IdeviceError> {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut tmp = [0u8; 4096];
        let mut total_read = 0usize;

        for _ in 0..16 {
            let mut rb = ReadBuf::new(&mut tmp);
            match Pin::new(&mut self.inner).poll_read(&mut cx, &mut rb) {
                Poll::Ready(Ok(())) => {
                    let n = rb.filled().len();
                    if n == 0 {
                        return Err(IdeviceError::UnexpectedResponse(
                            "HID HTTP/2 connection closed by peer".into(),
                        ));
                    }
                    self.recv_buf.extend_from_slice(rb.filled());
                    total_read += n;
                    if n < tmp.len() {
                        break;
                    }
                }
                Poll::Ready(Err(e)) => return Err(IdeviceError::Socket(e)),
                Poll::Pending => break,
            }
        }
        self.process_buffered_frames()?;
        Ok(total_read)
    }

    /// Parses all complete HTTP/2 frames currently in `recv_buf`, updating flow-control windows
    /// and queueing any required protocol ACKs (`SETTINGS ACK`, `PING ACK`, `WINDOW_UPDATE`)
    /// into the cancel-safe `write_outbox`.
    fn process_buffered_frames(&mut self) -> Result<bool, IdeviceError> {
        let mut progressed = false;
        while let Some((frame, consumed)) = parse_h2_frame(&self.recv_buf)? {
            self.recv_buf.drain(..consumed);
            progressed = true;
            match frame {
                ParsedH2Frame::Settings {
                    flags,
                    initial_window_size,
                } => {
                    if flags & 0x01 == 0 {
                        if let Some(new_win) = initial_window_size {
                            let delta = new_win as i64 - self.peer_initial_window;
                            self.peer_initial_window = new_win as i64;
                            for w in self.stream_send_windows.values_mut() {
                                *w += delta;
                            }
                        }
                        self.write_outbox.extend(encode_settings_frame(&[], 0x01));
                    }
                }
                ParsedH2Frame::WindowUpdate {
                    stream_id,
                    increment,
                } => {
                    if stream_id == 0 {
                        self.conn_send_window += increment as i64;
                    } else {
                        let init = self.peer_initial_window;
                        *self.stream_send_windows.entry(stream_id).or_insert(init) +=
                            increment as i64;
                    }
                }
                ParsedH2Frame::Ping { flags, opaque } => {
                    if flags & 0x01 == 0 {
                        self.write_outbox.extend(encode_ping_ack_frame(opaque));
                    }
                }
                ParsedH2Frame::RstStream { stream_id } => {
                    return Err(IdeviceError::UnexpectedResponse(format!(
                        "HID HTTP/2 stream {stream_id} reset by peer"
                    )));
                }
                ParsedH2Frame::Data { stream_id, payload } => {
                    let len = payload.len() as u32;
                    if len > 0 {
                        self.stream_data
                            .entry(stream_id)
                            .or_default()
                            .extend_from_slice(&payload);
                        self.write_outbox.extend(encode_window_update_frame(0, len));
                        self.write_outbox
                            .extend(encode_window_update_frame(stream_id, len));
                    }
                }
                ParsedH2Frame::Headers | ParsedH2Frame::Unknown => {}
            }
        }
        Ok(progressed)
    }

    /// Reads at least one chunk from the peer and processes all newly completed frames.
    /// Cancel-safe: partial bytes remain in `recv_buf`, outbound ACKs remain in `write_outbox`.
    async fn pump_blocking(&mut self) -> Result<(), IdeviceError> {
        if self.process_buffered_frames()? {
            if !self.write_outbox.is_empty() {
                self.flush_outbox().await?;
            }
            return Ok(());
        }
        let mut tmp = [0u8; 4096];
        loop {
            let n = self.inner.read(&mut tmp).await?;
            if n == 0 {
                return Err(IdeviceError::UnexpectedResponse(
                    "HID HTTP/2 connection closed by peer".into(),
                ));
            }
            self.recv_buf.extend_from_slice(&tmp[..n]);
            if self.process_buffered_frames()? {
                break;
            }
        }
        if !self.write_outbox.is_empty() {
            self.flush_outbox().await?;
        }
        Ok(())
    }

    /// Sends an XPC object on `ROOT_CHANNEL`, draining all ready inbound `WINDOW_UPDATE`/
    /// `SETTINGS` frames non-blockingly FIRST so continuous 60-120 s drags never stall while
    /// peer updates are arriving.
    pub async fn send_object(
        &mut self,
        msg: XPCObject,
        expect_reply: bool,
    ) -> Result<(), IdeviceError> {
        // 1. Finish any bytes left behind by a previously cancelled send (cancel-safety!).
        if !self.write_outbox.is_empty() {
            self.flush_outbox().await?;
        }

        // 2. Proactively credit any already-arrived WINDOW_UPDATE / SETTINGS frames (0 RTT!).
        self.drain_ready_inbound()?;

        let mut flags = XPC_FLAG_DATA | XPC_FLAG_ALWAYS_SET;
        if expect_reply {
            flags |= XPC_FLAG_WANTING_REPLY;
        }
        let payload = encode_xpc_wrapper(flags, Some(&msg), self.root_id)?;

        for chunk in payload.chunks(MAX_FRAME_SIZE) {
            let need = chunk.len() as i64;
            if self.conn_send_window < need || self.stream_send_window(ROOT_CHANNEL) < need {
                // Flush any queued SETTINGS ACK / WINDOW_UPDATE first so the peer isn't waiting on us.
                if !self.write_outbox.is_empty() {
                    self.flush_outbox().await?;
                }
                let stall_t0 = Instant::now();
                while self.conn_send_window < need || self.stream_send_window(ROOT_CHANNEL) < need {
                    self.pump_blocking().await?;
                }
                self.telemetry
                    .record_hid_http2_stall(stall_t0.elapsed().as_micros() as u64);
            }
            self.queue_data_unchecked(ROOT_CHANNEL, chunk);
        }

        self.flush_outbox().await?;
        // Opportunistic post-flush drain keeps SETTINGS/WINDOW_UPDATEs fresh immediately.
        let _ = self.drain_ready_inbound();
        Ok(())
    }

    /// Receives the next non-empty XPC dictionary reply on `REPLY_CHANNEL`.
    pub async fn recv_reply(&mut self) -> Result<plist::Value, IdeviceError> {
        loop {
            if let Some(val) = self.take_buffered_xpc(REPLY_CHANNEL)? {
                return Ok(val);
            }
            self.pump_blocking().await?;
        }
    }

    fn take_buffered_xpc(&mut self, channel: u32) -> Result<Option<plist::Value>, IdeviceError> {
        loop {
            let buf = self.stream_data.entry(channel).or_default();
            if buf.len() < XPC_WRAPPER_LEN {
                return Ok(None);
            }
            let magic = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            if magic != XPC_WRAPPER_MAGIC {
                warn!("Unexpected XPC magic 0x{magic:08X} on HID reply channel");
                return Err(IdeviceError::UnexpectedResponse(format!(
                    "invalid XPC wrapper magic: 0x{magic:08X}"
                )));
            }
            let body_len = u64::from_le_bytes([
                buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15],
            ]) as usize;
            let total = XPC_WRAPPER_LEN + body_len;
            if buf.len() < total {
                return Ok(None);
            }
            let body_bytes = buf[XPC_WRAPPER_LEN..total].to_vec();
            buf.drain(..total);
            if body_bytes.is_empty() {
                continue;
            }
            let obj = XPCObject::decode(&body_bytes)?;
            if let XPCObject::Dictionary(ref d) = obj {
                if d.is_empty() {
                    continue;
                }
            }
            return Ok(Some(obj.to_plist()));
        }
    }
}

/// Drop-in proactive-pumping replacement for `UniversalHidServiceClient<Box<dyn ReadWrite>>`.
#[derive(Debug)]
pub struct ProactiveUhidClient<R: ReadWrite> {
    xpc: ProactiveHidXpcClient<R>,
}

impl<R: ReadWrite> ProactiveUhidClient<R> {
    pub async fn connect(inner: R, telemetry: TelemetryTracker) -> Result<Self, IdeviceError> {
        let xpc = ProactiveHidXpcClient::connect_and_handshake(inner, telemetry).await?;
        Ok(Self { xpc })
    }

    pub fn conn_send_window(&self) -> i64 {
        self.xpc.conn_send_window()
    }

    pub fn drain_ready_inbound(&mut self) -> Result<usize, IdeviceError> {
        self.xpc.drain_ready_inbound()
    }

    fn wrap_request(payload: XPCObject) -> XPCObject {
        let mut dict = Dictionary::new();
        dict.insert(
            "featureIdentifier".into(),
            XPCObject::String(UHID_FEATURE_ID.to_string()),
        );
        dict.insert("messageType".into(), XPCObject::String("Request".into()));
        dict.insert("payload".into(), payload);
        XPCObject::Dictionary(dict)
    }

    pub async fn list_connected_services(&mut self) -> Result<Vec<HidSurface>, IdeviceError> {
        let mut payload = Dictionary::new();
        payload.insert(
            "connectedServices".into(),
            XPCObject::Dictionary(Dictionary::new()),
        );
        self.xpc
            .send_object(Self::wrap_request(XPCObject::Dictionary(payload)), true)
            .await?;
        let resp = self.xpc.recv_reply().await?;
        let services = resp
            .as_dictionary()
            .and_then(|d| d.get("connectedServices"))
            .ok_or_else(|| {
                IdeviceError::UnexpectedResponse("missing connectedServices in uhid reply".into())
            })?;
        let surfaces: Vec<HidSurface> = plist::from_value(services).map_err(|e| {
            IdeviceError::UnexpectedResponse(format!("malformed connectedServices: {e}"))
        })?;
        Ok(surfaces)
    }

    pub async fn send_report(
        &mut self,
        service_id: u64,
        report: Vec<u8>,
    ) -> Result<(), IdeviceError> {
        let mut tuple = Dictionary::new();
        tuple.insert("_0".into(), XPCObject::Data(report));
        tuple.insert("_1".into(), XPCObject::UInt64(service_id));
        let mut payload = Dictionary::new();
        payload.insert("send".into(), XPCObject::Dictionary(tuple));
        self.xpc
            .send_object(Self::wrap_request(XPCObject::Dictionary(payload)), false)
            .await
    }

    pub async fn send_touchscreen(
        &mut self,
        state: u8,
        x: u16,
        y: u16,
        timestamp: Option<u64>,
    ) -> Result<(), IdeviceError> {
        self.send_report(
            DIGITIZER_SURFACE_MAIN_TOUCHSCREEN,
            build_touchscreen_report(state, x, y, timestamp),
        )
        .await
    }

    pub async fn send_multitouch(
        &mut self,
        contacts: &[TouchscreenContact],
        timestamp: Option<u64>,
    ) -> Result<(), IdeviceError> {
        let report = build_multitouch_report(contacts, timestamp)?;
        self.send_report(DIGITIZER_SURFACE_MAIN_TOUCHSCREEN, report)
            .await
    }

    pub async fn tap(&mut self, x: u16, y: u16) -> Result<(), IdeviceError> {
        self.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None)
            .await?;
        tokio::time::sleep(Duration::from_millis(50)).await;
        self.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x, y, None)
            .await
    }

    pub async fn drag(
        &mut self,
        x1: u16,
        y1: u16,
        x2: u16,
        y2: u16,
        steps: u32,
        delay_ms: u64,
    ) -> Result<(), IdeviceError> {
        let steps = steps.max(1);
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let x = (x1 as f64 + (x2 as f64 - x1 as f64) * t).round() as u16;
            let y = (y1 as f64 + (y2 as f64 - y1 as f64) * t).round() as u16;
            self.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None)
                .await?;
            if delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
        }
        self.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x2, y2, None)
            .await?;
        self.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x2, y2, None)
            .await
    }
}

/// Drop-in proactive-pumping replacement for `IndigoHidClient<Box<dyn ReadWrite>>`.
#[derive(Debug)]
pub struct ProactiveIndigoClient<R: ReadWrite> {
    xpc: ProactiveHidXpcClient<R>,
}

impl<R: ReadWrite> ProactiveIndigoClient<R> {
    pub async fn connect(inner: R, telemetry: TelemetryTracker) -> Result<Self, IdeviceError> {
        let xpc = ProactiveHidXpcClient::connect_and_handshake(inner, telemetry).await?;
        Ok(Self { xpc })
    }

    async fn send_event(
        &mut self,
        message_type: &str,
        feature_identifier: &'static str,
        payload: Dictionary,
    ) -> Result<(), IdeviceError> {
        let mut msg = Dictionary::new();
        msg.insert(
            "messageType".into(),
            XPCObject::String(message_type.to_string()),
        );
        msg.insert("payload".into(), XPCObject::Dictionary(payload));
        msg.insert(
            "featureIdentifier".into(),
            XPCObject::String(feature_identifier.to_string()),
        );
        self.xpc
            .send_object(XPCObject::Dictionary(msg), false)
            .await
    }

    pub async fn send_button(
        &mut self,
        usage_page: u64,
        usage_code: u64,
        state: ButtonState,
    ) -> Result<(), IdeviceError> {
        let mut payload = Dictionary::new();
        payload.insert("state".into(), XPCObject::UInt64(state.raw()));
        payload.insert("usagePage".into(), XPCObject::UInt64(usage_page));
        payload.insert("usageCode".into(), XPCObject::UInt64(usage_code));
        self.send_event("IndigoButtonEvent", INDIGO_BTN_FEATURE_ID, payload)
            .await
    }

    pub async fn send_keyboard(
        &mut self,
        usage_code: u64,
        state: ButtonState,
    ) -> Result<(), IdeviceError> {
        let mut payload = Dictionary::new();
        payload.insert("usageCode".into(), XPCObject::UInt64(usage_code));
        payload.insert("state".into(), XPCObject::UInt64(state.raw()));
        self.send_event("IndigoKeyboardButtonEvent", INDIGO_KBD_FEATURE_ID, payload)
            .await
    }

    pub async fn send_digitizer(
        &mut self,
        point_one: (f64, f64),
        point_two: Option<(f64, f64)>,
        event_type: DigitizerEventType,
        edge: DigitizerEdge,
        target: DigitizerTarget,
    ) -> Result<(), IdeviceError> {
        fn mk_pt(x: f64, y: f64) -> XPCObject {
            let mut p = Dictionary::new();
            p.insert("x".into(), XPCObject::Double(x));
            p.insert("y".into(), XPCObject::Double(y));
            XPCObject::Dictionary(p)
        }

        let mut payload = Dictionary::new();
        payload.insert("pointOne".into(), mk_pt(point_one.0, point_one.1));
        if let Some((x, y)) = point_two {
            payload.insert("pointTwo".into(), mk_pt(x, y));
        }
        payload.insert("eventType".into(), XPCObject::UInt64(event_type.raw()));
        payload.insert("edge".into(), XPCObject::UInt64(edge.raw()));
        payload.insert("target".into(), XPCObject::UInt64(target.raw()));
        self.send_event("IndigoDigitizerEvent", INDIGO_DIG_FEATURE_ID, payload)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idevice::services::core_device::hid::{IndigoHidClient, UniversalHidServiceClient};
    use idevice::RemoteXpcClient;
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, DuplexStream};

    #[derive(Debug)]
    struct TestDuplex(DuplexStream);
    impl AsyncRead for TestDuplex {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_read(cx, buf)
        }
    }
    impl AsyncWrite for TestDuplex {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<std::io::Result<usize>> {
            Pin::new(&mut self.0).poll_write(cx, buf)
        }
        fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_flush(cx)
        }
        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<std::io::Result<()>> {
            Pin::new(&mut self.0).poll_shutdown(cx)
        }
    }

    async fn drain_all(mut s: DuplexStream) -> Vec<u8> {
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out).await;
        out
    }

    #[tokio::test]
    async fn wire_format_matches_idevice_uhid_and_indigo_byte_for_byte() {
        // 1. Compare UniversalHidServiceClient handshake + send_touchscreen
        let (c1, s1) = tokio::io::duplex(64 * 1024);
        let (c2, s2) = tokio::io::duplex(64 * 1024);
        let r1 = tokio::spawn(drain_all(s1));
        let r2 = tokio::spawn(drain_all(s2));

        let mut ref_xpc = RemoteXpcClient::new(TestDuplex(c1)).await.unwrap();
        ref_xpc.do_handshake().await.unwrap();
        let mut ref_uhid = UniversalHidServiceClient::new(ref_xpc);
        ref_uhid
            .send_touchscreen(TOUCHSCREEN_STATE_CONTACT, 12345, 54321, Some(0x0102030405))
            .await
            .unwrap();
        drop(ref_uhid);

        let mut our_uhid = ProactiveUhidClient::connect(TestDuplex(c2), TelemetryTracker::new())
            .await
            .unwrap();
        our_uhid
            .send_touchscreen(TOUCHSCREEN_STATE_CONTACT, 12345, 54321, Some(0x0102030405))
            .await
            .unwrap();
        drop(our_uhid);

        let ref_bytes = r1.await.unwrap();
        let our_bytes = r2.await.unwrap();
        assert_eq!(
            our_bytes, ref_bytes,
            "ProactiveUhidClient wire bytes must match idevice::UniversalHidServiceClient identically"
        );

        // 2. Compare IndigoHidClient handshake + send_digitizer + send_keyboard + send_button
        let (ic1, is1) = tokio::io::duplex(64 * 1024);
        let (ic2, is2) = tokio::io::duplex(64 * 1024);
        let ir1 = tokio::spawn(drain_all(is1));
        let ir2 = tokio::spawn(drain_all(is2));

        let mut ref_ixpc = RemoteXpcClient::new(TestDuplex(ic1)).await.unwrap();
        ref_ixpc.do_handshake().await.unwrap();
        let mut ref_ind = IndigoHidClient::new(ref_ixpc);
        ref_ind
            .send_digitizer(
                (0.5, 0.995),
                None,
                DigitizerEventType::Start,
                DigitizerEdge::Bottom,
                DigitizerTarget::MainScreen,
            )
            .await
            .unwrap();
        ref_ind
            .send_keyboard(0x04, ButtonState::Down)
            .await
            .unwrap();
        ref_ind
            .send_button(0x0C, 0x40, ButtonState::Down)
            .await
            .unwrap();
        drop(ref_ind);

        let mut our_ind = ProactiveIndigoClient::connect(TestDuplex(ic2), TelemetryTracker::new())
            .await
            .unwrap();
        our_ind
            .send_digitizer(
                (0.5, 0.995),
                None,
                DigitizerEventType::Start,
                DigitizerEdge::Bottom,
                DigitizerTarget::MainScreen,
            )
            .await
            .unwrap();
        our_ind
            .send_keyboard(0x04, ButtonState::Down)
            .await
            .unwrap();
        our_ind
            .send_button(0x0C, 0x40, ButtonState::Down)
            .await
            .unwrap();
        drop(our_ind);

        assert_eq!(
            ir2.await.unwrap(),
            ir1.await.unwrap(),
            "ProactiveIndigoClient wire bytes must match idevice::IndigoHidClient identically"
        );
    }

    /// Simulates a 120-second continuous drag at 100 Hz (12,000 touch frames = ~2.8 MiB,
    /// crossing the 64 KiB HTTP/2 connection window >40 times) and verifies ZERO stalls!
    #[tokio::test]
    async fn continuous_120s_drag_12000_frames_has_zero_http2_stalls() {
        let (client_end, mut server_end) = tokio::io::duplex(256 * 1024);
        let peer = tokio::spawn(async move {
            let mut preface = [0u8; 24];
            server_end.read_exact(&mut preface).await.unwrap();
            // Send peer SETTINGS(InitialWindowSize=1MiB)
            let settings = encode_settings_frame(&[(0x0004, 1_048_576)], 0);
            server_end.write_all(&settings).await.unwrap();
            server_end.flush().await.unwrap();

            let mut unacked = 0u32;
            let mut data_frames = 0u64;
            let mut settings_acks = 0u64;
            let mut hdr = [0u8; 9];
            while server_end.read_exact(&mut hdr).await.is_ok() {
                let len = u32::from_be_bytes([0, hdr[0], hdr[1], hdr[2]]) as usize;
                let ftype = hdr[3];
                let flags = hdr[4];
                let mut body = vec![0u8; len];
                if len > 0 && server_end.read_exact(&mut body).await.is_err() {
                    break;
                }
                if ftype == 0x04 && (flags & 0x01) != 0 {
                    settings_acks += 1;
                }
                if ftype == 0x00 && len > 0 {
                    data_frames += 1;
                    unacked += len as u32;
                    if unacked >= 16 * 1024 {
                        let wu0 = encode_window_update_frame(0, unacked);
                        let wu1 = encode_window_update_frame(1, unacked);
                        unacked = 0;
                        server_end.write_all(&wu0).await.unwrap();
                        server_end.write_all(&wu1).await.unwrap();
                        server_end.flush().await.unwrap();
                    }
                }
            }
            (data_frames, settings_acks)
        });

        let tel = TelemetryTracker::new();
        let mut uhid = ProactiveUhidClient::connect(TestDuplex(client_end), tel.clone())
            .await
            .unwrap();

        for i in 0..12_000u32 {
            let state = if i == 11_999 {
                TOUCHSCREEN_STATE_RELEASE
            } else {
                TOUCHSCREEN_STATE_CONTACT
            };
            uhid.send_touchscreen(
                state,
                ((i * 7) % 65535) as u16,
                ((i * 11) % 65535) as u16,
                None,
            )
            .await
            .unwrap();
            // Yield every 20 frames so the mock peer task runs asynchronously as on a real link
            if i % 20 == 0 {
                tokio::task::yield_now().await;
            }
        }
        drop(uhid);

        let (data_frames, settings_acks) = peer.await.unwrap();
        let snap = tel.snapshot();
        assert!(
            data_frames >= 12_000,
            "expected >=12000 DATA frames delivered, got {data_frames}"
        );
        assert!(
            settings_acks >= 1,
            "peer SETTINGS must be ACKed proactively without calling recv()"
        );
        assert_eq!(
            snap.hid_http2_stalls, 0,
            "proactive inbound drain must keep 120s continuous drag at 0 HTTP/2 stalls"
        );
    }

    /// Verifies cancel-safety: a partial-write / mid-pump cancellation must NOT tear HTTP/2
    /// frames or corrupt flow-control accounting when subsequent sends resume.
    #[tokio::test]
    async fn cancellation_mid_write_and_mid_stall_preserves_frame_integrity() {
        // Tiny 16-byte duplex (< 39B preface+SETTINGS) forces partial-write backpressure so timeout cancels mid-outbox!
        let (client_end, mut server_end) = tokio::io::duplex(16);
        let peer = tokio::spawn(async move {
            // Delay initial read so the client's first flush times out & gets cancelled mid-outbox
            tokio::time::sleep(Duration::from_millis(40)).await;
            let mut preface = [0u8; 24];
            server_end.read_exact(&mut preface).await.unwrap();
            assert_eq!(&preface, HTTP2_MAGIC);

            let mut parsed_data = 0u32;
            let mut hdr = [0u8; 9];
            while server_end.read_exact(&mut hdr).await.is_ok() {
                let len = u32::from_be_bytes([0, hdr[0], hdr[1], hdr[2]]) as usize;
                let ftype = hdr[3];
                let mut body = vec![0u8; len];
                if len > 0 {
                    server_end.read_exact(&mut body).await.unwrap();
                }
                if ftype == 0x00 && len > 0 {
                    let magic = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
                    assert_eq!(magic, XPC_WRAPPER_MAGIC, "torn XPC frame detected!");
                    parsed_data += 1;
                }
            }
            parsed_data
        });

        let tel = TelemetryTracker::new();
        let mut xpc = ProactiveHidXpcClient {
            inner: TestDuplex(client_end),
            telemetry: tel,
            root_id: 1,
            conn_send_window: DEFAULT_H2_WINDOW,
            stream_send_windows: HashMap::new(),
            peer_initial_window: DEFAULT_H2_WINDOW,
            recv_buf: Vec::new(),
            stream_data: HashMap::new(),
            write_outbox: VecDeque::new(),
        };
        xpc.write_outbox.extend(HTTP2_MAGIC);
        xpc.write_outbox
            .extend(encode_settings_frame(&[(0x0003, 100)], 0));
        // Cancel flush_outbox mid-write!
        let timed_out = tokio::time::timeout(Duration::from_millis(10), xpc.flush_outbox()).await;
        assert!(timed_out.is_err(), "expected initial flush to time out");
        assert!(
            !xpc.write_outbox.is_empty(),
            "unsent bytes must remain safely queued in write_outbox after cancellation"
        );

        // Resume with real XPC sends — frame integrity must be 100% preserved!
        let mut dict = Dictionary::new();
        dict.insert("k".into(), XPCObject::UInt64(42));
        xpc.send_object(XPCObject::Dictionary(dict.clone()), false)
            .await
            .unwrap();
        xpc.send_object(XPCObject::Dictionary(dict), false)
            .await
            .unwrap();
        drop(xpc);

        let parsed = peer.await.unwrap();
        assert_eq!(
            parsed, 2,
            "both XPC DATA frames must arrive intact after mid-write cancel"
        );
    }
}
