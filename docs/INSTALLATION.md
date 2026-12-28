# Installation Guide

This guide covers installing **iDock `v0.7.1`** on Windows 10/11 (x64) and preparing your iPhone.

---

## 1. Prerequisites

| Requirement | Why it is needed | How to get it |
| --- | --- | --- |
| **Windows 10 / 11 (x64)** | Target host platform (`x86_64-pc-windows-gnu`) | — |
| **DirectX 12 or Vulkan GPU driver** | Renders Control Hub and floating phone window via `wgpu` | Update via GPU vendor or Windows Update |
| **Apple Devices** *(or iTunes)* | Provides `usbmuxd` (`127.0.0.1:27015`) for iPhone USB discovery and tunnels | Microsoft Store (**Apple Devices**) |
| **HEVC Video Extensions** *(recommended)* | Decodes CoreDevice HEVC video via Windows Media Foundation | Preinstalled on many Windows 11 OEM PCs, or Microsoft Store |
| **Media Feature Pack** *(Windows N only)* | Restores Windows Media Foundation on N editions | Windows Optional Features / [Microsoft Guide](https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023) |
| **FFmpeg (`ffmpeg.exe`)** *(source builds only)* | Audio decoding fallback when built without `--features experimental-libavcodec-static` | `winget install Gyan.FFmpeg` or `scoop install ffmpeg` |

---

## 2. Download & Verify Integrity

Download release artifacts from **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)**:

| Package | Best for |
| --- | --- |
| `iDock-v0.7.1-windows-x64-setup.exe` | **Recommended.** Per-user installer (no Administrator rights required), optional Desktop shortcut and user `PATH` entry. |
| `iDock-v0.7.1-windows-x64-portable.zip` | Portable use without modifying Start Menu or `PATH`. Extract anywhere and run `idock.exe`. |
| `idock-v0.7.1-windows-x64.exe` | Standalone single executable. Double-click to open Control Hub with no console window. |

Each release also includes:
- `SHA256SUMS.txt` — SHA-256 checksums for every artifact.
- `artifact-manifest.json` — build metadata and source SHA.
- `compliance-report.json` & `sbom.cdx.json` — license gate and CycloneDX SBOM.

Verify your download in PowerShell:

```powershell
Get-FileHash .\iDock-v0.7.1-windows-x64-setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Confirm the printed hash matches `SHA256SUMS.txt` before running.

---

## 3. Installer Behavior & Local Data Paths

The Inno Setup installer (`packaging/windows/idock.iss`):
- Installs per user under `%LOCALAPPDATA%\Programs\iDock` (or your chosen directory) without requiring elevation.
- Only removes the user `PATH` entry on uninstall if the installer itself added it.
- Bundles `idock.exe`, `README.md`, `COMPATIBILITY.md`, `LICENSE-MIT`, `LICENSE-APACHE`, and `THIRD-PARTY-NOTICES.txt`.
- **Preserves** `%LOCALAPPDATA%\iDock` (configuration and Wi-Fi pairing data) across upgrades and uninstalls.

Screenshots are saved locally to `Pictures\iDock`.

---

## 4. Prepare Your iPhone

### For Full Control (USB & Wi-Fi, `iOS 17+`)
1. Connect your iPhone with a reliable USB data cable.
2. Unlock the phone and tap **Trust** when prompted.
3. Enable **Developer Mode**:
   - On the iPhone: **Settings → Privacy & Security → Developer Mode → On**, then reboot and confirm.
   - If the menu is hidden by iOS, open iDock Control Hub and click **Reveal Hidden Menu** (or run `idock inspect`).
4. Optional for wireless mirroring/control: click **Pair Wi-Fi** (or run `idock wifi-pair`) once while USB is attached.

### For AirPlay View-Only (`iOS 17+`)
- No Developer Mode and no USB cable required. Both devices must be on the same local Wi-Fi network.

### For USB File & Media Bridge
- No Developer Mode required — only USB connection and **Trust**.

### For Legacy WDA Compatibility Mode (`iOS 15+`)
- Requires a signed WebDriverAgent runner installed on the device (`iOS 16+` requires Developer Mode for dev-signed builds).

---

## 5. First-Time Verification

After installing (or extracting):

```powershell
idock --version
idock doctor
```

If you do not have an iPhone connected yet, launch the offline demo window:

```powershell
idock demo
```
