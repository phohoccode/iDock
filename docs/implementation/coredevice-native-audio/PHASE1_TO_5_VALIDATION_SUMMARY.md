# CoreDevice Native Audio, HID Hot-Swap Recovery & Experimental `libavcodec` Validation Summary

**Ngày ghi nhận**: 11/12/2026  
**Nhánh phát triển**: `feat/native-audio-hid-recovery` (không push/merge vào `main`)  
**Thiết bị kiểm thử**: iPhone 14 Pro (`Phở`), iOS 27.3 (`avcFrameworkVersion = 2265.5.2`), Windows x86_64 (`Intel(R) UHD Graphics`, `Speakers (Realtek(R) Audio)`).

---

## 1. Quyết định kỹ thuật & Phạm vi đã hoàn thành

- **Phase 1 (Checkpoint)**: Đóng chính thức `PoC-A02/A03/A04` với kết quả **NO-GO** cho Opus / LPCM / AAC-LC trên CoreDevice `AudioStreamMode=8` (xem `docs/audits/coredevice-native-audio/29-audio-payload-32bit-scan-results.md`). Chọn **AAC-ELD PT 101** (`48 kHz stereo`, `480 samples/frame`, `ASC = [0xF8, 0xE6, 0x50, 0x00]`) làm codec chính.
- **Phase 2 (HID Transport Hot-Swap Recovery)**:
  - Bổ sung timeout + hủy tức thì theo `stop_rx` cho mọi thao tác `CoreDeviceInputBackend` (`tap`, `drag`, `pinch`, `type_text`, `press_button`, live-touch worker) và retry kết nối `IndigoHidClient` / `list_connected_services` trong `crates/idock-ios/src/coredevice_stream.rs`.
  - Bổ sung `SwappableInputBackend::begin_recovery()` và hủy in-flight call theo `watch::Sender<u64>` trong `crates/idock-cli/src/hotswap.rs`.
  - Bổ sung per-command timeout trong `OrderedInputDispatcher` (`crates/idock-window/src/input_dispatch.rs`).
  - Unit test `usb_unplug_cancels_hanging_hid_call_and_recovers_all_inputs_on_wifi`: **PASS**.
- **Phase 3 (Production Native Audio Integration)**:
  - Triển khai `LiveAudioController` (`crates/idock-core/src/audio_control.rs`), mở rộng `IdockConfig` tương thích ngược (`audio_volume`, `audio_muted`, `audio_output_device`).
  - Tối ưu WASAPI pre-roll (`30 ms`), stale-packet startup drain (**0 startup overrun**), drift-trim giữ occupancy ổn định, live Volume / Mute / System Audio Toggle / Windows WASAPI device picker trong Control Hub (`crates/idock-window/src/hub.rs`), và tự động reconnect audio khi hot-swap USB ↔ Wi-Fi (`crates/idock-cli/src/hotswap.rs`).
  - Triển khai A/V Sync dựa trên RFC 3550 RTCP Sender Report NTP↔RTP verified clock (`parse_rtcp_sr_ntp_rtp`, `RtcpSrClockMapper`, `AvSyncTracker`) trong `crates/idock-core/src/av_sync.rs`.
- **Phase 4 & Experimental Direct `libavcodec` Integration (Internal Testing)**:
  - Loại bỏ hoàn toàn Matroska wrapper và external `ffmpeg.exe` subprocess qua `crates/idock-video/c/idock_eld_shim.c` + `crates/idock-video/src/libavcodec_eld.rs` + feature tùy chọn `experimental-libavcodec-static` (mặc định OFF).
  - Hỗ trợ cả **Static Single-EXE** (`dist/idock-experimental-libavcodec.exe`, `+723.5 KiB`) và **Dynamic sidecar DLL** (`idock_eld_libavcodec.dll`), giữ **external `ffmpeg.exe` làm fallback tự động** (ép chọn được qua `IDOCK_AUDIO_BACKEND=ffmpeg`).

---

## 2. Kết quả đo thực nghiệm (Release `x86_64-pc-windows-gnu`, USB)

### 2.1 So sánh các phương án giải mã AAC-ELD (1.044 gói PT 101 thật — Phase 4 Lab)

