# iDock Advanced Streaming Engine — Final Implementation Report

- **Date**: 2026-12-10
- **Baseline Commit**: `49b3aa728a35f14e353a9d9e928748d570e60a6c` (`main`, `v0.2.0`)
- **Release Artifact**: `dist/idock.exe` (`22,004,224` bytes, SHA-256 `AC0C49164DE39489613119819931D87E1CE10D84B3432A50FD1786D29D8E90FB`)
- **Git Actions**: No commits, pushes, tags, or releases performed (kept uncommitted in working tree per execution rules).

## 1. Completed Scope (`VERIFIED` in Automated / Host Validation)

1. **`T01` — Stage Metrics, Truthful Presentation Counting & Timestamp Provenance (`S01`, `S03`, `S04`, `S10`, `S23` / `A01`, `A07`, `A13`)**:
   - Added `MediaId { epoch, sequence }`, `TimestampProvenance`, `FrameMeta`, and typed `RenderOutcome` (`NewFrameSubmitted`, `RepeatedRedraw`, `SurfaceReconfigured`, `NoFrame`).
   - Fixed `S03`: `GpuRenderer::render` returns `RenderOutcome` so swapchain `Lost`/`Outdated` reconfigurations and hover/chrome redraws never inflate `unique_frames_presented` or `unique_presented_fps`.
   - Fixed `S04`: AirPlay synthetic ticks are explicitly tagged `TimestampProvenance::Synthetic`; CoreDevice frames carry real 90 kHz RTP source timestamps (`SourceTicks { clock_hz: 90_000 }`).
   - Moved quantile calculation (`p50`/`p95`/`p99`/`max`) off the frame hot path into `TelemetryTracker::snapshot()`, added bounded 128-sample rings for decode, GPU upload, queue wait, frame age, present, and HID queue delay, and marked optical E2E confidence explicitly as `MetricConfidence::Unavailable`.
2. **`T02` — Backend Capabilities, Ownership & Monotonic Session Epochs (`S16`, `S17`, `S18` / `A05`, `A11`, `A14`)**:
   - Added `SessionEpochGuard` and honest `BackendStreamingCaps` matrix in `crates/idock-core/src/session_epoch.rs`.
   - Wired session epochs into `hotswap.rs`, `CoreDeviceHevcVideoSource`, `SwappableInputBackend`, and `PhoneWindow::poll_latest_frame` to reject stale-epoch frames across USB ↔ Wi-Fi hot-swaps.
3. **`T03` — Codec-Safe HEVC Compressed Queue & IDR Recovery (`S02`, `S07`, `S26` / `A02`)**:
   - Replaced raw `Vec<u8>` HEVC channel with bounded `CompressedAccessUnit` (16 AUs / 4 MiB byte budget) and pure Annex-B NAL inspector (`inspect_hevc_annex_b`) detecting VPS/SPS/PPS and IRAP keyframes.
   - Added `HevcRecoveryGate` in `crates/idock-video/src/coredevice.rs`: on RTP loss or queue overflow (`discontinuity = true`), flushes WMF MFT and drops broken non-IRAP P-slices until a clean IRAP/IDR arrives, counting `compressed_drops` and `discontinuities` accurately.
   - Separated intra-only complete-JPEG pre-decode shedding in `MjpegVideoSource` into `compressed_drops`.
4. **`T04` — Ordered HID Input Envelope & Hot-Swap Barriers (`S05`, `S18` / `A02`, `A14`)**:
   - Added `OrderedInputDispatcher` (`crates/idock-window/src/input_dispatch.rs`) replacing per-event `rt_handle.spawn` calls in `PhoneWindow` with a single strict-FIFO serial worker.
   - Coalesces only adjacent `TouchMove` events within the same epoch while preserving strict order of every edge event (`TouchDown`, `TouchUp`, `Tap`, `Drag`, `Pinch`, keyboard, hardware buttons).
   - Enforces epoch barriers (stale queued events discarded after hot-swap), measures `hid_queue_ms`, releases active presses on window focus loss, and emits best-effort `TouchUp` / `TOUCHSCREEN_STATE_RELEASE` on teardown in both `OrderedInputDispatcher` and `coredevice_stream.rs`.
