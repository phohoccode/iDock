# iDock — Technical Research Report: Non-Jailbroken iOS Mirroring & Desktop Control on Windows

> **Scope**: Engineering analysis of protocols, Windows constraints, latency budgets, and open-source architectural choices for building **iDock** — a local-only, low-latency, single-binary Rust CLI/TUI + GPU-accelerated desktop controller for non-jailbroken iPhones.

---

## 1. Fundamental Constraints of Non-Jailbroken iOS

Unlike Android (which exposes `adb`, `SurfaceControl`, and `InputManager` over shell), iOS strictly enforces sandbox isolation and code-signing boundaries:

1. **No arbitrary OS-level touch injection API** for normal apps or USB protocols without Developer Mode + signed test runner (`XCUITest` / `testmanagerd`) or an external HID peripheral.
2. **iOS 17+ CoreDevice / RemoteXPC architectural shift**: Apple deprecated legacy `lockdownd`-based developer services (`debugserver`, `testmanagerd`, `DDI` mounting via `mobile_image_mounter`) in favor of **Remote Service Discovery (RSD)** over an encrypted IPv6 tunnel (`CoreDeviceProxy` / `RemotePairing`).
3. **Windows Bluetooth HID limitation**: While iOS AssistiveTouch accepts standard BLE HID mouse/keyboard peripherals without Developer Mode, Windows WinRT (`Windows.Devices.Bluetooth.GenericAttributeProfile.GattServiceProvider`) explicitly reserves and blocks user-mode apps from advertising the Bluetooth HID Service UUID (`0x1812`). Therefore, pure-software BLE HID emulation on Windows is not viable without a custom kernel driver or an external USB/ESP32 bridge.

---

## 2. Comparative Analysis of Input Control Mechanisms

| Mechanism | Jailbreak | Extra Hardware | Works on Windows (USB & Wi-Fi) | Typical Input Latency | Pros | Cons |
| :--- | :---: | :---: | :---: | :---: | :--- | :--- |
| **WebDriverAgent (WDA) / XCUITest** | No | None | **Yes (USB + Wi-Fi)** | 25–65 ms | 100% pure software; full tap, swipe, drag, multi-touch (pinch), typing, hardware buttons (Home/Volume/Lock), clipboard | Requires Developer Mode + signed WDA IPA (7-day re-sign on free Apple ID, 1-year on paid Dev account) |
| **Bluetooth HID (ESP32 / USB-BT Dongle + AssistiveTouch)** | No | Required | Yes (via USB serial → BLE) | 8–15 ms | Zero Developer Mode, zero sideloading/re-signing, native iOS mouse cursor + hardware keyboard | Requires buying/flashing external hardware; relative cursor sync needs calibration |
| **Accessibility / Voice Control** | No | None | Partial | >200 ms | Built-in | Unusable for responsive desktop control |

### Decision for iDock
- **Pluggable `InputBackend` trait** in `idock-input`.
- **Default v1 backend**: `WdaInputBackend` (HTTP/1.1 persistent keep-alive connection pool to WDA over USB port-forward via `usbmuxd` or direct LAN IP for Wi-Fi).
- **Latency optimization**: Keep-alive TCP sockets (`TCP_NODELAY`), coalesced drag/scroll gestures, W3C Actions API batching for swipe & pinch-to-zoom, and clipboard-assisted Unicode/Vietnamese input to bypass slow per-keystroke WDA typing.
- **Future extensibility**: `HidBridgeInputBackend` (e.g., ESP32-S3 USB-to-BLE HID bridge) can plug directly into the same `InputBackend` trait without changing the renderer, TUI, or CLI.

---

## 3. Comparative Analysis of Video Mirroring Pipelines

| Pipeline | Transport | Video Codec / FPS | Audio | Windows Driver Impact | Typical E2E Latency | Setup Friction |
| :--- | :--- | :--- | :---: | :--- | :---: | :--- |
| **Local AirPlay Mirroring Receiver** | Wi-Fi LAN (+ USB NCM/tether) | H.264 / HEVC @ 60fps | **Yes (ALAC/AAC)** | None (uses standard TCP/UDP + mDNS) | 35–70 ms | Zero iOS app install; tap Screen Mirroring once (or auto-trigger via WDA) |
| **WDA MJPEG Stream** | USB (`usbmuxd`) & Wi-Fi | MJPEG @ 20–35fps | No | None (uses Apple `usbmuxd`) | 45–90 ms | Zero extra setup once WDA is running |
| **QuickTime / CoreMediaIO USB (`quicktime_video_hack`)** | USB Bulk | Raw H.264 @ 60fps | Yes | **High conflict on Windows** (requires switching USB config / WinUSB via Zadig, risking conflict with `usbmuxd`/AMDS) | 20–40 ms | Fragile on Windows due to driver contention |
| **ReplayKit Broadcast Companion App** | USB (`usbmuxd`) & Wi-Fi | Custom H.264/HEVC @ 60fps | Yes | None | 25–45 ms | Requires building, signing, and maintaining a second iOS app + Broadcast Extension |

