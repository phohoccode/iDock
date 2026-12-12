# 05 — Pipeline & Advanced Telemetry Implementation (Phase 03 Fallback & Phase 05 Telemetry)

- **Trạng thái Phase 04 (High Refresh Rate Pipeline):** **SKIPPED / GATED** theo đúng quyết định PoC Gate (`BLOCKED / UNSUPPORTED` do iOS khóa nguồn ở 60 FPS). Toàn bộ đường nóng 60 FPS (lock-free SPSC audio, WMF D3D11 DXVA reduced-copy pool, FramePacer 0 ms hold, wgpu Mailbox) được **bảo toàn nguyên vẹn** — không tăng hàng đợi tùy tiện, không nội suy/nhân bản khung hình giả 90 FPS.
- **Phạm vi triển khai thực tế:** Phase 03 (phân tách `Requested / Negotiated / Actual FPS` + fallback minh bạch + sửa đồng hồ giao thức) và Phase 05 (bộ Advanced FPS Telemetry đầy đủ + HUD + Diagnostics UI + CLI JSON).

---

## 1. Các cải tiến đã triển khai theo từng crate

### 1.1. `crates/idock-core`
- **`crates/idock-core/src/telemetry.rs`:**
  - Bổ sung đầy đủ các trường Phase 05 vào `TelemetrySnapshot`:
    - `requested_fps`, `negotiated_fps`, `fps_fallback_reason`
    - `gpu_render_fps` (tách biệt với `unique_presented_fps` định danh theo `MediaId`, đảm bảo không đếm duplicate redraw thành frame mới)
    - `frame_time_p50_ms` (bổ sung cùng `frame_time_p95_ms`, `frame_time_p99_ms`, `fps_1pct_low`)
    - `audio_overruns` (bổ sung cùng `audio_underruns`)
    - `av_drift_ppm` (bổ sung cùng `av_sync_state` và `av_offset_ms`)
    - `cpu_usage_pct` (đo nhẹ qua Win32 `GetCurrentProcess` + `GetProcessTimes` trong `kernel32`, chuẩn hóa theo số luồng logic — **không thêm DLL/PE import mới**) và `gpu_usage_pct` (trung thực trả về `None` khi chưa có ETW/counter trực tiếp).
  - Bổ sung unit test `phase05_tracks_requested_negotiated_fallback_overruns_drift_and_p50`.
- **`crates/idock-core/src/session_epoch.rs`:**
  - Sửa sai lệch metadata `clock_hz` của `CoreDeviceUsb` & `CoreDeviceWifi` từ `90_000` thành **`24_000` Hz** (khớp thực nghiệm iPhone 14 Pro iOS 27.3) và cập nhật ghi chú năng lực trung thực.
- **`crates/idock-core/src/adaptive.rs`:**
  - Bổ sung `requested_fps` vào `EffectiveStreamingPlan` và thông điệp fallback rõ ràng `Fallback {requested} -> 60 FPS`.

### 1.2. `crates/idock-ios`
- **`crates/idock-ios/src/coredevice_stream/rtp_session.rs`:**
  - Trích trực tiếp `streamConfig.Framerate` từ phản hồi `start_media_stream` / `get_media_stream_server_status` của iOS để ghi `negotiated_fps` thật.
  - Khi `requested_fps > negotiated_fps` (ví dụ CLI `--fps 90`), tự động fallback về `60 FPS`, ghi `warn!` và gắn `fps_fallback_reason` cụ thể.
- **`crates/idock-ios/src/coredevice_stream/rtp_loop.rs`:**
  - Đẩy đầy đủ `av_drift_ppm` qua `set_av_sync_full(...)`.
- **`crates/idock-ios/src/video_fps_probe.rs`:**
  - Công cụ lab Phase 02 không xâm lấn (`probe-video-caps`) dùng `idevice` nguyên bản (không vendor/fork).

### 1.3. `crates/idock-video` & `third_party/shairplay`
- **`third_party/shairplay/src/raop/{connection,server,handlers_ap2}.rs`:**
  - Mở khóa cấu hình `mirroring_fps` (truyền `maxFPS` và `refreshRate = 1.0 / fps` vào `GET /info`) thay vì hardcode `60`.
- **`crates/idock-video/src/airplay/video_handler.rs` & `mod.rs`:**
  - Loại bỏ bước giả lập `pts_100ns += 166_667`; thay bằng đồng hồ monotonic 100ns cho WMF và quy đổi chính xác timestamp **NTP 32.32** từ header 128-byte của AirPlay (`airplay_ntp32_32_to_us`), đẩy trực tiếp vào `telemetry.record_source_timestamp(..., 1_000_000)`.
  - Bổ sung unit test `airplay_ntp32_32_converts_real_ios27_capture_deltas_to_60fps` xác minh bằng timestamp thật thu từ iPhone 14 Pro iOS 27.3.
- **`crates/idock-video/src/coredevice_audio/{ffmpeg_pipeline,libav_pipeline}.rs`:**
  - Đẩy `st.overruns` vào `telemetry.set_audio_overruns(...)` và `dec.drift_ppm` vào `telemetry.set_av_sync_full(...)`.

### 1.4. `crates/idock-window`
- **`crates/idock-window/src/phone_window/{mod,events}.rs`:**
  - Cập nhật `monitor_refresh_hz` động khi cửa sổ di chuyển hoặc thay đổi kích thước (`WindowEvent::Moved`, `WindowEvent::Resized`) giữa các màn hình 60 Hz / 120 Hz / 144 Hz.
  - Thêm phím tắt **`Ctrl+Shift+F`** bật/tắt HUD FPS nâng cao (mặc định tắt để giữ giao diện sạch).
- **`crates/idock-window/src/hub/views/doctor.rs`:**
  - Thêm thẻ **TELEMETRY FPS NÂNG CAO (LIVE)** ngay trong tab Chẩn đoán (Diagnostics) khi có phiên mirror đang chạy, hiển thị đầy đủ 17 chỉ số Phase 05.
- **`crates/idock-window/src/hub/views/settings.rs`:**
  - Giữ `30 FPS` và `60 FPS` hoạt động bình thường; hiển thị nút **`90 FPS (Khóa iOS)`** ở trạng thái capability-gated có tooltip giải thích nguyên nhân thực nghiệm để tránh gây hiểu lầm cho người dùng cuối.

### 1.5. `crates/idock-cli` & `scripts/`
- **`crates/idock-cli/src/{main,cmd_probe,cmd_connect,gui_backend}.rs`:**
  - Bổ sung `--fps <u32>` và `--json` cho `idock probe-stream`, truyền `requested_fps` vào mọi tuyến kết nối (`connect`, `gui`, `airplay`, `demo`, `probe-stream`).
- **`scripts/benchmark-fps-soak.ps1`:**
  - Script benchmark tự động hỗ trợ chạy so sánh `60 FPS` vs `90 FPS (fallback)` và soak `5 / 15 / 30 phút` cho cả USB và Wi-Fi kèm xuất JSON.
