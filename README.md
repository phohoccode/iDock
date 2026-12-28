# iDock

> **Ứng dụng Desktop GUI / CLI / TUI mã nguồn mở thuần Rust (1 file `idock.exe` duy nhất)** cho phép **hiển thị màn hình, phát âm thanh hệ thống, điều khiển iPhone không jailbreak bằng chuột & bàn phím và truyền ảnh/tệp hai chiều trực tiếp giữa iPhone và Windows** — hỗ trợ cả **cáp USB lẫn Wi-Fi** (tự động chuyển nóng), giải mã phần cứng GPU độ trễ thấp, 60fps Retina, chạy 100% cục bộ (không cloud, không cần cài thêm app trên iPhone).
>
> Tác giả: **[phohoccode](https://github.com/phohoccode)** · Phiên bản hiện tại: **`v0.7.1`** · Giấy phép: **MIT / Apache-2.0**

---

## Giao diện thực tế (`v0.7.1`)

| Khung iPhone Pro nổi 60fps Retina | Control Hub (Tối · Thiết bị & Âm thanh) |
| :---: | :---: |
| <img src="docs/screenshots/iphone-pro-floating.png" width="260" alt="iDock Floating iPhone Pro" /> | <img src="docs/screenshots/control-hub-devices.png" width="330" alt="iDock Control Hub Devices Dark" /> |

| Truyền Ảnh & Video — Lưới 4 cột (Sáng · Wi-Fi & USB) | Thư mục `iDock` — Kéo thả tệp hai chiều kiểu AirDrop |
| :---: | :---: |
| <img src="docs/screenshots/control-hub-files-media.png" width="330" alt="iDock File Bridge 4-Column Media Grid" /> | <img src="docs/screenshots/control-hub-files-apps.png" width="330" alt="iDock Dedicated Folder AirDrop Bridge" /> |

| Kiểm tra hệ thống 8 tầng (Sáng · Sửa lỗi 1 chạm) | Cài đặt & Cá nhân hóa (Tối) |
| :---: | :---: |
| <img src="docs/screenshots/control-hub-diagnostics.png" width="330" alt="iDock 8-Layer Diagnostics" /> | <img src="docs/screenshots/control-hub-settings.png" width="330" alt="iDock Settings Dark" /> |

---

## Tải & Cài đặt ngay (Windows 10/11 x64 — không cần cài Rust)

Tải phiên bản mới nhất tại **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)** (có kèm `SHA256SUMS.txt` và `artifact-manifest.json` kiểm tra toàn vẹn):

- **Windows Installer *(Khuyên dùng)***: **`iDock-v0.7.1-windows-x64-setup.exe`** — cài đặt theo người dùng (không cần quyền Admin), tự tạo shortcut Desktop/Start Menu và tùy chọn thêm lệnh `idock` vào `PATH`.
- **Portable ZIP**: **`iDock-v0.7.1-windows-x64-portable.zip`** — giải nén và bấm đúp **`idock.exe`** để chạy ngay.
- **File chạy thẳng**: **`idock-v0.7.1-windows-x64.exe`** — 1 file thực thi duy nhất (đã nhúng sẵn bộ giải mã âm thanh iPhone), mở thẳng **iDock Control Hub** không hiện cửa sổ dòng lệnh đen.

### 3 cách dùng nhanh ngay sau khi mở iDock

1. **Truyền Ảnh & Tệp hai chiều (USB & Wi-Fi — KHÔNG cần bật Chế độ nhà phát triển với USB)**:
   - Mở tab **`Tệp tin`** → xem toàn bộ thư viện **Ảnh & Video** bằng **Lưới 4 cột** (hoặc chuyển 1 bấm sang **Danh sách**), bấm **`Sao lưu ảnh mới`** để xuất ảnh/video gốc 100% không nén, hoặc kéo thả bất kỳ tệp nào từ Windows vào cửa sổ iDock để gửi thẳng sang **`Thư mục iDock`** trên iPhone.
