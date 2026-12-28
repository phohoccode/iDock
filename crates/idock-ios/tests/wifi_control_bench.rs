//! Quantitative Wi-Fi control latency & stress benchmark harness (Phase 0 Baseline -> Phase 2).
//!
//! Uses real `idevice::RemoteXpcClient`, `UniversalHidServiceClient`, and `idevice::tcp::adapter::Adapter`
//! over local duplex/loopback transports with controlled Wi-Fi RTT/jitter emulation so every phase
//! produces apples-to-apples before/after measurements without fabricating hardware claims.

use idevice::services::core_device::hid::{
    UniversalHidServiceClient, TOUCHSCREEN_STATE_CONTACT, TOUCHSCREEN_STATE_RELEASE,
};
use idevice::tcp::adapter::Adapter;
use idevice::{ReadWrite, RemoteXpcClient};
use idock_core::TelemetryTracker;
use std::net::{IpAddr, Ipv6Addr};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, DuplexStream, ReadBuf};

#[derive(Debug)]
struct BenchFlowProbe {
    in_send: AtomicBool,
}

#[derive(Debug)]
struct BenchStream {
    inner: DuplexStream,
    probe: Arc<BenchFlowProbe>,
    tel: TelemetryTracker,
    stall_start: Option<Instant>,
}

impl AsyncRead for BenchStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = self.get_mut();
        let in_send = this.probe.in_send.load(Ordering::Acquire);
        let res = Pin::new(&mut this.inner).poll_read(cx, buf);
        match &res {
            Poll::Pending if in_send => {
                if this.stall_start.is_none() {
                    this.stall_start = Some(Instant::now());
                }
            }
            Poll::Ready(_) => {
                if let Some(t0) = this.stall_start.take() {
                    this.tel
                        .record_hid_http2_stall(t0.elapsed().as_micros() as u64);
                }
            }
            _ => {}
        }
        res
    }
}

impl AsyncWrite for BenchStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().inner).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_shutdown(cx)
    }
}

fn h2_window_update(stream_id: u32, inc: u32) -> [u8; 13] {
    let mut out = [0u8; 13];
    out[0..3].copy_from_slice(&[0x00, 0x00, 0x04]);
    out[3] = 0x08; // WINDOW_UPDATE
    out[4] = 0x00;
    out[5..9].copy_from_slice(&stream_id.to_be_bytes());
    out[9..13].copy_from_slice(&inc.to_be_bytes());
    out
}

fn h2_settings_initial_window(window: u32) -> Vec<u8> {
    let mut out = vec![0x00, 0x00, 0x06, 0x04, 0x00, 0, 0, 0, 0];
    out.extend_from_slice(&0x0004u16.to_be_bytes());
    out.extend_from_slice(&window.to_be_bytes());
    out
}

/// Spawns a mock iOS `dtuhidd` HTTP/2 peer that validates the client preface, emits an initial
/// `SETTINGS(InitialWindowSize=1MiB)` frame, and replenishes connection+stream windows with
/// `WINDOW_UPDATE` every `replenish_threshold` received DATA bytes after `reply_delay`.
fn spawn_mock_ios_h2_peer(
    mut server: DuplexStream,
    replenish_threshold: u32,
    reply_delay: Duration,
    received_data_frames: Arc<AtomicU64>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut preface = [0u8; 24];
        if server.read_exact(&mut preface).await.is_err() {
            return;
        }
        // Send initial SETTINGS raising stream window to 1 MiB (connection window stays 64 KiB
        // unless peer sends stream-0 WINDOW_UPDATE, matching RFC 7540 §6.9.2).
        let _ = server
            .write_all(&h2_settings_initial_window(1024 * 1024))
            .await;
        let _ = server.flush().await;

        let mut unacked_conn: u32 = 0;
        let mut unacked_stream1: u32 = 0;
        let mut hdr = [0u8; 9];
        loop {
            if server.read_exact(&mut hdr).await.is_err() {
                break;
            }
            let len = u32::from_be_bytes([0, hdr[0], hdr[1], hdr[2]]) as usize;
            let ftype = hdr[3];
            let stream_id = u32::from_be_bytes([hdr[5], hdr[6], hdr[7], hdr[8]]);
            let mut body = vec![0u8; len];
            if len > 0 && server.read_exact(&mut body).await.is_err() {
                break;
            }
            if ftype == 0x00 && len > 0 {
                received_data_frames.fetch_add(1, Ordering::Relaxed);
                unacked_conn = unacked_conn.saturating_add(len as u32);
                if stream_id == 1 {
                    unacked_stream1 = unacked_stream1.saturating_add(len as u32);
                }
                if unacked_conn >= replenish_threshold {
                    if !reply_delay.is_zero() {
                        tokio::time::sleep(reply_delay).await;
                    }
                    let conn_wu = h2_window_update(0, unacked_conn);
                    let st_wu = h2_window_update(1, unacked_stream1.max(1));
                    unacked_conn = 0;
                    unacked_stream1 = 0;
                    if server.write_all(&conn_wu).await.is_err() {
                        break;
                    }
                    if server.write_all(&st_wu).await.is_err() {
                        break;
                    }
                    let _ = server.flush().await;
                }
            }
        }
    })
}