5. **`T05` — Frame-Ready Presentation Scheduler & Pacing (`S03`, `S07`, `S11` / `A01`, `A02`, `A07`)**:
   - Added lock-free `FrameReadyNotifier` (`crates/idock-window/src/scheduler.rs`) coalescing producer frame-ready wakeups to at most 1 in-flight `winit` event while clearing the pending bit prior to polling `watch` (zero missed wakes).
   - Added `PresentModePolicy` (`LowLatencyMailbox` vs `BalancedFifo` with safe `Fifo` fallback) and eliminated redundant GPU texture uploads on repeated UI redraws.
6. **`T07`–`T08` — Read-Only Capability Matrix & Host-Only Adaptive Controller (`S08`, `S09`, `S10`, `S19` / `A05`, `A06`, `A13`)**:
   - Implemented deterministic `HostAdaptiveController` (`crates/idock-core/src/adaptive.rs`) with 3-tick escalation hysteresis, 5-tick calm recovery, 4-second dwell timer, epoch reset, and strict `AdaptationScope::ReceiverSideOnly` enforcement (never issues undocumented source encoder commands or restarts streams).
7. **`T13` — Unified Streaming Profiles & Live Performance Diagnostics UI (`S04`, `S11`, `S22`, `S24` / `A12`, `A13`)**:
   - Added `StreamingProfile` (`Auto`, `LowLatency`, `Balanced`, `HighQuality`) to `IdockConfig` with seamless legacy `config.json` migration (`#[serde(default)]` -> `Balanced`) and `resolve_effective_profile` mapping.
   - Added Apple-consistent Streaming Profile segmented selector in Control Hub Settings and compact live performance diagnostics card (`Unique FPS`, `Decode P95`, `Upload`, `Frame Age`, `Drops C/D`, `Reconfig`, `Clock Provenance`, `Phía PC` pressure badge, and explicit `Quang học E2E: —`) without adding any unproven 90/120 FPS claims.
   - Added `export_safe_telemetry_json` in `idock-diagnostics` applying full `redact_sensitive` scrubbing.
8. **`T14`–`T15` — Regression Verification, Strict WMF Lane & Release Build**:
   - `49/49` portable unit/integration tests PASS (`+17` new deterministic tests).
   - Strict native WMF lane PASS (`h264` 2 frames, `hevc` 1 frame).
   - Release binary `dist/idock.exe` built cleanly and verified with **0 direct `mfplat.dll` PE imports**.

## 2. Deferred / Blocked Branches (Honest Release Gate Status)

- **DEFERRED (Next Pass)**:
  - `T06` (`P03` / `A04`): WMF async MFT & D3D11/DXVA zero-copy GPU interop.
  - `T10`–`T12` (`P08`–`P10` / `A08`–`A11`): Real-time AirPlay/CoreDevice audio playback and A/V sync (`shairplay` LGPL / FairPlay HOLDs preserved).
- **BLOCKED / NOT TESTED (External Lab / Device Conditions)**:
  - `T09` (`P06` / `P07`): Native 90/120 FPS source & high-Hz display proof (`INCONCLUSIVE`, remains hidden).
  - `T07` live WDA knobs (`P04`): No WDA bundle installed on physical test iPhone.
  - Live post-implementation HEVC frame probe on physical iPhone: Fast-path TLS-PSK CDTunnel + DisplayService verified (`272ms`), video stream blocked during check by active phone/VoIP call (`CoreDeviceError 9022`).
  - Optical E2E latency (`P01` optical / `P07`), clean Windows N VM, code-signing, and third-party distribution legal sign-off (`T15` external gates).

## 3. Production Certification Verdict
- **Engine Critical Path (Host / Automated / Build Contract)**: **VERIFIED**.
- **Full Public Release Promotion**: **HOLD** until external clean-Windows, physical soak (outside active call), code-signing, and inherited legal HOLDs (`shairplay` / FairPlay / DDI) are cleared.
