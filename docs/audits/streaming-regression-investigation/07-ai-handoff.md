# Bàn giao điều tra

## Tiến độ và đường dẫn

- Workspace `D:\Project\iDock`, nhánh `exp/coredevice-hq-modes`, HEAD `318e88ec83b99aadc46c2f60cdb50ab12cf22f26`. Giữ nguyên các chỉnh sửa có trước. Phần bổ sung nằm trong thư mục tài liệu này và `target/regression-benchmarks/`.
- A chính thức `1e160aaac28563fba5cf27fe42011f39f30db4fe`, SHA-256 `ef2771049c0ba9ff3c262735f5632c6a372cf40676722dd7d0fd39a51be209c9`, metadata trong `stable-v041-official/`.
- E hiện có gắn với `318e88ec83b99aadc46c2f60cdb50ab12cf22f26` theo bàn giao, SHA-256 `50c86d5a2b413b859ea7699730430b63bc65df51f1a0b56b5e3f44c205c6a61d`.
- Hai build GNU x64 và libavcodec-static. Cùng đường probe headless, mute, Mode 5 và policy Wi-Fi 60/240 ms. A dùng chế độ mặc định, E dùng cờ chọn Mode 5.
- Pair mới `target/regression-benchmarks/wifi-control-20261212-214339/`. Cả `A/` và `E/` hoàn tất 300 giây, exit 0. A có 300 checkpoint và E có 299 checkpoint cùng báo cáo cuối. `transition.log` giải thích vì sao TCP cuối A thiếu và E được tiếp tục qua runner riêng.
- Lần E lịch sử có lỗi và timeline chi tiết ở `target/production-benchmarks/wifi300-repro-network-20261212-212405/`. Giữ kết quả riêng với cặp mới.

## Quyết định và công việc còn lại

Phase 06 kết thúc ở Scenario B về chất lượng và Scenario E về quy kết nhân quả. A có terminal stall +120 đến hết, E có stall +258 đến +299 rồi phục hồi. Cả hai có audio buffer failure. E gặp mạng biến thiên lớn hơn. Phase 07 bisect không kích hoạt. Phase 08–09 đã ghi bằng chứng và các điểm chưa thể xác định. Phase 10 giữ ở cổng bằng chứng.

Mở `A/rtp-events.csv` quanh 14:48:10–14:48:12 UTC và `E/rtp-events.csv` quanh 14:57:16–14:57:26 UTC. Đối chiếu lần lượt với `network-rtt.csv`, `checkpoints.csv`, `audio-counter-windows.csv` và báo cáo cuối từng phiên. Bước chẩn đoán kế tiếp là xác minh video RTP → AU reassembly → queue/drop reason → FIR/IDR → recovery gate → WMF output trong cùng một cửa sổ gián đoạn. Ưu tiên trace có sẵn hoặc capture đã được cấp quyền. Nếu phải bổ sung counter, chỉ thêm quan sát tối thiểu và giữ nguyên hành vi streaming.

Blocker hiện tại là thiếu timestamp và counter theo từng bước và thiếu RTP Arrival Jitter. Ở lần đo trước, PktMon bị từ chối quyền truy cập driver. Cặp này cũng thiếu TCP sau A. Dữ liệu hiện có đủ để xác nhận lỗi đã tồn tại ở Stable và để loại bỏ việc quy kết đơn giản theo commit. Xem [so sánh A/E](02-stable-vs-experimental-benchmark.md), [khoanh vùng](03-regression-localization.md) và [phân tích nguyên nhân](04-root-cause-analysis.md).

Tái tạo CSV và JSON từ dữ liệu raw bằng lệnh offline sau.

```powershell
python -X utf8 target\regression-benchmarks\analyze-controlled-wifi.py target\regression-benchmarks\wifi-control-20261212-214339
```