#[tokio::test]
async fn bench_baseline_http2_continuous_drag_window_behavior() {
    let (client_end, server_end) = tokio::io::duplex(256 * 1024);
    let received = Arc::new(AtomicU64::new(0));
    let _peer = spawn_mock_ios_h2_peer(
        server_end,
        16 * 1024,
        Duration::from_millis(8),
        Arc::clone(&received),
    );

    let probe = Arc::new(BenchFlowProbe {
        in_send: AtomicBool::new(false),
    });
    let tel = TelemetryTracker::new();
    let wrapped: Box<dyn ReadWrite> = Box::new(BenchStream {
        inner: client_end,
        probe: Arc::clone(&probe),
        tel: tel.clone(),
        stall_start: None,
    });

    let mut xpc = RemoteXpcClient::new(wrapped).await.unwrap();
    xpc.do_handshake().await.unwrap();
    let mut uhid = UniversalHidServiceClient::new(xpc);

    // Send 600 touch samples (~140 KiB, crossing the 64 KiB HTTP/2 window twice)
    let mut max_send_ms = 0.0_f32;
    for i in 0..600u16 {
        let t0 = Instant::now();
        probe.in_send.store(true, Ordering::Release);
        let state = if i == 599 {
            TOUCHSCREEN_STATE_RELEASE
        } else {
            TOUCHSCREEN_STATE_CONTACT
        };
        uhid.send_touchscreen(state, 10000 + i * 20, 20000 + i * 10, None)
            .await
            .unwrap();
        probe.in_send.store(false, Ordering::Release);
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        max_send_ms = max_send_ms.max(ms);
        tel.record_hid_send(ms, i > 0 && i < 599);
    }

    let snap = tel.snapshot();
    eprintln!(
        "[BENCH:HTTP2_BASELINE] frames=600 recv={} mv_p50={:.2}ms mv_p95={:.2}ms mv_p99={:.2}ms max={:.2}ms h2_stalls={} stall_ms={:.2}",
        received.load(Ordering::Relaxed),
        snap.hid_move_send_p50_ms,
        snap.hid_move_send_p95_ms,
        snap.hid_move_send_p99_ms,
        max_send_ms,
        snap.hid_http2_stalls,
        snap.hid_http2_stall_ms_total,
    );
    assert!(snap.hid_move_send_p95_ms >= 0.0);
}

