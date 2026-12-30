<div align="center">

<img src="website/public/favicon.svg" alt="iDock logo" width="84" height="84" />

# iDock

**Your phone. Your desktop. Seamlessly connected.**

High-performance, open-source mobile screen mirroring, remote control, PC audio, and file transfer for Windows — built in Rust.

**English** | [Tiếng Việt](README.vi.md)

[![Latest Release](https://img.shields.io/github/v/release/phohoccode/iDock)](https://github.com/phohoccode/iDock/releases/latest)
[![CI](https://github.com/phohoccode/iDock/actions/workflows/ci.yml/badge.svg)](https://github.com/phohoccode/iDock/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)](LICENSE-MIT)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4)](docs/INSTALLATION.md)
[![Rust](https://img.shields.io/badge/Rust-1.94%2B%20(pinned%201.100.1)-orange)](rust-toolchain.toml)
[![GitHub Stars](https://img.shields.io/github/stars/phohoccode/iDock?style=flat)](https://github.com/phohoccode/iDock/stargazers)
[![GitHub Downloads](https://img.shields.io/github/downloads/phohoccode/iDock/total)](https://github.com/phohoccode/iDock/releases)

[Features](#key-features) · [Screenshots](#screenshots) · [Compatibility](#supported-devices--compatibility) · [Performance](#performance-highlights) · [Download](#download--installation) · [Quick Start](#quick-start) · [Build](#build-from-source) · [Docs](#documentation)

</div>

---

## Overview

**iDock** is a local-only, single-binary Windows desktop application (GUI, CLI, and TUI) that brings non-jailbroken iPhones to your Windows 10/11 PC over **USB**, **Wi-Fi**, or **AirPlay** — with no cloud relay and no companion app required on the phone.

It combines GPU-accelerated screen mirroring, low-latency mouse and keyboard control (including native Vietnamese `VNI`/`Telex` input and two-way clipboard sync), Windows PC audio playback, and direct photo/file transfer in one Rust workspace.

> **Latest release:** **`v0.8.0`** (`x86_64-pc-windows-gnu`), introducing the Apple-style Tauri v2 Desktop App (`idock-desktop.exe`), **Android USB/Wi-Fi mirroring, control, audio & file transfer (`adb` / `scrcpy v3.3.4`)**, Android OEM USB driver diagnostics & troubleshooting guide, FPS & audio stability improvements, and single-active-session auto-switch stabilization.

---

## Key Features

| Feature | Status | What it does for you |
| --- | --- | --- |
| **iPhone Screen Mirroring** | Available | Streams live iPhone video inside a frameless, floating titanium-style iPhone chassis with clickable side hardware buttons and 90° rotation. |
| **Remote Control (USB & Wi-Fi)** | Available | Click, drag, scroll, pinch-to-zoom, and use edge gestures via native CoreDevice HID (`iOS 17+`) — no WebDriverAgent sideloading required. |
| **USB ↔ Wi-Fi Hot-Swap** | Available | Unplug USB to continue over Wi-Fi, or plug USB back in to upgrade throughput — with mid-gesture touch release protection to prevent stuck touches. |
| **Hardware Video Decoding (H.264 / HEVC)** | Available | Decodes via Windows Media Foundation (`D3D11VA`/`DXVA` when supported by your GPU/driver) with safe software fallback and accurate `BT.709` color range. |
| **GPU-Accelerated Rendering** | Available | Renders frames directly via `wgpu` (`DirectX 12` / `Vulkan`) with non-blocking swapchain presentation and aspect-preserving coordinate mapping. |
| **PC Audio Streaming (WASAPI)** | Available\* | Routes iPhone system audio (CoreDevice AAC-ELD `48 kHz` stereo) and AirPlay audio (`AAC-ELD` / `ALAC`) to Windows speakers/headphones with automatic output-device switching and optional phone speaker attenuation. |
| **AirPlay 2 View-Only Mode** | Experimental\*\* | Mirror screen and audio over Wi-Fi using built-in Control Center Screen Mirroring without enabling Developer Mode (no mouse/keyboard control). |
| **Vietnamese Typing (`VNI` / `Telex`)** | Available | Types all 134 Vietnamese accented characters directly via HID, compatible with UniKey, EVKey, and Windows IME, plus standard editing shortcuts. |
| **Two-Way Clipboard Sync** | Available | Copy and paste text directly between Windows and iPhone (`Ctrl+C`, `Ctrl+V`, `Ctrl+X`) via CoreDevice Pasteboard. |
| **Native File & Media Bridge** | Available | Export original uncompressed photos/videos (`/DCIM`) via a 4-column thumbnail grid or list view, and drag-and-drop files into a dedicated `iDock` folder over USB or Wi-Fi. |
| **Device Discovery & Diagnostics** | Available | Automatic USB (`usbmuxd`) and Wi-Fi (mDNS / RemotePairing) discovery, plus an 8-layer `idock doctor` engine with guided `--fix` actions and redacted `--json` output. |
| **Automatic Reconnect & Adaptive Engine** | Available | Monitors jitter, loss, and stalls to tune buffering, recover keyframes (`FIR`), and self-heal dropped control channels in place. |
| **Live Performance HUD (`Ctrl+Shift+F`)** | Available | Shows real-time FPS (source/decoded/presented), bitrate, decode/present latency, A/V sync, HID `P50/P95/P99`, HTTP/2 stalls, and tunnel retransmissions. |
| **Bilingual UI (English & Vietnamese)** | Available | Auto-detects Windows display language on first launch; switch anytime in **Control Hub → Settings**. |
| **Legacy WDA Compatibility Mode** | Available | Optional WebDriverAgent (`iOS 15+`) MJPEG + W3C Actions backend for older devices or custom setups. |
| **Android Support (`adb` / `scrcpy v3.3.4`)** | Available (`v0.8.0`) | Mirror, control (`Auto / 60 / 90 / 120 FPS`), stream Android 11+ audio over WASAPI, transfer photos/files over USB, ADB TCP/IP, or Wireless Debugging, with built-in OEM USB driver guidance. |
| **Apple-Style Desktop App (Tauri v2)** | Available (`v0.8.0`) | Redesigned Control Hub (`idock-desktop.exe`) paired with a dedicated-thread native `winit`/`wgpu` floating mirror engine and seamless single-device Auto-Switch. |
| **Multi-Device Simultaneous Windows** | Planned | Core session/budget architecture is in place; currently capped at `1` active session in `v0.8.0` for stability before re-enabling N-device concurrency. |

<sub>\* Release binaries optionally embed minimal LGPL FFmpeg `n7.1.1` `libavcodec` statically (`--features experimental-libavcodec-static`) for out-of-the-box AAC/AAC-ELD audio decoding; default source builds fall back to external `ffmpeg.exe` on `PATH`.</sub>  
<sub>\*\* AirPlay 2 uses `shairplay` (`LGPL-3.0-or-later`), which is subject to pending legal/provenance review for public binary redistribution. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [docs/release/third-party-policy.md](docs/release/third-party-policy.md).</sub>

---

## Screenshots

> Real desktop captures from iDock's UI (Control Hub captures show an earlier `v0.6.0` build footer; updated `v0.7.1` captures are tracked as a documentation refresh item).

| Floating iPhone Pro Window | Control Hub — Devices & Audio (Dark) |
| :---: | :---: |
| <img src="docs/screenshots/iphone-pro-floating.png" alt="Floating iPhone Pro mirror window rendered by iDock on Windows" width="250" /> | <img src="docs/screenshots/en/control-hub-devices.png" alt="iDock Control Hub Devices and Audio view in dark mode" width="340" /> |

| File Bridge — 4-Column Media Grid | File Bridge — `iDock` Folder |
| :---: | :---: |
| <img src="docs/screenshots/en/control-hub-files-media.png" alt="iDock File Bridge 4-column photo and video grid" width="340" /> | <img src="docs/screenshots/en/control-hub-files-apps.png" alt="iDock File Bridge dedicated iDock folder view" width="340" /> |

| 8-Layer Diagnostics (`Doctor`) | Settings & Language |
| :---: | :---: |
| <img src="docs/screenshots/en/control-hub-diagnostics.png" alt="iDock 8-layer diagnostics dashboard" width="340" /> | <img src="docs/screenshots/en/control-hub-settings.png" alt="iDock Control Hub settings view" width="340" /> |

---

## Supported Devices & Compatibility

| Mode | Devices & OS | Connection | Input Control | Clipboard | PC Audio | Extra Setup |
| --- | --- | --- | --- | --- | --- | --- |
| **Full Control (CoreDevice)** | iPhone, `iOS 17+` | USB or Wi-Fi (after 1-time USB pairing) | Mouse, touch, zoom, buttons, `VNI`/`Telex`, shortcuts | Two-way | Yes (WASAPI) | Developer Mode + Trust PC |
| **AirPlay (View-Only)** | iPhone, `iOS 17+` | Same Wi-Fi LAN | View only | No | Yes (WASAPI) | No Developer Mode needed |
| **Compatibility (WDA)** | iPhone, `iOS 15+` | USB or Wi-Fi | Mouse, zoom, Unicode/IME | Two-way text | No | Signed WebDriverAgent |
| **Demo Mode (`idock demo`)** | No phone needed | Local | Simulated | No | No | None |
| **Android (`idock-android`)** | Android (`adb` + `scrcpy v3.3.4`, audio requires Android 11+) | USB, ADB TCP/IP, or Wireless Debugging (Android 11+) | Mouse, drag, scroll, pinch, `Back/Home/Recents/Screen Off`, clipboard | Two-way | Yes (Android 11+, WASAPI) | USB Debugging (+ OEM USB driver e.g. Samsung USB Driver if needed; `adb` / `scrcpy-server v3.3.4` via Doctor) |

See [COMPATIBILITY.md](COMPATIBILITY.md) for codec, Windows N, and driver details.

---

## Performance Highlights

In `v0.7.1` (merged from `perf/wifi-control-latency` at `8eef2a5`, baseline `309a8b6`), iDock fixed several `v0.7.0` Wi-Fi control regressions and optimized the CoreDevice HTTP/2 HID client and vendored `jktcp` userspace tunnel stack.

The numbers below are **synthetic local transport benchmarks** measured on `x86_64-pc-windows-gnu` `--release` builds (`rustc 1.100.1`), not end-to-end physical-device input-to-photon measurements:

| Synthetic Benchmark | Baseline (`309a8b6` / `v0.7.0`) | Optimized (`v0.7.1` / `190015b`) | What changed |
| --- | --- | --- | --- |
| **HTTP/2 Continuous Drag** *(600 frames, 8 ms peer RTT)* | P99 `10.99 ms` · **7 stalls** (`96.40 ms`) | P99 `0.03 ms` · **0 stalls** (`0.00 ms`) | Proactive non-blocking `WINDOW_UPDATE` drain eliminates 64 KiB send-window stalls |
| **Simulated Wi-Fi TCP Stall Backlog** *(Mode 5, 6 Mbps)* | `1024 KiB` (`1398.1 ms` est. drain) | `272 KiB` (`371.4 ms` est. drain) | Removed `2 MiB` pinned `SO_RCVBUF`/`SO_SNDBUF`; restored Windows auto-tuning + `128 KiB` send buffer |
| **`jktcp` Outbox Batching** *(16 queued UDP packets)* | `16` transport writes | **`4` transport writes** (`0 ms` wait) | Cancel-safe, partial-write-safe 16 KiB batching (fewer TLS records) |
| **`jktcp` Adaptive RTO** *(260 ms + 330 ms AWDL spikes)* | `2` spurious retransmits (`200 ms` fixed) | **`0` spurious retransmits** (`500/400 ms` adaptive) | RFC 6298 adaptive RTO; real loss recovery measured at `511.4 ms` |
| **`jktcp` Inbound RTP Allocations** *(500 × 1200 B)* | ~5+ allocs/packet | **`1.00` allocs/packet** (`1202.1 B/pkt`) | Zero-copy framing & scratch buffers (verified with custom counting allocator) |
| **Mid-Gesture Hot-Swap Stress** *(200 gestures / 40 swaps)* | — | **0 stuck touches** | Atomic generation barrier + automatic `touch_up` on outgoing backend |

> **Important scope note:** The HTTP/2 framing P99 reduction (`10.99 ms → 0.03 ms`) measures isolated local flow-control stalls inside the HTTP/2 HID client — it does **not** mean end-to-end physical input-to-photon latency dropped 366×. Over Wi-Fi, real-world latency remains bounded by LAN RTT, iOS RF/AWDL spikes, and Apple's CoreDevice Mode 5 jitter buffer. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) for full methodology, caveats, and the physical-device benchmark procedure.

---

## System Requirements

- **OS:** Windows 10 or Windows 11 (x64).
- **GPU:** DirectX 12 or Vulkan-capable adapter and up-to-date driver.
- **iOS USB connectivity:** **Apple Devices** (Microsoft Store) or iTunes so `usbmuxd` listens on `127.0.0.1:27015`.
- **Developer Mode on iPhone:** Required only for **Full Control** (`iOS 17+`) and dev-signed WDA (`iOS 16+`). Not required for **AirPlay View-Only** or **USB File Bridge**.
- **Video codecs:** Windows Media Foundation with **HEVC Video Extensions** recommended for CoreDevice mirroring. On Windows N editions, install the **Media Feature Pack**.
- **Audio (source builds without embedded decoder):** `ffmpeg.exe` available in `PATH` when building without `--features experimental-libavcodec-static`.

Detailed setup instructions live in [docs/INSTALLATION.md](docs/INSTALLATION.md).

---

## Download & Installation

Download binaries from **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)**. Each release includes `SHA256SUMS.txt`, `artifact-manifest.json`, `compliance-report.json`, and `sbom.cdx.json`.

- **Installer (Recommended):** `iDock-v0.8.0-windows-x64-setup.exe` — per-user install (no Admin required), launches `idock-desktop.exe` by default, optional Desktop shortcut and user `PATH` integration for `idock.exe`.
- **Portable Archive:** `iDock-v0.8.0-windows-x64-portable.zip` — extract and launch `idock-desktop.exe` (or `idock.exe` for CLI / classic egui).
- **Standalone CLI/Classic Executable:** `idock-v0.8.0-windows-x64.exe` — standalone CLI and classic egui Control Hub binary with no installer required.

Verify file integrity before running:

```powershell
Get-FileHash .\iDock-v0.8.0-windows-x64-setup.exe -Algorithm SHA256
```

Compare the output against the matching entry in `SHA256SUMS.txt`.

---

## Quick Start

### Desktop Control Hub (Recommended)

Launch `idock.exe` to open the **Control Hub**, then pick a workflow:

1. **Full Control (USB / Wi-Fi):** Connect via USB, tap **Trust** on your iPhone, enable **Developer Mode** (click **Reveal Hidden Menu** if needed), and click **Connect**. Click **Pair Wi-Fi** once to use wireless mirroring and hot-swap later.
2. **AirPlay View-Only:** Click **View Only (AirPlay)** in the **Devices** tab, then select **iDock Desktop** in iPhone Control Center → **Screen Mirroring**.
3. **File & Media Bridge:** Open the **Files** tab to browse/export original `/DCIM` photos and videos or drag-and-drop files into the **`iDock`** folder.
4. **Offline Demo:** Run `idock demo` to test the floating window, controls, and HUD without a physical iPhone.

### Common CLI Commands

When `idock.exe` is on your `PATH` (or run from its folder):

```powershell
idock --version                 # Print version
idock                           # Launch Desktop Control Hub GUI
idock tui                       # Launch terminal dashboard (ratatui)
idock doctor                    # Run 8-layer diagnostics (--fix to repair, --json for redacted report)
idock devices                   # List discovered USB/Wi-Fi iPhones (--json supported)
idock inspect                   # Inspect iPhone OS, Developer Mode, DDI, and WDA status
idock ddi-mount                 # Download/sign/mount Developer Disk Image
idock wifi-pair                 # One-time USB-assisted Wi-Fi RemotePairing
idock connect                   # Mirror & control (auto USB/Wi-Fi with hot-swap)
idock connect --wifi            # Connect directly over Wi-Fi
idock airplay                   # Run standalone AirPlay receiver (View-Only)
idock demo                      # Launch 60 FPS offline interactive demo window
idock probe-stream --seconds 10 --prod-audio   # Headless CoreDevice video + audio probe
```

See [docs/USER_GUIDE.md](docs/USER_GUIDE.md) for the full command reference and configuration options.

---

## Keyboard Shortcuts & Controls

| Input | Action |
| --- | --- |
| Left Click / Hold & Drag | Tap / direct 120 Hz touch drag |
| Mouse Wheel | Scroll / vertical swipe |
| `Ctrl + Drag` / `Ctrl + Scroll` | Two-finger pinch-to-zoom |
| Right Click | Edge-swipe Back (configurable) |
| Middle Click / `Esc` / `Ctrl+Shift+H` | Home button |
| `F3` / `Ctrl+Shift+A` | App Switcher |
| `Ctrl+Shift+L` | Lock / Wake screen |
| `Ctrl+Shift+Up` / `Down` | Volume Up / Down |
| Click bezel buttons / `Alt + Drag` | Side hardware buttons / move floating window |
| `Ctrl + +` / `Ctrl + -` | Resize iPhone window |
| `Ctrl+Shift+R` | Rotate 90° (Portrait ↔ Landscape) |
| `Ctrl+Shift+T` | Toggle Always on Top |
| `Ctrl+Shift+S` | Save PNG screenshot to `Pictures\iDock` |
| `Ctrl+Shift+F` | Toggle live Performance HUD |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+X` | Two-way clipboard sync (when enabled) |
| `Ctrl+A` / `Z` / `Y` / `Ctrl+Shift+Z` | Select All / Undo / Redo |
| `Tab` / `Delete` / Arrow keys | Navigation and text editing keys |
| `Ctrl+Q` | Close mirror window |

---

## Architecture Overview

```mermaid
flowchart TB
    subgraph UI["User Interfaces (idock-cli, idock-window, idock-tui)"]
        HUB["Control Hub (egui + wgpu)"]
        WIN["Floating iPhone Window (winit + wgpu)"]
        TUI["Terminal Dashboard (ratatui)"]
        CLI["CLI (clap)"]
    end

    subgraph CORE["Core Runtime (idock-core, idock-diagnostics)"]
        CFG["Config, Adaptive Engine & Telemetry"]
        DOC["8-Layer Diagnostics (idock doctor)"]
        SWAP["Hot-Swap Supervisor (USB ↔ Wi-Fi)"]
    end

    subgraph IOS["iOS Transport & Input (idock-ios, idock-input)"]
        USB["USB / usbmuxd / RemotePairing"]
        TUN["CoreDevice Tunnel (patched jktcp)"]
        HID["Proactive HTTP/2 HID & File Bridge (AFC / House Arrest)"]
        WDA["Legacy WDA Backend (iOS 15+)"]
    end

    subgraph MEDIA["Media Pipeline (idock-video)"]
        VID["Video Decode: WMF D3D11VA / Software / MJPEG"]
        AUD["Audio: AAC-ELD / ALAC -> WASAPI (cpal)"]
        AIR["AirPlay 2 Receiver (shairplay)"]
    end

    HUB --> SWAP
    CLI --> SWAP
    TUI --> SWAP
    HUB --> DOC
    CLI --> DOC
    SWAP --> CFG
    SWAP --> USB
    SWAP --> TUN
    TUN --> HID
    TUN --> VID
    TUN --> AUD
    USB --> WDA
    AIR --> VID
    AIR --> AUD
    VID --> WIN
    WIN --> HID
```

*For the detailed 8-crate workspace diagram, hot-swap state machine, audio/video pipeline, and the separate **in-development** Android/multi-device architecture (`feat/android-multi-device`), see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).*

---

## Technology Stack

- **Language & Runtime:** Rust (edition 2021, MSRV `1.94`, pinned `1.100.1-x86_64-pc-windows-gnu`), `tokio`, `clap`.
- **UI & Graphics:** `winit`, `wgpu` (`DirectX 12` / `Vulkan`), `egui` + `lucide-icons`, `ratatui`.
- **iOS & Networking:** `idevice`, patched `third_party/jktcp`, `mdns-sd`, `reqwest` (`rustls-tls`), patched `third_party/shairplay` (AirPlay 2).
- **Media:** Windows Media Foundation (`D3D11VA`/DXVA via `windows`), `zune-jpeg`, `cpal` (WASAPI), `symphonia`, optional minimal LGPL FFmpeg `n7.1.1` static `libavcodec`.
- **Packaging:** Inno Setup 6 (`packaging/windows/idock.iss`), CycloneDX SBOM & PE verification scripts.

---

## Build from Source

Requires the pinned Rust GNU toolchain (`1.100.1-x86_64-pc-windows-gnu`) with MinGW `gcc` and `windres`:

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# 1. Verify toolchain and Cargo.lock
.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu

# 2. Default release build (no embedded FFmpeg; requires ffmpeg.exe on PATH for PC audio)
cargo build --locked --release --target x86_64-pc-windows-gnu --bin idock

# Optional: production-parity release build with minimal static LGPL FFmpeg n7.1.1 libavcodec
# .\scripts\build-ci-libavcodec.ps1
# cargo build --locked --release --target x86_64-pc-windows-gnu --features experimental-libavcodec-static --bin idock

# 3. Verify formatting, linting, tests, and native WMF decode
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu
cargo test --locked --workspace --lib --target x86_64-pc-windows-gnu
.\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
```

---

## Documentation

| Document | Description |
| --- | --- |
| [docs/INSTALLATION.md](docs/INSTALLATION.md) | Windows installer, portable ZIP, prerequisites, and SHA-256 verification |
| [docs/USER_GUIDE.md](docs/USER_GUIDE.md) | Workflows, File Bridge, Vietnamese typing, audio, HUD, and CLI reference |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Detailed workspace architecture, diagrams, and in-development Android design |
| [docs/PERFORMANCE.md](docs/PERFORMANCE.md) | Synthetic & physical-device benchmark methodology, results, and limits |
| [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | Common issues and `idock doctor` diagnostics guide |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Released, in-development, and planned milestones (no unconfirmed dates) |
| [COMPATIBILITY.md](COMPATIBILITY.md) | Modes, OS/codec matrix, and system requirements |
| [CHANGELOG.md](CHANGELOG.md) | Release history in Keep a Changelog format |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Development setup, testing, commit conventions, and PR workflow |
| [SECURITY.md](SECURITY.md) | Responsible disclosure, trust model, privacy, and advisory triage |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community behavior standards |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Third-party attribution, vendored crates, and distribution notes |

---

## Roadmap

- **Released (`v0.8.0`):** Apple-style Tauri v2 Desktop App (`idock-desktop.exe`), pure-Rust Android `adb` + pinned `scrcpy-server v3.3.4` mirroring/control/audio/file transfer, OEM USB driver diagnostics & guide, FPS & click-free audio stability optimizations, plus full iPhone CoreDevice USB/Wi-Fi mirroring, hot-swap, File & Media Bridge, bilingual UI, Vietnamese `VNI`/`Telex`, clipboard sync, and 8-layer `idock doctor`.
- **Planned:** Expanded physical hardware validation (A/V sync measurement, iPhone USB/Wi-Fi/AirPlay/Hot-Swap, Android USB & 120 Hz hardware), re-enabling N-device simultaneous mirror windows, and future cross-platform exploration.

See [docs/ROADMAP.md](docs/ROADMAP.md) for the full breakdown.

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request or filing an issue.

---

## Security

iDock runs locally without a cloud relay, redacts UDIDs and local IP addresses by default in `idock doctor --json`, and stores pairing keys locally under `%LOCALAPPDATA%\iDock`. Please review [SECURITY.md](SECURITY.md) before reporting vulnerabilities.

---

## Acknowledgements

iDock builds on outstanding open-source work including [idevice](https://github.com/jkcoxson/idevice) and [jktcp](https://github.com/jkcoxson/jktcp) (Jackson Coxson), [shairplay-rust](https://github.com/metaneutrons/shairplay-rust), [wgpu](https://github.com/gfx-rs/wgpu), [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [ratatui](https://github.com/ratatui/ratatui), [Symphonia](https://github.com/pdeljanov/Symphonia), [lucide-icons](https://github.com/WhySoBad/lucide-icons-rs), and [FFmpeg](https://ffmpeg.org/) (optional minimal LGPL static `libavcodec`). Full attributions are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

---

## License

Licensed under either of:

- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))

at your option. Third-party components retain their own licenses (including `shairplay` under `LGPL-3.0-or-later` and `Symphonia` under `MPL-2.0`); see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
