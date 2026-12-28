//! Quantitative heap-allocation benchmark for `jktcp` inbound RTP hot path (Requirement #11).
//!
//! Uses a custom `#[global_allocator]` wrapper around `std::alloc::System` in an isolated test
//! binary on a `current_thread` Tokio runtime to measure exact allocations per inbound IPv6+UDP
//! RTP packet — ensuring we report verified numbers rather than unverified claims.

use idevice::tcp::adapter::Adapter;
use idevice::tcp::packets::{Ipv6Packet, ProtocolNumber, UdpPacket};
use std::alloc::{GlobalAlloc, Layout, System};
use std::net::{IpAddr, Ipv6Addr};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, DuplexStream, ReadBuf};

struct CountingAllocator;

static TRACKING: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            ALLOC_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if TRACKING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            ALLOC_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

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

#[tokio::test(flavor = "current_thread")]
async fn bench_phase2_jktcp_inbound_rtp_allocations() {
    let host_v6 = Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1);
    let peer_v6 = Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2);
    let (adapter_end, mut peer_end) = tokio::io::duplex(512 * 1024);

    let adapter = Adapter::new(
        Box::new(DuplexRw(adapter_end)),
        IpAddr::V6(host_v6),
        IpAddr::V6(peer_v6),
    );
    let mut handle = adapter.to_async_handle();
    let udp = handle.bind_udp(0).await.unwrap();
    let dst_port = udp.local_port();

    // Pre-build one realistic 1200-byte RTP IPv6+UDP frame so packet creation itself is excluded.
    let rtp_payload = vec![0x80u8; 1200];
    let udp_pkt = UdpPacket::create(
        IpAddr::V6(peer_v6),
        IpAddr::V6(host_v6),
        6000,
        dst_port,
        &rtp_payload,
    );
    let raw_ip_frame = Ipv6Packet::create(peer_v6, host_v6, ProtocolNumber::Udp, 255, &udp_pkt);

    // Warmup 32 packets so HashMaps / VecDeques / mpsc chunks reach steady-state capacity.
    for _ in 0..32 {
        peer_end.write_all(&raw_ip_frame).await.unwrap();
        let dg = udp.recv().await.unwrap();
        assert_eq!(dg.data.len(), 1200);
    }

    // Measure 500 steady-state inbound RTP packets
    const PKTS: usize = 500;
    ALLOC_COUNT.store(0, Ordering::SeqCst);
    ALLOC_BYTES.store(0, Ordering::SeqCst);
    TRACKING.store(true, Ordering::SeqCst);

    for _ in 0..PKTS {
        peer_end.write_all(&raw_ip_frame).await.unwrap();
        let dg = udp.recv().await.unwrap();
        debug_assert_eq!(dg.data.len(), 1200);
    }

    TRACKING.store(false, Ordering::SeqCst);
    let total_allocs = ALLOC_COUNT.load(Ordering::SeqCst);
    let total_bytes = ALLOC_BYTES.load(Ordering::SeqCst);
    let allocs_per_pkt = total_allocs as f64 / PKTS as f64;
    let bytes_per_pkt = total_bytes as f64 / PKTS as f64;

    eprintln!(
        "[BENCH:JKTCP_ALLOC] pkts={PKTS} total_allocs={total_allocs} allocs_per_pkt={allocs_per_pkt:.2} bytes_per_pkt={bytes_per_pkt:.1}"
    );

    // Before Phase 2: ~5+ allocs/pkt (Ipv6Packet.payload Vec + UdpPacket.payload Vec + udp_drain Vec
    // + 2x Vec<u16> in write_buffer_flush + tokio::time::sleep timer node).
    // After Phase 2: expect <= 1.25 allocs/pkt (essentially only the single owned UdpDatagram.data Vec<u8>
    // transferred over mpsc + amortized mpsc block chunk).
    assert!(
        allocs_per_pkt <= 1.5,
        "expected <= 1.5 allocs/pkt on inbound RTP hot path, measured {allocs_per_pkt:.2}"
    );

    drop(udp);
    let _ = handle.close().await;
}
