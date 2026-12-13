# 04 — Experimental 90 FPS PoC & PoC Gate Decision

- **Trạng thái PoC Gate:** **`BLOCKED / UNSUPPORTED (iOS Source Cap = 60 FPS)`**
- **Thiết bị kiểm chứng:** iPhone 14 Pro (`iPhone15,2`, ProMotion 120 Hz), iOS 27.3 (Build `24C65`)
- **Host Windows:** 1920×1080 @ 144 Hz, Intel UHD Graphics (DXVA) + RTX 3050 Laptop GPU

---

## 1. Mục tiêu và thiết kế PoC

Thay vì giả lập 90 FPS bằng nội suy khung hình (frame interpolation) hay nhân bản khung hình (frame duplication), PoC kiểm chứng trực tiếp khả năng nhận **~90 khung hình mới độc lập mỗi giây** từ iPhone 14 Pro theo 3 tầng tách biệt:
1. **`Requested FPS`:** Mức người dùng yêu cầu (`30`, `60 — Stable`, `90 — Experimental`).
2. **`Negotiated FPS`:** Mức thực tế iOS trả về trong quá trình đàm phán (`CoreDevice streamConfig.Framerate` hoặc AirPlay display negotiation).
3. **`Actual Source FPS`:** Tần số khung hình nguồn thực đo từ timestamp gốc của iOS (`24 kHz` RTP clock trên CoreDevice; `NTP 32.32` trên AirPlay) trong điều kiện nội dung chuyển động liên tục.

---

## 2. Kết quả chạy PoC trên thiết bị thật

| Kịch bản PoC | Requested FPS | Negotiated FPS (từ iOS) | Actual Source FPS (timestamp gốc) | Decoded FPS | Kết luận Gate |
|---|---:|---:|---:|---:|---|
| CoreDevice USB (Mode 5, HID scroll 120 Hz) | `90` | **`60`** (`formats=0x200`) | **`60.0 fps`** (`400` ticks @ 24 kHz) | `60.2 fps` | **BLOCKED (iOS cap 60)** |
| CoreDevice USB (Modes 2, 7, 9 — 40–60 Mbps) | `90` | **`60`** (`formats=0x200`) | **`60.0 fps`** (`400` ticks @ 24 kHz) | — | **BLOCKED (iOS cap 60)** |
| CoreDevice Wi-Fi (TLS-PSK CDTunnel) | `90` | **`60`** (`formats=0x200`) | **`60.0 fps`** (`400` ticks @ 24 kHz) | `59.8 fps` | **BLOCKED (iOS cap 60)** |
| AirPlay 2 (`maxFPS=90`, `refreshRate=1/90`, active scroll) | `90` | Không vượt 60 | **`59.95 fps`** (`71.64M / 2^32 s`) | `57.4 fps` | **BLOCKED (iOS cap 60)** |

---

## 3. Quyết định cổng PoC Gate (Go / No-Go cho Phase 04)

- **Tiêu chí vượt cổng (Acceptance Criteria mục 9):** Nguồn thiết bị phải thực sự cung cấp vượt 60 FPS (tiệm cận 90 khung hình mới/giây) khi màn hình chuyển động, không dùng interpolation và không đếm trùng frame.
- **Quyết định:** **NO-GO cho Phase 04** (`BLOCKED / UNSUPPORTED` do giới hạn cứng của iOS).
  - Không thay đổi cấu trúc pipeline 60 FPS đang chạy ổn định (không tăng kích thước queue, không bật nội suy giả 90 FPS).
  - **Giữ lại các cải tiến minh bạch và giá trị cao cho sản phẩm:**
    1. Tách rõ `Requested FPS` / `Negotiated FPS` / `Actual Source FPS` trong `TelemetrySnapshot` & `EffectiveStreamingPlan`.
    2. Tự động fallback an toàn về `60 FPS` kèm lý do cụ thể (`fps_fallback_reason`) khi người dùng truyền `--fps 90` qua CLI hoặc probe.
    3. Trên giao diện Settings của Control Hub, giữ `30 FPS` và `60 FPS (Ổn định)` là chế độ hoạt động, hiển thị `90 FPS (Thử nghiệm)` ở trạng thái khóa theo capability kèm giải thích rõ nguồn iOS bị giới hạn ở 60 FPS — không gây hiểu nhầm cho người dùng.
    4. Triển khai trọn vẹn **Phase 05 — Advanced FPS Telemetry** (bao gồm `frame_time_p50_ms`, `gpu_render_fps`, `audio_overruns`, `av_drift_ppm`, `cpu_usage_pct`, dynamic `monitor_refresh_hz`, tab Diagnostics, phím tắt HUD `Ctrl+Shift+F`, và CLI `--json`).
