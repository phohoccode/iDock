# iDock — Architecture Specification

**iDock** is an open-source (`MIT OR Apache-2.0`), Windows-first Rust workspace for local mobile screen mirroring, remote control, PC audio, and direct file transfer.

This document describes the **active `main` architecture** (iOS USB/Wi-Fi/AirPlay, Android USB/Wi-Fi via pure-Rust ADB + pinned `scrcpy-server v3.2`, Tauri v2 Desktop App, and multi-device resource budgeting) along with the **Architecture & Maintainability Guardrails** enforced across the repository.

---

## 1. Active `v0.7.1` System Architecture (`main`)

```mermaid
flowchart TB
    subgraph UX["Presentation Layer"]
        HUB["Control Hub (egui + wgpu)<br/>idock-window::hub"]
        WIN["Floating iPhone Window (winit + wgpu)<br/>BT.709 Shader + HUD (Ctrl+Shift+F)"]
        TUI["Terminal Dashboard (ratatui)<br/>idock-tui"]
        CLI["CLI Entrypoint (clap)<br/>idock-cli"]
    end

    subgraph CORE["Core Runtime & Orchestration (idock-core)"]
        CFG["IdockConfig & platform_paths<br/>(%LOCALAPPDATA%\\iDock)"]
        ADAPT["Adaptive Streaming Engine<br/>(network_stats + adaptive)"]
        TEL["TelemetryTracker<br/>(FPS, Decode, Present, HID, H2 Stalls, Retrans)"]
        DIAG["8-Layer Diagnostics Engine<br/>(idock-diagnostics)"]
    end

    subgraph SWAP["Hot-Swap & Recovery (idock-cli)"]
        SUP["Hot-Swap Supervisor<br/>(USB <-> Wi-Fi)"]
        SWI["SwappableInputBackend<br/>(Atomic Generation Barrier)"]
    end

    subgraph IOS["iOS Transport & Services (idock-ios & idock-input)"]
        MUX["usbmuxd & mDNS Discovery"]
        PAIR["Lockdown / RemotePairing / AMFI / DDI"]
        TUN["CoreDevice TLS-PSK Tunnel<br/>(patched third_party/jktcp)"]
        HID["Proactive HTTP/2 HID Client<br/>(hid_h2.rs + touch_worker.rs)"]
        FB["File & Media Bridge<br/>(AFC + House Arrest + afc_fast)"]
        WDA["Legacy WDA Backend<br/>(idock-input::wda, iOS 15+)"]
    end

    subgraph MEDIA["Media Pipeline (idock-video)"]
        VDEC["Video Decode<br/>WMF D3D11VA / Software / zune-jpeg"]
        ADEC["Audio Decode<br/>static libavcodec (opt.) / external FFmpeg"]
        WAS["Audio Output<br/>cpal / Windows WASAPI + av_sync"]
        AIR["AirPlay 2 Receiver<br/>(patched third_party/shairplay)"]
    end

    CLI --> SUP
    HUB --> SUP
    TUI --> SUP
    CLI --> DIAG
    HUB --> DIAG
    SUP --> MUX
    SUP --> PAIR
    SUP --> TUN
    SUP --> SWI
    TUN --> HID
    TUN --> VDEC
    TUN --> ADEC
    MUX --> FB
    MUX --> WDA
    SWI --> HID
    SWI --> WDA
    AIR --> VDEC
    AIR --> ADEC
    ADEC --> WAS
    VDEC --> WIN
    WIN --> SWI
    WIN --> TEL
    HID --> TEL
    TUN --> TEL
    ADAPT --> TEL
    CFG --> SUP
```

---

## 2. Cargo Workspace Layout (`main`, `v0.7.1`)

```text
Cargo.toml                  # 8-crate workspace + [patch.crates-io] for jktcp & shairplay
crates/
├── idock-core/             # Domain types, config, errors, i18n, Adaptive Engine, A/V sync, telemetry
├── idock-ios/              # usbmuxd, mDNS, AMFI, DDI, CoreDevice USB/Wi-Fi, hid_h2, File Bridge
├── idock-diagnostics/      # 8-layer checks (AMDS, usbmuxd, pairing, Dev Mode, DDI, WDA, firewall, GPU/WMF)
├── idock-input/            # WDA HTTP/W3C Actions backend, CoordinateMapper, clipboard, VNI/Telex
├── idock-video/            # WMF D3D11VA/SW H.264/HEVC, CoreDevice AAC-ELD, AirPlay 2, MJPEG, mock
├── idock-window/           # Control Hub (egui + wgpu), floating iPhone window (winit + wgpu), HUD, thumb cache
├── idock-tui/              # Interactive ratatui dashboard
└── idock-cli/              # idock.exe binary (Zero-CMD Windows GUI, CLI subcommands, hot-swap supervisor)

third_party/
├── jktcp/                  # Patched userspace TCP/UDP stack (MIT)
└── shairplay/              # Patched AirPlay 2 receiver crate (LGPL-3.0-or-later)
```