2. **Chỉ xem màn hình & nghe âm thanh (AirPlay — KHÔNG cần bật Chế độ nhà phát triển)**:
   - Bấm **`Chỉ xem (AirPlay)`** trong tab **Thiết bị** → mở **Trung tâm điều khiển** trên iPhone → **Phản chiếu màn hình** → chọn **`iDock Desktop`**.
3. **Hiển thị + Điều khiển bằng chuột & bàn phím (USB & Wi-Fi 60fps)**:
   - Cắm cáp USB → bấm **`Tin cậy`** trên iPhone → nếu mục *Chế độ nhà phát triển* bị Apple ẩn, bấm **`Hiện mục bị ẩn`** ngay trong Control Hub rồi bật 1 lần trong *Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển*.
   - Bấm **`Kết nối`** (và bấm **`Ghép Wi-Fi`** 1 lần duy nhất nếu muốn rút cáp dùng hoàn toàn không dây với **Auto Hot-Swap**).

---

## iDock `v0.7.1` làm được gì?

**iDock** kết hợp khả năng điều khiển màn hình iPhone mượt mà trên Windows (tương tự `scrcpy` cho Android) với **truyền ảnh & tệp trực tiếp hai chiều** không qua iTunes, iCloud hay ứng dụng trung gian:

### 1. Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi)
- **Xuất ảnh & video gốc 100% không nén (`/DCIM`)**: Đọc trực tiếp ảnh `.HEIC`, `.JPG`, `.PNG`, `.DNG` và video `.MOV`, `.MP4` nguyên bản về máy tính; nút **`Sao lưu ảnh mới`** tự động bỏ qua các tệp đã lưu trước đó.
- **Lưới ảnh 4 cột kiểu Apple Photos + nút chuyển `Lưới` · `Danh sách`**:
  - Tải ảnh thu nhỏ theo khung nhìn (chỉ tải ~12–16 ô đang hiện), tự hủy lô cũ khi cuộn xa và chờ dừng cuộn `100 ms`.
  - Bộ nhớ đệm kép **GPU LRU (tối đa 180 ảnh)** + **ổ cứng giới hạn 50 MB** (tự dọn ảnh cũ nhất) giúp lần sau mở lại trên Wi-Fi hiện ảnh gần như tức thì.
  - Bấm vào giữa ảnh để **xem trước trực tiếp** (hoặc bấm **`Mở ngoài`** để mở bằng Windows Photos / Media Player); bấm vòng tròn góc trái để chọn nhiều mục cùng lúc (`O(1)` ngay cả khi chọn hàng chục nghìn ảnh).
- **Wi-Fi File Bridge Turbo & tối ưu thư viện siêu lớn (10.000 – 50.000+ ảnh)**:
  - Có thanh chuyển nhanh **`Tự động · USB · Wi-Fi`** ngay trong tab **Tệp tin**, giữ phiên kết nối nóng 60 giây trong RAM, quét nhanh thư viện Wi-Fi trong ~2–3 giây và quét song song 4 luồng trên USB (tự áp dụng ngưỡng quét nhanh cho thư viện trên 2.000 mục).
- **Gửi tệp hai chiều kiểu AirDrop vào `Thư mục iDock`**:
  - Kéo thả tệp hoặc cả thư mục từ Windows vào bất kỳ vị trí nào trên Control Hub hoặc cửa sổ iPhone nổi → tệp đi thẳng vào **`Thư mục iDock`** tự tạo sẵn (mở xem trực tiếp ngay trong ứng dụng **Tệp** trên iPhone).
  - Ẩn menu chọn ứng dụng chứa vào nút nhỏ **`Đổi nơi chứa`** cho giao diện gọn gàng, hỗ trợ tạo thư mục con, tải về PC và xóa tệp.

