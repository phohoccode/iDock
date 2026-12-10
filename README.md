# iDock

> **Ứng dụng Desktop GUI / CLI / TUI mã nguồn mở thuần Rust (1 file `idock.exe` duy nhất)** cho phép **hiển thị và điều khiển iPhone không jailbreak trực tiếp trên máy tính Windows bằng chuột và bàn phím** — độ trễ thấp, 60fps Retina, chạy 100% cục bộ (không cloud), hỗ trợ **USB & Wi-Fi Zero-WDA (Auto Hot-Swap)** và tự động chẩn đoán lỗi kết nối 8 tầng.
>
> Tác giả: **[phohoccode](https://github.com/phohoccode)** · Giấy phép: **MIT / Apache-2.0**

---

## Giao diện thực tế

| Khung iPhone Pro nổi 60fps Retina | Control Hub (Tối · Điều khiển & Hot-Swap) |
| :---: | :---: |
| <img src="docs/screenshots/iphone-pro-floating.png" width="290" alt="iDock Floating iPhone Pro" /> | <img src="docs/screenshots/control-hub-devices.png" width="320" alt="iDock Control Hub Dark" /> |

| Chẩn đoán 8 tầng (Sáng · 1-Click Sửa lỗi) | Cài đặt & Giới thiệu (phohoccode) |
| :---: | :---: |
| <img src="docs/screenshots/control-hub-diagnostics.png" width="320" alt="iDock 8-Layer Diagnostics" /> | <img src="docs/screenshots/control-hub-settings.png" width="320" alt="iDock Settings & About" /> |

---

## Tải & Chạy ngay (Windows x64 — không cần cài Rust)

1. Tải gói phát hành mới nhất tại **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)**: **`iDock-v0.1.0-windows-x64.zip`** *(hoặc file `idock.exe` trực tiếp)*.
2. Giải nén và **bấm đúp vào `idock.exe`** để mở thẳng giao diện **iDock Control Hub** (không hiện cửa sổ dòng lệnh đen).
3. Cắm cáp USB iPhone → bấm **Kết nối** (iDock tự kiểm tra & mount DDI nếu cần, sau đó bật chiếc iPhone Pro nổi 60fps ngay trên desktop).
4. *(Tùy chọn dùng không dây)*: Bấm **Ghép đôi** ở mục *Ghép đôi Wi-Fi không dây* 1 lần khi đang cắm cáp → từ đó bạn có thể rút cáp và iDock tự động chuyển nóng sang **Wi-Fi 60fps**!

---

## iDock làm được gì?

**iDock** giúp bạn dùng chuột và bàn phím máy tính để thao tác trực tiếp lên iPhone ngay trên màn hình desktop (tương tự `scrcpy` cho Android, tối ưu riêng cho hệ sinh thái Apple trên Windows):

- **Desktop GUI phong cách iOS (Control Hub)**:
  - Mở thẳng bằng 1 cú double-click vào `idock.exe` — cửa sổ bo tròn không viền chuẩn Apple, **Dynamic Island** hiển thị FPS/kênh kết nối trực tiếp, thẻ Hero iPhone gộp thông minh USB + Wi-Fi, lưới nút **Control Center** vẽ icon vector sắc nét, **Chế độ Sáng / Tối**, công tắc gạt iOS và thanh Tab kính nổi ở đáy.
- **Khung thân máy iPhone Pro nổi trong suốt (`idock-window`)**:
  - Cửa sổ không viền trong suốt (Vulkan + DWM), viền Titanium 3D, **4 nút cứng bấm được bên hông** (Tắt/Bật âm thanh, Tăng/Giảm âm lượng, Nguồn có hiệu ứng bấm lún), kéo viền để di chuyển, `Ctrl+ +/-` thu phóng, `Ctrl+Shift+T` ghim luôn nổi trên cùng.
- **Chế độ Zero-WDA Native CoreDevice (iOS 17–27+) qua cả USB & Wi-Fi (Auto Hot-Swap)**:
  - Tự động tải, ký qua Apple TSS và mount **Developer Disk Image (Cryptex1 / Personalized DDI)** bằng 1 click hoặc lệnh `idock ddi-mount`.
  - Mở khóa trực tiếp **`com.apple.coredevice.displayservice`** (luồng hình ảnh **HEVC 60fps Retina** qua đường hầm userspace — không cần quyền Admin hay driver WinTun) kết hợp **`dtuhidd` / `IndigoHID`** (cảm ứng theo tay 120Hz, bàn phím, nút cứng native) — **không cần sideload WDA hay gia hạn Apple ID mỗi 7 ngày**.
  - **Zero-WDA qua Wi-Fi (`idock wifi-pair`)**: Chỉ cần ghép đôi 1 lần qua USB (Apple RemotePairing + TLS-PSK CDTunnel thuần Rust), sau đó rút cáp vẫn chiếu **60.0 FPS Retina** & điều khiển mượt qua Wi-Fi.
  - **Chuyển nóng tự động (Auto Hot-Swap USB ↔ Wi-Fi)**: Rút cáp khi đang chạy → tự động chuyển mượt sang Wi-Fi mà không tắt cửa sổ; cắm cáp lại → tự động nâng cấp lên USB.
