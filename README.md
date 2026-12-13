# iDock

> **Ứng dụng Desktop GUI / CLI / TUI mã nguồn mở thuần Rust (1 file `idock.exe` duy nhất)** cho phép **hiển thị, phát âm thanh hệ thống và điều khiển iPhone không jailbreak trực tiếp trên máy tính Windows bằng chuột và bàn phím** — tăng tốc giải mã phần cứng **D3D11/DXVA**, độ trễ thấp, 60fps Retina, chạy 100% cục bộ (không cloud), hỗ trợ **USB & Wi-Fi Zero-WDA (Auto Hot-Swap cả Video + Audio + HID)** và tự động chẩn đoán lỗi kết nối 8 tầng.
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

## Tải & Cài đặt ngay (Windows 10/11 x64 — không cần cài Rust)

Tải phiên bản mới nhất tại **[GitHub Releases](https://github.com/phohoccode/iDock/releases/latest)** (có kèm `SHA256SUMS.txt` kiểm tra toàn vẹn):

- **Windows Installer *(Khuyên dùng)***: **`iDock-vX.Y.Z-windows-x64-setup.exe`** — cài đặt không cần quyền Admin, tự tạo shortcut Desktop/Start Menu và tùy chọn thêm `idock` vào `PATH`.
- **Portable ZIP**: **`iDock-vX.Y.Z-windows-x64-portable.zip`** — giải nén và bấm đúp **`idock.exe`** để chạy ngay.
- **File chạy thẳng**: **`idock-vX.Y.Z-windows-x64.exe`** — 1 file duy nhất, mở thẳng **iDock Control Hub** (không hiện cửa sổ dòng lệnh đen).

### 2 chế độ sử dụng linh hoạt

1. **Chỉ xem màn hình (AirPlay — KHÔNG cần bật Chế độ nhà phát triển)**:
   - Bấm **`Chỉ xem (AirPlay)`** trong Control Hub → mở **Trung tâm điều khiển** trên iPhone → **Phản chiếu màn hình** → chọn **`iDock Desktop`**.
2. **Hiển thị + Điều khiển bằng chuột & bàn phím (USB & Wi-Fi 60fps)**:
   - Cắm cáp USB → bấm **`Tin cậy`** trên iPhone → nếu mục *Chế độ nhà phát triển* bị Apple ẩn, bấm **`Hiện mục bị ẩn`** ngay trong Control Hub rồi bật 1 lần trong *Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển*.
   - Bấm **`Kết nối`** (và bấm **`Ghép đôi`** Wi-Fi 1 lần nếu muốn rút cáp dùng không dây **Auto Hot-Swap**).

---

## iDock làm được gì?

**iDock** giúp bạn dùng chuột và bàn phím máy tính để thao tác trực tiếp lên iPhone ngay trên màn hình desktop (tương tự `scrcpy` cho Android, tối ưu riêng cho hệ sinh thái Apple trên Windows):

- **Desktop GUI phong cách iOS (Control Hub)**:
  - Mở thẳng bằng 1 cú double-click vào `idock.exe` — cửa sổ bo tròn không viền chuẩn Apple, **Dynamic Island** hiển thị FPS/kênh kết nối trực tiếp, thẻ Hero iPhone gọn 2 dòng tự động đồng bộ trạng thái **USB / Wi-Fi / AirPlay**, lưới **Control Center 4×2** sử dụng bộ icon **Lucide Icons** sắc nét, dải điều khiển **Âm thanh hệ thống trực tiếp** (Bật/Tắt, Tắt tiếng, Âm lượng), tab Cài đặt chọn **Thiết bị loa WASAPI** & **Streaming Profiles** (*Auto / Low Latency / Balanced / High Quality*), thông báo lỗi ánh xạ tiếng Việt rõ ràng, **Chế độ Sáng / Tối** và thanh Tab kính nổi ở đáy.
- **Khung thân máy iPhone Pro nổi trong suốt (`idock-window`)**:
  - Cửa sổ không viền trong suốt (Vulkan + DWM), viền Titanium 3D, **4 nút cứng bấm được bên hông** (Tắt/Bật âm thanh, Tăng/Giảm âm lượng, Nguồn có hiệu ứng bấm lún), **tự động & thủ công xoay ngang 90°** (`Ctrl+Shift+R` / nút **Xoay 90°**) và tự khớp tỉ lệ màn hình thật của từng dòng iPhone (không méo, không viền thừa).
- **Chế độ Chỉ xem (AirPlay 2 / FairPlay v3 — Không cần Developer Mode)**:
  - Tích hợp sẵn bộ thu AirPlay thuần Rust (quảng bá mDNS `_airplay._tcp` & `_raop._tcp` chuẩn iOS 17–27+, bắt tay Ed25519/X25519 + FairPlay v3, giải mã phần cứng WMF H.264/HEVC) kèm **phát âm thanh AirPlay (AAC-ELD `ct=8` 44.1 kHz & ALAC → Windows WASAPI)** dùng chung thanh âm lượng, Tắt tiếng và chọn loa đầu ra trong Control Hub.
- **Chế độ Điều khiển Zero-WDA Native CoreDevice (iOS 17–27+) qua USB & Wi-Fi (Auto Hot-Swap)**:
  - Hỗ trợ mở khóa mục **Chế độ nhà phát triển** bị Apple ẩn bằng 1 click (`AMFI`), tự động tải, ký qua Apple TSS và mount **Developer Disk Image (Cryptex1 / Personalized DDI)** bằng 1 click hoặc lệnh `idock ddi-mount`.
  - Mở khóa trực tiếp **`com.apple.coredevice.displayservice`** (luồng hình ảnh **HEVC 60fps Retina** qua đường hầm userspace — không cần quyền Admin hay driver WinTun) kết hợp **`dtuhidd` / `IndigoHID`** (cảm ứng theo tay 120Hz, bàn phím, nút cứng native) — **không cần sideload WDA hay gia hạn Apple ID mỗi 7 ngày**.
  - **Zero-WDA qua Wi-Fi (`idock wifi-pair`) + Tự phục hồi luồng**: Ghép đôi 1 lần qua USB (Apple RemotePairing + TLS-PSK CDTunnel thuần Rust), rút cáp tự chuyển nóng sang **Wi-Fi 60.0 FPS Retina**; tự phát hiện rớt gói RTP / xin IDR keyframe tức thì, tự phát hiện khóa Wi-Fi bị hủy trên iPhone (`Ghép lại` 1 click qua USB) và dừng thử lại vô ích.
  - **Chuyển nóng tự động & phục hồi HID/Audio (Auto Hot-Swap USB ↔ Wi-Fi)**: Rút cáp khi đang chạy → tự động hủy ngay lệnh HID bị treo trên socket USB cũ, chuyển mượt sang Wi-Fi mà không tắt cửa sổ và **tự động nối lại cả Video, Âm thanh hệ thống và điều khiển HID** (chạm, kéo, thu phóng, bàn phím, nút cứng); cắm cáp lại → tự động nâng cấp lên USB.
  - **Gõ tiếng Việt VNI/Telex & Clipboard 2 chiều CoreDevice**: Hỗ trợ gõ đủ 134 ký tự tiếng Việt có dấu trực tiếp qua HID (VNI mặc định hoặc Telex trong Cài đặt, tương thích mượt với UniKey/EVKey/Windows IME), đầy đủ phím tắt soạn thảo (`Ctrl+A/C/V/X/Z/Shift+Z`, phím mũi tên, Delete, Tab) và đồng bộ Clipboard 2 chiều qua CoreDevice `PasteboardService`.
- **Âm thanh hệ thống iPhone → PC (CoreDevice Native Audio + RTCP-SR A/V Sync + Tự giảm âm loa iPhone)**:
  - Thu trực tiếp luồng RTP **AAC-ELD (`PT 101`, 48 kHz stereo)** từ CoreDevice qua cả **USB và Wi-Fi** và phát độ trễ thấp qua **Windows WASAPI Shared** (lock-free SPSC ring, pre-roll `30 ms`, stale-packet drain loại bỏ startup overrun, drift-trim ổn định).
  - **Tự động giảm âm loa iPhone khi kết nối**: Tự hạ âm lượng loa vật lý iPhone theo cơ chế pre-fader khi phát âm thanh ra PC để tránh tiếng vọng/phát song song hai thiết bị, và tự khôi phục khi tắt âm thanh PC (bật/tắt trong Cài đặt).
  - **Đồng bộ hình–tiếng bằng clock thật (RFC 3550 RTCP Sender Report)**: tự động khóa độ lệch A/V dựa trên NTP↔RTP chung miền giữa luồng Video (`24 kHz`) và Audio (`48 kHz`).
  - **Điều khiển trực tiếp trong GUI**: Bật/Tắt âm thanh hệ thống, Tắt tiếng (Mute), kéo âm lượng, chuyển nóng thiết bị loa đầu ra Windows WASAPI mà không cần ngắt kết nối iPhone.
  - **2 cơ chế giải mã linh hoạt**:
    - Bản mặc định thuần MIT: sử dụng `ffmpeg.exe` có sẵn trên máy (hoặc tự động nạp dynamic sidecar `idock_eld_libavcodec.dll` nếu có).
    - Backend thử nghiệm nội bộ *(opt-in feature `experimental-libavcodec-static`, tắt mặc định)*: giải mã AAC-ELD trực tiếp trong tiến trình bằng Minimal LGPL `libavcodec` (không cần Matroska muxer, không cần `ffmpeg.exe` subprocess, độ trễ giải mã `~0.05 ms`, giữ fallback tự động sang `ffmpeg.exe` qua `IDOCK_AUDIO_BACKEND=ffmpeg`).
- **Kiến trúc Pluggable đa tầng (USB + Wi-Fi)**:
  - **Tầng điều khiển (`idock-input`)**: Hỗ trợ **CoreDevice Native HID 120Hz (Zero-WDA)** có timeout + hủy theo thế hệ phiên khi chuyển transport, **WebDriverAgent / XCUITest** (iOS 15–27+ qua USB & Wi-Fi), và **Mock Simulator** để test CLI.
  - **Tầng hình ảnh & giải mã (`idock-video` + `idock-window`)**:
    - Giải mã phần cứng **Windows Media Foundation D3D11/DXVA H.264 & HEVC MFT** (`MF_LOW_LATENCY`, Reduced-Copy Pool, nạp động `mfplat.dll` từ `System32` an toàn trên Windows N, đầu ra NV12, tự cắt phần đệm macroblock qua `MF_MT_MINIMUM_DISPLAY_APERTURE`) trên OS thread riêng kèm fallback software an toàn.
    - Shader GPU chuyển đổi **BT.709 Full-Range NV12 → sRGB/Linear**, 4 **Streaming Profiles** (*Auto / Low Latency / Balanced / High Quality*) và bộ điều phối khung hình thích ứng phía receiver.
    - Hỗ trợ chọn độc lập từng nguồn (1 producer / cửa sổ): **CoreDevice HEVC**, **AirPlay Chỉ xem (`shairplay`)**, hoặc **WDA MJPEG** (`zune-jpeg` SIMD).
- **Giới hạn hiện tại (xem chi tiết tại [COMPATIBILITY.md](COMPATIBILITY.md))**:
    - Âm thanh hệ thống CoreDevice & AirPlay ở bản tự build thuần MIT cần `ffmpeg.exe` có sẵn trong `PATH` (hoặc dynamic sidecar); bản đóng gói phát hành nhúng trực tiếp Minimal LGPL `libavcodec` (`experimental-libavcodec-static`).
    - Luồng CoreDevice Zero-WDA yêu cầu **Microsoft HEVC Video Extensions** trên Windows (chưa đóng gói bộ giải mã HEVC nội bộ).
- **Tự động chẩn đoán lỗi kết nối 8 tầng (`idock doctor`)**:
  - Tự kiểm tra toàn chuỗi: `Apple Devices / AMDS` (`E101`), `usbmuxd` (`E102`), Pairing (`E202`), Developer Mode thật qua `AMFI` (`E301`), CoreDevice RSD & DDI (`E401`), WDA Runner (`E501`), Windows Firewall & mDNS (`E601`), mạng LAN (`E701`), GPU `wgpu` & Windows Media Foundation (`E801–E802`).
  - Hỗ trợ nút **Sửa ngay** trong GUI (`--fix` trong CLI) và xuất `--json` tự động ẩn UDID/IP cục bộ.

---

## Yêu cầu hệ thống (Windows)

1. **Windows 10 / 11 (x64)** có GPU hỗ trợ Vulkan / DirectX 12.
2. **Apple Devices** từ Microsoft Store *(hoặc iTunes)* để Windows có dịch vụ `usbmuxd` chuẩn (`127.0.0.1:27015`).
3. **Chế độ nhà phát triển trên iPhone** *(chỉ bắt buộc khi điều khiển bằng chuột/bàn phím; chế độ **Chỉ xem AirPlay** không cần bật)*:
   - `Cài đặt` → `Quyền riêng tư & Bảo mật` → `Chế độ nhà phát triển (Developer Mode)` → **Bật** *(nếu bị ẩn, cắm USB rồi bấm **`Hiện mục bị ẩn`** trong iDock)*.
4. *(Khuyến nghị cho luồng HEVC Zero-WDA)*: **HEVC Video Extensions** trên Windows (hầu hết máy Windows 11 OEM đã có sẵn).
5. *(Tùy chọn cho âm thanh hệ thống iPhone → PC trên bản mặc định thuần MIT)*: **FFmpeg (`ffmpeg.exe`)** trong `PATH` (ví dụ `winget install Gyan.FFmpeg` hoặc `scoop install ffmpeg`).

---

## Build từ mã nguồn

Yêu cầu [Rust toolchain](https://rustup.rs/) (`rust-version = 1.94+`, phát hành và kiểm chứng trên bản pin `1.100.1` target `x86_64-pc-windows-gnu` kèm MinGW `gcc`/`windres`):

```powershell
git clone https://github.com/phohoccode/iDock.git
cd iDock

# Kiểm tra toolchain & khóa phụ thuộc
.\scripts\verify-build-env.ps1

# Build bản tối ưu mặc định (thuần MIT, 1 file thực thi duy nhất tại target\release\idock.exe)
cargo build --locked --release --bin idock

# (Tùy chọn kiểm thử nội bộ) Build Single-EXE nhúng trực tiếp Minimal LGPL libavcodec (không cần ffmpeg.exe ngoài)
# $env:IDOCK_LIBAVCODEC_STATIC_DIR = "<đường-dẫn-prefix-chứa-include-và-lib>"
# cargo build --locked --release --features experimental-libavcodec-static --bin idock

# Chạy kiểm thử portable toàn workspace (không phụ thuộc HEVC MFT)
cargo test --locked --workspace --lib
cargo test --locked -p idock-video --test native_media

# Chạy kiểm thử native Windows Media Foundation thật (H.264 + HEVC fixtures) trên máy Windows có codec
.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc
```

Để dùng lệnh `idock` từ bất kỳ thư mục nào, cài CLI một lần từ thư mục gốc dự án. Cargo sẽ thay bản iDock cũ do Cargo quản lý nếu đã cài trước đó.

```powershell
cargo install --locked --force --path .\crates\idock-cli
idock --version | Out-Host
```

---

## Sử dụng qua dòng lệnh (CLI & TUI)

Các ví dụ dùng iDock 0.5.0 từ `PATH`. Khi dùng bộ cài Windows, bật tùy chọn **Add iDock CLI (idock.exe) to current user PATH**, rồi mở cửa sổ PowerShell mới. Khi cài từ mã nguồn, dùng `cargo install` theo hướng dẫn bên trên.

Nếu lệnh `idock` gọi nhầm bản cũ, chạy `Get-Command idock -All` để xem PowerShell tìm thấy những bản nào.

Tab **Dòng lệnh (CLI)** trên landing page mô phỏng phiên PowerShell. Chọn lệnh để xem từng bước, đổi lệnh để dừng phiên đang phát, hoặc bấm **Sao chép** để lấy lệnh đầy đủ. Số đo của `probe-stream` để trống trong bản mô phỏng và được thu khi chạy với iPhone thật. Xem [cách chạy landing page ở máy local](website/README.md#local-development).

```powershell
# Kiểm tra phiên bản
idock --version | Out-Host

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

# 6. Tự tìm iPhone đã ghép đôi Wi-Fi Zero-WDA
idock connect --wifi

# Với WDA, thay IP ví dụ bằng địa chỉ của iPhone
idock connect --wifi 192.168.1.50

# 7. Chạy thử chế độ mô phỏng 60fps không cần cắm iPhone
idock demo

# 8. Đo hiệu năng thực tế luồng Zero-WDA CoreDevice HEVC + giải mã WMF D3D11/DXVA + Audio + A/V Sync
idock probe-stream --seconds 10 --prod-audio
idock probe-stream --wifi --seconds 15 --prod-audio --audio-volume 0.8
```

### Kiểm chứng tự động iDock 0.5.0 trên Windows

| Kiểm tra | Kết quả |
| --- | --- |
| `idock --version` | Trả về `idock 0.5.0`. |
| `cargo test --locked --workspace --lib` | Đạt `93/93` unit test (bỏ qua 2 test phần cứng thủ công; `94` khi bật `experimental-libavcodec-static`). |
| `cargo test --locked --bin idock` | Đạt `8/8` unit test (`hotswap`, `auto_silence`, `session_recovery`, `session_plan`). |
| `cargo fmt --all -- --check` & `cargo clippy --locked --workspace --all-targets` | Đạt chuẩn CI (`exit 0`). |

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
| **`Ctrl+Shift+R`** | Xoay khung iPhone 90° (Dọc ↔ Ngang Trái ↔ Ngang Phải) |
| **`Ctrl+Shift+T`** | Bật/tắt ghim luôn nổi trên cùng (Always on Top) |
| **`Ctrl+Shift+S`** | Lưu ảnh chụp màn hình PNG tại máy tính |
| **Gõ phím / Tiếng Việt (UniKey, EVKey, Windows IME)** | Nhập tiếng Việt có dấu (VNI mặc định hoặc Telex) & phím tắt soạn thảo ở CoreDevice; Unicode/IME ở WDA |
| **`Ctrl+C` / `Ctrl+V` / `Ctrl+X`** | Đồng bộ Clipboard 2 chiều trên cả **CoreDevice** (Pasteboard) lẫn **WDA** |
| **`Ctrl+Q` / nút `×` góc trên-phải** | Đóng cửa sổ |

---

## Kiến trúc Workspace

```text
iDock/
├── .github/workflows/
│   └── release.yml              # CI/CD tự tăng version, build, đóng gói Installer/ZIP, SHA256 & phát hành GitHub Releases
├── docs/
│   ├── RESEARCH.md              # Báo cáo nghiên cứu giao thức iOS & giới hạn Windows
│   ├── ARCHITECTURE.md          # Đặc tả kiến trúc hệ thống & lộ trình phát triển
│   └── screenshots/             # Ảnh chụp HiDPI giao diện thực tế
├── packaging/windows/
│   └── idock.iss                # Script Inno Setup tạo bộ cài đặt Windows x64 không cần Admin
├── scripts/
│   ├── release.ps1              # Script build, đóng gói & phát hành tự động từ local
│   └── generate-release-notes.ps1 # Tự sinh Release Notes phân loại commit + cập nhật CHANGELOG.md
└── crates/
    ├── idock-core/              # Kiểu dữ liệu lõi, cấu hình (config.json), audio_control, RTCP-SR av_sync, telemetry, trait InputBackend & VideoSource
    ├── idock-ios/               # usbmuxd, mDNS, inspect thật, AMFI Dev Mode reveal, DDI mounter, CoreDevice USB & Wi-Fi TLS-PSK + HID cancellation
    ├── idock-diagnostics/       # Động cơ tự động chẩn đoán 8 tầng, --fix & ẩn danh JSON
    ├── idock-input/             # WdaInputBackend (W3C Actions), CoordinateMapper, Clipboard, Mock
    ├── idock-video/             # WMF D3D11/DXVA H.264/HEVC decoder, CoreDevice AAC-ELD audio + WASAPI + direct libavcodec backend, AirPlay 2, MJPEG
    ├── idock-window/            # Control Hub GUI (egui + wgpu + Lucide Icons + Audio controls) & Khung iPhone Pro nổi trong suốt xoay 90°
    ├── idock-tui/               # Bảng điều khiển TUI tương tác (ratatui)
    └── idock-cli/               # Binary chính `idock.exe` (Zero-CMD Windows GUI + CLI + Auto Hot-Swap Video/Audio/HID)
```

---

## Tài liệu kỹ thuật

- [Báo cáo tương thích nền tảng (COMPATIBILITY.md)](COMPATIBILITY.md)
- [Báo cáo kiểm chứng CoreDevice Native Audio, HID Hot-Swap & Direct `libavcodec`](docs/implementation/coredevice-native-audio/PHASE1_TO_5_VALIDATION_SUMMARY.md)
- [Báo cáo nghiên cứu kỹ thuật (RESEARCH.md)](docs/RESEARCH.md)
- [Đặc tả kiến trúc phần mềm (ARCHITECTURE.md)](docs/ARCHITECTURE.md)

---

## Tác giả & Giấy phép

- **Tác giả**: [phohoccode](https://github.com/phohoccode)
- **Giấy phép**: Phát hành theo giấy phép kép mã nguồn mở [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).
