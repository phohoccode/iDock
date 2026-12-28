# Performance & Benchmark Documentation

This document records the methodology, build configuration, measured **synthetic** results, and hardware limits for **iDock `v0.7.1`** Wi-Fi control latency optimizations.

For the general production-parity hardware measurement SOP, see [docs/perf/production-benchmark-sop.md](perf/production-benchmark-sop.md). For startup/WMF regression budgets, see [docs/perf/baseline.md](perf/baseline.md).

---

## 1. Benchmark Context & Reproducibility

| Field | Value |
| --- | --- |
| **Baseline commit** | `309a8b6` (`v0.7.0`) |
| **Optimization branch** | `perf/wifi-control-latency` (`cd9e3c3` → `f6ea0cb` → `db37a87` → `d67cecd` → `1af2b1c`) |
| **Merged / Release commit** | `8eef2a5` (merge) · `190015b` (`v0.7.1`) |
| **Toolchain & Target** | `rustc 1.100.1-x86_64-pc-windows-gnu`, MinGW `gcc 16.2.0`, Windows 10/11 x64 |
| **Build configuration** | `--locked --release --target x86_64-pc-windows-gnu` |
| **Test suites** | `crates/idock-ios/tests/wifi_control_bench.rs`, `crates/idock-ios/tests/jktcp_alloc_bench.rs`, `crates/idock-cli/src/hotswap/swappable_input.rs` |
| **Measurement type** | **Synthetic local duplex/loopback benchmarks** (NOT physical iPhone input-to-photon) |

> **Important interpretation rule:** Never treat isolated synthetic transport metrics (such as HTTP/2 framing P99 dropping from `10.99 ms` to `0.03 ms`) as an end-to-end physical-device latency multiplier. Real Wi-Fi control latency is bounded by wireless RTT, iOS RF/AWDL scan spikes, and Apple's CoreDevice Mode 5 jitter buffer.

---

## 2. Reproducing Synthetic Benchmarks

```powershell
cargo test --locked --release -p idock-ios --test wifi_control_bench --test jktcp_alloc_bench --target x86_64-pc-windows-gnu -- --nocapture
cargo test --locked -p idock-cli --target x86_64-pc-windows-gnu -- --nocapture
```

---

## 3. Summary of Synthetic Results (`--release`)

| Optimization Area | Metric | Before (`v0.7.0` / Baseline) | After (`v0.7.1` / `190015b`) | Methodology |
| --- | --- | --- | --- | --- |
| **HTTP/2 Flow Control** | 600-frame continuous drag (8 ms peer RTT) | `P99 = 10.99 ms`, `max = 21.22 ms`, **7 stalls** (`96.40 ms`) | `P99 = 0.03 ms`, `max = 0.06 ms`, **0 stalls** (`0.00 ms`) | Mock iOS `dtuhidd` peer over `tokio::io::duplex` replenishing 64 KiB window every 16 KiB after 8 ms delay |
| **HTTP/2 Long Drag** | 120 s continuous drag (12,000 frames, ~2.8 MiB) | Stalls every 64 KiB | **0 stalls**, 100% frames delivered | `ProactiveUhidClient` unit stress test (`hid_h2.rs`) |
| **Wi-Fi TCP Bufferbloat** | Accepted backlog during 120 ms stall (Mode 5, 6 Mbps) | `pinned_2m_v070`: **`1024 KiB`** (`1398.1 ms` est. drain) | `os_autotune_snd128k`: **`272 KiB`** (`371.4 ms` est. drain) | Loopback TCP socket pushing 16 KiB chunks during 120 ms reader pause (`256 KiB` variant measured `400 KiB` / `546.1 ms`) |
| **`jktcp` HID Priority** | 100 HID TCP writes vs 300 UDP TX + 300 RTP RX (1200 B) | Single FIFO queue | HID `P50 = 0.01 ms`, `P95 = 0.17 ms`, `max = 0.32 ms`; UDP TX `300/300`, RTP RX `300/300`, TCP `24,000/24,000 B` | Fair 4-queue scheduler verified with zero starvation |
| **`jktcp` Outbox Batching** | 16 queued UDP packets | `16` transport writes | **`4` transport writes** (`0 ms` wait) | Counting transport wrapper; 400× 13 B partial-write torture preserved 100% IPv6 framing |
| **`jktcp` Adaptive RTO** | 260 ms + 330 ms simulated AWDL spikes | `fixed_200ms`: **2 spurious retransmits** | `adaptive_500_400ms`: **0 spurious retransmits** | Real single-packet drop recovered in `511.4 ms` (`retransmits = 1`) |
| **`jktcp` Inbound RTP Allocations** | 500 steady-state 1200 B IPv6+UDP packets | ~5+ allocs/pkt *(prior unpatched code path)* | **`1.00` allocs/pkt** (`1202.1 B/pkt`, 501 total) | Isolated `#[global_allocator]` counting test (`jktcp_alloc_bench.rs`) — strictly the single owned `UdpDatagram.data: Vec<u8>` sent over `mpsc` |
| **Hot-Swap Race Safety** | 200 concurrent gestures / 40 swaps | — | **0 stuck touches** | Multi-threaded `SwappableInputBackend` stress test |