### 2. Adaptive Intelligence Streaming Engine & Hiển thị 60fps Retina
- **Tự thích nghi theo thời gian thực (`Adaptive Streaming Engine`)**: Tự phát hiện mạng yếu, jitter, mất gói và tự phân biệt ngữ cảnh đang dùng (**chơi game**, **xem phim**, **nhập văn bản**) để cân chỉnh bộ đệm hình/tiếng, chọn bộ giải mã GPU tối ưu và chủ động khôi phục khi phát hiện video bị đứng.
- **USB High-Bitrate Mode 9 (20–40 Mbps, 1179×2556 gốc) & Chuẩn màu BT.709**: Tự đàm phán băng thông cao qua cáp USB kèm fallback an toàn về Mode 5, đồng bộ dải màu `420v` (Limited) & `420f` (Full) giữ màu đen OLED sâu chuẩn xác không bị xám bệt.
- **HUD đo hiệu năng trực tiếp (`Ctrl+Shift+F`)**: Hiện bảng thông số nổi ngay trên cửa sổ iPhone (FPS nguồn/giải mã/hiển thị, `1% Low`, Bitrate Mbps, độ trễ giải mã & trình chiếu `0.3–0.4 ms` DWM Immediate, CPU, Audio underrun/overrun và A/V Sync).
- **Khung thân máy iPhone Pro nổi trong suốt (`idock-window`)**: Viền Titanium 3D, **4 nút cứng bấm được bên hông**, xoay ngang 90° (`Ctrl+Shift+R`), tự khớp tỉ lệ màn hình thật của từng dòng iPhone.

### 3. Điều khiển Zero-WDA (USB & Wi-Fi Auto Hot-Swap), Gõ tiếng Việt & Clipboard
- **CoreDevice Native (`iOS 17–27+`) không cần sideload WDA**: Mở khóa mục *Chế độ nhà phát triển* bằng 1 bấm (`AMFI`), tự tải & mount **Developer Disk Image (Cryptex1)**, truyền hình ảnh HEVC 60fps cùng cảm ứng **120Hz Native HID** (`dtuhidd` / `IndigoHID`) mà không cần gia hạn Apple ID mỗi 7 ngày.
- **Chuyển nóng tự động USB ↔ Wi-Fi (Auto Hot-Swap)**: Rút cáp khi đang dùng → tự hủy lệnh HID cũ và nối mượt cả **Video + Âm thanh + Điều khiển** sang Wi-Fi mà không tắt cửa sổ; cắm lại cáp → tự nâng cấp về USB.
- **Gõ tiếng Việt VNI/Telex & Clipboard 2 chiều**: Gõ đủ 134 ký tự tiếng Việt có dấu trực tiếp qua HID (VNI mặc định hoặc Telex trong Cài đặt, tương thích UniKey/EVKey/Windows IME), đủ phím tắt soạn thảo và sao chép/dán văn bản 2 chiều (`Ctrl+C/V/X`).

### 4. Âm thanh hệ thống iPhone → PC & AirPlay 2 Chỉ xem
- **Nhúng sẵn bộ giải mã âm thanh tĩnh (`libavcodec-static`)**: Bản đóng gói phát hành trên GitHub phát âm thanh iPhone ra loa/tai nghe Windows ngay khi mở (CoreDevice AAC-ELD `48 kHz` stereo & AirPlay AAC-ELD/ALAC → Windows WASAPI Shared), độ trễ giải mã `~0.05–0.08 ms`, đồng bộ hình–tiếng chuẩn **RTCP-SR** và tự phục hồi khi đổi tai nghe/loa Windows.
- **Tự động giảm âm loa iPhone khi kết nối**: Tự hạ âm lượng loa vật lý của iPhone theo cơ chế pre-fader để tránh vọng tiếng khi phát ra PC, và tự khôi phục khi tắt âm thanh PC.
- **Chế độ Chỉ xem (AirPlay 2 / FairPlay v3)**: Thu hình & tiếng hoàn toàn không dây qua AirPlay mà không cần bật Chế độ nhà phát triển.

