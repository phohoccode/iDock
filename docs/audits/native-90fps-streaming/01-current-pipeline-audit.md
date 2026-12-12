# 01 — Current Pipeline Audit (60 FPS Limits & Bottleneck Inventory)

- **Dự án:** iDock (`v0.4.1`, Rust workspace)
- **Ngày kiểm toán:** 2026-12-12
- **Môi trường host Windows:** 1920×1080 @ **144 Hz**, Intel(R) UHD Graphics (iGPU) + NVIDIA GeForce RTX 3050 Laptop GPU (dGPU)
- **Mục tiêu:** Kiểm toán toàn bộ 11 tầng của pipeline hiện tại để phân biệt rõ **giới hạn do iDock tự đặt** (self-imposed) với **giới hạn thực tế của iOS / giao thức** trước khi chỉnh sửa mã nguồn.

---

## 1. Bảng tổng hợp 11 tầng pipeline

| # | Tầng Pipeline | File / Vị trí chính | Giới hạn 60 FPS hiện hữu | Phân loại nguồn gốc | Khả năng đáp ứng 90 FPS (11,11 ms) |
|---|---|---|---|---|---|
| 1 | **CoreDevice Display Service** | `crates/idock-ios/src/coredevice_stream/rtp_session.rs:142-256`<br>`idevice 0.1.68` `display_stream/negotiation.rs:113-201` | Offer HEVC cố định `SCREEN_HEVC_FLS` (`RR:3`, `HTS:2`) và `format_desc(0xc3c3)`; không truyền `target_fps`; không gửi thông số mở rộng vượt mặc định DeviceHub | **Hỗn hợp:** `idevice` hardcode offer mặc định (self-imposed/SDK) + hành vi thực tế của iOS `AVConference` cần xác minh ở Phase 02 | Cần thực nghiệm trực tiếp trên iPhone ProMotion (Phase 02–03) |
| 2 | **AirPlay Negotiation** | `third_party/shairplay/src/raop/config.rs:187`<br>`third_party/shairplay/src/raop/handlers_ap2.rs:264`<br>`crates/idock-video/src/airplay/mod.rs:24-32` | `MIRRORING_FPS: i64 = 60` hardcode trong `GET /info` (`displays[0].maxFPS = 60`), không có trường `refreshRate` cấu hình được, không nhận `target_fps` từ `IdockConfig` | **iDock / vendored `shairplay` tự đặt** ở phía receiver + **giới hạn iOS AirPlay Mirroring** (cần kiểm chứng khi nâng `maxFPS`/`refreshRate` lên 90/120 ở Phase 02) | Có thể thử nghiệm trực tiếp bằng cách sửa `third_party/shairplay` |
| 3 | **RTP Receiving Pipeline** | `crates/idock-ios/src/coredevice_stream/rtp_loop.rs:46-320`<br>`crates/idock-ios/src/coredevice_stream/mod.rs:17-18` | Không có giới hạn 60 FPS; `MAX_COMPRESSED_QUEUE_UNITS = 16`, `MAX_COMPRESSED_QUEUE_BYTES = 4 MiB`, `rctl_tick = 50 ms`, `FIR_MIN_INTERVAL = 150 ms`, per-frame ACK gửi ngay khi `pkt.marker = true` | **Không giới hạn 60 FPS** | **Sẵn sàng** (cần kiểm tra thêm chu kỳ `RCTL` 50 ms & băng thông 4 MiB nếu bitrate tăng 1,5×) |
| 4 | **Video Capture Configuration** | `crates/idock-core/src/session_epoch.rs:88-150`<br>`crates/idock-core/src/adaptive.rs:73-116`<br>`crates/idock-video/src/mjpeg.rs` | `backend_streaming_caps()` hardcode `verified_max_fps: 60`, `high_refresh_proven: false`; `resolve_effective_profile()` kẹp `requested_fps.clamp(15, 60)`. *(Phát hiện phụ: `session_epoch.rs:97` ghi nhầm `clock_hz: 90_000` trong khi CoreDevice thực tế là `24_000` Hz)* | **iDock tự đặt** (chủ đích bảo thủ từ audit trước vì chưa có bằng chứng P06/P07 >60 FPS) | Cần mở riêng chế độ Experimental có tách biệt `Requested / Negotiated / Actual FPS` |
| 5 | **H.264 / HEVC Decoder** | `crates/idock-video/src/wmf/decoder_win.rs:170-264`<br>`crates/idock-video/src/coredevice.rs:191-293`<br>`crates/idock-video/src/airplay/video_handler.rs:203` | **CoreDevice WMF HEVC:** Không set `MF_MT_FRAME_RATE`, bật `MF_LOW_LATENCY = 1` + D3D11 DXVA, `pts_100ns` dùng monotonic clock thực → **không giới hạn 60 FPS**.<br>**AirPlay handler:** Line 203 hardcode `pts_100ns += 166_667` (bước 60 FPS giả lập) và không gọi `telemetry.record_source_timestamp()` | **CoreDevice:** Không giới hạn.<br>**AirPlay handler:** **iDock tự đặt** bước PTS 16,667 ms & thiếu source timestamp telemetry | CoreDevice WMF sẵn sàng; AirPlay handler cần sửa dùng timestamp nguồn thực |
| 6 | **FrameBufferPool** | `crates/idock-core/src/pool.rs:10-79` | `DEFAULT_MAX_POOLED_BUFFERS = 5`, tái sử dụng không zero-fill (`memset(0)` đã loại bỏ). Không có giới hạn 60 FPS; lưu lượng NV12 1184×2576 ở 90 FPS ≈ **411 MiB/s** (tăng từ 274 MiB/s ở 60 FPS) | **Không giới hạn 60 FPS** | **Sẵn sàng** (cần theo dõi pool hit-rate và độ trễ copy D3D11 staging ở 90 FPS) |
| 7 | **FramePacer** | `crates/idock-window/src/scheduler.rs:112-167` | `source_interval_ms` khởi tạo `16.667`, tự học EWMA trong dải `4.0..=100.0 ms` (tới 250 FPS). `plan_presentation()` luôn trả `PresentNow` (0 ms artificial hold) | **Không giới hạn 60 FPS** | **Sẵn sàng** (không bị quantized theo timer 15,625 ms của Windows) |
| 8 | **GPU Renderer** | `crates/idock-window/src/gpu.rs:53-154, 289-320` | Chọn `wgpu::PowerPreference::LowPower` (ưu tiên Intel UHD iGPU thay vì RTX 3050 dGPU trên máy hybrid), backend Vulkan → DX12, upload trực tiếp NV12 `R8Unorm` + `Rg8Unorm` qua `queue.write_texture` | **Không giới hạn 60 FPS** (nhưng `LowPower` iGPU có thể ảnh hưởng frame-time P99 ở 90 FPS + chassis shader) | Sẵn sàng trên phần cứng hiện đại; cần đo baseline & P99 trên Intel UHD |
| 9 | **VSync & Presentation Scheduling** | `crates/idock-window/src/scheduler.rs:43-100`<br>`crates/idock-window/src/lib.rs:68-135`<br>`crates/idock-window/src/phone_window/mod.rs:120-127, 336-423`<br>`crates/idock-window/src/hub/app.rs:28-45` | Event-driven `ControlFlow::Wait` + `FrameReadyNotifier` lock-free coalescing (không có vòng lặp ngủ 16 ms). Swapchain ưu tiên `PresentMode::Mailbox` (latency 1–2) → fallback `Fifo`. Đọc `monitor.refresh_rate_millihertz()` một lần lúc tạo cửa sổ (chưa tự cập nhật khi đổi màn hình / refresh rate động) | **Không giới hạn 60 FPS** (nếu màn hình host >60 Hz như 144 Hz hiện tại). Trên màn hình 60 Hz, DWM scanout tự giới hạn hiển thị ở 60 Hz | **Sẵn sàng** trên màn 120/144 Hz; cần hỗ trợ cập nhật dynamic refresh rate khi cửa sổ di chuyển giữa màn hình 60 Hz ↔ 144 Hz |
| 10 | **A/V Synchronization & Audio Engine** | `crates/idock-core/src/av_sync.rs:17-246`<br>`crates/idock-video/src/coredevice_audio/jitter_buffer.rs`<br>`crates/idock-video/src/audio/ring_buffer.rs` | `AvSyncEngine` tính theo miền thời gian microsecond từ RTCP Sender Report (`video 24 kHz`, `audio 48 kHz`), hoàn toàn độc lập với FPS video. `SpscAudioRing` lock-free có sẵn counter `underruns` và `overruns` (nhưng `overruns` chưa được đẩy ra `TelemetrySnapshot`) | **Không giới hạn 60 FPS** | **Sẵn sàng**; cần expose `audio_overruns` và `av_drift_ppm` ra Telemetry Phase 05 |
| 11 | **CLI, GUI & User Config** | `crates/idock-core/src/config.rs:42, 110`<br>`crates/idock-window/src/hub/views/settings.rs:447`<br>`crates/idock-cli/src/main.rs:195, 206` | `settings.rs:447` chỉ hiển thị 2 nút `30 FPS` và `60 FPS`. `config.target_fps` hiện **chỉ được dùng cho `Demo` (Mock)** (`main.rs:286`), **không hề được nối xuống CoreDevice hay AirPlay** | **iDock tự đặt** | Cần tách rõ `Requested FPS` / `Negotiated FPS` / `Actual Source FPS` và chỉ bật 90 FPS trên GUI khi có xác nhận hoặc fallback minh bạch |