- **Kiến trúc Pluggable đa tầng (USB + Wi-Fi)**:
  - **Tầng điều khiển (`idock-input`)**: Hỗ trợ **CoreDevice Native HID 120Hz (Zero-WDA)**, **WebDriverAgent / XCUITest** (iOS 15–27+ qua USB & Wi-Fi), và **Mock Simulator** để test offline.
  - **Tầng hình ảnh & giải mã phần cứng (`idock-video` + `idock-window`)**:
    - Giải mã phần cứng **Windows Media Foundation H.264 & HEVC MFT** (`MF_LOW_LATENCY`, đầu ra NV12, độ trễ giải mã ~6ms) trên OS thread riêng.
    - Shader GPU chuyển đổi **BT.709 Full-Range NV12 → sRGB/Linear chuẩn màu**.
    - Hỗ trợ đồng thời **CoreDevice HEVC**, **Local AirPlay Mirroring Receiver** (mDNS `_airplay._tcp` + `_raop._tcp`, RTSP, AES-128-CTR + âm thanh WASAPI qua `cpal`), và **WDA MJPEG** (`zune-jpeg` SIMD).
- **Tự động chẩn đoán lỗi kết nối 8 tầng (`idock doctor`)**:
  - Tự kiểm tra toàn chuỗi: `Apple Devices / AMDS` (`E101`), `usbmuxd` (`E102`), Pairing (`E202`), Developer Mode thật qua `AMFI` (`E301`), CoreDevice RSD & DDI (`E401`), WDA Runner (`E501`), Windows Firewall & mDNS (`E601`), mạng LAN (`E701`), GPU `wgpu` & Windows Media Foundation (`E801–E802`).
  - Hỗ trợ nút **Sửa ngay** trong GUI (`--fix` trong CLI) và xuất `--json` tự động ẩn UDID/IP cục bộ.

---

## Yêu cầu hệ thống (Windows)

1. **Windows 10 / 11 (x64)** có GPU hỗ trợ Vulkan / DirectX 12.
2. **Apple Devices** từ Microsoft Store *(hoặc iTunes)* để Windows có dịch vụ `usbmuxd` chuẩn (`127.0.0.1:27015`).
3. **Bật Developer Mode trên iPhone**: `Cài đặt` → `Quyền riêng tư & Bảo mật` → `Chế độ nhà phát triển (Developer Mode)` → **Bật**.
4. *(Khuyến nghị cho luồng HEVC Zero-WDA)*: **HEVC Video Extensions** trên Windows (hầu hết máy Windows 11 OEM đã có sẵn).

---

## Build từ mã nguồn

