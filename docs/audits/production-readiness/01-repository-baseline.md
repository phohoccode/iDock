# 01 · Baseline repository

Ảnh chụp ngày 2026-12-10, múi giờ Asia/Saigon. Branch `main` trùng ref theo dõi `origin/main` quan sát tại máy. HEAD đầu audit `15c49fc35490e095c718a5bc0f367262be1981d9`. Trong lúc audit, workspace tiến lên `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`, không có tag ở HEAD. Mười file đã sửa ở lúc bắt đầu giữ nguyên hash byte và nằm trong commit mới. Commit còn cập nhật README, đã được đối chiếu riêng. Không có delta staged. Workspace `0.2.0`, Rust edition 2021, resolver 2. Tag cục bộ `v0.2.0` trỏ `43996a4`, trước thay đổi AirPlay ở HEAD. Báo cáo lấy source và dependencies khớp HEAD mới, dùng historical tag để đối chiếu CI. [Nhật ký bằng chứng](23-evidence-and-references.md).

| File có thay đổi từ trước | Nội dung quan sát |
|---|---|
| `Cargo.toml`, `Cargo.lock`, `crates/idock-window/Cargo.toml` | Thêm Lucide vào đồ thị phụ thuộc. |
| `crates/idock-video/src/wmf.rs` | Đọc stride/display aperture, crop NV12 và thêm test hình học. |
| `crates/idock-window/src/hub.rs`, `ios_ui.rs`, `lib.rs` (hai file sau cùng thư mục `src`) | Điều chỉnh Control Hub, icon/font và tỉ lệ khung theo video. |
| `docs/screenshots/control-hub-{devices,diagnostics,settings}.png` | Ba ảnh thay đổi. |

## Bản đồ workspace

| Crate | Mã chính và trách nhiệm |
|---|---|
| `idock-cli` | `main.rs` dùng Clap, tạo Tokio runtime, điều phối GUI/CLI/TUI. `gui_backend.rs` nối Hub với USB/Wi-Fi/AirPlay. `hotswap.rs` giữ cửa sổ và đổi input/video cho CoreDevice. `build.rs` sinh ICO và VERSIONINFO trên Windows. |
| `idock-core` | `config`, `device`, `error`, `input`, `video`, `telemetry`: config JSON, model, traits `InputBackend`, `VideoSource`, frame RGBA/NV12 và metrics chung. |
| `idock-ios` | `usbmuxd`, `discovery`, `forwarder`, `inspect`, `ddi`, `wireless`, `coredevice_stream`, `wda_launcher`: USB, mDNS, Lockdown/AMFI, RemotePairing, DDI/TSS, RSD, video RTP, HID và WDA bridge. |
| `idock-input` | `wda`, `clipboard`, `mapper`, `mock`: W3C Actions và pasteboard WDA, clipboard Windows, ánh xạ tọa độ, demo. Cửa sổ hiện dùng hình học `PhoneFrameLayout` riêng. |
| `idock-video` | `wmf`, `coredevice`, `airplay`, `mjpeg`, `audio`, `mock`: decoder WMF, consumer HEVC, shairplay, JPEG, sink PCM chưa nối, nguồn demo. |
| `idock-window` | `hub`, `ios_ui`, `lib`, `layout`, `gpu`, `icon`, `screenshot_gen`: Hub, thiết kế tiếng Việt, cửa sổ nổi, định hướng, shader NV12, icon và bộ sinh ảnh chạy theo test ignore. |
| `idock-tui` | `lib.rs`: ratatui/crossterm, ba tab thiết bị, chẩn đoán, hướng dẫn. Trả action để CLI mở mirror/demo. |
| `idock-diagnostics` | `checks`, `model`, `fix`: 8 lớp kiểm tra, report JSON/filter, sửa AMDS và firewall. |

Ngoài workspace có [workflow](../../../.github/workflows/release.yml), [release script](../../../scripts/release.ps1), [release notes generator](../../../scripts/generate-release-notes.ps1), [Inno Setup](../../../packaging/windows/idock.iss), [README](../../../README.md), [kiến trúc](../../ARCHITECTURE.md), [research](../../RESEARCH.md), changelog, license và ảnh. `target/` và `dist/` bị ignore. Không có `rust-toolchain.toml`, `.cargo/config.toml`, workflow CI riêng hay thư mục integration fixture trong baseline.

