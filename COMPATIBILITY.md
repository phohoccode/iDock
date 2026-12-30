# Compatibility Matrix

This matrix reflects **iDock `v0.8.0`** on [GitHub Releases](https://github.com/phohoccode/iDock/releases). Each release attaches `artifact-manifest.json`, `SHA256SUMS.txt`, `compliance-report.json`, and `sbom.cdx.json`.

---

## Modes Overview

| Mode | Status | Devices & OS | Connection | Input Control | Clipboard Sync | PC Audio | Extra Setup |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Full Control (CoreDevice)** | Available | iPhone, `iOS 17+` | USB or Wi-Fi (after 1-time USB pairing) | Mouse, drag, scroll, pinch, bezel buttons, `VNI`/`Telex`, shortcuts | Two-way (`Ctrl+C/V/X`) | Yes (WASAPI + optional iPhone speaker attenuation) | Trust PC + Developer Mode |
| **AirPlay 2 (View-Only)** | Experimental\* | iPhone, `iOS 17+` | Same Wi-Fi LAN | View only | No | Yes (`AAC-ELD` / `ALAC` → WASAPI) | No Developer Mode required |
| **Compatibility (WDA)** | Available | iPhone, `iOS 15+` | USB or Wi-Fi | Mouse, zoom, Unicode/IME | Two-way text | No | Signed WebDriverAgent (`iOS 16+` requires Dev Mode for dev signing) |
| **Offline Demo (`idock demo`)** | Available | No phone required | Local | Simulated | No | No | None |
| **Android (`idock-android`)** | Available (`v0.8.0`) | Android (`adb` + `scrcpy v3.3.4`, audio requires Android 11+) | USB, ADB TCP/IP, or Wireless Debugging (Android 11+) | Mouse, drag, scroll, pinch, `Back/Home/Recents/Screen Off`, `Auto/60/90/120 FPS` | Two-way (`Ctrl+C/V/X`) | Yes (Android 11+, 48 kHz WASAPI) | USB Debugging (+ OEM USB driver such as Samsung Android USB Driver when required; `adb` & pinned `scrcpy-server v3.3.4` via Doctor) |

<sub>\* AirPlay 2 uses `shairplay` (`LGPL-3.0-or-later`), currently gated under pending legal/provenance review for public redistribution — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).</sub>

---

## Windows Host Requirements

| Component | Requirement | Notes |
| --- | --- | --- |
| Operating System | Windows 10 / 11 (x64) | Tested target: `x86_64-pc-windows-gnu`. macOS and Linux are not currently supported. |
| GPU & Driver | DirectX 12 or Vulkan | Required for `wgpu` rendering of the Control Hub and floating phone window. |
| Desktop UI Runtime | Microsoft Edge WebView2 Runtime (built into Windows 11 & updated Windows 10) | Required by `idock-desktop.exe` (bundled with `WebView2Loader.dll`). Classic `idock.exe` CLI/egui hub works without WebView2. |
| USB Transport (iOS) | Apple Devices (Microsoft Store) or iTunes | Provides `usbmuxd` on `127.0.0.1:27015`. Not required for Android-only users. |
| USB / Wi-Fi Transport (Android) | Android Platform Tools (`adb`) + pinned `scrcpy-server v3.3.4` (+ OEM USB driver if needed) | Optional — never required for iPhone-only users. Installable on demand via `Doctor → Auto-Fix`; Samsung phones on Windows often require the official Samsung Android USB Driver. |
| Video Decode | Windows Media Foundation (`H.264` / `HEVC`) | Install **HEVC Video Extensions** if missing. On Windows N editions, install the **Media Feature Pack** and reboot. |
| Hardware Acceleration | `D3D11VA` / DXVA (when supported by GPU/driver) | Falls back safely to software decoding when unavailable; reduced-copy paths still perform a staging readback. |
| Audio Decoder | Static LGPL FFmpeg `n7.1.1` `libavcodec` *(embedded in release builds with `experimental-libavcodec-static`)* | Default source builds without that feature fall back to external `ffmpeg.exe` on `PATH` (or alongside `idock.exe`). |

---

## Feature & Language Notes

- **Native File & Media Bridge:** Export uncompressed photos/videos (`/DCIM`, 4-column thumbnail grid or list view) and drag-and-drop files into the dedicated `iDock` folder over USB or Wi-Fi. USB File Bridge does **not** require Developer Mode.
- **Vietnamese Input & Editing:** Full Control supports typing all 134 Vietnamese accented characters via HID (`VNI` default or `Telex`, selectable in Settings), compatible with UniKey, EVKey, and Windows IME, plus standard editing shortcuts (`Ctrl+A/C/V/X/Z/Y`, arrow keys, `Tab`, `Delete`).
- **Two-Way Clipboard Sync:** Uses CoreDevice Pasteboard over USB/Wi-Fi in Full Control mode (`Ctrl+C`, `Ctrl+V`, `Ctrl+X`).
- **Physical Hardware Verification:** Hardware validation reports from prior releases are archived in [docs/implementation/production-readiness/VALIDATION_RESULTS.md](docs/implementation/production-readiness/VALIDATION_RESULTS.md). Physical-device validation for the `v0.7.1` Wi-Fi latency optimizations is tracked in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).
- **Official External Links:**
  - [Apple: Enabling Developer Mode on a device](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/)
  - [Microsoft: Media Feature Pack for Windows 10/11 N](https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023)