### 5. Control Hub Liquid Glass & Kiểm tra hệ thống 8 tầng (`idock doctor`)
- **Control Hub thống nhất `540 × 700` mượt 60 FPS**: Dynamic Island hiện trạng thái trực tiếp, lưới **Điều khiển nhanh 4×2** bằng icon **Lucide**, chế độ **Tối / Sáng**, toàn bộ thông báo lỗi và hướng dẫn viết bằng tiếng Việt đơn giản, dễ hiểu.
- **Tự kiểm tra & sửa lỗi 1 chạm**: Rà soát đủ 8 tầng (`Apple Devices / AMDS`, `usbmuxd`, ghép đôi, `AMFI Developer Mode`, `CoreDevice / DDI`, `WDA`, tường lửa Windows & mDNS, mạng LAN, GPU `wgpu` & WMF H.264/HEVC) kèm nút **`Sửa ngay`** (`--fix` trên CLI) và xuất `--json` ẩn danh.

---

## Yêu cầu hệ thống (Windows)

1. **Windows 10 / 11 (x64)** có GPU hỗ trợ Vulkan hoặc DirectX 12.
2. **Apple Devices** từ Microsoft Store *(hoặc iTunes)* để Windows có dịch vụ `usbmuxd` (`127.0.0.1:27015`).
3. **Chế độ nhà phát triển trên iPhone** *(chỉ bắt buộc khi điều khiển bằng chuột/bàn phím; chế độ **Chỉ xem AirPlay** và **Truyền tệp qua USB** không cần bật)*:
   - `Cài đặt` → `Quyền riêng tư & Bảo mật` → `Chế độ nhà phát triển` → **Bật** *(nếu bị ẩn, cắm USB rồi bấm **`Hiện mục bị ẩn`** trong iDock)*.
4. *(Khuyến nghị cho chiếu màn hình HEVC)*: **HEVC Video Extensions** trên Windows (hầu hết máy Windows 11 OEM đã cài sẵn).
5. *(Chỉ cần khi tự build từ mã nguồn bản thuần MIT không nhúng `libavcodec`)*: **FFmpeg (`ffmpeg.exe`)** trong `PATH` (`winget install Gyan.FFmpeg` hoặc `scoop install ffmpeg`). Bản phát hành trên GitHub đã nhúng sẵn bộ giải mã âm thanh tĩnh.

---

## Build từ mã nguồn