---

## 2. Phân tích chi tiết giới hạn: iDock tự đặt vs. iOS / Giao thức

### A. Các giới hạn do iDock tự đặt (có thể gỡ bỏ / cấu hình ở phía host)
1. **Capability Matrix & Profile Planner (`idock-core`):**
   - `session_epoch.rs` khóa `verified_max_fps = 60` và `high_refresh_proven = false`.
   - `adaptive.rs::resolve_effective_profile()` kẹp mọi `requested_fps > 60` xuống `60`.
   - Sai lệch metadata nhỏ: `session_epoch.rs` khai báo `CoreDeviceUsb` / `CoreDeviceWifi` dùng `clock_hz: 90_000`, trong khi `coredevice.rs:16` và `rtp_loop.rs:70` xác nhận thực tế là `24_000` Hz (400 ticks/frame @ 60 FPS).
2. **GUI & CLI wiring (`idock-window`, `idock-cli`):**
   - `settings.rs:447` chỉ cung cấp 2 mức `[30, 60]`.
   - `config.target_fps` không được truyền vào `start_coredevice_mirror_session()`, `start_coredevice_mirror_over_tunnel()`, hay `AirPlayConfig`.
3. **Vendored AirPlay receiver (`third_party/shairplay`):**
   - `config.rs:187` hardcode `MIRRORING_FPS = 60`, khiến `GET /info` luôn quảng bá `displays[0].maxFPS = 60` cho iPhone.
   - `crates/idock-video/src/airplay/video_handler.rs:203` cộng cứng `pts_100ns += 166_667` (60 FPS) và không gọi `telemetry.record_source_timestamp(...)`, khiến `source_fps` luôn báo `0.0` hoặc dựa vào giả lập.
