# User Guide

This guide covers daily workflows, features, shortcuts, and CLI commands for **iDock `v0.7.1`**.

---

## 1. Operating Modes

### Full Control (CoreDevice, `iOS 17+`)
- Streams live HEVC video over **USB** (supports high-bitrate Mode 9 when negotiated) or **Wi-Fi** (after one-time USB-assisted pairing).
- Provides direct 120 Hz native HID touch/drag, scroll, pinch-to-zoom, bezel buttons, Vietnamese `VNI`/`Telex` typing, two-way clipboard sync, and low-latency PC audio.
- **Auto Hot-Swap:** Unplug USB to continue over Wi-Fi, or plug USB back in to upgrade throughput — without closing the mirror window. Mid-gesture swaps automatically release the outgoing backend to prevent stuck touches.

### AirPlay 2 View-Only (`iOS 17+`, Experimental)
- Click **View Only (AirPlay)** in Control Hub → **Devices** (or run `idock airplay`).
- On your iPhone, open **Control Center → Screen Mirroring → iDock Desktop**.
- Streams video and `AAC-ELD`/`ALAC` PC audio over Wi-Fi without Developer Mode. Does **not** support mouse/keyboard control or clipboard sync.

### Compatibility Mode (WebDriverAgent, `iOS 15+`)
- Uses a signed WDA runner (`MJPEG` video + W3C Actions input).
- Supports mouse, zoom, Unicode/IME typing, and two-way text clipboard. Does **not** stream PC audio.

### Offline Demo (`idock demo`)
- Runs a local 60 FPS interactive simulated phone window with no physical device required.

---

## 2. Native File & Media Bridge (`Files` Tab)

- **Export Original Photos & Videos (`/DCIM`):** Browse your library in a **4-column thumbnail grid** (or toggle to **List** view), preview items inline, open in Windows Photos/Media Player, or use **Backup New Photos** to export uncompressed originals (`.HEIC`, `.JPG`, `.PNG`, `.DNG`, `.MOV`, `.MP4`) while skipping files already saved locally.
- **Two-Way File Drop (`iDock` Folder):** Drag and drop files or folders onto the Control Hub or floating phone window to send them into the dedicated `iDock` folder (visible directly inside the iOS **Files** app).
- **Transport Switcher:** Switch between **`Auto · USB · Wi-Fi`** directly inside the **Files** tab.
- **Thumbnail Caching:** Uses a dual GPU LRU cache (180 images) and 50 MB disk cache for fast re-opening.

---

## 3. Vietnamese Typing & Two-Way Clipboard

- **Vietnamese Input:** In Full Control mode, iDock supports typing all 134 accented Vietnamese characters directly via HID. Choose **`VNI`** (default) or **`Telex`** in **Control Hub → Settings**. Works with UniKey, EVKey, and Windows IME.
- **Editing Shortcuts:** `Ctrl+A` (Select All), `Ctrl+Z` (Undo), `Ctrl+Y` / `Ctrl+Shift+Z` (Redo), `Tab`, `Delete`, `Backspace`, `Enter`, and Arrow keys.
- **Clipboard Sync:** `Ctrl+C`, `Ctrl+V`, and `Ctrl+X` synchronize text between Windows and iPhone via CoreDevice Pasteboard when enabled in Settings.

---

## 4. PC Audio & Streaming Profiles

- **PC Audio (WASAPI):** Routes CoreDevice `48 kHz` stereo `AAC-ELD` and AirPlay `AAC-ELD`/`ALAC` audio to your Windows speakers/headphones with automatic switching when you plug/unplug audio devices.
- **Auto-Mute iPhone Speaker:** Optionally attenuates the physical iPhone speaker pre-fader when streaming CoreDevice audio to Windows (preventing echo without muting PC audio) and restores volume when PC audio is turned off.
- **Streaming Profiles:** Choose *Auto*, *Low Latency*, *Balanced*, or *High Quality* depending on whether you prioritize latency or jitter tolerance.
- **Adaptive Streaming Engine:** Monitors packet loss, jitter, and usage context (gaming, video, typing) to tune buffering and recover stalled keyframes automatically.

---

## 5. Performance HUD (`Ctrl+Shift+F`)

Press **`Ctrl+Shift+F`** while focused on the mirror window to toggle the live telemetry overlay:

- **Video:** Source, decoded, and presented FPS, `1% Low`, bitrate (`Mbps`), color range, decode and present latency (`ms`), frame age `P50/P99`.
- **Audio:** Ring buffer occupancy, underruns/overruns, and A/V sync offset/drift.
- **HID & Transport:** Worker queue latency, HID send `P50/P95/P99`, HTTP/2 stalls (count & total ms), HID channel reopens, inner tunnel retransmissions, and software-estimated input-to-photon latency.

---

## 6. Keyboard Shortcuts & Mouse Controls

| Input | Action |
| --- | --- |
| Left Click | Tap |
| Left Hold & Drag | Direct 120 Hz touch drag |
| Mouse Wheel | Scroll / vertical swipe |
| `Ctrl + Left Drag` / `Ctrl + Scroll` | Two-finger pinch-to-zoom |
| Right Click | Edge-swipe Back (configurable) |
| Middle Click / `Esc` / `Ctrl+Shift+H` | Home button |
| `F3` / `Ctrl+Shift+A` | App Switcher |
| `Ctrl+Shift+L` | Lock / Wake screen |
| `Ctrl+Shift+Up` / `Down` | Volume Up / Down |
| Click bezel side buttons | Mute / Volume Up / Volume Down / Lock |
| Drag bezel / `Alt + Drag` | Move floating iPhone window |
| `Ctrl + +` / `Ctrl + -` | Resize floating window |
| `Ctrl+Shift+R` | Rotate 90° (Portrait ↔ Landscape) |
| `Ctrl+Shift+T` | Toggle Always on Top |
| `Ctrl+Shift+S` | Save PNG screenshot to `Pictures\iDock` |
| `Ctrl+Shift+F` | Toggle Performance HUD |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+X` | Two-way clipboard sync (when enabled) |
| `Ctrl+Q` | Close mirror window |

---

## 7. CLI Reference

All commands run via `idock <command>` (global flag: `-v` / `--verbose` for debug logging; `RUST_LOG` is also respected):

| Command | Description |
| --- | --- |
| `idock` / `idock gui` | Launch the Desktop Control Hub GUI (default when double-clicking `idock.exe`). |
| `idock tui` | Launch the interactive terminal dashboard (`ratatui`). |
| `idock devices [--json]` | List connected USB and Wi-Fi iOS devices. |
| `idock doctor [--json] [--no-redact] [--fix] [-y]` | Run 8-layer auto-diagnostics; `--json` redacts UDIDs/IPs by default. |
| `idock inspect [--json]` | Inspect iPhone hardware, iOS version, Developer Mode, DDI, RSD, and WDA bundles. |
| `idock ddi-mount` | Download, TSS-sign, and mount the Developer Disk Image. |
| `idock wifi-pair` | One-time USB-assisted Wi-Fi RemotePairing setup. |
| `idock wifi-forget <UDID>` | Revoke and delete locally stored Wi-Fi pairing keys for `<UDID>`. |
| `idock connect` *(alias: `mirror`)* | Open GPU mirror window. Flags: `--udid`, `--wifi [IP]`, `--wda-url`, `--mjpeg-url`, `--wda-bundle`, `--no-auto-wda`, `--backend <auto\|airplay\|mjpeg\|mock>`, `--fps <N>`, `--negotiator-mode <auto\|2\|5\|7\|9>`, `--poc-audio`. |
| `idock airplay` | Run standalone AirPlay receiver. Flags: `--name`, `--rtsp-port` (default `7000`), `--fps` (default `60`). |
| `idock demo [--fps <N>]` | Launch offline 60 FPS interactive demo window. |
| `idock probe-stream` | Headless CoreDevice HEVC + WMF + audio probe. Flags: `--seconds`, `--wifi`, `--prod-audio`, `--audio-volume`, `--audio-muted`, `--audio-device`, `--progress-secs`, `--fps`, `--negotiator-mode`, `--json`, `--poc-audio`, `--poc-audio-wav`, `--poc-audio-mkv`. |
| `idock probe-audio-masks` | Lab probe for CoreDevice `audioPayloads` bitmask over USB. |
| `idock probe-video-caps [--capture-ms <N>]` | Lab probe for CoreDevice video FPS negotiation over USB. |

---

## 8. Configuration & Language

Settings are saved per user under `%LOCALAPPDATA%\iDock`. From **Control Hub → Settings**, you can configure:
- Language (**English** / **Tiếng Việt**, auto-detected from Windows on first launch).
- Theme (**Dark** / **Light**).
- Vietnamese typing mode (**VNI** / **Telex**).
- Streaming profile, audio output device, volume, mute, and auto-mute iPhone speaker toggle.
- Clipboard sync and default export directory / `iDock` folder target.
