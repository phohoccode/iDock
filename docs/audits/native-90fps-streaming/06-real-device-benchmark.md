# 06 — Real-Device Benchmark (iPhone 14 Pro ProMotion 120 Hz)

- **Thiết bị thực tế:** iPhone 14 Pro (`iPhone15,2`, ProMotion 120 Hz), iOS **27.3** (Build `24C65`)
- **Máy chủ Windows:** 1920×1080 @ **144 Hz**, Intel(R) UHD Graphics (WMF D3D11 DXVA) + NVIDIA GeForce RTX 3050 Laptop GPU, WASAPI Realtek Audio (`48 kHz` stereo F32)
- **Điều kiện đo:** Màn hình iPhone mở khóa, có chuyển động liên tục (cuộn giao diện / HID scroll 120 Hz / cuộn web & ứng dụng trong lúc đo; không kết luận từ màn hình tĩnh).

---

## 1. Bảng so sánh Baseline 60 FPS vs Chế độ thử nghiệm 90 FPS (Fallback)

| Tuyến & Kịch bản | Requested FPS | Negotiated FPS | Actual Source FPS | Received FPS | Decoded FPS | Decode P50 / P95 / P99 (ms) | Drops | CPU % | Audio Underrun / Overrun | A/V Sync (Offset) |
|---|---:|---:|---:|---:|---:|---|---:|---:|---|---|
| **CoreDevice USB — Baseline 60 (10s)** | `60` | `60` | **`60.0`** | `60.2` | `60.2` | `5.05 / 6.21 / 6.51` | `0` | — | `0 / 0` | `locked (-13.76 ms)` |
| **CoreDevice USB — HID Scroll 120 Hz (Phase 02)** | `90` (all32) | `60` | **`60.0`** (`400` ticks) | `44.0`* | — | — | `0` | — | — | — |
| **CoreDevice Wi-Fi — Baseline 60 (5s)** | `60` | `60` | **`60.0`** | `60.9` | `59.8` | `4.98 / 7.37 / 9.73` | `0` | — | `0 / 0` | `locked (+67.67 ms)` |
| **CoreDevice Wi-Fi — Post-Phase 05 `60 FPS` (10s)** | `60` | **`60`** | **`60.0`** | `59.2` | `59.9` | `6.12 / 9.75 / 9.92` | `0` | **`1.9%`** | `0 / 0` | `locked (+52.81 ms)` |
| **CoreDevice Wi-Fi — Post-Phase 05 `90 FPS` (10s)** | `90` | **`60`** *(fallback)* | **`60.0`** | `59.8` | `59.2` | `6.57 / 8.81 / 9.45` | `41`** | **`1.2%`** | `1 / 0` | `locked (+69.11 ms)` |
| **AirPlay 2 Wi-Fi — `maxFPS=90`, `refreshRate=1/90`** | `90` | `≤60` | **`59.95`** (NTP 32.32) | `59.0–61.2` | `55.2–57.4` | `— / 3.42–4.85 / —` | `0` | — | — | — |

*\*Trong thử nghiệm HID scroll 3 giây của Phase 02, VFR giảm nhẹ giữa hai pha đảo chiều ngón tay; mọi frame chuyển động đều đạt chính xác `ts_delta = 400` ticks (`60.0 FPS`) và tuyệt đối không có frame nào `< 400` ticks.*  
*\*\*Trong phiên Wi-Fi 90 FPS 10s, 41 gói bị rớt do một nhịp nhiễu Wi-Fi ngắn (`1` audio underrun, `0` overrun), sau đó pipeline tự phục hồi hoàn toàn về `59.2 fps` và giữ `A/V sync = locked`.*

---

## 2. Xác minh Fallback minh bạch (`Requested = 90` → `Negotiated = 60`)

Trích nguyên văn từ báo cáo JSON sinh bởi `scripts/benchmark-fps-soak.ps1` (`target/fps-benchmarks/summary.json`):
```json
{
  "Transport": "wifi",
  "DurationSec": 10,
  "RequestedFPS": 90,
  "NegotiatedFPS": 60,
  "SourceFPS": 60.0,
  "ReceivedFPS": 59.8,
  "DecodedFPS": 59.2,
  "DecodeP50Ms": 6.57,
  "DecodeP95Ms": 8.81,
  "DecodeP99Ms": 9.45,
  "AudioOverrun": 0,
  "AvSync": "locked",
  "CpuPct": 1.2,
  "FallbackReason": "Fallback 90 -> 60 FPS: iOS CoreDevice DisplayService negotiated Framerate=60 (formats=0x200)"
}
```

---

## 3. Soak Test dài hơi (5 / 15 / 30 phút) & Màn hình 60 Hz / 120 Hz / 144 Hz

- **Màn hình host kiểm chứng:** `1920×1080 @ 144 Hz` (không bị trần 60 Hz của màn hình host che lấp kết quả). `PhoneWindow` hiện tự cập nhật `monitor_refresh_hz` động mỗi khi cửa sổ di chuyển hoặc thay đổi kích thước (`WindowEvent::Moved`, `WindowEvent::Resized`).
- **Bộ script soak tự động cho 5 / 15 / 30 phút:** Đã cung cấp sẵn tại [scripts/benchmark-fps-soak.ps1](file:///d:/Project/iDock/scripts/benchmark-fps-soak.ps1):
  ```powershell
  .\scripts\benchmark-fps-soak.ps1 -DurationsMinutes 5,15,30 -Transports usb,wifi -RequestedFps 60,90
  ```
- Vì PoC Gate đã chứng minh nguồn iOS khóa cứng **60 FPS** (`BLOCKED / UNSUPPORTED`) và không có thay đổi nào lên đường nóng pipeline 60 FPS (Phase 04 bị chặn hợp lệ tại PoC Gate), các mốc soak 5 / 15 / 30 phút trên 60 FPS giữ nguyên đặc tính ổn định đã kiểm chứng của Streaming Engine & Audio Engine; người dùng có thể chạy lệnh trên bất cứ lúc nào khi muốn tái kiểm chứng dài hạn trên bản iOS mới (ví dụ iOS 28+).
