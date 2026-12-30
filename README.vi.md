<div align="center">

<img src="website/public/favicon.svg" alt="Logo iDock" width="84" height="84" />

# iDock

**Điện thoại của bạn. Máy tính của bạn. Kết nối liền mạch.**

Ứng dụng mã nguồn mở hiệu năng cao giúp chiếu màn hình, điều khiển thiết bị di động, phát âm thanh và truyền tệp trên Windows — xây dựng bằng Rust.

[English](README.md) | **Tiếng Việt**

[![Latest Release](https://img.shields.io/github/v/release/phohoccode/iDock)](https://github.com/phohoccode/iDock/releases/latest)
[![CI](https://github.com/phohoccode/iDock/actions/workflows/ci.yml/badge.svg)](https://github.com/phohoccode/iDock/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)](LICENSE-MIT)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4)](docs/INSTALLATION.md)
[![Rust](https://img.shields.io/badge/Rust-1.94%2B%20(pinned%201.100.1)-orange)](rust-toolchain.toml)
[![GitHub Stars](https://img.shields.io/github/stars/phohoccode/iDock?style=flat)](https://github.com/phohoccode/iDock/stargazers)
[![GitHub Downloads](https://img.shields.io/github/downloads/phohoccode/iDock/total)](https://github.com/phohoccode/iDock/releases)

[Tính năng](#tính-năng-nổi-bật) · [Ảnh chụp](#ảnh-chụp-giao-diện) · [Tương thích](#thiết-bị-hỗ-trợ--tương-thích) · [Hiệu năng](#điểm-nổi-bật-hiệu-năng) · [Tải xuống](#tải-xuống--cài-đặt) · [Bắt đầu nhanh](#bắt-đầu-nhanh) · [Build](#build-từ-mã-nguồn) · [Tài liệu](#tài-liệu)

</div>

---

## Tổng quan

**iDock** là ứng dụng desktop Windows chạy cục bộ (GUI, CLI và TUI trong một file thực thi duy nhất) giúp kết nối iPhone chưa jailbreak với Windows 10/11 qua **USB**, **Wi-Fi** hoặc **AirPlay** — không qua máy chủ đám mây và không cần cài thêm ứng dụng trên iPhone.

Dự án kết hợp chiếu màn hình tăng tốc GPU, điều khiển chuột/bàn phím độ trễ thấp (gõ tiếng Việt `VNI`/`Telex` gốc và đồng bộ clipboard hai chiều), phát âm thanh iPhone ra loa Windows và truyền ảnh/tệp trực tiếp trong một Rust workspace.

> **Phiên bản mới nhất:** **`v0.8.0`** (`x86_64-pc-windows-gnu`), ra mắt ứng dụng Desktop Tauri v2 giao diện mới (`idock-desktop.exe`), hỗ trợ **Android (USB/Wi-Fi, âm thanh, truyền tệp qua `adb` / `scrcpy v3.3.4`)**, chẩn đoán driver USB Android theo hãng, tối ưu ổn định FPS & âm thanh và cơ chế chuyển máy đơn phiên tự động.

---

## Tính năng nổi bật

| Tính năng | Trạng thái | Giá trị mang lại cho người dùng |
| --- | --- | --- |
| **Chiếu màn hình iPhone** | Available | Hiển thị màn hình iPhone trong khung viền nổi không thanh tiêu đề, có nút cứng bấm được bên hông và xoay 90°. |
| **Điều khiển từ xa (USB & Wi-Fi)** | Available | Chạm, kéo, cuộn, thu phóng 2 ngón và vuốt cạnh qua CoreDevice HID gốc (`iOS 17+`) — không cần sideload WebDriverAgent. |
| **Chuyển nóng USB ↔ Wi-Fi** | Available | Rút cáp để chuyển sang Wi-Fi hoặc cắm lại để dùng USB, có cơ chế tự nhả cảm ứng khi chuyển kết nối giữa thao tác kéo. |
| **Giải mã video phần cứng (H.264 / HEVC)** | Available | Sử dụng Windows Media Foundation (`D3D11VA`/`DXVA` khi GPU/driver hỗ trợ), có fallback phần mềm an toàn và chuẩn màu `BT.709`. |
| **Hiển thị tăng tốc GPU** | Available | Kết xuất trực tiếp qua `wgpu` (`DirectX 12` / `Vulkan`), trình chiếu không chặn và ánh xạ tọa độ chuẩn theo tỉ lệ khung hình. |
| **Âm thanh PC (WASAPI)** | Available\* | Phát âm thanh hệ thống iPhone (CoreDevice AAC-ELD `48 kHz` stereo) và AirPlay (`AAC-ELD` / `ALAC`) ra loa/tai nghe Windows, tự chuyển theo thiết bị mặc định và hỗ trợ tự hạ âm loa iPhone. |
| **Chế độ Chỉ xem AirPlay 2** | Experimental\*\* | Phản chiếu hình & tiếng qua Wi-Fi bằng tính năng có sẵn trên iPhone, không cần Chế độ nhà phát triển (không điều khiển chuột/phím). |
| **Gõ tiếng Việt (`VNI` / `Telex`)** | Available | Nhập đủ 134 ký tự tiếng Việt có dấu trực tiếp qua HID, tương thích UniKey, EVKey và Windows IME cùng các phím tắt soạn thảo. |
| **Đồng bộ Clipboard hai chiều** | Available | Sao chép/dán văn bản trực tiếp giữa Windows và iPhone (`Ctrl+C`, `Ctrl+V`, `Ctrl+X`) qua CoreDevice Pasteboard. |
| **Truyền Ảnh & Tệp (File Bridge)** | Available | Xuất ảnh/video gốc không nén (`/DCIM`) với lưới 4 cột hoặc danh sách, kéo thả tệp vào thư mục `iDock` qua USB hoặc Wi-Fi. |
| **Tìm thiết bị & Chẩn đoán 8 tầng** | Available | Tự tìm USB (`usbmuxd`) và Wi-Fi (mDNS / RemotePairing), đi kèm `idock doctor` hỗ trợ `--fix` và xuất báo cáo ẩn danh `--json`. |
| **Tự kết nối lại & Adaptive Engine** | Available | Theo dõi jitter, mất gói và đứng hình để cân chỉnh bộ đệm, xin lại keyframe (`FIR`) và tự phục hồi kênh điều khiển. |
| **HUD đo hiệu năng (`Ctrl+Shift+F`)** | Available | Xem FPS (nguồn/giải mã/hiển thị), bitrate, độ trễ giải mã/trình chiếu, A/V sync, HID `P50/P95/P99`, HTTP/2 stalls và tunnel retransmits. |
| **Giao diện song ngữ (Việt / Anh)** | Available | Tự nhận diện ngôn ngữ Windows lần đầu; chuyển đổi bất cứ lúc nào trong **Control Hub → Cài đặt**. |
| **Chế độ tương thích WDA** | Available | Backend WebDriverAgent (`iOS 15+`) tùy chọn dùng MJPEG + W3C Actions cho thiết bị đời cũ. |
| **Hỗ trợ Android (`adb` / `scrcpy v3.3.4`)** | Available (`v0.8.0`) | Chiếu màn hình, điều khiển (`Auto / 60 / 90 / 120 FPS`), phát âm thanh Android 11+ qua WASAPI, truyền ảnh/tệp qua USB, ADB TCP/IP hoặc Gỡ lỗi không dây, kèm hướng dẫn driver USB theo hãng. |
| **Ứng dụng Desktop mới (Tauri v2)** | Available (`v0.8.0`) | Giao diện Control Hub mới (`idock-desktop.exe`) tách luồng riêng cho engine chiếu màn hình `winit`/`wgpu` và tự động chuyển máy mượt. |
| **Đa thiết bị nhiều cửa sổ** | Dự kiến | Nền tảng quản lý phiên và resource budget đã sẵn sàng; tạm khóa `1` phiên hoạt động trong `v0.8.0` để tối ưu ổn định trước khi mở lại. |

<sub>\* Bản phát hành đóng gói sẵn tùy chọn nhúng tối giản FFmpeg `n7.1.1` `libavcodec` tĩnh theo LGPL (`--features experimental-libavcodec-static`) để phát âm thanh ngay khi mở; build nguồn mặc định sẽ dùng `ffmpeg.exe` ngoài trên `PATH`.</sub>  
<sub>\*\* Chế độ AirPlay 2 liên kết `shairplay` (`LGPL-3.0-or-later`), hiện đang chờ chủ dự án rà soát pháp lý/nguồn gốc trước khi phân phối nhị phân công khai. Xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) và [docs/release/third-party-policy.md](docs/release/third-party-policy.md).</sub>

---

## Ảnh chụp giao diện

> Ảnh chụp giao diện thật của iDock (các ảnh Control Hub hiện còn hiển thị chân trang `v0.6.0`; việc chụp lại bộ ảnh `v0.7.1` được ghi nhận trong danh sách tài nguyên cần cập nhật).

| Khung iPhone Pro nổi | Control Hub — Thiết bị & Âm thanh (Tối) |
| :---: | :---: |
| <img src="docs/screenshots/iphone-pro-floating.png" alt="Cửa sổ iPhone Pro nổi do iDock kết xuất trên Windows" width="250" /> | <img src="docs/screenshots/control-hub-devices.png" alt="Giao diện Control Hub Thiết bị và Âm thanh ở chế độ Tối" width="340" /> |

| File Bridge — Lưới ảnh 4 cột | File Bridge — Thư mục `iDock` |
| :---: | :---: |
| <img src="docs/screenshots/control-hub-files-media.png" alt="Giao diện lưới ảnh và video 4 cột trong iDock File Bridge" width="340" /> | <img src="docs/screenshots/control-hub-files-apps.png" alt="Giao diện thư mục iDock gửi tệp hai chiều" width="340" /> |

| Chẩn đoán 8 tầng (`Doctor`) | Cài đặt & Ngôn ngữ |
| :---: | :---: |
| <img src="docs/screenshots/control-hub-diagnostics.png" alt="Bảng kiểm tra hệ thống 8 tầng của iDock" width="340" /> | <img src="docs/screenshots/control-hub-settings.png" alt="Giao diện Cài đặt trong iDock Control Hub" width="340" /> |

---

## Thiết bị hỗ trợ & Tương thích

| Chế độ | Thiết bị & HĐH | Kết nối | Điều khiển | Clipboard | Âm thanh PC | Thiết lập thêm |
| --- | --- | --- | --- | --- | --- | --- |
| **Điều khiển đầy đủ (CoreDevice)** | iPhone, `iOS 17+` | USB hoặc Wi-Fi (sau khi ghép đôi USB 1 lần) | Chuột, chạm, zoom, nút cứng, `VNI`/`Telex`, phím tắt | Hai chiều | Có (WASAPI) | Chế độ nhà phát triển + Tin cậy PC |
| **AirPlay (Chỉ xem)** | iPhone, `iOS 17+` | Cùng mạng Wi-Fi | Chỉ xem | Không | Có (WASAPI) | Không cần Chế độ nhà phát triển |
| **Tương thích (WDA)** | iPhone, `iOS 15+` | USB hoặc Wi-Fi | Chuột, zoom, Unicode/IME | Hai chiều (văn bản) | Không | WebDriverAgent đã ký |
| **Chế độ thử (`idock demo`)** | Không cần điện thoại | Cục bộ | Mô phỏng | Không | Không | Không |
| **Android (`idock-android`)** | Android (`adb` + `scrcpy v3.3.4`, âm thanh cần Android 11+) | USB, ADB TCP/IP hoặc Gỡ lỗi không dây (Android 11+) | Chuột, kéo, cuộn, zoom, nút `Quay lại/Home/Đa nhiệm/Tắt màn` | Hai chiều | Có (Android 11+, WASAPI) | Gỡ lỗi USB (+ driver USB hãng như Samsung USB Driver nếu cần; cài `adb`/`scrcpy-server` 1 chạm qua Doctor) |

Xem chi tiết codec, Windows N và driver tại [COMPATIBILITY.md](COMPATIBILITY.md).

---

## Điểm nổi bật hiệu năng

Ở bản `v0.7.1` (merge từ `perf/wifi-control-latency` tại `8eef2a5`, so với baseline `309a8b6`), iDock khắc phục các regression điều khiển Wi-Fi của `v0.7.0` và tối ưu trình điều khiển HTTP/2 HID cùng stack đường hầm người dùng `jktcp`.

Các số liệu dưới đây là **benchmark tổng hợp cục bộ (synthetic)** chạy trên bản `--release` (`x86_64-pc-windows-gnu`, `rustc 1.100.1`), không phải phép đo input-to-photon end-to-end trên phần cứng thật:

| Phép đo tổng hợp | Baseline (`309a8b6` / `v0.7.0`) | Sau tối ưu (`v0.7.1` / `190015b`) | Thay đổi chính |
| --- | --- | --- | --- |
| **HTTP/2 kéo liên tục** *(600 frame, RTT giả lập 8 ms)* | P99 `10.99 ms` · **7 stalls** (`96.40 ms`) | P99 `0.03 ms` · **0 stalls** (`0.00 ms`) | Chủ động rút `WINDOW_UPDATE` không chặn, xóa bỏ khựng cửa sổ 64 KiB |
| **TCP backlog giả lập trên Wi-Fi** *(Mode 5, 6 Mbps)* | `1024 KiB` (`1398.1 ms` ước lượng xả) | `272 KiB` (`371.4 ms` ước lượng xả) | Bỏ ép cứng `2 MiB`; khôi phục Windows auto-tuning + `SO_SNDBUF = 128 KiB` |
| **Gộp outbox `jktcp`** *(16 gói UDP sẵn có)* | `16` lần ghi transport | **`4` lần ghi transport** (`0 ms` chờ) | Gộp tối đa 16 KiB an toàn khi partial write/cancel |
| **Adaptive RTO `jktcp`** *(spike AWDL 260 + 330 ms)* | `2` retransmit giả (`200 ms` cố định) | **`0` retransmit giả** (`500/400 ms` adaptive) | RFC 6298 adaptive RTO; phục hồi mất gói thật trong `511.4 ms` |
| **Cấp phát heap RTP nhận vào** *(500 × 1200 B)* | ~5+ alloc/gói | **`1.00` alloc/gói** (`1202.1 B/gói`) | Framing zero-copy & scratch buffer (đo bằng counting allocator) |
| **Stress test hot-swap giữa thao tác** *(200 gesture / 40 swap)* | — | **0 stuck touch** | Generation barrier nguyên tử + tự nhả `touch_up` trên backend cũ |

> **Lưu ý phạm vi đo:** Con số HTTP/2 P99 (`10.99 ms → 0.03 ms`) chỉ đo tình trạng stall điều khiển luồng ở tầng framing HTTP/2 cục bộ — **không** được diễn giải thành độ trễ input-to-photon thực tế giảm 366 lần. Trên Wi-Fi thật, độ trễ cuối cùng vẫn chịu giới hạn bởi RTT mạng LAN, spike quét RF/AWDL của iOS và jitter buffer Mode 5 của Apple. Xem chi tiết phương pháp đo, giới hạn và hướng dẫn đo thiết bị thật tại [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

---

## Yêu cầu hệ thống

- **HĐH:** Windows 10 hoặc Windows 11 (x64).
- **GPU:** Hỗ trợ DirectX 12 hoặc Vulkan cùng driver mới.
- **Kết nối USB iOS:** Cài **Apple Devices** (Microsoft Store) hoặc iTunes để có `usbmuxd` tại `127.0.0.1:27015`.
- **Chế độ nhà phát triển trên iPhone:** Chỉ bắt buộc với **Điều khiển đầy đủ** (`iOS 17+`) và WDA ký để phát triển (`iOS 16+`). Không cần cho **AirPlay Chỉ xem** hoặc **File Bridge USB**.
- **Codec video:** Nên cài **HEVC Video Extensions** cho luồng CoreDevice. Trên bản Windows N, cài thêm **Media Feature Pack**.
- **Âm thanh (khi tự build không nhúng decoder):** Có `ffmpeg.exe` trong `PATH` nếu không bật `--features experimental-libavcodec-static`.

Xem hướng dẫn chi tiết tại [docs/INSTALLATION.md](docs/INSTALLATION.md).

---

## Tải xuống & Cài đặt

Tải bản phát hành tại **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)**. Mỗi bản đều kèm `SHA256SUMS.txt`, `artifact-manifest.json`, `compliance-report.json` và `sbom.cdx.json`.

- **Bộ cài Windows (Khuyên dùng):** `iDock-v0.8.0-windows-x64-setup.exe` — cài theo người dùng (không cần quyền Admin), mở mặc định `idock-desktop.exe`, tùy chọn shortcut Desktop và thêm `idock` vào `PATH`.
- **Bản Portable ZIP:** `iDock-v0.8.0-windows-x64-portable.zip` — giải nén và chạy `idock-desktop.exe` (hoặc `idock.exe` cho CLI / egui cổ điển).
- **File thực thi CLI/Cổ điển độc lập:** `idock-v0.8.0-windows-x64.exe` — file độc lập dùng cho CLI hoặc giao diện egui cổ điển không cần cài đặt.

Kiểm tra tính toàn vẹn trước khi chạy:

```powershell
Get-FileHash .\iDock-v0.8.0-windows-x64-setup.exe -Algorithm SHA256
```

Đối chiếu kết quả với dòng tương ứng trong `SHA256SUMS.txt`.

---

## Bắt đầu nhanh

### Dùng giao diện Control Hub (Khuyên dùng)

Mở `idock.exe` để vào **Control Hub**, sau đó chọn nhu cầu:

1. **Điều khiển đầy đủ (USB / Wi-Fi):** Cắm cáp USB, bấm **Tin cậy** trên iPhone, bật **Chế độ nhà phát triển** (bấm **Hiện mục bị ẩn** nếu bị Apple ẩn) và nhấn **Kết nối**. Nhấn **Ghép Wi-Fi** một lần để dùng không dây và tự chuyển nóng sau này.
2. **AirPlay Chỉ xem:** Chọn **Chỉ xem (AirPlay)** ở tab **Thiết bị**, sau đó mở Trung tâm điều khiển trên iPhone → **Phản chiếu màn hình** → chọn **iDock Desktop**.
3. **Truyền Ảnh & Tệp:** Mở tab **Tệp tin** để xem/xuất ảnh video gốc `/DCIM` hoặc kéo thả tệp vào thư mục **`iDock`**.
4. **Dùng thử không cần iPhone:** Chạy `idock demo` để trải nghiệm cửa sổ iPhone nổi, thao tác điều khiển và HUD.

### Các lệnh CLI phổ biến

```powershell
idock --version                 # Xem phiên bản
idock                           # Mở Control Hub GUI
idock tui                       # Mở bảng điều khiển terminal (ratatui)
idock doctor                    # Chẩn đoán 8 tầng (--fix tự sửa, --json xuất ẩn danh)
idock devices                   # Liệt kê iPhone USB/Wi-Fi (--json)
idock inspect                   # Xem OS, Developer Mode, DDI và WDA
idock ddi-mount                 # Tải/ký/mount Developer Disk Image
idock wifi-pair                 # Ghép đôi Wi-Fi 1 lần qua USB
idock connect                   # Chiếu & điều khiển (tự chọn USB/Wi-Fi + hot-swap)
idock connect --wifi            # Kết nối trực tiếp qua Wi-Fi
idock airplay                   # Chạy bộ thu AirPlay độc lập (Chỉ xem)
idock demo                      # Chạy cửa sổ mô phỏng 60 FPS không cần iPhone
idock probe-stream --seconds 10 --prod-audio   # Đo luồng video + âm thanh không GUI
```

Xem đầy đủ tùy chọn và cấu hình tại [docs/USER_GUIDE.md](docs/USER_GUIDE.md).

---

## Phím tắt & Điều khiển

| Thao tác | Hành động |
| --- | --- |
| Click trái / Giữ & kéo | Chạm / kéo trực tiếp 120 Hz |
| Cuộn chuột | Cuộn / vuốt dọc |
| `Ctrl + kéo` / `Ctrl + cuộn` | Thu phóng 2 ngón (Pinch-to-Zoom) |
| Click phải | Vuốt mép trái quay lại (Back, có thể tùy chỉnh) |
| Click giữa / `Esc` / `Ctrl+Shift+H` | Nút Home |
| `F3` / `Ctrl+Shift+A` | Trình đa nhiệm (App Switcher) |
| `Ctrl+Shift+L` | Khóa / Mở màn hình |
| `Ctrl+Shift+Up` / `Down` | Tăng / Giảm âm lượng |
| Nút cứng viền máy / `Alt + kéo` | Bấm nút bên hông / di chuyển cửa sổ nổi |
| `Ctrl + +` / `Ctrl + -` | Phóng to / Thu nhỏ cửa sổ iPhone |
| `Ctrl+Shift+R` | Xoay 90° (Dọc ↔ Ngang) |
| `Ctrl+Shift+T` | Bật/tắt ghim luôn trên cùng |
| `Ctrl+Shift+S` | Lưu ảnh chụp PNG vào `Pictures\iDock` |
| `Ctrl+Shift+F` | Bật/tắt HUD đo hiệu năng |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+X` | Đồng bộ clipboard hai chiều (khi bật) |
| `Ctrl+A` / `Z` / `Y` / `Ctrl+Shift+Z` | Chọn tất cả / Hoàn tác / Làm lại |
| `Tab` / `Delete` / Phím mũi tên | Di chuyển và chỉnh sửa văn bản |
| `Ctrl+Q` | Đóng cửa sổ chiếu màn hình |

---

## Tổng quan kiến trúc

```mermaid
flowchart TB
    subgraph UI["Giao diện người dùng (idock-cli, idock-window, idock-tui)"]
        HUB["Control Hub (egui + wgpu)"]
        WIN["Cửa sổ iPhone nổi (winit + wgpu)"]
        TUI["Terminal Dashboard (ratatui)"]
        CLI["CLI (clap)"]
    end

    subgraph CORE["Lõi điều phối (idock-core, idock-diagnostics)"]
        CFG["Cấu hình, Adaptive Engine & Telemetry"]
        DOC["Chẩn đoán 8 tầng (idock doctor)"]
        SWAP["Hot-Swap Supervisor (USB ↔ Wi-Fi)"]
    end

    subgraph IOS["Vận chuyển & Nhập liệu iOS (idock-ios, idock-input)"]
        USB["USB / usbmuxd / RemotePairing"]
        TUN["CoreDevice Tunnel (jktcp patched)"]
        HID["Proactive HTTP/2 HID & File Bridge (AFC / House Arrest)"]
        WDA["WDA Backend tương thích (iOS 15+)"]
    end

    subgraph MEDIA["Pipeline Hình & Tiếng (idock-video)"]
        VID["Giải mã Video: WMF D3D11VA / Phần mềm / MJPEG"]
        AUD["Âm thanh: AAC-ELD / ALAC -> WASAPI (cpal)"]
        AIR["Bộ thu AirPlay 2 (shairplay)"]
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

*Xem sơ đồ chi tiết 8 crates, state machine hot-swap, pipeline hình/tiếng và kiến trúc Android/đa thiết bị **đang phát triển** (`feat/android-multi-device`) tại [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).*

---

## Công nghệ sử dụng

- **Ngôn ngữ & Runtime:** Rust (edition 2021, MSRV `1.94`, pin `1.100.1-x86_64-pc-windows-gnu`), `tokio`, `clap`.
- **UI & Đồ họa:** `winit`, `wgpu` (`DirectX 12` / `Vulkan`), `egui` + `lucide-icons`, `ratatui`.
- **iOS & Mạng:** `idevice`, `third_party/jktcp` (patched), `mdns-sd`, `reqwest` (`rustls-tls`), `third_party/shairplay` (patched, AirPlay 2).
- **Media:** Windows Media Foundation (`D3D11VA`/DXVA qua `windows`), `zune-jpeg`, `cpal` (WASAPI), `symphonia`, tùy chọn FFmpeg `n7.1.1` LGPL tĩnh (`libavcodec`).
- **Đóng gói:** Inno Setup 6 (`packaging/windows/idock.iss`), script sinh CycloneDX SBOM & kiểm định PE.

---

## Build từ mã nguồn

Yêu cầu toolchain Rust GNU được pin (`1.100.1-x86_64-pc-windows-gnu`) kèm MinGW `gcc` và `windres`:

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# 1. Kiểm tra toolchain và Cargo.lock
.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu

# 2. Build release mặc định (không nhúng FFmpeg; cần ffmpeg.exe trong PATH để phát tiếng)
cargo build --locked --release --target x86_64-pc-windows-gnu --bin idock

# Tùy chọn: build giống bản phát hành nhúng tĩnh tối giản FFmpeg n7.1.1 libavcodec (LGPL)
# .\scripts\build-ci-libavcodec.ps1
# cargo build --locked --release --target x86_64-pc-windows-gnu --features experimental-libavcodec-static --bin idock

# 3. Kiểm tra format, lint, unit test và giải mã WMF
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu
cargo test --locked --workspace --lib --target x86_64-pc-windows-gnu
.\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
```

---

## Tài liệu

| Tài liệu | Nội dung |
| --- | --- |
| [docs/INSTALLATION.md](docs/INSTALLATION.md) | Bộ cài Windows, Portable ZIP, điều kiện hệ thống và kiểm tra SHA-256 |
| [docs/USER_GUIDE.md](docs/USER_GUIDE.md) | Hướng dẫn dùng File Bridge, gõ tiếng Việt, âm thanh, HUD và CLI |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Kiến trúc chi tiết 8 crates, sơ đồ và thiết kế Android đang phát triển |
| [docs/PERFORMANCE.md](docs/PERFORMANCE.md) | Phương pháp benchmark, kết quả synthetic/phần cứng và giới hạn |
| [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | Lỗi thường gặp và hướng dẫn `idock doctor` |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Lộ trình đã phát hành, đang phát triển và dự kiến |
| [COMPATIBILITY.md](COMPATIBILITY.md) | Ma trận chế độ, hệ điều hành và codec |
| [CHANGELOG.md](CHANGELOG.md) | Lịch sử phiên bản theo chuẩn Keep a Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Thiết lập môi trường dev, test, commit và quy trình PR |
| [SECURITY.md](SECURITY.md) | Báo cáo lỗ hổng, mô hình tin cậy, quyền riêng tư và tư vấn bảo mật |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Quy tắc ứng xử cộng đồng |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Ghi công bên thứ ba, thư viện vendored và lưu ý phân phối |

---

## Lộ trình phát triển

- **Đã phát hành (`v0.8.0`):** Ứng dụng Desktop Tauri v2 (`idock-desktop.exe`), hỗ trợ Android bằng Rust thuần (`adb` + `scrcpy-server v3.3.4` ghim SHA-256) kèm âm thanh/truyền tệp/hướng dẫn driver USB theo hãng, tối ưu ổn định FPS & âm thanh không tiếng click, cùng toàn bộ tính năng iPhone CoreDevice USB/Wi-Fi, hot-swap, File & Media Bridge, giao diện song ngữ, tiếng Việt `VNI`/`Telex`, clipboard hai chiều và `idock doctor` 8 tầng.
- **Dự kiến:** Mở rộng kiểm thử phần cứng thật (đo A/V sync, iPhone USB/Wi-Fi/AirPlay/Hot-Swap, Android USB & máy 120 Hz), mở lại đa thiết bị nhiều cửa sổ song song và nghiên cứu hỗ trợ đa nền tảng.

Xem chi tiết tại [docs/ROADMAP.md](docs/ROADMAP.md).

---

## Đóng góp

Mọi đóng góp đều được chào đón! Vui lòng đọc [CONTRIBUTING.md](CONTRIBUTING.md) và [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) trước khi mở pull request hoặc tạo issue.

---

## Bảo mật

iDock chạy hoàn toàn cục bộ không qua cloud, tự ẩn danh UDID và IP nội bộ mặc định trong `idock doctor --json`, và lưu khóa ghép đôi cục bộ tại `%LOCALAPPDATA%\iDock`. Vui lòng xem [SECURITY.md](SECURITY.md) trước khi báo cáo lỗ hổng bảo mật.

---

## Ghi công

iDock kế thừa từ các dự án mã nguồn mở tuyệt vời: [idevice](https://github.com/jkcoxson/idevice) và [jktcp](https://github.com/jkcoxson/jktcp) (Jackson Coxson), [shairplay-rust](https://github.com/metaneutrons/shairplay-rust), [wgpu](https://github.com/gfx-rs/wgpu), [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [ratatui](https://github.com/ratatui/ratatui), [Symphonia](https://github.com/pdeljanov/Symphonia), [lucide-icons](https://github.com/WhySoBad/lucide-icons-rs) và [FFmpeg](https://ffmpeg.org/) (tùy chọn `libavcodec` tĩnh tối giản theo LGPL). Danh sách đầy đủ nằm tại [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) và [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

---

## Giấy phép

Phát hành theo một trong hai giấy phép tùy chọn:

- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))

Các thành phần bên thứ ba giữ nguyên giấy phép riêng (bao gồm `shairplay` theo `LGPL-3.0-or-later` và `Symphonia` theo `MPL-2.0`); xem [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