| Phương án | Matroska / Subprocess | Binary Footprint | Decode Latency (`avg / p95`) | CPU (1 nhân) | Peak RSS | PCM Verified (`peak / RMS`) |
| --- | --- | --- | --- | --- | --- | --- |
| External `ffmpeg 9.1` | Có (EBML + pipe) | `220.4 MiB` ngoài | `10.13 ms / 22.56 ms` *(pipeline)* | `~1.4%` | `~22.3 MiB` | `0.7815 / -16.8 dBFS` |
| **Minimal LGPL `libavcodec` (n7.1.1)** | **Không** | **`1.37 MiB` DLL / `+723.5 KiB` static EXE** | **`13.0 µs / 18.1 µs`** | **`0.131%`** | **`6.61 MiB`** | `0.7815 / -16.8 dBFS` |
| Fraunhofer `fdk-aac` static | **Không** | `891.5 KiB` stripped (`1.25 MiB` `.a`) | `31.4 µs / 40.8 µs` | `0.324%` | `6.60 MiB` | `0.7815 / -16.8 dBFS` |
| Pure Rust (`symphonia`, `syom`) / WMF `MSAACDecMFT` | — | — | **NO-GO** (không hỗ trợ AOT 39 AAC-ELD) | — | — | — |

### 2.2 Benchmark A/B & Soak 5 phút trên bản Release (USB — iPhone 14 Pro)

| Kịch bản | Binary | GPU DXVA P95 (`1184×2576`) | Drops (c/d/disc) | `idock` RAM / CPU | `ffmpeg` Procs | Audio Lat `avg / p95` | WASAPI `underrun / overrun / trim` | RTCP-SR A/V Sync |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Audio OFF (20s) | `dist/idock.exe` | `10.95 ms` (`592` f) | `0 / 0 / 0` | `148.3 MiB` / `9.91%` | `0` | — | — | — |
| Audio ON External FFmpeg (20s) | `dist/idock.exe` | `10.96 ms` (`639` f) | `0 / 0 / 0` | `155.1 MiB` / `8.21%` | `1` (`22.3 MiB`) | `10.13 / 22.56 ms` | `0 / 0 / 0` | `locked` (`46.1 ms`) |
| Reconnect USB (10s) | `dist/idock.exe` | `10.97 ms` (`292` f) | `0 / 0 / 0` | `153.9 MiB` / `11.64%` | `1` (`22.1 MiB`) | `10.22 / 22.31 ms` | `0 / 0 / 0` | `locked` (`34.6 ms`) |
| **Soak 5 phút — External FFmpeg (300s)** | `dist/idock.exe` | `12.04 ms` (`9,363` f) | `0 / 0 / 0` | `156.0→157.2 MiB` / `9.58%` | `1` | `10.37 / 22.90 ms` | `6 / 0 / 2` (`restarts=0`) | `locked` (`86.7 ms`, `34.1 ppm`) |
| Fallback check (`IDOCK_AUDIO_BACKEND=ffmpeg`, 10s) | `idock-experimental-libavcodec.exe` | `12.03 ms` (`480` f) | `0 / 0 / 0` | — | `1` | `10.22 / 22.36 ms` | `0 / 0 / 0` | `locked` (`80.5 ms`) |
| **Soak 5 phút — Direct Static `libavcodec` (300s, USB)** | **`idock-experimental-libavcodec.exe`** | **`10.64 ms` (`9,141` f)** | **`0 / 0 / 0`** | **`157.2→158.1 MiB` / `8.67%`** | **`0`** | **`0.05 / 0.09 ms`** | **`8 / 0 / 3` (`restarts=0`)** | **`locked` (`88.9 ms`)** |
| **Dynamic LGPL Sidecar DLL (8s, USB)** | `dist/idock.exe` + `idock_eld_libavcodec.dll` | `28.70 ms` *(cold IDR)* | `223 / 0 / 148` | — | **`0`** | **`0.05 / 0.09 ms`** | **`0 / 0 / 0` (`restarts=0`)** | **`locked` (`15.0 ms`)** |
| **Wi-Fi Zero-WDA + Static `libavcodec` + HID (15s)** | **`idock-experimental-libavcodec.exe`** | **`10.43 ms` (`446` f)** | **`0 / 0 / 0`** | — | **`0`** | **`0.07 / 0.16 ms`** | **`6 / 0 / 0` (`restarts=0`)** | **`locked` (`79.3 ms`)** |

### 2.3 Artifact Release đã kiểm chứng (`x86_64-pc-windows-gnu`, `Cargo.lock` nguyên vẹn)