```mermaid
flowchart LR
  EXE["idock.exe"] --> Hub["Control Hub GUI"]
  EXE --> CLI["CLI / TUI"]
  Hub --> Orchestrate["Hub callbacks và CLI session"]
  CLI --> Orchestrate
  Hub --> Doctor["Doctor 8 lớp"]
  CLI --> Doctor
  Orchestrate --> IOS["usbmuxd / RemotePairing / RSD"]
  IOS --> Core["CoreDevice RTP HEVC + HID"]
  Orchestrate --> WDA["WDA HTTP + MJPEG"]
  Orchestrate --> AP["shairplay LAN / AirPlay"]
  Orchestrate --> Demo["Mock"]
  Core --> WMF["Windows Media Foundation"]
  AP --> WMF
  WDA --> JPEG["JPEG → RGBA"]
  WMF --> Frame["watch latest frame"]
  JPEG --> Frame
  Demo --> Frame
  Frame --> Win["winit + wgpu / cửa sổ iPhone"]
  Win --> Input["InputBackend"]
  Input --> Core
  Input --> WDA
  Doctor --> IOS
  Doctor --> OS["AMDS / firewall / adapter / kiểm tra file DLL"]
```

## Hành vi theo lối vào

- GUI mặc định hoặc `gui`. Control Hub có thiết bị, chẩn đoán, cài đặt, chế độ thu gọn, Quick Setup và cửa sổ nổi. Profile USB đến từ inspect. Wi-Fi chỉ hiển thị match từ cặp đã lưu. Kết nối USB trong Hub tự mount DDI khi thiếu. Hub có AirPlay chỉ xem, không có nhánh WDA tương đương CLI.
- CLI có `devices`, `doctor`, `inspect`, `ddi-mount`, `wifi-pair`, `probe-stream`, `connect` (alias `mirror`), `demo`, `airplay`, `gui`, `tui`. `inspect`, `ddi-mount` và việc ghép lần đầu dùng iPhone USB đầu tiên. TUI đi qua luồng CLI khi chọn thiết bị.
- `connect` ưu tiên CoreDevice khi đáp ứng điều kiện, WDA là nhánh tương thích riêng. `--backend airplay` qua `connect` vẫn khởi chạy MJPEG, còn `airplay` độc lập chạy receiver headless không cấp frame sink biểu diễn. Hub AirPlay cấp frame sink và dùng input mô phỏng. Chi tiết lựa chọn trong [pipeline](06-video-decoder-research.md).
- Có logic hot swap/retry, crop, xoay, pin, chụp PNG, mapping click/drag/scroll/pinch, phím tắt và các stats. “Có implementation” chỉ xác nhận route tới mã. Chứng nhận iOS/thiết bị thật và độ mượt xem [test plan](21-validation-test-plan.md).
- Stub hoặc nối chưa hết: CoreDevice clipboard đọc chuỗi rỗng/ghi no-op, `health_check` trả true, HID gõ theo bảng ASCII. AirPlay dùng `SilentAudioHandler`; CoreDevice nhận RTCP kênh audio mà chưa phát PCM. Cài FPS chỉ thấy hữu hiệu cho demo, `enable_audio`/`max_width` chưa có consumer chạy. TUI không có tab metrics/logs như Architecture. WDA import/sideload IPA, driver và codec không được installer cài. 
- README tại HEAD mới đã đổi tên ZIP theo phiên bản và bỏ claim phát audio WASAPI. Các claim hardware decode, khoảng iOS rộng, 60 FPS và 6 ms chưa có hồ sơ xác nhận chung. Architecture còn mô tả AirPlay skeleton, WDA là mặc định, TUI là entry mặc định và có tab khác code. Changelog v0.2 không thể thay cho HEAD. [F31](22-risk-register.md#f31).

## Phạm vi và phương pháp

Kiểm tra code/manifest hiện tại và so các đoạn nhạy với HEAD/tag, đọc lock metadata theo target GNU, PE artifact có sẵn, đối chiếu public run CI, tra nguồn upstream và thực hiện kiểm tra local có thể tái lập. Dùng trạng thái chính xác đến từng mệnh đề: đọc được code khác với đo hành vi trên máy sạch. Không xuất dữ liệu pairing, UDID, tên máy, IP hay cấu hình cá nhân.
