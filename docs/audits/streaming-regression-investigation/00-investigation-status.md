# Trạng thái điều tra độ ổn định streaming

Phạm vi là xác minh regression trên iPhone 14 Pro, iOS 27.3, Windows và CoreDevice Wi-Fi. Branch kiểm tra là `exp/coredevice-hq-modes` tại `318e88ec83b99aadc46c2f60cdb50ab12cf22f26`.

| Giai đoạn | Trạng thái | Bằng chứng |
| --- | --- | --- |
| 01–03. Bảo toàn workspace, thu hồi bằng chứng, ma trận Git | Hoàn thành | [Baseline và ancestry](01-baseline-and-git-ancestry.md) |
| 04–06. Đối chứng A/E và quyết định | Hoàn thành | Cả hai đủ 300 giây, lỗi có ở Stable, khác biệt mạng hạn chế so sánh nhân quả. [Kết quả](02-stable-vs-experimental-benchmark.md) |
| 07. Git bisect phần cứng | Không kích hoạt | Chưa có tín hiệu GOOD/BAD theo commit. [Khoanh vùng](03-regression-localization.md) |
| 08–09. Phân tích giả thuyết và bảo toàn | Hoàn thành trong phạm vi dữ liệu | [Nguyên nhân](04-root-cause-analysis.md) · [Ma trận](05-optimization-preservation-matrix.md) |
| 10. Đề xuất & nghiệm thu bản sửa | Hoàn thành (2026-12-13) | [Cổng phê duyệt](06-minimal-fix-proposal.md) · [Báo cáo Production](../coredevice-high-bitrate-modes/03-production-parity-benchmark-report.md#18-cập-nhật-chẩn-đoán-gốc--nghiệm-thu-sau-tối-ưu-2026-12-13) |

Working tree đầu phiên có thay đổi cảnh báo Debug trong `scripts/benchmark-fps-soak.ps1` và ba file chưa được theo dõi gồm harness Production, SOP và báo cáo Production. Staging area trống. Benchmark mới ghi vào target riêng. Hai binary được xác minh SHA-256 và dùng trực tiếp.

**Kết luận (cập nhật 2026-12-13).** Trace per-stage bổ sung (`wifi-diag120-static` và `usb-diag-nodelay105-static`) đã xác định rõ cả hai nguyên nhân gốc: (1) iOS Mode 5 dùng Infinite GOP (`iraps = 2` cố định suốt 120s khi `frame_ack` tiếp tục gửi), gây livelock giữa `HevcRecoveryGate` (`awaiting_keyframe`) và `rtp_loop.rs` sau khi mất gói; (2) iOS `AVConference` định kỳ xả cụm audio `50–100.4 ms` làm cạn đệm `42/60 ms`. Sau khi áp dụng bản sửa tối thiểu được phê duyệt (chia sẻ `AtomicBool awaiting_keyframe` để tạm dừng ACK P-frame bị bỏ và gửi lại `FIR` mỗi `500 ms`, mở cửa sổ reorder `1..=16` cho `HevcDepacketizer`, cân chỉnh đệm `HighQuality` USB `110/280 ms` & Wi-Fi `130/360 ms`, và cập nhật post-decode video anchor cho `probe-stream`), cả hai phiên soak 5 phút USB Mode 9 và Wi-Fi Mode 5 đều đạt **`0` video drops, `0` discontinuities, `0` audio underrun và `0` audio overrun**.
