# Ma trận bảo toàn tối ưu

Mỗi phân loại áp dụng cho phạm vi bằng chứng được ghi. Các số liệu USB, GUI và headless được giữ riêng.

| Tối ưu | Phân loại | Bằng chứng và phạm vi |
| --- | --- | --- |
| High-Fidelity Mode 9 | KEEP | USB Mode 9 đo 30.668 kbps so với 4.453 kbps ở Mode 5 trong phép thử 8 giây. Soak USB mới hơn có 0 video drops. Chỉ tiêu audio và A/V của soak vẫn chưa đạt. |
| Mode 2/7/9 Negotiation | KEEP | USB đã chứng minh negotiation và các profile. Mode 7 giữ cách chọn opt-in vì decode tail cao trong thử nghiệm trước. Auto Wi-Fi dùng Mode 5. |
| Color Range Handling | KEEP | Thử nghiệm luma xác nhận khác biệt Full 420f và Limited 420v. Kiểm chứng USB Mode 9 ghi Limited đúng trong output WMF. |
| GPU Upload Optimization | KEEP | Đường upload NV12 stride phù hợp bỏ sao chép từng dòng. Tài liệu Mode 2/9 ghi bằng chứng hình học và đường upload. Hai probe headless không chạy phép đo upload GUI. |
| Embedded libavcodec-static | KEEP | Đối chứng Release cùng nhánh trước đây có Audio Pipeline P95 22,11 → 0,13 ms khi chuyển External → Static. A và E đều dùng static trong phép so sánh hiện tại. |
| Advanced Frame Pacing | KEEP | Log GUI trước đó có Active Frame Time P95 thấp hơn và giữ được raw telemetry. Thiết kế đối chứng hiện tại là headless. |
| Adaptive Present Mode | REVIEW | Capture GUI ghi Immediate và Present P95 phần mềm 0,3–0,4 ms. Chưa có đối chứng đồng điều kiện đủ rộng theo tần số màn hình và swapchain mode. |
| OLS Clock Drift Estimation | REVIEW | Có lợi ích trong phép đo trước theo clock tracker. So sánh drift A/E chịu ảnh hưởng cách ước lượng và mất liên tục đầu vào. Cần trace timestamp giống nhau để đánh giá định lượng. |
| USB Audio Buffer Optimization | REVIEW | Target/cap USB 42/200 ms đã được xác nhận. Soak USB ghi 4 underrun và offset cuối +67,74 ms. Hai phiên Wi-Fi chạy policy 60/240 ms. |
| Startup Audio Backlog Shedding | REVIEW | Bằng chứng lịch sử chủ yếu dùng External FFmpeg. Phép đối chứng static không kiểm tra phần startup của đường FFmpeg subprocess. |
| A/V Synchronization | REVIEW | Giữ RTCP clock mapping và khả năng quan sát. Offset ngoài ±25 ms và timestamp discontinuity cần điều tra. Dữ liệu probe mang tính phần mềm. |
| Raw & Source-Adjusted Telemetry | KEEP | Hai nhóm số liệu bổ sung ngữ cảnh cho thay đổi cadence iOS và gián đoạn trình bày. Capture cũ lưu cả hai. Giữ nguyên định nghĩa khi so sánh. |

Tham chiếu [Mode 2/7/9](../coredevice-high-bitrate-modes/01-modes-2-7-9-benchmark-report.md), [Pacing và A/V](../coredevice-high-bitrate-modes/02-frame-pacing-av-sync-optimization-report.md) và [Production Parity](../coredevice-high-bitrate-modes/03-production-parity-benchmark-report.md).
