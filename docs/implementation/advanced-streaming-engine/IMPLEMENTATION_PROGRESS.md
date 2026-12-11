# Advanced Streaming Engine — Implementation Progress

- **Base Commit**: `068c180` (`main`, v0.2.0) — built atop earlier Advanced Streaming Engine baseline (`49b3aa7`) + Vietnamese error catalog (`068c180`).
- **Current State (2026-12-11)**:
  - **`T01`–`T05`, `T06` (D3D11/DXVA Hardware-Decode Reduced-Copy + Pooled Buffer), `T07`–`T08`, `T11` (Lock-Free WASAPI Playback Engine), `T12` (Provenance-Gated A/V Sync Engine), `T13`–`T15`**: **IMPLEMENTED & VERIFIED** within local host/automated/native-GPU/native-WASAPI scope.
  - **`T09` (Native 90/120 FPS Source)**: **BLOCKED** by Apple CoreDevice fixed `VCMediaNegotiationBlobV2` (`idevice 0.1.68` exposes no 90/120 FPS knob) + lack of live >60 unique source FPS capture (`P06`) and optical/ETW lab (`P07`). Host decode (>1,937 FPS) & pacing telemetry (`source_fps`, `fps_1pct_low`, `monitor_refresh_hz`) verified; 90/120 FPS UI toggle remains honestly hidden.
  - **`T10` (Production Audio Streaming Activation)**: **IMPLEMENTED (Opt-In / Flag-Off) & COMPLIANCE-HELD** — CoreDevice audio RTP observer (`P08`) wired; AirPlay `IdockAirPlayAudioHandler` wired behind `AirPlayConfig::enable_audio = false` default so `shairplay` LGPL-3.0 / FairPlay provenance HOLDs (`docs/release/distribution-approval.json`) remain fail-closed.
- **Release Candidate Binary**: `dist/idock.exe` (`22,221,312` bytes / `21.19 MiB`, SHA-256 `5b3af14ed0cc3fb99dfe2085aefec153cc483c3febe38744507dd7a441f721f3`, **0 direct `mfplat.dll` AND 0 direct `d3d11.dll` PE imports**).
- **Automated + Native Verification**: `61/61` portable workspace unit/integration tests PASS, strict native WMF `h264` + `hevc` PASS, native `P03` DXVA A/B benchmark PASS (`500/500` GPU frames on `Intel(R) UHD Graphics`), native `P09` WASAPI shared endpoint PASS (`Speakers (Realtek(R) Audio)`, 48 kHz 2ch, 0 underruns), `cargo fmt --all -- --check` PASS, `cargo clippy` PASS, `dist/idock.exe doctor --json` PASS (`schema=idock.diagnostic_report.v2`, `redacted=True`, `10` checks).

## Task Status Matrix (DAG Order)

