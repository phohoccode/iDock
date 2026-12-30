# Changelog

All notable changes to **iDock** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0] - 2026-12-30

### Added
- **Apple-Style Desktop App (`idock-desktop` / `apps/desktop`):** Consolidated Tauri v2 + React 19 + Tailwind CSS v4 Control Hub (`idock-desktop.exe`) alongside `idock.exe`, featuring centered Dynamic Island status pill, responsive maximize, Mini Bar, quick hardware controls, live audio device refresh, bilingual VI/EN UI, AirDrop-style drag-and-drop overlay, and isolated-thread native `winit`/`wgpu` mirror engine (`idock-mirror-loop`).
- **Android USB OEM Driver Diagnostics & Brand Troubleshooting Guide:** Added automatic OEM USB driver detection in `idock-diagnostics` (`Doctor`) and an in-app troubleshooting modal in `apps/desktop` covering Samsung (`Samsung Android USB Driver`), Xiaomi/POCO, OPPO/Realme/OnePlus, Vivo/iQOO, Google Pixel, and generic Android devices.
- **Android Support (`idock-android`, pinned `scrcpy-server v3.3.4`):** Pure-Rust ADB client, SHA-256 verified `scrcpy-server v3.3.4`, USB/Wi-Fi/Wireless Debugging (mDNS), Auto-Reconnect, `PhysicalDeviceId` deduplication, Android 11+ WASAPI audio, and Android File & Media Bridge.
- **Maintainability Guardrails:** Completed Maintainability Refactor Waves 1–4 across non-hot-path modules (preserving all Red List hot paths) and added advisory file-size CI check (`scripts/check-file-sizes.ps1`).

### Performance & Stability
- **Click-Free Audio Trim Crossfade (`idock-video/src/audio/ring_buffer.rs`):** Replaced hard gain drop on ring-buffer trim with a lock-free, zero-allocation `4 ms` cosine crossfade to reduce audible trim clicks/pops.
- **Transport- & Profile-Aware Audio Buffer Policies (`wasapi.rs`, `adaptive/engine.rs`):** Unified single-owner audio target control with sticky `90 s` underrun cushion, watermark invariant checks, and single-layer silence shedding (`target + 60 ms`), preserving `LowLatency` for latency-sensitive workflows.
- **Android Wi-Fi Stability-First `Auto` Mode (`idock-android/src/auto_fps.rs`):** Defaults Android Wi-Fi `Auto` to `60 FPS / 6 Mbps / max_size 1440` when not manually overridden, while preserving manual `Fixed 90 / 120 FPS` and active USB refresh rates.
- **Monitor-Aware Present Mode Hook (`idock-window`):** Added `IDOCK_PRESENT_MODE=fifo|immediate` hook; retained `Immediate` as default after 144 Hz Intel UHD Vulkan A/B benchmarking showed `Fifo` reduced throughput by `8.1%`.
- **Dynamic Source-Cadence Telemetry & Monotonic Demo Pacing (`idock-core`, `idock-video/src/mock.rs`):** Derived active frame-time cadence dynamically from actual source FPS (`24/30/60/90/120 FPS`) with cadence-shift resets (never masking dropped frames or network stalls), and replaced relative sleep drift in `MockVideoSource` with monotonic deadline pacing (`43.0 → 59.2 FPS` live `demo --fps 60` at `1.5–2.6%` CPU).

### Verification & Known Limitations
- **Verified on physical hardware:** 20-minute Samsung SM-S908E (Android 16) Wi-Fi session (10m active + 10m soak) with static `libavcodec` (`AAC 128 kbps`, `672×1440`, `60 FPS / 6 Mbps`) and 5× interleaved H.264/HEVC DXVA A/B benchmarks. Does not claim zero crackle or absolute locked 60 FPS under all network conditions.
- **Not verified in this cycle (`NOT VERIFIED`):** Quantitative A/V Sync measurement, Android USB live run, OPPO regression on the new audio/FPS pipeline, iPhone USB/Wi-Fi/AirPlay/Hot-Swap live tests, 120 Hz Android hardware, and multi-device concurrency (capped at `1` active session).

## [0.8.0-beta.1] - 2026-12-29 *(Pre-release / Beta)*