### Decision for iDock
- **Pluggable `VideoSource` + `VideoDecoder` pipeline** in `idock-video`:
  - **Tier 1 (Primary high-performance)**: Local **AirPlay Mirroring Receiver** (`_airplay._tcp` / `_raop._tcp` mDNS + RTSP + FairPlay/HAP session + AES-128-CTR H.264/HEVC NAL stream + audio) paired with **Windows Media Foundation (D3D11VA hardware decode)** and pure-Rust software fallback (`openh264`).
  - **Tier 2 (Zero-setup instant fallback)**: **WDA MJPEG Stream** (`http://127.0.0.1:<local_port>/` over `usbmuxd` USB tunnel or LAN Wi-Fi) decoded with SIMD-accelerated pure-Rust `zune-jpeg`, ensuring instant USB + Wi-Fi functionality on every Windows machine without WinUSB driver hacks.
  - **Tier 3 (Offline/CI Mock Source)**: Synthetic 60fps test pattern generator (`MockVideoSource`) for headless benchmarking, UI verification, and testing without a physical iPhone attached.

---

## 4. iOS Device Connectivity & Protocol Stack on Windows

### 4.1 USB Layer: Apple Mobile Device Support (`usbmuxd`)
- On Windows, Apple installs `Apple Mobile Device Service` (`AMDS`), which listens on `127.0.0.1:27015` speaking the binary/plist `usbmuxd` protocol.
- Using `usbmuxd` avoids replacing Windows USB drivers with WinUSB/Zadig and preserves simultaneous compatibility with iTunes, Apple Devices, Explorer photo import, and multiple concurrent port forwards.

### 4.2 iOS 15–16 vs. iOS 17–26+ Protocol Differences
- **iOS 15–16**: `usbmuxd` → `lockdownd` (TLS with pairing record) → `mobile_image_mounter` (DMG + signature) → `com.apple.testmanagerd.lockdown.secure` → launch WDA.
- **iOS 17+**: Apple requires **Personalized Developer Disk Image** + **CoreDeviceProxy / RemoteXPC (RSD)** over an encrypted tunnel.
  - Traditional tools (`pymobiledevice3` / `go-ios`) create an OS-level `WinTun` virtual network adapter, which requires **Administrator privileges** and frequently breaks under corporate VPNs/firewalls.
  - **Key Rust Advantage**: The pure-Rust `idevice` crate supports `core_device_proxy` + `tunnel_tcp_stack` (userspace TCP/IP stack over `usbmuxd`), enabling RemoteXPC/RSD communication **without requiring WinTun drivers or Administrator privileges**!

---

## 5. End-to-End Latency Budget Target

To feel responsive on a desktop monitor (target **< 65 ms** glass-to-glass for AirPlay H.264, **< 90 ms** for WDA MJPEG):

| Stage | AirPlay + D3D11VA Budget | WDA MJPEG + `zune-jpeg` Budget |
| :--- | :---: | :---: |
| iOS Screen Capture + Encode | 12–20 ms | 15–30 ms |
| Transport (USB / 5GHz Wi-Fi LAN) | 2–8 ms | 2–10 ms |
| Demux + Decrypt (AES-CTR / Multipart) | 1–2 ms | 1–3 ms |
| Decode (D3D11VA HW / SIMD JPEG) | 2–6 ms | 4–10 ms |
| Upload + GPU Render (`wgpu` Mailbox/FIFO-Immediate) | 3–8 ms | 3–8 ms |
| **Total Visual Latency** | **~20–44 ms** | **~25–61 ms** |

---

## 6. Auto-Diagnostics Taxonomy (`idock doctor`)

Windows + iOS connectivity fails along 8 well-defined layers. `idock doctor` tests them sequentially with deterministic error codes (`E1xx`–`E8xx`), remediation steps, optional safe `--fix`, and redacted `--json` bug-report export:

| Layer | Code Range | What Is Checked | Safe Auto-Fix (`--fix`) |
| :--- | :---: | :--- | :--- |
| **L1: USB & Apple Services** | `E101–E109` | `Apple Mobile Device Service` (`AMDS`) installed/running; TCP `127.0.0.1:27015` reachable | Prompt to start `AMDS` service / print direct Apple Devices install command |
| **L2: Device Discovery & Pairing** | `E201–E209` | Connected USB/Wi-Fi devices via `usbmuxd`; valid pairing record; passcode/Trust prompt | Trigger pair request & guide "Trust This Computer" |
| **L3: Developer Mode** | `E301–E309` | iOS 16+ `DeveloperModeStatus` via `lockdownd` / `amfi` | Print exact Settings → Privacy & Security → Developer Mode steps |
| **L4: DDI & CoreDevice Tunnel** | `E401–E409` | iOS 15–16 DDI mount or iOS 17+ Personalized DDI + `CoreDeviceProxy` RSD handshake | Auto-reestablish userspace CoreDevice tunnel |
| **L5: WDA Runner** | `E501–E509` | WDA bundle installed; provisioning expiry check; WDA HTTP `/status` reachability; port forward | Auto-start WDA via `testmanagerd` or re-bind local TCP forwarder |
| **L6: Windows Firewall & mDNS** | `E601–E609` | Bonjour / mDNS UDP `5353` availability; Windows Firewall inbound rules for AirPlay RTSP/mirror ports | Prompt to add scoped local-subnet Windows Firewall allow rule |
| **L7: Wi-Fi & Network Quality** | `E701–E709` | Local LAN interface detection, subnet match with iPhone IP, RTT/jitter ping probe, AP isolation warning | Suggest USB fallback or switch active NIC binding |
| **L8: GPU & Media Decoder** | `E801–E809` | `wgpu` DX12/Vulkan adapter availability; Windows Media Foundation H.264/HEVC MFT probe | Automatically switch to software decoder (`openh264`/`zune-jpeg`) or fallback renderer |