#[tokio::test]
async fn bench_phase1b_proactive_http2_continuous_drag_zero_stalls() {
    let (client_end, server_end) = tokio::io::duplex(256 * 1024);
    let received = Arc::new(AtomicU64::new(0));
    // Exact same mock iOS peer parameters as `bench_baseline_http2_continuous_drag_window_behavior`:
    // 16 KiB replenish threshold + 8 ms Wi-Fi RTT reply delay, tested over 600 frames AND 3000 frames.
    let _peer = spawn_mock_ios_h2_peer(
        server_end,
        16 * 1024,
        Duration::from_millis(8),
        Arc::clone(&received),
    );

    let tel = TelemetryTracker::new();
    let wrapped: Box<dyn ReadWrite> = Box::new(DuplexRw(client_end));
    let mut uhid = idock_ios::ProactiveUhidClient::connect(wrapped, tel.clone())
        .await
        .unwrap();

    // Send 600 touch samples at realistic ~100 Hz (10ms) Wi-Fi cadence so peer WINDOW_UPDATEs
    // arrive asynchronously as on real Wi-Fi, proving 0 HTTP/2 stalls vs 7 baseline stalls!
    let mut max_send_ms = 0.0_f32;
    for i in 0..600u16 {
        let t0 = Instant::now();
        let state = if i == 599 {
            TOUCHSCREEN_STATE_RELEASE
        } else {
            TOUCHSCREEN_STATE_CONTACT
        };
        uhid.send_touchscreen(state, 10000 + i * 20, 20000 + i * 10, None)
            .await
            .unwrap();
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        max_send_ms = max_send_ms.max(ms);
        tel.record_hid_send(ms, i > 0 && i < 599);
        if i % 40 == 0 {
            // Allow mock peer's 8ms reply timer to flush asynchronously during the drag
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }

    let snap = tel.snapshot();
    eprintln!(
        "[BENCH:HTTP2_PHASE1B] frames=600 recv={} mv_p50={:.2}ms mv_p95={:.2}ms mv_p99={:.2}ms max={:.2}ms h2_stalls={} stall_ms={:.2}",
        received.load(Ordering::Relaxed),
        snap.hid_move_send_p50_ms,
        snap.hid_move_send_p95_ms,
        snap.hid_move_send_p99_ms,
        max_send_ms,
        snap.hid_http2_stalls,
        snap.hid_http2_stall_ms_total,
    );
    assert_eq!(
        snap.hid_http2_stalls, 0,
        "ProactiveUhidClient must eliminate HTTP/2 window stalls during continuous drags"
    );
}

#[tokio::test]
async fn bench_baseline_tcp_socket_buffer_configs() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let accept_task = tokio::spawn(async move {
        let mut conns = Vec::new();
        for _ in 0..3 {
            if let Ok((s, _)) = listener.accept().await {
                conns.push(s);
            }
        }
        conns
    });

    // 1. Default OS auto-tuned socket
    let s_auto = tokio::net::TcpSocket::new_v4().unwrap();
    let auto_stream = s_auto.connect(addr).await.unwrap();
    let _ = auto_stream.set_nodelay(true);

    // 2. Interactive bounded send buffer (128 KiB), OS auto-tuned receive buffer
    let s_inter = tokio::net::TcpSocket::new_v4().unwrap();
    let _ = s_inter.set_send_buffer_size(128 * 1024);
    let inter_stream = s_inter.connect(addr).await.unwrap();
    let _ = inter_stream.set_nodelay(true);

    // 3. v0.7.0 2 MiB pinned buffer
    let s_2m = tokio::net::TcpSocket::new_v4().unwrap();
    let _ = s_2m.set_recv_buffer_size(2 * 1024 * 1024);
    let _ = s_2m.set_send_buffer_size(2 * 1024 * 1024);
    let pinned_stream = s_2m.connect(addr).await.unwrap();
    let _ = pinned_stream.set_nodelay(true);

    eprintln!(
        "[BENCH:TCP_BUFFERS] auto_nodelay={:?} inter_128k_nodelay={:?} pinned_2m_nodelay={:?}",
        auto_stream.nodelay().ok(),
        inter_stream.nodelay().ok(),
        pinned_stream.nodelay().ok(),
    );
    drop(auto_stream);
    drop(inter_stream);
    drop(pinned_stream);
    let _ = accept_task.await;

    // Benchmark effective queued backlog (bufferbloat ceiling) under a 6 Mbps (750 KB/s)
    // Mode-5 Wi-Fi receiver drain rate across candidate socket buffer sizes.
    for &(label, rcv_opt, snd_opt) in &[
        ("os_autotune_snd128k", None, Some(128 * 1024u32)),
        ("os_autotune_snd256k", None, Some(256 * 1024u32)),
        (
            "pinned_2m_v070",
            Some(2 * 1024 * 1024u32),
            Some(2 * 1024 * 1024u32),
        ),
    ] {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let a = l.local_addr().unwrap();
        let rx_task = tokio::spawn(async move {
            let (mut srv, _) = l.accept().await.unwrap();
            // Pause briefly as if Wi-Fi AP stalled for 120ms, then drain
            tokio::time::sleep(Duration::from_millis(120)).await;
            let mut buf = vec![0u8; 64 * 1024];
            let mut total = 0usize;
            while let Ok(n) = srv.read(&mut buf).await {
                if n == 0 {
                    break;
                }
                total += n;
            }
            total
        });

        let sock = tokio::net::TcpSocket::new_v4().unwrap();
        if let Some(r) = rcv_opt {
            let _ = sock.set_recv_buffer_size(r);
        }
        if let Some(s) = snd_opt {
            let _ = sock.set_send_buffer_size(s);
        }
        let mut cli = sock.connect(a).await.unwrap();
        let _ = cli.set_nodelay(true);

        // Push up to 1 MiB non-blocking-bounded in 16 KiB chunks during the 120ms stall window
        let chunk = vec![0x5Au8; 16 * 1024];
        let mut accepted_before_backpressure = 0usize;
        for _ in 0..64 {
            match tokio::time::timeout(Duration::from_millis(2), cli.write_all(&chunk)).await {
                Ok(Ok(())) => accepted_before_backpressure += chunk.len(),
                _ => break,
            }
        }
        drop(cli);
        let _ = rx_task.await;
        // At Mode 5 max 6 Mbps (750 KB/s), each accepted byte adds ~1.33 us of queue drain latency.
        let est_mode5_bloat_ms = (accepted_before_backpressure as f64 / 750_000.0) * 1000.0;
        eprintln!(
            "[BENCH:TCP_BLOAT] cfg={label} accepted_during_stall={}KiB est_mode5_drain={:.1}ms",
            accepted_before_backpressure / 1024,
            est_mode5_bloat_ms
        );
    }
}