### Added
- **New Apple-Style Desktop App (`idock-desktop` / `apps/desktop`):** Tauri v2 + React 19 + Tailwind CSS v4 Control Hub with centered Dynamic Island status pill, responsive maximize support, collapsible Mini Bar, quick hardware controls, live audio controls, bilingual Vietnamese/English UI, and AirDrop-style drag-and-drop overlay, backed by a dedicated-thread native `winit`/`wgpu` mirror engine (`idock-mirror-loop`).
- **Android Mirroring, Control, Audio & File Bridge (`idock-android`):**
  - Pure-Rust ADB smart-socket client with pinned `scrcpy-server v3.2` (SHA-256 verified), USB, ADB TCP/IP, Android 11+ Wireless Debugging (mDNS), Auto-Reconnect, and strict `PhysicalDeviceId` deduplication.
  - Separate Android `Auto / 60 / 90 / 120 FPS` and `Native / Max size 1600 px / 1280 px` settings (`90 FPS` verified on OPPO Reno 6 5G over Wi-Fi at `Max size 1600 px`; `120 FPS` real-device verification pending).
  - Android 11+ 48 kHz stereo audio over WASAPI with automatic video-only fallback on Android < 11.
  - Native Android File & Media Bridge (`/sdcard/DCIM`, `/sdcard/Pictures`, `/sdcard/Movies`, `/sdcard/Download/iDock`), strict USB/Wi-Fi transport selection, hot-plug sync, and Wi-Fi thumbnail throttling during active mirroring.
  - 4-layer Android diagnostics checks, ADB auto-fix helpers, and smart platform filters in `Doctor`.
- **Release Packaging & Build Workflow:** Upgraded `release.ps1`, `release.yml`, `ci.yml`, `validate-release-artifacts.ps1`, and `idock.iss` to build and package `idock-desktop.exe` (+ `WebView2Loader.dll`) as the default GUI app alongside `idock.exe`, plus SemVer pre-release/beta tag support and faster Rust dev builds (`line-tables-only`, bundled `ld.lld`, portable `.cargo/config.toml` aliases).

### Changed & Fixed
- **Single-Active-Session Auto-Switch (`MAX_CONCURRENT_SESSIONS = 1`):** Enforced single active mirror session with global `session_transition_lock`, synchronous `oneshot` open/close barriers in `PhoneWindowManagerHandle`, automatic `release_active_touch()` on window shutdown, `180 ms` teardown settle, and `ClipboardLoopGuard` cleanup (preserving multi-session core primitives for future re-enablement).
- **Android Wi-Fi Smoothness & Frame Pacing:** Bounded TCP backpressure with 2-second IDR cadence, 64 KiB buffered readers, zero-wait `TouchMove` coalescing, fixed mouse-drag frame starvation on Windows `WM_MOUSEMOVE`, and audio overrun storm mitigation.

## [0.7.1] - 2026-12-28

### Performance
- **Wi-Fi Touch Pacing:** Measured `TouchMove` pacing from **send start** (`10 ms` fast / `16 ms` congested) instead of post-send, removed artificial delay immediately after `TouchDown`, and kept `0 ms` pacing on USB.
- **Wi-Fi Socket Bufferbloat Reduction:** Removed `2 MiB` pinned TCP buffers on Wi-Fi `CdTunnel` sockets (preserving Windows TCP Receive Window Auto-Tuning with `SO_SNDBUF = 128 KiB` and `TCP_NODELAY`), reducing simulated stall backlog from `1024 KiB` to `272 KiB` (`3.76×`), and removed redundant `4 MiB` allocations on periodic `usbmuxd` polls.
- **Proactive HTTP/2 HID Client:** Added cancel-safe `ProactiveUhidClient` / `ProactiveIndigoClient` that drains inbound `SETTINGS`, `WINDOW_UPDATE`, and `PING` frames non-blockingly before and after sends — eliminating 64 KiB flow-control stalls in synthetic 600-frame (`7 → 0` stalls, P99 `10.99 ms → 0.03 ms`) and 120 s continuous-drag benchmarks.
- **Semantic-Safe Outbound RTP Control Queue:** Replaced FIFO `mpsc::channel(48)` with a 5-slot priority queue (`FIR` > `RTCP` > `AudioRtcp` > `FrameAck` > `RCTL`) and raised fast 250 ms congestion RTCP RR thresholds (`jitter >= 35 ms` or `loss >= 2.0%`) using non-mutating metric peeks.
- **Vendored `jktcp` Tunnel Optimizations (`third_party/jktcp`):**
  - Fair 4-queue HID priority scheduling preventing starvation of UDP control, inbound RTP/TCP ACKs, and RTO maintenance.
  - Zero-wait, partial-write-safe, cancel-safe 16 KiB outbox batching (16 → 4 transport writes in synthetic bursts).
  - RFC 6298 adaptive RTO (`500 ms` initial / `400 ms` min on Wi-Fi), eliminating spurious TCP-over-TCP retransmissions under simulated 260 ms / 330 ms Wi-Fi spikes.
  - Reduced inbound RTP heap allocations to `1.00` allocation per 1200 B packet (verified via counting allocator benchmark).

