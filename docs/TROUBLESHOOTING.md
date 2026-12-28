# Troubleshooting Guide

Start by running the built-in 8-layer diagnostic tool:

```powershell
idock doctor
```

To attempt safe guided repairs automatically:

```powershell
idock doctor --fix
```

To generate a privacy-redacted report for a GitHub bug report:

```powershell
idock doctor --json
```

*(UDIDs, device names, and private LAN IP addresses are redacted by default unless you pass `--no-redact`.)*

---

## 1. iPhone Not Detected Over USB

- **Install Apple Devices (Microsoft Store)** or iTunes so `usbmuxd` runs on `127.0.0.1:27015`.
- Use a **data-capable USB cable** (charge-only cables will not show the device).
- Unlock your iPhone and tap **Trust This Computer**, then enter your passcode.
- Verify detection with `idock devices`.

---

## 2. "Developer Mode" Missing or Disabled (`iOS 17+`)

- Developer Mode is required **only** for **Full Control** (`iOS 17+`) and dev-signed WDA (`iOS 16+`). It is **not** required for AirPlay View-Only or USB File Bridge.
- If the menu does not appear under **Settings → Privacy & Security → Developer Mode**:
  1. Connect via USB and trust the PC.
  2. Click **Reveal Hidden Menu** in Control Hub (or run `idock inspect`).
  3. Toggle **Developer Mode** On, reboot the iPhone, and confirm after restart.

---

## 3. Developer Disk Image (DDI) Mount Fails

- Run `idock ddi-mount` to inspect the specific error.
- Check internet access (Apple TSS signing requires reaching Apple's servers) or supply an offline DDI directory via `IDOCK_DDI_LOCAL_DIR`.
- Confirm the device is unlocked and trusted during mounting.

---

## 4. Wi-Fi Connection Fails or Key Was Revoked

- Confirm both Windows and your iPhone are on the **same local Wi-Fi network** (no AP/client isolation).
- If you tapped *Clear Trusted Computers* or reset trust on iPhone, delete the stale pairing key and re-pair via USB:
  ```powershell
  idock wifi-forget <DEVICE_UDID>
  idock wifi-pair
  ```
- Allow iDock through **Windows Firewall** on **Private networks** so mDNS (`UDP 5353`) discovery works.

---

## 5. AirPlay Device Not Visible

- Ensure **View Only (AirPlay)** is running in Control Hub (or `idock airplay` in terminal).
- Confirm both devices are on the same LAN subnet and not isolated by a guest Wi-Fi network or VPN.
- Check that Windows Firewall permits `UDP 5353` (mDNS) and the configured RTSP port (default `TCP 7000`).

---

## 6. Black Screen or Codec Error

- Install **HEVC Video Extensions** from the Microsoft Store if Windows lacks an HEVC decoder.
- On **Windows 10/11 N editions**, install the **Media Feature Pack** and reboot.
- Update your GPU driver (DirectX 12 or Vulkan required by `wgpu`).
- Check decoder capability directly:
  ```powershell
  .\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
  ```

---

## 7. No PC Audio

- If you built iDock **from source** without `--features experimental-libavcodec-static`, ensure `ffmpeg.exe` is installed and available on `PATH` (or placed next to `idock.exe`).
- Check **Control Hub → Devices / Settings** to verify PC Audio is enabled, unmuted, and routed to the right Windows output device.
- Check that volume isn't muted in Windows Volume Mixer.

---

## 8. Wi-Fi Control Lag or Stuttering

- Prefer a **5 GHz Wi-Fi network** close to the access point; avoid congested 2.4 GHz bands or active large downloads.
- Press **`Ctrl+Shift+F`** in the mirror window to inspect the Performance HUD:
  - High **`h2_stalls` / `reopen`**: confirm you are running **`v0.7.1+`** (which replaces the `v0.7.0` HTTP/2 flow-control path).
  - High **`retrans`**: usually indicates Wi-Fi packet loss or iOS AWDL/RF scan spikes; move closer to the router or switch to USB Type-C for latency-sensitive work.
- Try the **Low Latency** streaming profile if jitter buffers feel too conservative.

---

## 9. Still Stuck?

Open an issue using the [Bug Report template](../.github/ISSUE_TEMPLATE/bug_report.yml) and attach:
1. iDock version (`idock --version`), Windows version, iPhone model, and iOS version.
2. Redacted `idock doctor --json` output.
3. Relevant Performance HUD metrics (`Ctrl+Shift+F`) if the issue involves lag, audio, or frame drops.