4. **CoreDevice Offer Builder (kế thừa từ `idevice 0.1.68`):**
   - `idevice::services::core_device::display_stream::build_screen_video_offer()` gửi cứng chuỗi FLS `"FLS;MS:-1;LF:-1;LTR;CABAC;POS:0;EOD:1;HTS:2;RR:3;AR:16/9,5/8;XR:16/9,5/8;"` và `format_desc` `0xc3c3`.
   - Vì `DisplayServiceClient::start_media_stream` nhận `XpcDictionary` tự do, iDock hoàn toàn có thể tự dựng `negotiatorOffer` mà không cần fork `idevice`.
5. **Telemetry & Refresh Rate gaps:**
   - Thiếu `requested_fps`, `negotiated_fps`, `frame_time_p50_ms`, `gpu_render_fps`, `audio_overruns`, `cpu_usage_pct`, `gpu_usage_pct`.
   - `monitor_refresh_hz` chỉ đọc lúc khởi tạo `PhoneWindow::create()`, chưa tự cập nhật khi di chuyển cửa sổ sang màn hình khác.

### B. Các điểm có thể là giới hạn cứng từ iOS / Giao thức (phải kiểm chứng ở Phase 02–03)
1. **CoreDevice `com.apple.coredevice.displayservice` (`AVConference` / `VCMediaNegotiationBlobV2`):**
   - Dịch vụ này phục vụ Xcode DeviceHub / QuickTime / CoreDevice screen sharing trên iOS 17–27+.
   - Câu hỏi cốt lõi: `AVConference` trên iPhone ProMotion có cho phép đàm phán 90 FPS hoặc 120 FPS thông qua `VCMediaNegotiationBlobV2` / `VCMediaNegotiationBlobVideoRuleCollection` (`formats` bitmask, `RR`, `HTS`, `screen_res`, `max_network_bitrate`, hoặc `startvideooutput` vs `startmediastream`) hay `mediaserverd` / `AVConference` khóa cứng screen-capture encoder ở 60 FPS?
2. **AirPlay 2 Screen Mirroring (`displays` / `maxFPS` / `refreshRate`):**
   - Chuẩn AirPlay Mirroring cổ điển của Apple TV (`AppleTV2,1`, `AppleTV5,3`, `AppleTV6,2`...) lịch sử thường giới hạn mirroring ở 60 FPS (khác với video playback).
   - Câu hỏi cốt lõi: Khi receiver quảng bá `maxFPS = 90` hoặc `120` (và/hoặc `refreshRate`, `model` mới hơn), iPhone ProMotion có phát thực >60 khung hình/giây không, hay iOS AirPlay mirroring encoder vẫn giới hạn 60 FPS?

---

## 3. Kết luận Audit Phase 01

- **Tin tốt về kiến trúc host:** Toàn bộ đường nóng phía Windows của iDock — gồm **RTP depacketizer**, **WMF D3D11 DXVA HEVC decoder**, **FrameBufferPool**, **FramePacer (0 ms hold)**, **wgpu Mailbox renderer**, **FrameReadyNotifier**, và **RTCP-SR A/V Sync + lock-free WASAPI audio** — **KHÔNG có nút cổ chai 60 FPS cứng** và về mặt thiết kế đã đủ nền tảng để chạy >60 FPS trên màn hình 144 Hz.
- **Điểm quyết định nằm ở tầng đàm phán nguồn (CoreDevice & AirPlay):** Toàn bộ giới hạn 60 FPS hiện hữu phía iDock đều là tự đặt ở lớp capability/UI/config/offer; còn việc iPhone có thực sự chịu xuất >60 FPS gốc hay không phụ thuộc hoàn toàn vào thực nghiệm giao thức trên thiết bị thật ở **Phase 02 & Phase 03**.
- **Bước tiếp theo:** Đo **Baseline 60 FPS** trên iPhone thật (USB + Wi-Fi) trước khi thay đổi bất kỳ mã nguồn nào (`03-baseline-benchmark.md`).