### Added
- **Expanded Control Telemetry & HUD (`Ctrl+Shift+F`):** Added HID queue/send `P50/P95/P99`, HTTP/2 stall counts/duration, HID channel reopens, inner tunnel retransmissions, frame age `P50/P99`, and software-estimated input-to-photon latency.

### Fixed
- **Point-Bounded Screen-Edge Gestures:** Switched edge-swipe detection from pure normalized percentages to point-bounded zones (`TOP <= min(44pt, 5.5%)`, `BOTTOM <= min(28pt, 4.2%)`, `LEFT <= min(16pt, 4%)`, `75 ms` edge hold) tested across iPhone SE, Pro, Pro Max, and Landscape orientations.
- **Race-Safe Mid-Gesture Hot-Swap:** Hardened `SwappableInputBackend` with atomic generation ownership, post-`touch_down` generation barrier, and automatic best-effort `touch_up` release on the outgoing backend (verified across 200-gesture / 40-swap stress tests with zero stuck touches).

## [0.7.0] - 2026-12-20

### Added
- **Bilingual App Interface (English & Vietnamese):** Auto-detects Windows display language on first launch with manual switching in **Control Hub → Settings**, covering tabs, statuses, adaptive alerts, and guided error messages.

### Performance
- **Video Pipeline & FPS:** Non-blocking Control Hub presentation, HUD caching, lock-free telemetry hot paths, SWAR HEVC scanning, single-readback WMF frame draining, decoupled non-blocking RTCP outbound sends, `250 ms` keyframe recovery (`FIR`), and Wi-Fi socket tuning *(the `2 MiB` Wi-Fi buffer was subsequently replaced in `0.7.1`)*.
- **PC Audio Stability:** Real-time WASAPI MMCSS priority, automatic default audio device hot-switching, zero-click cubic resampler with 2-pole anti-aliasing filter, frame-aligned SPSC ring buffer, Wi-Fi burst cushions (`60 / 85 / 140 ms`), full reprime on Wi-Fi/AirPlay, and `2 ms` post-PLC crossfade.
- **File Transfer Acceleration:** `TCP_NODELAY` on `usbmuxd`, zero-copy sliding-window pipelined AFC transfers (`afc_fast`), parallel DCIM/upload workers, House Arrest session caching, and background thumbnail decoding.
- **Wi-Fi Control Resilience:** Lock-free input dispatch epoch reads, `55 Hz` Wi-Fi pacing *(improved in `0.7.1`)*, and in-place HID/Indigo RSD self-healing without interrupting video or audio.

### Fixed
- **Dynamic Island & Edge-Swipe Disambiguation:** Separated taps/holds on the Dynamic Island or screen edges from system edge swipes.
- **WMF Reusable Output Buffer Safety:** Extracted reusable output samples before the next drain to prevent blank/cleared frames on pooled CPU decode paths.

## [0.6.0] - 2026-12-14

### Added
- **Adaptive Intelligence Streaming Engine:** Monitors jitter, loss, congestion, and usage context (gaming, video, typing) to tune buffering, select optimal decoders, and recover from stalls.
- **Native File & Media Bridge (USB & Wi-Fi):** Uncompressed `/DCIM` photo/video export with incremental backup, 4-column thumbnail grid and list toggle, live preview, and AirDrop-style drag-and-drop into a dedicated `iDock` folder (`Auto · USB · Wi-Fi` switcher).

### Performance
- **Large Photo Library & Wi-Fi Turbo:** Fast Wi-Fi library scanning, 60 s warm session cache, `1 MiB` USB / `256 KiB` Wi-Fi transfer chunks, dual GPU LRU (180 images) + 50 MB disk thumbnail cache, viewport cancellation, `100 ms` scroll debounce, `O(1)` selection counter, and 4-thread parallel USB scan (> 2,000 items).
- **Control Hub Liquid Glass Polish:** Unified `540 × 700` layout at 60 FPS, simplified copy, and Light Mode visibility fixes.

## [0.5.0] - 2026-12-13

