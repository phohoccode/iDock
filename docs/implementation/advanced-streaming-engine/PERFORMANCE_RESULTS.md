# Advanced Streaming Engine — Performance Results

> All numbers in this file are strictly measured on real local runs with explicit Git commit / working-tree context. Unmeasured metrics are explicitly marked `NOT TESTED` or `UNAVAILABLE`.

## Pre-Optimization Reference (Commit `49b3aa7` / `922b007` local host)
- **Strict Native WMF Fixture Decode**:
  - H.264 64×64 synthetic fixture (2 frames): `121 ms` total test wall time (includes COM + MFStartup + MFT activate + decode)
  - HEVC 64×64 synthetic fixture (1 frame): `62 ms` total test wall time
- **Prior Observed Live Wi-Fi Zero-WDA Probe (`922b007`, iPhone 14 Pro iOS 27.3 @ `192.168.2.88`)**:
  - Fast-path TCP connect to first decoded frame: `~1.09 s`
  - 2s probe: `108` decoded NV12 frames (`1184×2576`), `63.1 fps`, `9.03 ms` EMA decode (`p95 11.27 ms`), `3549 kbps`
- **Optical Capture-to-Display / Input-to-Photon Latency**: `NOT TESTED` (no high-speed optical camera / photodiode lab available).

## Post-Implementation Measurements (Working Tree on top of `49b3aa7`, Release `dist/idock.exe`)
- **Strict Native WMF Fixture Decode (`scripts/test-native-media.ps1 -Policy strict -Codecs h264,hevc`)**:
  - H.264 64×64 synthetic fixture (2 frames): `129 ms` total test wall time (`outcome=pass`, `reason=OK`, `candidates=1`)
  - HEVC 64×64 synthetic fixture (1 frame): `90 ms` total test wall time (`outcome=pass`, `reason=OK`, `candidates=1`)
- **Hot-Path Telemetry Overhead**:
  - Quantile sorting (`p50`/`p95`/`p99`/`max`) moved off the per-frame decode hot path into `TelemetryTracker::snapshot()` (O(1) bounded `VecDeque<f32>` push of max 128 samples on decode/upload/present).
  - Duplicate GPU texture uploads on chrome/hover redraws eliminated (`MediaId` equality guard in `PhoneWindow::poll_latest_frame`).
  - Producer-to-UI wakeups coalesced via lock-free `AtomicBool` (`FrameReadyNotifier`) — 100 burst signals collapse to 1 `winit` event while preserving zero missed wakes.
- **Live Wi-Fi Fast-Path Probe (`dist/idock.exe probe-stream --wifi --seconds 3`, 2026-12-10T17:28:30Z)**:
  - Cached endpoint Fast-Path TCP connect → TLS-PSK CDTunnel established (`MTU 16000`): **`272 ms`** (`17:28:30.359Z` → `17:28:30.632Z`).
  - CoreDevice `DisplayService` connected (`logical screen 393x852`).
  - Live HEVC video frame capture: **`BLOCKED / NOT TESTED`** during this run because iPhone returned `CoreDeviceError 9022: "A phone or VoIP call is currently in progress on the device."`.
- **Optical Capture-to-Display / Input-to-Photon Latency**: **`NOT TESTED / UNAVAILABLE`** (explicitly surfaced as `MetricConfidence::Unavailable` and `Quang học E2E: —` in Control Hub UI).
- **Release Binary Size**: `22,004,224` bytes (`20.98 MiB`, GNU Release `x86_64-pc-windows-gnu`).
