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
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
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