| Task | Title | Priority | Related Findings | Related ADRs | PoC Gate | Dependencies | Status |
|---|---|---|---|---|---|---|---|
| T01 | Stage metrics and baseline | P0 | S01, S03, S04, S10, S23 | A01, A07, A13 | P01 (host verified; optical NOT TESTED) | — | **VERIFIED** (host/unit; optical NOT TESTED) |
| T02 | Backend capabilities, ownership and epoch | P0 | S16, S17, S18 | A05, A11, A14 | — | T01 | **VERIFIED** |
| T03 | Codec-safe queues and decoded shedding | P1 | S02, S07, S26 | A02 | P02 (unit/gate verified) | T02 | **VERIFIED** |
| T04 | Ordered HID and input continuity | P1 | S05, S18 | A02, A14 | — | T02 | **VERIFIED** (unit/async; physical soak pending) |
| T05 | Frame-ready presentation scheduler | P1 | S03, S07, S11 | A01, A02, A07 | P02 | T02 | **VERIFIED** |
| T06 | D3D11/DXVA hardware decode & reduced-copy GPU pipeline | P2 | S06, S07, S20 | A03, A04 | P03 (**CONDITIONAL GO: Reduced-Copy**; True Zero-Copy **NO-GO** on `wgpu 24.0.5`) | T03, T05 | **VERIFIED** (`HardwareDecodeReducedCopy` + `FrameBufferPool` + dynamic `d3d11.dll` + safe fallback) |
| T07 | Encoder capability and safe negotiation | P2 | S08, S09 | A05, A06 | P04 (live WDA knobs BLOCKED) | T02 | **VERIFIED** (read-only matrix scope) |
| T08 | Adaptive policy and profiling | P2 | S09, S10, S19 | A05, A06, A13 | P05 (host simulation verified) | T03, T07 | **VERIFIED** (host-only `ReceiverSideOnly` scope) |
| T09 | Native high-FPS proof and scheduler qualification | P2 | S01, S03, S11, S12 | A01, A07, A12 | P06 (**BLOCKED**), P07 (**PARTIAL: Host >1937 FPS; Optical BLOCKED**) | T03, T05 | **BLOCKED** (source >60 FPS unproven; honest telemetry wired, 90/120 toggle hidden) |
| T10 | Authorized audio discovery & streaming engine | P2 | S13, S14, S21 | A08, A09 | P08 (**PARTIAL / COMPLIANCE HOLD**) | T02 | **IMPLEMENTED (OPT-IN / LEGAL HOLD)** (CoreDevice RTP observer + opt-in AirPlay handler `enable_audio=false`) |
| T11 | Windows WASAPI lock-free audio playback & resilience | P2 | S14, S15 | A08, A09, A10 | P09 (**PASS** on Realtek WASAPI 48kHz) | T10 | **VERIFIED** (host/native WASAPI; physical Bluetooth/USB hot-unplug soak pending) |
| T12 | Provenance-gated A/V sync & drift policy | P2 | S04, S16 | A01, A11, A13 | P10 (**PASS (Engine/Unit)**; Live shared A/V clock **BLOCKED** by P08/Legal HOLD) | T02, T11 | **VERIFIED (Engine)** (strictly rejects Synthetic/Unavailable clocks) |
| T13 | Profiles, diagnostics and settings | P3 | S04, S11, S22, S24 | A12, A13 | — | T02 | **VERIFIED** (expanded with GPU transfer mode, adapter, monitor Hz, Source FPS, 1% Low, Audio/A-V sync status) |
| T14 | Recovery and combined stress | P2 | S17, S18, S19, S25, S26 | A02, A14 | P11 (automated + 1000-frame pool & 50-cycle DXVA flush stress PASS) | T03, T04, T05 | **VERIFIED** (automated; multi-hour physical iPhone soak pending) |
| T15 | Performance, privacy and release certification | P0 | S21, S22, S23 | A03, A08, A09, A13 | — | T13, T14 | **IMPLEMENTED / PARTIAL** (local build/PE/WMF/DXVA/WASAPI/privacy PASS; external clean-Windows/optical/legal gates HOLD) |

## Files Added / Modified in This Phase (On Top of `068c180`)
- **Added**:
  - `crates/idock-core/src/pool.rs` (`FrameBufferPool`, `PooledBytes` zero-realloc frame recycler + 1000-frame HD stress test)
  - `crates/idock-core/src/av_sync.rs` (`AvSyncEngine`, `AvSyncState`, provenance-gated drift/offset estimator + unit tests)
  - `crates/idock-video/src/d3d11_dxva.rs` (dynamic System32 `d3d11.dll` loader, `D3d11DxvaContext`, `IMFDXGIDeviceManager` integration, cached staging readback, TDR device-loss detection)
- **Modified**:
  - `Cargo.toml` (declared `Win32_Graphics_Dxgi_Common` feature on existing `windows 0.58` dependency — zero lockfile/crate additions)
  - `crates/idock-core/src/{lib.rs,video.rs,telemetry.rs,error_vi.rs,platform_paths.rs}`
  - `crates/idock-ios/src/coredevice_stream.rs` (P08 non-RTCP audio RTP observer)
  - `crates/idock-video/src/{lib.rs,wmf_platform.rs,wmf.rs,coredevice.rs,airplay.rs,audio.rs,mjpeg.rs,mock.rs}`
  - `crates/idock-video/tests/native_media.rs` (`p03_benchmark_dxva_reduced_copy_vs_cpu_baseline` real GPU A/B benchmark)
  - `crates/idock-window/src/{gpu.rs,lib.rs,hub.rs,scheduler.rs}`
  - `crates/idock-cli/src/main.rs`, `crates/idock-cli/build.rs`
  - `docs/implementation/advanced-streaming-engine/*.md`