| Artifact | Kích thước | PE Imports | SHA-256 | Ghi chú |
| --- | --- | --- | --- | --- |
| `dist/idock.exe` *(mặc định, thuần MIT)* | `22,842,368 B` (`21.78 MiB`) | `27` system DLLs (**0** `mfplat.dll`) | `6f1b4ba8cfa11bf2c73c3eae586f296496237dc49adbc270c26967d31b691b04` | Hỗ trợ tự nạp dynamic sidecar `idock_eld_libavcodec.dll` (`13.5 KiB`) hoặc fallback `ffmpeg.exe` |
| `dist/idock-experimental-libavcodec.exe` *(nội bộ)* | `23,560,192 B` (`22.47 MiB`, `+701.0 KiB`) | `31` system DLLs (**0** `mfplat.dll`, **0** `avcodec`/`avutil` DLL) | `05fb129fd04a18f2421a5c7900bfb50a8993ef465dad1609fb8d38f7578d08fb` | Single-EXE thực sự, nhúng static `libavcodec` LGPL, vẫn giữ fallback `IDOCK_AUDIO_BACKEND=ffmpeg` |

- **Kiểm chứng nền tảng**: `cargo fmt` PASS · `cargo clippy` PASS · `70/70` unit/bin tests PASS (`63` lib + `6` cli bins + `1` static `libavcodec` ELD test) · `verify-build-env.ps1` (**0** direct import `mfplat.dll`, **0** `avcodec`/`avutil` DLL import trong bản static) PASS · `test-native-media.ps1 -Policy strict -Codecs h264,hevc` PASS · `doctor --json` PASS · Wi-Fi HID auth `uhid=OK, indigo=true` (5 surfaces) PASS.
- **Xác nhận chất lượng âm thanh thực tế từ người dùng**: **PASS** — người dùng xác nhận qua loa Windows trong các phiên phát 5 phút USB & 15 giây Wi-Fi: *"Âm thanh rõ, mượt, khớp hình — không méo/rè/giật đáng kể"*.
- **Trạng thái kiểm thử dài hạn 30–60 phút**: **DEFERRED / NOT RUN** (hoãn sang giai đoạn Release Candidate theo yêu cầu chủ dự án).
- **Trạng thái kiểm thử rút/cắm cáp vật lý USB ↔ Wi-Fi trên GUI**: **USER MANUAL VERIFICATION** (chủ dự án chọn kết thúc để tự kiểm thử thủ công; đã kiểm chứng tự động qua unit test `usb_unplug_cancels_hanging_hid_call_and_recovers_all_inputs_on_wifi` **PASS** và các phiên thực tế USB/Wi-Fi độc lập gồm Video DXVA + Audio AAC-ELD + HID `uhid=OK, indigo=true`).

---

## 3. Nghĩa vụ giấy phép & Bằng sáng chế (Third-Party Compliance Record)

- **Mã nguồn iDock**: Giữ nguyên giấy phép **MIT** (`c/idock_eld_shim.c` và `libavcodec_eld.rs` do iDock viết dưới giấy phép MIT).
- **FFmpeg Minimal LGPL (`n7.1.1`, `--disable-gpl --disable-nonfree --enable-decoder=aac`)**:
  - Giấy phép mã nguồn: **LGPL v2.1+**.
  - **Nghĩa vụ khi phân phối công khai bản binary (Public Redistribution Gate — HOLD)**:
    1. **LGPL v2.1 §6 (Relinking)**: Nếu phân phối bản **static Single-EXE** (`experimental-libavcodec-static`), phải đính kèm bản sao LGPL v2.1, thông báo bản quyền FFmpeg, mã nguồn FFmpeg tương ứng (hoặc written offer), **và** cung cấp file object/library để người nhận có thể tự relink lại với phiên bản `libavcodec` đã chỉnh sửa. Nếu dùng **dynamic DLL sidecar** (`avcodec-61.dll` + `avutil-59.dll` + `idock_eld_libavcodec.dll`), người dùng thay trực tiếp DLL nên đáp ứng §6 đơn giản hơn nhiều.
    2. **Patent Gate (ISO/IEC 14496-3 / Via LA AAC-ELD)**: Cả FFmpeg và Fraunhofer FDK-AAC đều không cấp quyền bằng sáng chế AAC-ELD; phân phối công khai file thực thi có nhúng bộ giải mã AAC-ELD cần xem xét nghĩa vụ bản quyền bằng sáng chế Via Licensing Alliance (Via LA) trước khi phát hành ra công chúng.
  - **Phạm vi nội bộ hiện tại**: Feature `experimental-libavcodec-static` tắt mặc định (`default = []`), bản `dist/idock.exe` mặc định vẫn thuần MIT + external FFmpeg fallback; bản `dist/idock-experimental-libavcodec.exe` chỉ dùng cho phát triển và kiểm thử nội bộ.
