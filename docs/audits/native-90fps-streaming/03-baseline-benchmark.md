# 03 — Baseline 60 FPS Benchmark (Unmodified Codebase)

- **Ngày đo:** 2026-12-12
- **Trạng thái mã nguồn:** Nguyên bản trước mọi thay đổi (`v0.4.1`, chưa sửa bất kỳ file Rust nào)
- **Thiết bị nguồn:** iPhone 14 Pro (`iPhone15,2`, ProMotion 120 Hz), iOS **27.3** (Build `24C65`), Pin 77%, Developer Mode ON, DDI Mounted
- **Máy chủ Windows:** 1920×1080 @ **144 Hz**, Intel(R) UHD Graphics (DXVA + wgpu LowPower) + NVIDIA GeForce RTX 3050 Laptop GPU, WASAPI Realtek Audio (48 kHz stereo F32)

---

## 1. Metadata đàm phán mặc định (CoreDevice DisplayService)

Trích trực tiếp từ `get_media_stream_server_status()` trong phiên USB mặc định:

| Tham số `streamConfig` | Giá trị iOS 27.3 trả về | Ghi chú |
|---|---|---|
| `TxPayloadType` / `RxPayloadType` | `100` / `100` | HEVC plaintext RTP |
| `Framerate` | **`60`** | Đàm phán mặc định 60 FPS |
| `CustomWidth` × `CustomHeight` | `1184 × 2560` | WMF NV12 coded `1184 × 2576` |
| `VideoResolution` | `12` | Custom resolution |
| `VideoStreamMode` | `4` | CoreDevice screen output |
| `TXMaxBitrate` / `RXMaxBitrate` | `6,000,000` bps | 6 Mbps ceiling |
| `TXMinBitrate` / `RXMinBitrate` | `333,000` bps | 333 kbps floor |
| `RateAdaptationEnabled` | `true` | |
| `IsltrpEnabled` | `true` | Long-term reference pictures |
| `PixelFormat` | `875704422` (`0x34323066` = `420f`) | NV12 full-range |
| `HDRMode` | `0` | SDR |
| `TxCodecFeatureListString` | `"FLS"` | |
| Video RTP Clock | `24,000 Hz` | Quan sát trực tiếp `ts_delta = 400` ticks/frame (`24000 / 400 = 60.0 FPS`) |
| Audio Stream | PT `101` (`AudioStreamMode = 8`), `48 kHz`, `ts_delta = 480` ticks (10 ms/pkt) | AAC-ELD |

---

## 2. Kết quả đo Baseline (CoreDevice USB & Wi-Fi)

Lệnh đo nguyên bản:
- USB: `cargo run --quiet -- probe-stream --seconds 10 --prod-audio --audio-muted --progress-secs 5`
- Wi-Fi: `cargo run --quiet -- probe-stream --wifi --seconds 5 --prod-audio --audio-muted`

| Chỉ số | CoreDevice USB (10s, Active Motion) | CoreDevice Wi-Fi (5s, Active Motion) | Đánh giá headroom cho 90 FPS (11,11 ms) |
|---|---|---|---|
| **Negotiated FPS (`streamConfig`)** | `60` | `60` | Baseline chuẩn 60 FPS |
| **Actual Source FPS (24 kHz RTP)** | **`60.0 fps`** | **`60.0 fps`** | Khớp tuyệt đối 400 ticks/frame |
| **Received FPS** | `60.2 fps` | `60.9 fps` | Ổn định, không rớt gói |
| **Decoded FPS** | `60.2 fps` (`293 frames` ở 5s đầu, `414` tổng 10s) | `59.8 fps` (`295 frames` / 5s) | Theo kịp 100% nguồn |
| **Decode Latency (Avg)** | `5.45 ms` | `5.44 ms` | < 50% budget 11,11 ms |
| **Decode Latency (P50)** | `5.05 ms` | `4.98 ms` | Rất dư dả |
| **Decode Latency (P95)** | **`6.21 ms`** | **`7.37 ms`** | Dưới ngưỡng 11,11 ms ngay trên Intel UHD iGPU |
| **Decode Latency (P99 / Max)** | `6.51 ms / 6.53 ms` | `9.73 ms / 11.85 ms` | USB dư ~4,6 ms; Wi-Fi max tiệm cận 11,85 ms |
| **Compressed / Decoded Drops** | `0 / 0` | `0 / 0` | Zero drop |
| **Discontinuities** | `0` | `0` | Zero RTP gap |
| **Bitrate** | `2,746 kbps` | `2,759 kbps` | Dư dả so với ceiling 6 Mbps |
| **Acceleration Mode** | WMF D3D11 DXVA (`HardwareDecodeReducedCopy`) | WMF D3D11 DXVA (`HardwareDecodeReducedCopy`) | Zero CPU-only fallback |
| **Audio RTP / Seq Gaps** | `975 pkts / 0 gaps` | `464 pkts / 0 gaps` | Ổn định 100 pkt/s |
| **WASAPI Underrun / Overrun** | `0 / 0` | `0 / 0` | Không gián đoạn âm thanh |
| **Audio Pipeline Latency (Avg / P95)** | `10.37 ms / 21.87 ms` | `10.32 ms / 22.56 ms` | Tốt |
| **A/V Sync State & Offset** | `locked` (`-13.76 ms`, `-174.4 ppm`) | `locked` (`+67.67 ms`, `+39.4 ppm`) | Khóa clock chung RTCP SR |

---

## 3. Nhận xét Baseline

1. **Độ sẵn sàng phần cứng phía Windows:** Giải mã HEVC `1184×2576` qua WMF D3D11 DXVA trên Intel UHD Graphics chỉ tốn **5,05 ms (P50)** và **6,21 ms (P95)** trên USB — hoàn toàn nằm trong ngân sách **11,11 ms/frame** của 90 FPS mà thậm chí chưa cần chuyển sang RTX 3050 dGPU.
2. **Hành vi VFR của iPhone:** Khi nội dung màn hình tạm dừng chuyển động (ví dụ nửa sau phiên 10s USB hoặc lần probe 6s đầu với `43.9 fps` decoded trong khi `source=60.0 fps`), iPhone giảm tốc độ phát khung hình động (VFR). Do đó mọi thí nghiệm đo trần FPS ở Phase 02–03 **bắt buộc** đi kèm kích thích chuyển động liên tục (ví dụ cuộn giao diện bằng CoreDevice HID hoặc người dùng cuộn trực tiếp).
3. **Mốc so sánh:** Bất kỳ thay đổi nào ở Phase 03–05 đều phải bảo toàn mốc baseline USB 60 FPS (`decode p95 ≤ 7.5 ms`, `drops = 0`, `underruns/overruns = 0`, `A/V sync = locked`).
