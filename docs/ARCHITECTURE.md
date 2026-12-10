# iDock — Software Architecture Specification

**iDock** is an open-source (MIT / Apache-2.0), pure-Rust, single-binary CLI/TUI + GPU-accelerated desktop mirroring and control tool for non-jailbroken iPhones, engineered Windows-first with clean cross-platform abstractions.

---

## 1. High-Level System Architecture

```mermaid
flowchart TB
    subgraph UX["User Interfaces (idock-cli)"]
        CLI["CLI Commands (clap)<br/>connect | mirror | devices | doctor | wda"]
        TUI["TUI Dashboard (ratatui)<br/>Devices | Metrics | Diagnostics | Logs"]
        WIN["Native GPU Window (winit + wgpu)<br/>60fps Frame Display + Mouse/Keyboard/IME/Clipboard"]
    end

    subgraph CORE["Core Runtime & Orchestration (idock-core)"]
        SM["Session Manager & Self-Healing State Machine"]
        CFG["Config & Telemetry Bus (FPS, RTT, Bitrate, Drops)"]
        DIAG["8-Layer Auto-Diagnostics Engine (idock-diagnostics)"]
    end

    subgraph PROTOCOL["iOS & Network Protocol Layer"]
        DEV["idock-ios<br/>usbmuxd Client (127.0.0.1:27015)<br/>Lockdown / Pairing / CoreDeviceProxy (iOS 17+)"]
        INP["idock-input (Pluggable InputBackend)<br/>Default: WdaInputBackend (HTTP keep-alive + W3C Actions)<br/>Future: HidBridgeInputBackend"]
        VID["idock-video (Pluggable VideoSource + VideoDecoder)<br/>Tier 1: Local AirPlay Receiver (mDNS/RTSP/H.264+Audio)<br/>Tier 2: WDA MJPEG over usbmuxd/LAN (zune-jpeg)<br/>Tier 3: Mock Frame Generator"]
        DEC["Hardware / Software Decode<br/>Win32 Media Foundation (D3D11VA) + openh264 / zune-jpeg"]
    end

    CLI --> SM
    CLI --> DIAG
    TUI --> SM
    TUI --> DIAG
    WIN <--> SM
    SM --> DEV
    SM --> INP
    SM --> VID
    VID --> DEC
    DEC --> WIN
    DIAG --> DEV
    DIAG --> INP
    DIAG --> VID
```

---

## 2. Cargo Workspace Layout

The project uses a clean multi-crate Cargo workspace so each subsystem is independently testable, loosely coupled, and pluggable:

```text
d:\Project\iDock\
├── Cargo.toml                      # Workspace manifest (edition 2024 / 2021, LTO release profile)
├── LICENSE-MIT
├── LICENSE-APACHE
├── README.md
├── docs/
│   ├── RESEARCH.md                 # Protocol & Windows feasibility research
│   └── ARCHITECTURE.md             # This specification
└── crates/
    ├── idock-core/                 # Shared domain types, telemetry metrics, config, errors, traits
    ├── idock-ios/                  # usbmuxd protocol client, device discovery, USB port-forwarding, iOS 17+ CoreDevice abstraction
    ├── idock-diagnostics/          # 8-layer auto-diagnostics engine (AMDS, usbmuxd, pairing, WDA, firewall, mDNS, LAN, GPU/WMF) + --fix + JSON export
    ├── idock-input/                # Pluggable InputBackend trait, WDA HTTP/W3C Actions client, coordinate mapper, clipboard & Vietnamese/Unicode helper
    ├── idock-video/                # Pluggable VideoSource/VideoDecoder traits, WDA MJPEG streaming source + zune-jpeg SIMD decoder, AirPlay receiver skeleton (mDNS/RTSP), Windows Media Foundation probe, Mock source
    ├── idock-window/               # Native GPU renderer (winit + wgpu RGBA/NV12 shader) + mouse/drag/scroll/pinch/keyboard/shortcut capture
    ├── idock-tui/                  # Interactive ratatui dashboard (Devices, Live Telemetry, Diagnostics, Logs)
    └── idock-cli/                  # Main binary (`idock.exe`): clap subcommands, orchestration, single-binary entrypoint
```

---

## 3. Core Pluggable Interfaces (`idock-core`)

### 3.1 `InputBackend` Trait
Decouples desktop input translation from the iOS transport:
- `connect()` / `health_check()`
- `screen_size() -> ScreenSize` (logical iOS points vs video pixels)
- `tap(x, y)`
- `drag(from, to, duration_ms)` / `swipe(...)`
- `pinch(center, scale, velocity)` (triggered by `Ctrl + Mouse Drag` or `Ctrl + Scroll`)
- `type_text(text)` (supports Unicode/Vietnamese via WDA keys or pasteboard fallback)
- `press_button(HardwareButton)` (`Home`, `VolumeUp`, `VolumeDown`, `Lock`)
- `get_clipboard()` / `set_clipboard(text)`

### 3.2 `VideoSource` & `VideoDecoder` Traits
Decouples network transport from decoding and GPU upload:
- `VideoFrame { width, height, format: PixelFormat::Rgba8 | Nv12, pts_us, data }`
- `VideoSource` pushes latest decoded frames into a **lock-free / latest-frame ring slot (drop-oldest policy)** so render latency never accumulates into a multi-second queue if a frame stalls.
- **Automatic Fallback Policy**: If AirPlay is unavailable or stalls, `SessionManager` gracefully falls back to `MjpegVideoSource` (via WDA over `usbmuxd` or LAN) and reports the transition in the TUI telemetry panel.

