# iDock · Windows Compatibility & Feature Prerequisites Matrix

Tài liệu này mô tả chính xác yêu cầu hệ thống, phạm vi tính năng theo chế độ và các giới hạn hiện tại của iDock (cập nhật theo Production Readiness Blueprint / F11 / F31).

## 1. Supported Operating Systems

| Edition / Environment | Startup (GUI / CLI / Doctor / Demo) | WDA / MJPEG Mode | AirPlay View-Only | CoreDevice Zero-WDA (HEVC + HID) |
|---|---|---|---|---|
| **Windows 11 x64 (Standard)** | Supported (Vulkan / DX12 GPU) | Requires signed WDA on iPhone | Requires WMF H.264/HEVC MFT | Requires WMF HEVC MFT (HEVC Video Extensions) + Apple Devices |
| **Windows 11 x64 N / KN (No Media Feature Pack)** | Designed to launch without `mfplat.dll` (dynamic System32 load; clean VM test pending V03) | Supported (pure-Rust `zune-jpeg`, no WMF required) | Requires installing Windows Media Feature Pack + restart | Requires Media Feature Pack + HEVC Video Extensions + restart |
| **Windows 10 x64 (Serviced 22H2 / ESU)** | Supported (Vulkan / DX12 GPU; clean VM test pending) | Requires signed WDA on iPhone | Requires WMF H.264/HEVC MFT | Requires WMF HEVC MFT + Apple Devices |

> **Lưu ý:** iDock **không** đóng gói sẵn Microsoft Media Feature Pack, Microsoft HEVC Video Extensions, Apple Devices / AMDS, hay file IPA WebDriverAgent. Người dùng cài đặt các thành phần hệ thống này qua kênh chính thức của Microsoft / Apple.

## 2. Mode Prerequisites & Input/Media Capabilities

| Mode | Video Codec & Decoder | Input Capabilities | Clipboard Sync | Audio Playback |
|---|---|---|---|---|
| **CoreDevice Zero-WDA (USB / Wi-Fi)** | HEVC Annex-B → Windows Media Foundation HEVC MFT (NV12) | 120Hz Touch/Drag/Pinch, Hardware Buttons, ASCII HID Keyboard | Not supported (no-op; does not overwrite PC clipboard) | Supported (48 kHz stereo AAC-ELD → WASAPI + RTCP-SR A/V sync; needs `ffmpeg.exe` in PATH or optional sidecar) |
| **WDA / MJPEG Compatibility** | Multipart JPEG → pure-Rust `zune-jpeg` SIMD (RGBA8) | Tap/Drag/Pinch, Full Unicode/IME text entry, Hardware Buttons | Supported (2-way pasteboard via WDA) | Not available in this mode |
| **AirPlay (View-Only)** | H.264 / HEVC → Windows Media Foundation MFT (NV12) | View-Only (no touch/keyboard injection) | Not supported | Supported (44.1 kHz AAC-ELD `ct=8` & ALAC → WASAPI with live Control Hub volume/mute/device picker; AAC-ELD needs `ffmpeg.exe` in PATH or optional sidecar) |
| **Offline Demo (`idock demo`)** | Synthetic RGBA8 test pattern | Interactive local simulator | Local mock clipboard | None |

## 3. Known Limitations & Pending Verification

- **Hardware decode acceleration (`D3D11VA` / `DXVA`):** Hiện dùng đường WMF synchronous đã kiểm chứng decode NV12 qua fixture tổng hợp; tăng tốc phần cứng D3D11/async đang ở trạng thái Pending PoC (ADR-01).
- **AirPlay distribution compliance (F25):** Thành phần `shairplay` (`LGPL-3.0-or-later`, có FairPlay v3) đang trong hàng đợi thẩm định pháp lý trước khi phát hành nhị phân công khai (`docs/release/third-party-policy.md`).
- **Physical iPhone & Clean VM matrix:** Các trường hợp kiểm thử vật lý (V08, V09, V11), Windows 11 N sạch (V03), cài đặt ký số sạch (V12) và lab hiệu năng (V16) yêu cầu môi trường lab chuyên biệt trước khi mở khóa phát hành production.