Yêu cầu [Rust toolchain](https://rustup.rs/) (`rust-version = 1.94+`, phát hành và kiểm chứng trên bản pin `1.100.1-x86_64-pc-windows-gnu` kèm MinGW `gcc`/`windres`):

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# 1. Kiểm tra toolchain & Cargo.lock
.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu

# 2. Build bản tối ưu mặc định (thuần MIT, 1 file thực thi tại target\x86_64-pc-windows-gnu\release\idock.exe)
cargo build --locked --release --target x86_64-pc-windows-gnu --bin idock

# (Tùy chọn Production Parity) Build Single-EXE nhúng trực tiếp Minimal LGPL libavcodec tĩnh (không cần ffmpeg.exe ngoài)
# .\scripts\build-ci-libavcodec.ps1
# cargo build --locked --release --target x86_64-pc-windows-gnu --features experimental-libavcodec-static --bin idock

# 3. Chạy kiểm thử toàn workspace & giải mã phần cứng WMF (H.264 + HEVC)
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu
cargo test --locked --workspace --lib --target x86_64-pc-windows-gnu
.\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
```

Để gọi lệnh `idock` từ bất kỳ thư mục nào trong PowerShell:

```powershell
cargo install --locked --force --path .\crates\idock-cli
idock --version | Out-Host
```

---

## Sử dụng qua dòng lệnh (CLI & TUI)

Các ví dụ dùng iDock `0.7.1` từ `PATH` (khi dùng bộ cài Windows, bật tùy chọn **Add iDock CLI (idock.exe) to current user PATH** rồi mở PowerShell mới):

```powershell
# Kiểm tra phiên bản
idock --version | Out-Host

# Mở Desktop GUI Control Hub (mặc định khi bấm đúp idock.exe)
idock

# Mở giao diện TUI Dashboard trong terminal
idock tui

# 1. Kiểm tra tự động 8 tầng kết nối (thêm --fix để sửa tự động, --json để xuất báo cáo ẩn danh)
idock doctor

# 2. Xem thông số thật của iPhone đang cắm (Model, iOS, Pin, AMFI Dev Mode, DDI, RSD)
idock inspect

# 3. Tự động tải, ký qua Apple TSS và mount Developer Disk Image
idock ddi-mount

# 4. Ghép đôi Wi-Fi 1 lần duy nhất qua USB (sau đó rút cáp vẫn chiếu 60fps, điều khiển và truyền tệp được)
idock wifi-pair

# 5. Kết nối & mở iPhone nổi 60fps Retina (tự chọn USB hoặc Wi-Fi, tự chuyển nóng USB <-> Wi-Fi)
idock connect

# 6. Kết nối trực tiếp qua Wi-Fi
idock connect --wifi

# 7. Chạy thử chế độ mô phỏng 60fps không cần cắm iPhone
idock demo

# 8. Đo hiệu năng thực tế luồng CoreDevice HEVC + giải mã WMF DXVA + Audio + A/V Sync
idock probe-stream --seconds 10 --prod-audio
idock probe-stream --wifi --seconds 15 --prod-audio --audio-volume 0.8
```

### Kiểm chứng tự động iDock `0.7.1` trên Windows

| Kiểm tra | Kết quả |
| --- | --- |
| `idock --version` | Trả về `idock 0.7.1`. |
| `cargo test --locked --workspace` | Toàn bộ unit, integration & stress tests đạt chuẩn CI (`0 failed`), bao gồm benchmark HTTP/2 liên tục 120s, TCP bufferbloat, `jktcp` HID priority/RTO/alloc profiler và hot-swap đồng thời. |
| `.\scripts\test-native-media.ps1 -Codecs h264,hevc` | Giải mã phần cứng WMF DXVA NV12 thành công cho cả **H.264** và **HEVC** (kèm test hồi quy `pooled_cpu_h264_survives_output_buffer_reuse`). |
| `cargo fmt --all -- --check` & `cargo clippy --locked --workspace --all-targets` | Đạt chuẩn CI (`exit 0`). |
| `.\scripts\release.ps1` (PE Import Contract + SBOM + SHA-256) | Đạt chuẩn đóng gói (`ProductVersion: 0.7.1`, `0` static import `mfplat.dll` / `avcodec`). |

---

## Phím tắt & Thao tác nhanh

| Thao tác trên Desktop | Hành động trên iPhone / iDock |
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
| **`Ctrl+Shift+R`** | Xoay khung iPhone 90° (Dọc ↔ Ngang Trái ↔ Ngang Phải) |
| **`Ctrl+Shift+T`** | Bật/tắt ghim luôn nổi trên cùng (Always on Top) |
| **`Ctrl+Shift+S`** | Lưu ảnh chụp màn hình PNG tại máy tính |
| **`Ctrl+Shift+F`** | Bật/tắt bảng HUD đo hiệu năng trực tiếp (FPS, Bitrate, Latency, A/V Sync) |
| **Kéo thả tệp/thư mục vào Control Hub hoặc khung iPhone** | Gửi thẳng sang **`Thư mục iDock`** trên iPhone (xem ngay trong app Tệp) |
| **Gõ phím / Tiếng Việt (UniKey, EVKey, Windows IME)** | Nhập tiếng Việt có dấu (VNI mặc định hoặc Telex) & phím tắt soạn thảo |
| **`Ctrl+C` / `Ctrl+V` / `Ctrl+X`** | Đồng bộ Clipboard 2 chiều giữa Windows và iPhone |
| **`Ctrl+Q` / nút `×` góc trên-phải** | Đóng cửa sổ |

---

## Kiến trúc Workspace

```text
iDock/
├── .github/workflows/
│   ├── release.yml              # CI/CD thủ công build, kiểm định PE/SBOM, đóng gói Installer/ZIP & phát hành GitHub Releases
│   └── pages.yml                # Triển khai landing page Astro lên GitHub Pages (thủ công)
├── docs/
│   ├── release-notes/           # Ghi chú phát hành song ngữ Anh / Việt theo từng phiên bản (v0.6.0, v0.7.0, ...)
│   ├── RESEARCH.md              # Báo cáo nghiên cứu giao thức iOS & giới hạn Windows
│   ├── ARCHITECTURE.md          # Đặc tả kiến trúc hệ thống & lộ trình phát triển
│   └── screenshots/             # Bộ ảnh chụp HiDPI 2× song ngữ (Việt / Anh) giao diện thực tế
├── packaging/windows/
│   └── idock.iss                # Script Inno Setup tạo bộ cài đặt Windows x64 không cần Admin
├── scripts/
│   ├── release.ps1              # Script build, kiểm định PE/SBOM/SHA-256 & đóng gói ứng viên phát hành
│   ├── build-ci-libavcodec.ps1  # Build Minimal LGPL FFmpeg n7.1.1 libavcodec tĩnh (chỉ giải mã AAC/AAC-ELD)
│   ├── test-native-media.ps1    # Kiểm chứng giải mã phần cứng thật Windows Media Foundation (H.264 / HEVC)
│   └── benchmark-production-parity.ps1 # Quy trình đo hiệu năng chuẩn Production Build
├── website/                     # Landing page & PWA song ngữ (Astro 5 + React 19 + Tailwind CSS v4)
└── crates/
    ├── idock-core/              # Kiểu dữ liệu lõi, cấu hình, Adaptive Streaming Engine, File Bridge types, audio_control, RTCP-SR av_sync, telemetry
    ├── idock-ios/               # usbmuxd, mDNS, AMFI Dev Mode reveal, DDI mounter, CoreDevice USB/Wi-Fi, Native File & Media Bridge (AFC + House Arrest)
    ├── idock-diagnostics/       # Động cơ tự động chẩn đoán 8 tầng, --fix & xuất JSON ẩn danh
    ├── idock-input/             # WdaInputBackend, CoordinateMapper, Tiếng Việt VNI/Telex, Clipboard 2 chiều
    ├── idock-video/             # WMF D3D11/DXVA H.264/HEVC, CoreDevice AAC-ELD + WASAPI + static libavcodec, AirPlay 2, MJPEG
    ├── idock-window/            # Control Hub Liquid Glass (egui + wgpu + Lucide + 4-column Grid + 50 MB LRU thumb cache) & Khung iPhone Pro nổi
    ├── idock-tui/               # Bảng điều khiển TUI tương tác (ratatui)
    └── idock-cli/               # Binary chính `idock.exe` (Zero-CMD Windows GUI + CLI + Auto Hot-Swap)
```

---

## Tài liệu & Lịch sử phiên bản

- [Lịch sử thay đổi (CHANGELOG.md)](CHANGELOG.md) · [Ghi chú phát hành v0.7.1](docs/release-notes/v0.7.1.md)
- [Báo cáo tương thích nền tảng (COMPATIBILITY.md)](COMPATIBILITY.md)
- [Báo cáo nghiên cứu kỹ thuật (RESEARCH.md)](docs/RESEARCH.md)
- [Đặc tả kiến trúc phần mềm (ARCHITECTURE.md)](docs/ARCHITECTURE.md)

---

## Tác giả & Giấy phép

- **Tác giả**: [phohoccode](https://github.com/phohoccode)
- **Giấy phép**: Phát hành theo giấy phép kép mã nguồn mở [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).