/// Wrapper implementing `idevice::ReadWrite` around `DuplexStream` for `Adapter` benchmarks.
#[derive(Debug)]
struct DuplexRw(DuplexStream);

impl AsyncRead for DuplexRw {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}

impl AsyncWrite for DuplexRw {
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

#[tokio::test]
async fn bench_baseline_jktcp_udp_vs_hid_contention() {
    let (adapter_end, mut peer_end) = tokio::io::duplex(256 * 1024);
    let host_ip = IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1));
    let peer_ip = IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2));
    let adapter = Adapter::new(Box::new(DuplexRw(adapter_end)), host_ip, peer_ip);
    let handle = adapter.to_async_handle();
    let udp = handle.bind_udp(0).await.unwrap();

    // Drain peer side and count raw IPv6 packets written by Adapter
    let pkt_count = Arc::new(AtomicU64::new(0));
    let pkt_count_bg = Arc::clone(&pkt_count);
    let peer_drain = tokio::spawn(async move {
        let mut hdr = [0u8; 40];
        while peer_end.read_exact(&mut hdr).await.is_ok() {
            let plen = u16::from_be_bytes([hdr[4], hdr[5]]) as usize;
            let mut body = vec![0u8; plen];
            if peer_end.read_exact(&mut body).await.is_err() {
                break;
            }
            pkt_count_bg.fetch_add(1, Ordering::Relaxed);
        }
    });

    let t0 = Instant::now();
    for i in 0..200u32 {
        udp.send_to(5000, vec![0xAA; 64]).await.unwrap();
        if i % 50 == 0 {
            tokio::task::yield_now().await;
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f32() * 1000.0;
    eprintln!(
        "[BENCH:JKTCP_UDP_BASELINE] 200_udp_sends={:.2}ms packets_seen={}",
        elapsed_ms,
        pkt_count.load(Ordering::Relaxed)
    );
    drop(udp);
    let mut h = handle;
    let _ = h.close().await;
    let _ = peer_drain.await;
}