*Note on RTP allocations:* We deliberately report **`1.00` allocs/pkt** rather than claiming "zero-allocation," because the owned payload buffer passed over the `mpsc` channel still allocates once per packet.

---

## 4. What Software Optimizations Fixed vs Physical Limits

### Fixed in Software (`v0.7.1`)
- `TouchMove` pacing stamped after `await` in `v0.7.0` compounded `RTT + 18 ms` and delayed the first move after `TouchDown`.
- `2 MiB` pinned Wi-Fi `CdTunnel` buffers disabled Windows TCP Receive Window Auto-Tuning and amplified stall backlog (`3.76×`).
- Fast 250 ms congestion RTCP RR checks fired too aggressively (`jitter >= 12 ms`) and mutated report metrics.
- `idevice::Http2Client` stalled every 64 KiB during continuous drags when no `recv()` was active.
- `jktcp` used a single FIFO queue, per-packet writes, fixed `200 ms` RTO (spurious TCP-over-TCP retransmits during AWDL spikes), and extra per-packet allocations.
- Normalized screen-edge zones overlapped bottom navigation elements and widened left-edge bands in landscape.

### Inherent Physical & Protocol Limits
- Over **Wi-Fi**, Apple CoreDevice runs inside a single TLS-PSK TCP tunnel using Mode 5 (`JBM=1` jitter buffer) and shares the radio with iOS AWDL/RF scans.
- Over **USB Type-C**, CoreDevice uses bulk plaintext framing with Mode 9 (`JBM=0`, ~0.5–2 ms RTT). Software optimization narrows Wi-Fi overhead significantly but cannot eliminate physical wireless RTT/jitter.

---

## 5. Physical-Device Verification Status

> **Status: `MANUAL VERIFICATION REQUIRED` for automated lab records.**  
> No physical iPhone was attached to the automated benchmark runner during the `v0.7.1` optimization pass (`idock devices --json` returned `[]`). Informal user smoke testing confirmed `v0.7.1` behavior before release, but repeatable physical-device lab metrics (end-to-end input-to-photon, P50/P95/P99 on 5 GHz Wi-Fi vs USB Mode 9) have **not** yet been recorded.

To collect production-parity physical-device measurements:

```powershell
.\scripts\benchmark-production-parity.ps1 `
  -BinaryPath target\x86_64-pc-windows-gnu\release\idock.exe `
  -Label wifi-v071 `
  -ExpectBackend static `
  -Transport wifi `
  -Seconds 60 `
  -ProgressSecs 15 `
  -SampleSecs 5
```

Check the live `Ctrl+Shift+F` HUD during a 60–120 s continuous drag for:
- `h2_stalls == 0`
- `reopen == 0`
- `retrans == 0` on clean LAN
- Responsive feel comparing Wi-Fi vs USB Type-C
