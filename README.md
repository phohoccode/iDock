# iDock

> **Công cụ CLI/TUI mã nguồn mở thuần Rust (single-binary)** cho phép **hiển thị và điều khiển iPhone không jailbreak trực tiếp trên máy tính Windows bằng chuột và bàn phím** — độ trễ thấp, 60fps Retina, chạy 100% cục bộ (không cloud), hỗ trợ USB & Wi-Fi và tích hợp hệ thống tự động chẩn đoán lỗi kết nối 8 tầng.

---

## iDock làm được gì?

**iDock** giúp bạn dùng chuột và bàn phím máy tính để thao tác trực tiếp lên iPhone ngay trên màn hình desktop (tương tự `scrcpy` cho Android, tối ưu riêng cho hệ sinh thái Apple trên Windows):

- **Không jailbreak · Không cloud · Không cần mua phần cứng phụ**: Mọi dữ liệu hình ảnh và thao tác điều khiển chỉ đi trực tiếp qua cáp USB hoặc mạng LAN/Wi-Fi nội bộ.
- **Chế độ Zero-WDA Native CoreDevice (iOS 17–27+) qua cả USB & Wi-Fi (Auto Hot-Swap)**:
  - Tự động tải, ký qua Apple TSS và mount **Developer Disk Image (Cryptex1 / Personalized DDI)** bằng 1 lệnh (`idock ddi-mount`).
  - Mở khóa trực tiếp **`com.apple.coredevice.displayservice`** (luồng hình ảnh **HEVC 60fps Retina** qua đường hầm userspace — không cần quyền Admin hay driver WinTun) kết hợp **`dtuhidd` / `IndigoHID`** (cảm ứng theo tay 120Hz, bàn phím, nút cứng native) — **không cần sideload WDA hay gia hạn Apple ID mỗi 7 ngày**.
  - **Zero-WDA qua Wi-Fi (`idock wifi-pair`)**: Chỉ cần ghép đôi 1 lần qua USB (Apple RemotePairing + TLS-PSK CDTunnel thuần Rust), sau đó rút cáp vẫn chiếu 60fps Retina & điều khiển mượt qua Wi-Fi.
  - **Chuyển nóng tự động (Auto Hot-Swap USB ↔ Wi-Fi)**: Rút cáp khi đang chạy → tự động chuyển mượt sang Wi-Fi mà không tắt cửa sổ; cắm cáp lại → tự động nâng cấp lên USB.
- **Giao diện thân máy iPhone Pro nổi trong suốt (`idock-window`)**:
  - Cửa sổ không viền trong suốt (Vulkan + DWM), viền Titanium 3D, 4 nút cứng bấm được bên hông (Tắt/Bật âm thanh, Tăng/Giảm âm lượng, Nguồn có hiệu ứng bấm lún), kéo viền để di chuyển, `Ctrl+ +/-` thu phóng, `Ctrl+Shift+T` ghim luôn nổi trên cùng.
- **Kiến trúc Pluggable đa tầng (USB + Wi-Fi)**:
  - **Tầng điều khiển (`idock-input`)**: Hỗ trợ **CoreDevice Native HID (Zero-WDA)**, **WebDriverAgent / XCUITest** (tự động khởi chạy qua `idevice` cho iOS 15–27+ qua USB & Wi-Fi), và **Mock Simulator** để test offline.
  - **Tầng hình ảnh & giải mã phần cứng (`idock-video` + `idock-window`)**:
    - Giải mã phần cứng **Windows Media Foundation H.264 & HEVC MFT** (`MF_LOW_LATENCY`, đầu ra NV12, độ trễ giải mã ~9ms).
    - Cửa sổ hiển thị native tăng tốc GPU (**`winit` + `wgpu`**) với shader chuyển đổi **BT.709 NV12 → sRGB/Linear chuẩn màu ngay trên GPU**.
    - Hỗ trợ đồng thời **CoreDevice HEVC**, **Local AirPlay Mirroring Receiver** (mDNS `_airplay._tcp` + `_raop._tcp`, RTSP, AES-128-CTR + âm thanh WASAPI qua `cpal`), và **WDA MJPEG** (giải mã SIMD thuần Rust bằng `zune-jpeg`).
- **TUI Dashboard tương tác (`ratatui`)**: Giao diện terminal trực quan quản lý danh sách thiết bị USB/Wi-Fi, xem kết quả chẩn đoán 8 tầng, và mở cửa sổ điều khiển chỉ với 1 phím bấm.
- **Tự động chẩn đoán lỗi kết nối 8 tầng (`idock doctor`)**:
  - Tự kiểm tra toàn chuỗi: `Apple Devices / AMDS` (`E101`), `usbmuxd` (`E102`), Pairing (`E202`), Developer Mode thật qua `AMFI` (`E301`), CoreDevice RSD & DDI (`E401`), WDA Runner (`E501`), Windows Firewall & mDNS (`E601`), mạng LAN (`E701`), GPU `wgpu` & Windows Media Foundation (`E801–E802`).
  - Hỗ trợ `--fix` tự sửa các lỗi an toàn (có xác nhận) và `--json` tự động ẩn UDID/IP cục bộ khi gửi báo lỗi.