### Added
- **USB High-Bitrate Mode 9 (`20–40 Mbps`, native `1179×2556`, `JBM=0`) & Mode 2:** Automatic negotiation with safe fallback to Mode 5.
- **BT.709 `420v` (Limited) / `420f` (Full) Color Pipeline:** Synchronized across WMF DXVA, `wgpu` shader (`chassis.wgsl`), and screenshots.
- **Live Performance HUD (`Ctrl+Shift+F`) & Telemetry:** Source/negotiated/decoded/presented FPS, `1% Low`, bitrate, color range, decode/present latency, CPU, audio underruns/overruns, and A/V sync.
- **Production Parity Benchmark Harness:** Added `scripts/benchmark-production-parity.ps1` and `docs/perf/production-benchmark-sop.md`.

### Performance
- **DWM `Immediate` Present Mode:** Lowered `Present Latency P95` to `0.3–0.4 ms` on high-refresh displays; separated source-adjusted vs raw frame time.
- **OLS Clock Drift & Post-Decode Video Anchor:** Long-window OLS drift estimation (`-54 ppm` USB / `+37 ppm` Wi-Fi in reference tests).
- **`HighQuality` Audio Buffer Tuning:** Configured `110/280 ms` (USB) and `130/360 ms` (Wi-Fi) cushions for zero underrun/overrun in 5-minute soak tests while preserving `LowLatency` and `Balanced` profiles.

### Fixed
- **Wi-Fi Infinite-GOP Livelock:** Synchronized `awaiting_keyframe` between `HevcRecoveryGate` and `rtp_loop.rs`, pausing `frame_ack` on dropped P-frames and retrying `FIR` every `500 ms`.

## [0.4.1] - 2026-12-12

### Performance
- Removed `WaitUntil` frame holding on USB 60 FPS paths affected by the 15.6 ms Windows timer resolution.
- Zero-repack 256-byte-aligned NV12 GPU upload from D3D11/DXVA.
- Switched *High Quality* profile to `SmoothMailbox` presentation, added Windows MMCSS audio thread priority, and reused resampler/jitter buffers.

### Added
- Smooth Catmull-Rom cubic resampling with post-underrun crossfade and automatic WASAPI output device recovery.

### Fixed
- Resolved USB FPS drops (60 → 25–30 FPS) under the *High Quality* profile and improved CoreDevice/AirPlay audio jitter handling.

## [0.4.0] - 2026-12-11

### Added
- **AirPlay PC Audio:** Decodes AAC-ELD and ALAC audio to Windows WASAPI in AirPlay View-Only mode.
- **Automatic iPhone Speaker Attenuation:** Lowers physical iPhone speaker volume pre-fader when streaming CoreDevice audio to PC, restoring it when PC audio is turned off (toggleable in Settings).
- **Vietnamese HID Typing (`VNI`/`Telex`) & Two-Way Clipboard Sync:** 134 accented Vietnamese characters plus editing shortcuts and `Ctrl+C/V/X` via CoreDevice Pasteboard.

### Changed
- Refactored 14 large modules across `crates/` into focused submodules with full API parity.
- Improved UI guidance for re-pairing revoked Wi-Fi RemotePairing keys.

### Fixed
- Clean Wi-Fi pairing validation and reset flow after revoking trust on iPhone.
- Pre-fader iPhone speaker attenuation preventing PC audio from muting alongside the phone.

## [0.3.0] - 2026-12-11

### Added
- **CoreDevice Native Audio + RTCP-SR A/V Sync:** AAC-ELD `48 kHz` stereo over USB/Wi-Fi to WASAPI Shared with optional static LGPL `libavcodec` or external `ffmpeg.exe`.
- **USB ↔ Wi-Fi HID Hot-Swap Recovery:** Cancels hanging HID calls on unplug and migrates video, audio, and HID to Wi-Fi without closing the window.
- **D3D11/DXVA Decode & Streaming Profiles:** Added *Auto / Low Latency / Balanced / High Quality* profiles.

## [0.2.0] - 2026-12-10

### Added
- Developer Mode onboarding (`AMFI` reveal), auto/manual 90° landscape rotation, and manual Windows release pipeline (`workflow_dispatch`).

## [0.1.0] - 2026-12-10

### Added
- Desktop Control Hub GUI (`egui` + `wgpu`), floating titanium-style iPhone Pro window, Zero-WDA USB/Wi-Fi CoreDevice mirroring with hot-swap, and 8-layer `idock doctor` diagnostics.
