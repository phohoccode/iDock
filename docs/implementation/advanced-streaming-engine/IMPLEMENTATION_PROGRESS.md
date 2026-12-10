# Advanced Streaming Engine — Implementation Progress

- **Baseline Commit**: `49b3aa728a35f14e353a9d9e928748d570e60a6c` (`main`, v0.2.0)
- **Current State**: Critical Path + Host-Only Adaptive + Profiles/Diagnostics (`T01`, `T02`, `T03`, `T04`, `T05`, `T07`, `T08`, `T13`, `T14`, `T15`) **IMPLEMENTED & VERIFIED** within local host/automated scope; optional PoC/legal-gated branches (`T06`, `T09`, `T10`–`T12`) preserved as **DEFERRED / BLOCKED** behind honest capability gates.
- **Release Binary**: `dist/idock.exe` (`22,004,224` bytes, SHA-256 `AC0C49164DE39489613119819931D87E1CE10D84B3432A50FD1786D29D8E90FB`, 0 direct `mfplat.dll` imports).
- **Automated Verification**: `49/49` portable workspace unit/integration tests PASS, strict native WMF `h264` + `hevc` PASS, `cargo fmt --all -- --check` PASS, `cargo clippy` PASS (0 new warnings in modified files), `dist/idock.exe doctor --json` PASS (`schema=idock.diagnostic_report.v2`, `redacted=true`, `10` checks).

## Task Status Matrix (DAG Order)

| Task | Title | Priority | Related Findings | Related ADRs | PoC Gate | Dependencies | Status |
|---|---|---|---|---|---|---|---|
| T01 | Stage metrics and baseline | P0 | S01, S03, S04, S10, S23 | A01, A07, A13 | P01 (host verified; optical NOT TESTED) | — | **VERIFIED** (host/unit; optical NOT TESTED) |
| T02 | Backend capabilities, ownership and epoch | P0 | S16, S17, S18 | A05, A11, A14 | — | T01 | **VERIFIED** |
| T03 | Codec-safe queues and decoded shedding | P1 | S02, S07, S26 | A02 | P02 (unit/gate verified) | T02 | **VERIFIED** |
| T04 | Ordered HID and input continuity | P1 | S05, S18 | A02, A14 | — | T02 | **VERIFIED** (unit/async; physical drag pending call end) |
| T05 | Frame-ready presentation scheduler | P1 | S03, S07, S11 | A01, A02, A07 | P02 | T02 | **VERIFIED** |
| T06 | WMF/D3D decoder and reduced-copy trials | P2 | S06, S07, S20 | A03, A04 | P03 | T03, T05 | **DEFERRED** (`PENDING POC`) |
| T07 | Encoder capability and safe negotiation | P2 | S08, S09 | A05, A06 | P04 (live WDA knobs BLOCKED) | T02 | **VERIFIED** (read-only matrix scope) |
| T08 | Adaptive policy and profiling | P2 | S09, S10, S19 | A05, A06, A13 | P05 (host simulation verified) | T03, T07 | **VERIFIED** (host-only `ReceiverSideOnly` scope) |
| T09 | Native high-FPS proof and scheduler qualification | P2 | S01, S03, S11, S12 | A01, A07, A12 | P06, P07 | T03, T05 | **BLOCKED** (`PENDING P06/P07`) |
| T10 | Authorized audio discovery | P2 | S13, S14, S21 | A08, A09 | P08 | T02 | **DEFERRED** (`PENDING POC / LEGAL HOLD`) |
| T11 | Endpoint playback and resilience | P2 | S14, S15 | A08, A09, A10 | P08, P09 | T10 | **DEFERRED** (`PENDING POC / LEGAL HOLD`) |
| T12 | A/V sync and drift policy | P2 | S04, S16 | A01, A11, A13 | P08–P10 | T02, T11 | **DEFERRED** (`PENDING POC`) |
| T13 | Profiles, diagnostics and settings | P3 | S04, S11, S22, S24 | A12, A13 | — | T02 | **VERIFIED** |
| T14 | Recovery and combined stress | P2 | S17, S18, S19, S25, S26 | A02, A14 | P11 (automated suite PASS) | T03, T04, T05 | **VERIFIED** (automated; physical soak pending) |
| T15 | Performance, privacy and release certification | P0 | S21, S22, S23 | A03, A08, A09, A13 | — | T13, T14 | **IMPLEMENTED / PARTIAL** (local build/PE/WMF/privacy PASS; external clean-Windows/optical/legal gates BLOCKED) |

## Files Changed / Added
- **Added**:
  - `crates/idock-core/src/session_epoch.rs` (T02: `SessionEpochGuard`, `SourceQualityControl`, `BackendStreamingCaps`)
  - `crates/idock-core/src/adaptive.rs` (T07/T08/T13: `StreamingProfile`, `EffectiveStreamingPlan`, `HostAdaptiveController`, hysteresis/dwell pressure classifier)
  - `crates/idock-window/src/input_dispatch.rs` (T04: strict-FIFO `OrderedInputDispatcher`, adjacent `TouchMove`-only coalescing, epoch barrier, stuck-touch teardown release)
  - `crates/idock-window/src/scheduler.rs` (T05: lock-free `FrameReadyNotifier` coalescer, `PresentModePolicy`)
  - `docs/implementation/advanced-streaming-engine/*.md` (12 tracking/validation reports)
- **Modified**:
  - `crates/idock-core/src/{lib.rs,video.rs,telemetry.rs,config.rs}`
  - `crates/idock-diagnostics/src/{lib.rs,model.rs}`
  - `crates/idock-ios/src/coredevice_stream.rs`
  - `crates/idock-video/src/{coredevice.rs,airplay.rs,mjpeg.rs,mock.rs}`
  - `crates/idock-window/src/{gpu.rs,lib.rs,hub.rs,screenshot_gen.rs}`
  - `crates/idock-cli/src/{hotswap.rs,gui_backend.rs,main.rs}`