---

## Yêu cầu hệ thống (Windows)

1. **Windows 10 / 11 (x64)** có GPU hỗ trợ DirectX 12 / Vulkan.
2. **Apple Devices** từ Microsoft Store *(hoặc iTunes)* để Windows có dịch vụ `usbmuxd` chuẩn (`127.0.0.1:27015`).
3. **Bật Developer Mode trên iPhone**: `Cài đặt` → `Quyền riêng tư & Bảo mật` → `Chế độ nhà phát triển (Developer Mode)` → **Bật**.
4. *(Khuyến nghị cho luồng HEVC Zero-WDA)*: Cài **HEVC Video Extensions** trên Windows (hầu hết máy Windows 11 OEM đã có sẵn).

---

## Cài đặt & Build từ mã nguồn

Yêu cầu [Rust toolchain](https://rustup.rs/) (`stable` 1.82+):

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# Build bản tối ưu (1 file thực thi duy nhất tại target\release\idock.exe)
cargo build --release

# Hoặc chạy kiểm thử toàn workspace (bao gồm test thật WMF H.264 & HEVC MFT)
cargo test --workspace --lib
```

---

## Hướng dẫn sử dụng nhanh

```powershell
# 1. Kiểm tra tự động 8 tầng kết nối (thêm --fix để sửa tự động, --json để xuất báo cáo ẩn danh)
idock doctor

# 2. Xem thông số thật của iPhone đang cắm (Model, iOS, Pin, AMFI Dev Mode, DDI, RSD services)
idock inspect

# 3. Tự động tải, ký qua Apple TSS và mount Developer Disk Image (chỉ cần làm 1 lần sau khi khởi động lại iPhone)
idock ddi-mount

# 4. Ghép đôi Wi-Fi Zero-WDA 1 lần duy nhất qua USB (sau đó rút cáp vẫn chiếu 60fps & điều khiển được)
idock wifi-pair

# 5. Kết nối & mở iPhone nổi 60fps Retina (tự chọn USB hoặc Wi-Fi, tự chuyển nóng USB <-> Wi-Fi khi cắm/rút cáp)
idock connect

# 6. Kết nối trực tiếp qua Wi-Fi Zero-WDA (hoặc truyền IP nếu dùng WDA: idock connect --wifi 192.168.1.50)
idock connect --wifi

# 7. Mở giao diện TUI Dashboard tương tác
idock

# 8. Chạy thử chế độ mô phỏng 60fps không cần cắm iPhone
idock demo

# 9. Đo hiệu năng thực tế luồng Zero-WDA CoreDevice HEVC + giải mã WMF (thêm --wifi để đo qua Wi-Fi)
idock probe-stream --seconds 5
idock probe-stream --wifi --seconds 5
```

---

## Phím tắt & Thao tác trên cửa sổ hiển thị

| Thao tác trên Desktop | Hành động trên iPhone |
| :--- | :--- |
| **Click trái** | Chạm (Tap) |
| **Giữ & kéo chuột trái** | Vuốt / Kéo (Drag / Swipe) |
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
├── docs/
│   ├── RESEARCH.md              # Báo cáo nghiên cứu giao thức iOS & giới hạn Windows
│   └── ARCHITECTURE.md          # Đặc tả kiến trúc hệ thống & lộ trình phát triển
└── crates/
    ├── idock-core/              # Kiểu dữ liệu lõi, cấu hình, telemetry, trait InputBackend & VideoSource
    ├── idock-ios/               # usbmuxd client, port-forwarder, mDNS, inspect thật, DDI mounter (Cryptex1/Personalized), CoreDevice HEVC+HID & WDA auto-launcher
    ├── idock-diagnostics/       # Động cơ tự động chẩn đoán 8 tầng, --fix & ẩn danh JSON
    ├── idock-input/             # WdaInputBackend (W3C Actions), CoordinateMapper letterbox, Clipboard, Mock
    ├── idock-video/             # Windows Media Foundation H.264/HEVC decoder, CoreDevice HEVC source, AirPlay receiver, WDA MJPEG (zune-jpeg), WASAPI audio
    ├── idock-window/            # Cửa sổ GPU native (winit + wgpu, shader RGBA8 + NV12 BT.709 sRGB-correct)
    ├── idock-tui/               # Bảng điều khiển TUI tương tác (ratatui)
    └── idock-cli/               # Binary chính `idock.exe` (clap)
```

---

## Tài liệu kỹ thuật

- [Báo cáo nghiên cứu kỹ thuật (RESEARCH.md)](docs/RESEARCH.md)
- [Đặc tả kiến trúc phần mềm (ARCHITECTURE.md)](docs/ARCHITECTURE.md)

---

## Giấy phép

Phát hành theo giấy phép kép mã nguồn mở [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).
