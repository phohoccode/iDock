# 08 — Final Report: Native 90 FPS Streaming & ProMotion Capability Discovery

- **Dự án:** iDock (`v0.4.1`)
- **Ngày hoàn tất:** 2026-12-12
- **Thiết bị kiểm chứng:** iPhone 14 Pro (`iPhone15,2`, ProMotion 120 Hz), iOS **27.3** (Build `24C65`), `AVConference 2265.5.2`
- **Host Windows:** 1920×1080 @ **144 Hz**, Intel(R) UHD Graphics + NVIDIA GeForce RTX 3050 Laptop GPU

---

## 1. Kết luận cuối cùng (Executive Verdict)

### **`NATIVE 90 FPS STREAMING: BLOCKED / UNSUPPORTED BY iOS SOURCE ENCODER (60 FPS HARD CAP)`**

Nghiên cứu và kiểm chứng thực nghiệm trực tiếp trên **iPhone 14 Pro (ProMotion 120 Hz, iOS 27.3)** kết luận dứt khoát rằng:

1. **Pipeline phía Windows của iDock ĐÃ ĐỦ NĂNG LỰC cho 90 FPS (11,11 ms):**
   - Giải mã HEVC `1184×2576` qua WMF D3D11 DXVA ngay trên iGPU Intel UHD chỉ tốn **5,05 ms (P50)** / **6,21 ms (P95)** trên USB (dư ~4,9 ms so với budget 11,11 ms).
   - Toàn bộ đường nóng phía PC (RTP depacketizer, FrameBufferPool, FramePacer 0 ms hold, wgpu Mailbox, FrameReadyNotifier, WASAPI SPSC + RTCP-SR A/V Sync) **không có giới hạn cứng 60 FPS** và đã chạy trên màn hình **144 Hz**.
2. **Giới hạn 60 FPS nằm hoàn toàn ở tầng capture/encoder của iOS trên tất cả giao thức Zero-App:**
   - **CoreDevice DisplayService USB & Wi-Fi (`com.apple.coredevice.displayservice`):** Quét toàn bộ 21 `AVCMediaStreamNegotiatorMode` (`0..=20`) cho thấy iOS 27.3 chỉ chấp nhận 4 mode video (**2, 5, 7, 9**). Khi giải nén trực tiếp protobuf `VCMediaNegotiationBlob` từ iPhone 14 Pro ở cả 4 mode (bao gồm cả mode 40–60 Mbps `1179×2556` `422f`), iOS **chỉ trả về duy nhất 1 bit định dạng `formats = 0x200` (không có `formatsExt1`)** và khóa `streamConfig.Framerate = 60`. Dưới kích thích cuộn 120 Hz qua CoreDevice HID, khoảng cách timestamp nguồn trên clock `24 kHz` không bao giờ xuống dưới **`400` ticks (`60.0 FPS`)**.
   - **AirPlay 2 Screen Mirroring:** Thực nghiệm trực tiếp quảng bá `maxFPS = 90` & `refreshRate = 1/90` trong `GET /info` (`third_party/shairplay`): iPhone 14 Pro vẫn mã hóa và phát ở **`59.95 FPS`** (delta NTP 32.32 = `71.64M / 2^32 s = 16.680 ms/frame`).
   - **Các cơ chế khác:** WDA MJPEG bị giới hạn ≤60 FPS và chậm hơn; USB QuickTime/CMIO trên Windows xung đột driver `usbmuxd` và bị khóa 60 FPS; ReplayKit vi phạm triết lý Zero-App và cũng bị iOS giới hạn 60 FPS.

---

## 2. Tuân thủ PoC Gate & Giá trị đã bàn giao vào mã nguồn

Tuân thủ nghiêm ngặt tiêu chí **không vượt PoC Gate khi chưa có nguồn >60 FPS** và **không giả lập 90 FPS**:

- **Phase 04 (High Refresh Pipeline mutations):** **Dừng hợp lệ (SKIPPED)** — bảo toàn 100% độ ổn định của Streaming Engine & Audio Engine 60 FPS.
- **Các nâng cấp bền vững đã triển khai & kiểm chứng PASS:**
  1. **Tách biệt `Requested / Negotiated / Actual Source FPS` & Fallback an toàn:** Đọc trực tiếp `streamConfig.Framerate` thật từ iOS, tự động fallback `90 → 60 FPS` kèm `fps_fallback_reason` rõ ràng khi gọi qua CLI (`--fps 90`); trên GUI Settings hiển thị `90 FPS (Khóa iOS)` ở trạng thái khóa trung thực theo capability.
  2. **Sửa chuẩn đồng hồ giao thức:** Sửa metadata CoreDevice `24 kHz` trong `session_epoch.rs` và sửa chuyển đổi timestamp AirPlay 2 theo đúng chuẩn **NTP 32.32** thực đo (`airplay_ntp32_32_to_us`), xóa bước PTS giả lập 60 FPS (`166_667`).
  3. **Phase 05 Advanced FPS Telemetry đầy đủ:** Bổ sung `requested_fps`, `negotiated_fps`, `fps_fallback_reason`, `gpu_render_fps`, `frame_time_p50_ms`, `audio_overruns`, `av_drift_ppm`, `cpu_usage_pct` (zero extra PE DLL), dynamic `monitor_refresh_hz`, thẻ Telemetry nâng cao trong tab Diagnostics, phím tắt **`Ctrl+Shift+F`** bật/tắt HUD FPS, và xuất JSON qua `idock probe-stream --json`.
  4. **Bộ công cụ kiểm chứng tái lập:** Lệnh `idock probe-video-caps` và script [scripts/benchmark-fps-soak.ps1](file:///d:/Project/iDock/scripts/benchmark-fps-soak.ps1) sẵn sàng tái kiểm chứng ngay khi Apple ra mắt phiên bản iOS mới (ví dụ iOS 28+) có thể mở khóa >60 FPS trên CoreDevice/AirPlay.

---

## 3. Phát hiện phụ có giá trị cao cho tương lai

Trong quá trình quét `AVCMediaStreamNegotiatorMode`, nhóm nghiên cứu phát hiện iOS 27.3 hỗ trợ sẵn các mode băng thông cao **Mode 2 (40 Mbps, native `1179×2556`, `420v`)**, **Mode 7 (60 Mbps, native `1179×2556`, `422f`)** và **Mode 9 (40 Mbps, `JitterBufferMode=0`, native `1179×2556`)** so với Mode 5 mặc định (`6 Mbps`, `1184×2560`). Dù cả 4 mode đều bị khóa ở **60 FPS**, đây là hướng nghiên cứu rất hứa hẹn riêng cho **chất lượng hình ảnh siêu nét / độ trễ cực thấp ở 60 FPS** trong một task tối ưu chất lượng hình ảnh độc lập sau này.

---

## 4. Danh mục 8 tài liệu bàn giao (`docs/audits/native-90fps-streaming/`)

1. [01-current-pipeline-audit.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/01-current-pipeline-audit.md)
2. [02-protocol-capability-research.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/02-protocol-capability-research.md)
3. [03-baseline-benchmark.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/03-baseline-benchmark.md)
4. [04-native-90fps-poc.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/04-native-90fps-poc.md)
5. [05-pipeline-implementation.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/05-pipeline-implementation.md)
6. [06-real-device-benchmark.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/06-real-device-benchmark.md)
7. [07-regression-validation.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/07-regression-validation.md)
8. [08-final-report.md](file:///d:/Project/iDock/docs/audits/native-90fps-streaming/08-final-report.md)