---

## 4. Input Coordinate Mapping & Desktop UX

1. **Aspect-Preserving Letterbox Math**:
   - The native `wgpu` window scales the iPhone frame proportionally (`fit-to-window`) while supporting dynamic rotation (Portrait ↔ Landscape).
   - Every mouse coordinate `(win_x, win_y)` is mapped cleanly through the inverse viewport transform into normalized `[0.0, 1.0]` coordinates, then multiplied by the iPhone's **logical point dimensions** (`WdaScreenSize`, e.g., `393 × 852` on iPhone 15 Pro rather than physical pixels `1179 × 2556`).
2. **Mouse Gesture Translation**:
   - Left Click (< 180 ms, movement < 8 px) → `tap(x, y)`
   - Left Press + Move + Release → `drag(start, end, elapsed_ms)`
   - Mouse Wheel → vertical/horizontal `swipe` centered at cursor
   - `Ctrl + Left Drag` or `Ctrl + Scroll` → symmetric 2-finger `pinch` (zoom in/out)
   - Right Click → configurable (default: iOS edge-swipe Back or Home)
3. **Keyboard & Shortcuts**:
   - Printable text (including Vietnamese Unicode from Windows IME via `winit` `WindowEvent::KeyboardInput` logical `text`) → dispatched to `type_text`.
   - Desktop shortcuts:
     - `Ctrl+Shift+H` / `Middle Click`: Home
     - `Ctrl+Shift+L`: Lock / Wake screen
     - `Ctrl+Shift+Up/Down`: Volume Up / Down
     - `Ctrl+C` / `Ctrl+V`: Sync clipboard between Windows (`arboard`) and iPhone (WDA pasteboard)
     - `Ctrl+Shift+S`: Save PNG screenshot locally
     - `Ctrl+Shift+D`: Trigger quick diagnostics overlay/log

---

## 5. Runtime Self-Healing & Diagnostics Architecture

```mermaid
stateDiagram-v2
    [*] --> Discovering
    Discovering --> Probing : Device Selected (USB/Wi-Fi)
    Probing --> Diagnosing : Probe Error
    Diagnosing --> Recovering : Auto-Fix / Fallback Available
    Diagnosing --> ErrorState : User Action Required (Trust / DevMode / Sign WDA)
    Probing --> Streaming : Video + Input Ready
    Streaming --> Recovering : Disconnect / Frame Timeout (>2.5s)
    Recovering --> Streaming : Reconnected / Switched Fallback
    Recovering --> ErrorState : Max Retries Exceeded
    ErrorState --> Probing : User Retry ('r')
```

- **Redaction Guarantee**: When running `idock doctor --json`, UDIDs, device names, and private LAN IPs are deterministically hashed/masked by default (unless `--no-redact` is explicitly passed) so users can safely paste reports into GitHub issues.

---

## 6. Milestone Delivery Plan

- **Milestone 1 (Delivered Now — Working Rust MVP)**:
  - Complete 8-crate Cargo workspace (`idock.exe`) compiling cleanly on Windows.
  - Native `usbmuxd` binary/plist client (`127.0.0.1:27015`) for real USB/Wi-Fi device discovery and TCP port forwarding (zero external runtime dependencies).
  - Full 8-layer `idock doctor` diagnostics engine (real Windows Service/AMDS check, `usbmuxd` socket check, device discovery, WDA health probe, Windows Firewall rule check, mDNS/Bonjour UDP 5353 check, LAN/NIC & RTT check, GPU/`wgpu` adapter + Media Foundation check) with `--json`, `--fix`, and unit tests.
  - Complete `WdaInputBackend` (W3C Actions tap, drag/swipe, pinch-to-zoom, Unicode/Vietnamese typing, hardware buttons, clipboard sync) + `MjpegVideoSource` (`zune-jpeg` SIMD decoder) + `MockVideoSource` (live animated 60fps demo mode so everything can be tested immediately even without an iPhone connected).
  - AirPlay local receiver module (`_airplay._tcp` / `_raop._tcp` mDNS advertiser + RTSP control server foundation) ready for Milestone 2 FairPlay/H.264/Audio completion.
  - Full `winit` + `wgpu` GPU-accelerated native mirror window with letterbox coordinate mapping, mouse/drag/scroll/pinch/keyboard/clipboard handling, and FPS telemetry.
  - Full `ratatui` TUI Dashboard (`idock` / `idock tui`) with tabbed Devices, Diagnostics, Live Metrics, and Logs views + keybindings to launch Mirror or Demo Window directly.
- **Milestone 2 (AirPlay H.264/HEVC + Windows Media Foundation D3D11VA + Audio)**:
  - Complete FairPlay/HAP SRP pairing & AES-128-CTR decryption in `idock-video::airplay`.
  - Complete `IMFTransform` D3D11VA hardware H.264/HEVC decoder + NV12→RGBA `wgpu` shader + `cpal` ALAC/AAC audio output.
  - Integrate `idevice` CoreDeviceProxy userspace tunnel + `testmanagerd` WDA auto-launcher for seamless one-click iOS 17–26+ startup.
- **Milestone 3 (Packaging & Polish)**:
  - GitHub Actions Windows x64/ARM64 release builds, Scoop & Winget manifests, multi-device TUI switcher, and optional ESP32 BLE HID hardware plugin.