---

## 3. Key Subsystems

### 3.1 CoreDevice Tunnel (`third_party/jktcp`)
- Patched via `[patch.crates-io]` to eliminate contention between HID TCP writes, UDP control datagrams (`FrameAck`/`RCTL`/`RTCP`), inbound RTP video packets, and retransmission timers:
  - **Fair 4-queue priority scheduler** (`MAX_HI_STREAK = 4` alternating UDP/RX yield, `MAX_RX_STREAK = 8`).
  - **Zero-wait 16 KiB outbox batching** (cancel-safe & partial-write-safe).
  - **RFC 6298 adaptive RTO** with Karn's algorithm (`500 ms` initial / `400 ms` min / `6400 ms` max on Wi-Fi) wired to `TelemetryTracker::tunnel_retransmits`.
  - **Low-allocation inbound RTP framing** (`try_frame_v6`, `process_udp_slice`, `for_each_udp`, reusable scratch buffers, allocation-free TCP checksum).

### 3.2 Control Input & Proactive HTTP/2 HID (`idock-ios::coredevice_stream`)
- `hid_h2.rs`: `ProactiveUhidClient` and `ProactiveIndigoClient` drain inbound `SETTINGS`, `WINDOW_UPDATE`, and `PING` frames non-blockingly before and after sends with a cancel-safe `write_outbox`, avoiding 64 KiB flow-control stalls during sustained drags.
- `touch_worker.rs`: Send-start `TouchMove` pacing (`10 ms` fast / `16 ms` congested on Wi-Fi; `0 ms` on USB and first move after `TouchDown`), plus point-bounded edge gesture detection across device sizes and orientations.
- `rtp_loop.rs`: Semantic-safe 5-slot `OutboundControlQueue` (`VideoFir` > `VideoRtcp` > `AudioRtcp` > `VideoFrameAck` > `VideoRctl`) and non-mutating `peek_report_metrics()` congestion checks.

### 3.3 Video & Audio Pipeline (`idock-video` & `idock-window`)
- **Video:** CoreDevice HEVC (USB Mode 9 / Mode 5 fallback, Wi-Fi Mode 5) and AirPlay H.264/HEVC decoded via Windows Media Foundation (`D3D11VA`/`DXVA` when supported, staging readback into `wgpu` textures with `BT.709` Limited `420v` / Full `420f` shader handling). Legacy WDA uses `zune-jpeg`.
- **Audio:** CoreDevice `48 kHz` stereo `AAC-ELD` and AirPlay `AAC-ELD`/`ALAC` decoded via optional static minimal LGPL FFmpeg `n7.1.1` `libavcodec` (`--features experimental-libavcodec-static`) or external `ffmpeg.exe`, resampled and played through `cpal`/WASAPI Shared with MMCSS thread priority, automatic default-device switching, and RTCP-SR clock drift tracking.

### 3.4 USB ↔ Wi-Fi Hot-Swap State Machine (`idock-cli::hotswap`)

```mermaid
stateDiagram-v2
    [*] --> Discovering
    Discovering --> StreamingUsb : USB Ready
    Discovering --> StreamingWifi : Paired Wi-Fi Ready
    StreamingUsb --> Recovering : USB Unplugged / Error
    StreamingWifi --> Recovering : Wi-Fi Drop / Timeout
    Recovering --> StreamingWifi : Wi-Fi Reconnected (Auto Release Old Touch)
    Recovering --> StreamingUsb : USB Reattached (Auto Release Old Touch)
    Recovering --> ErrorState : Recovery Budget Exhausted
    ErrorState --> Discovering : User Retry
```

- `SwappableInputBackend` guards live-touch fast-path calls with an atomic `ActiveBackendSlot` (`generation`, `recovering`, `active_touch_gen`, `interrupted_gesture`) and a post-`touch_down` generation barrier. Any mid-gesture swap triggers a best-effort `touch_up` release on the outgoing backend so touches do not stay stuck or leak onto the new backend.