Yêu cầu [Rust toolchain](https://rustup.rs/) (`stable` 1.82+):

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# Build bản tối ưu (1 file thực thi duy nhất tại target\release\idock.exe)
cargo build --release --bin idock

# Hoặc chạy kiểm thử toàn workspace (bao gồm test thật WMF H.264 & HEVC MFT)
cargo test --release --workspace --lib
```

---

## Sử dụng qua dòng lệnh (CLI & TUI)

Ngoài việc bấm đúp trực tiếp `idock.exe` để mở **Desktop GUI**, bạn vẫn có thể gọi đầy đủ lệnh CLI trong PowerShell:

```powershell
# Mở Desktop GUI Control Hub (mặc định khi double-click idock.exe)
idock

# Mở giao diện TUI Dashboard trong terminal
idock tui

# 1. Kiểm tra tự động 8 tầng kết nối (thêm --fix để sửa tự động, --json để xuất báo cáo ẩn danh)
idock doctor

# 2. Xem thông số thật của iPhone đang cắm (Model, iOS, Pin, AMFI Dev Mode, DDI, RSD services)
idock inspect

# 3. Tự động tải, ký qua Apple TSS và mount Developer Disk Image
idock ddi-mount

# 4. Ghép đôi Wi-Fi Zero-WDA 1 lần duy nhất qua USB (sau đó rút cáp vẫn chiếu 60fps & điều khiển được)
idock wifi-pair

# 5. Kết nối & mở iPhone nổi 60fps Retina (tự chọn USB hoặc Wi-Fi, tự chuyển nóng USB <-> Wi-Fi)
idock connect

# 6. Kết nối trực tiếp qua Wi-Fi Zero-WDA (hoặc truyền IP nếu dùng WDA: idock connect --wifi 192.168.1.50)
idock connect --wifi

# 7. Chạy thử chế độ mô phỏng 60fps không cần cắm iPhone
idock demo

# 8. Đo hiệu năng thực tế luồng Zero-WDA CoreDevice HEVC + giải mã WMF
idock probe-stream --seconds 5
idock probe-stream --wifi --seconds 5
```

---

## Phím tắt & Thao tác trên cửa sổ iPhone nổi

| Thao tác trên Desktop | Hành động trên iPhone |
| :--- | :--- |
| **Click trái** | Chạm (Tap) |
| **Giữ & kéo chuột trái** | Vuốt / Kéo trực tiếp theo tay 120Hz |
| **Cuộn chuột (Scroll)** | Cuộn màn hình |
| **`Ctrl + kéo chuột` / `Ctrl + cuộn`** | Thu phóng 2 ngón (Pinch-to-Zoom) |
| **Click phải** | Vuốt mép trái để quay lại (Back) |
| **Click giữa / `Esc` / `Ctrl+Shift+H`** | Nút Home |
| **`F3` / `Ctrl+Shift+A`** | Mở trình đa nhiệm (App Switcher) |
| **`Ctrl+Shift+L`** | Khóa / Mở màn hình |
| **`Ctrl+Shift+↑` / `↓`** | Tăng / Giảm âm lượng |
| **Bấm trực tiếp nút bên hông khung iPhone** | Tắt/Bật âm thanh, Tăng/Giảm âm lượng, Khóa màn hình |
| **Kéo viền khung / `Alt + kéo chuột`** | Di chuyển cửa sổ iPhone nổi |
| **`Ctrl + +` / `Ctrl + -`** | Phóng to / Thu nhỏ kích thước iPhone |
| **`Ctrl+Shift+T`** | Bật/tắt ghim luôn nổi trên cùng (Always on Top) |
| **`Ctrl+Shift+S`** | Lưu ảnh chụp màn hình PNG tại máy tính |
| **Gõ phím / Windows IME** | Nhập văn bản trực tiếp vào iPhone |
| **`Ctrl+C` / `Ctrl+V`** | Đồng bộ Clipboard 2 chiều (chế độ WDA) |
| **`Ctrl+Q` / nút `×` góc trên-phải** | Đóng cửa sổ |

---

## Kiến trúc Workspace

```text
iDock/
├── .github/workflows/
│   └── release.yml              # Tự động build & phát hành bản Windows x64 lên GitHub Releases
├── docs/
│   ├── RESEARCH.md              # Báo cáo nghiên cứu giao thức iOS & giới hạn Windows
│   ├── ARCHITECTURE.md          # Đặc tả kiến trúc hệ thống & lộ trình phát triển
│   └── screenshots/             # Ảnh chụp giao diện thực tế
└── crates/
    ├── idock-core/              # Kiểu dữ liệu lõi, cấu hình (config.json), telemetry, trait InputBackend & VideoSource
    ├── idock-ios/               # usbmuxd, port-forwarder, mDNS, inspect thật, DDI mounter, CoreDevice USB & Wi-Fi RemotePairing TLS-PSK
    ├── idock-diagnostics/       # Động cơ tự động chẩn đoán 8 tầng, --fix & ẩn danh JSON
    ├── idock-input/             # WdaInputBackend (W3C Actions), CoordinateMapper, Clipboard, Mock
    ├── idock-video/             # Windows Media Foundation H.264/HEVC decoder, CoreDevice HEVC, AirPlay receiver, MJPEG, WASAPI
    ├── idock-window/            # Control Hub GUI (egui + wgpu phong cách iOS) & Khung iPhone Pro nổi trong suốt
    ├── idock-tui/               # Bảng điều khiển TUI tương tác (ratatui)
    └── idock-cli/               # Binary chính `idock.exe` (Zero-CMD Windows GUI + CLI + Auto Hot-Swap)
```

---

## Tài liệu kỹ thuật

- [Báo cáo nghiên cứu kỹ thuật (RESEARCH.md)](docs/RESEARCH.md)
- [Đặc tả kiến trúc phần mềm (ARCHITECTURE.md)](docs/ARCHITECTURE.md)

---

## Tác giả & Giấy phép

- **Tác giả**: [phohoccode](https://github.com/phohoccode)
- **Giấy phép**: Phát hành theo giấy phép kép mã nguồn mở [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).