### 3.5 Diagnostics & Privacy (`idock-diagnostics`)
- 8-layer checks: Apple Devices/AMDS, `usbmuxd`, pairing, AMFI Developer Mode, CoreDevice/DDI, WDA health, Windows Firewall & mDNS (`UDP 5353`), LAN/NIC, and GPU/WMF decode.
- `idock doctor --json` redacts UDIDs, device names, and private LAN IPs by default unless `--no-redact` is explicitly passed.

---

## 4. Android, Tauri Desktop & Multi-Device Architecture (`main`)

```mermaid
flowchart LR
    subgraph DESKTOP["Tauri Desktop & Multi-Device"]
        UI["Tauri Desktop UI<br/>(apps/desktop — React + Vite)"]
        SHELL["idock-desktop<br/>(Tauri v2 IPC Commands & State)"]
        MGR["Session & Resource Budget<br/>(idock-core::multi_device)"]
        MW["Mirror Manager & Phone Windows<br/>(idock-window::mirror_manager)"]
        ADB["idock-android<br/>Pure-Rust ADB Client (127.0.0.1:5037)"]
        SCR["Pinned scrcpy-server v3.2<br/>(SHA-256 verified, /data/local/tmp)"]
        ANNEX["WmfAnnexBVideoSource<br/>(idock-video::annex_b)"]
    end

    UI --> SHELL
    SHELL --> MGR
    MGR --> MW
    MGR --> ADB
    ADB --> SCR
    SCR --> ANNEX
    ANNEX --> MW
```

---

## 5. Architecture & Maintainability Guardrails

To keep the workspace maintainable without compromising low-latency streaming or hardware decode performance, all contributions follow these structural rules:

1. **Single Responsibility & High Cohesion:** Group code by cohesive domain boundary rather than letting single files accumulate unrelated concerns (e.g., splitting transport framing, protocol parsing, state transitions, and UI views into focused submodules).
2. **Explicit Layer Separation:** Keep **UI / presentation**, **state**, **business logic**, **transport / protocol**, and **tests** cleanly separated. Large test suites for performance-sensitive modules should live in sibling `*_tests.rs` files via `#[cfg(test)] #[path = "..._tests.rs"] mod tests;` so production code remains concise without altering runtime behavior.
3. **Clean Module Boundaries:** Avoid circular dependencies between sibling modules and avoid unnecessary multi-hop `pub use` chains. Export only the minimal stable API surface from each module's `mod.rs` / `lib.rs`.
4. **File-Size Thresholds (Advisory CI Check):**
   - **> 800 lines:** Review threshold — evaluate whether the file mixes distinct responsibilities and split along natural boundaries when it improves clarity.
   - **> 1,000 lines:** Requires an explicit justification if kept intact (such as a Red List hot-path, benchmark harness, diagnostic probe, generated code, or cohesive static lookup table).
   - **No mechanical splitting:** Never break apart tightly coupled logic purely to satisfy a line limit, and do not introduce out-of-scope architectural rewrites or extra dependencies.
   - CI executes `.\scripts\check-file-sizes.ps1` in **advisory warning mode** (`::warning::`), with explicit exemptions for Red List hot-paths, generated code, and benchmarks.
5. **Hot-Path Protection (Red List):** The following latency- and throughput-critical files are protected against speculative refactoring; changes require profiling evidence and `--release` regression verification:
   - `crates/idock-video/src/wmf/decoder_win.rs` (WMF H.264/HEVC decode loop)
   - `crates/idock-video/src/wmf/d3d11_dxva.rs` (D3D11/DXVA hardware surface management)
   - `crates/idock-video/src/audio/wasapi.rs` (WASAPI audio render loop & device hot-plug)
   - `crates/idock-video/src/audio/ring_buffer.rs` (lock-free audio ring buffer)
   - `crates/idock-video/src/audio/resampler.rs` (real-time PCM resampling)
   - `crates/idock-ios/src/coredevice_stream/rtp_loop.rs` (inbound RTP depacketizer & control queue)
   - `crates/idock-ios/src/coredevice_stream/touch_worker.rs` (HID touch pacing & gesture worker)
   - `crates/idock-ios/src/coredevice_stream/hid_input.rs` (HID report encoding & coordinate mapping)
   - `crates/idock-window/src/gpu.rs` (`wgpu` render pipeline & frame upload)
