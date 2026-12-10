# 19 · Kết luận nghiên cứu

## Final Research Gate · NO-GO

**Tắt nguồn màn hình vật lý và vẫn giữ iOS đang làm việc, HEVC cập nhật và native HID hoạt động chưa triển khai được với backend hiện tại.** iDock có luồng yêu cầu mở DisplayService và gửi input trong phạm vi được iOS chấp nhận. Code và upstream pinned không cung cấp thao tác đặt trạng thái panel, nguồn đọc lại trạng thái Off có nghĩa vật lý, hợp đồng chống đánh thức khi input, hoặc khôi phục an toàn khi mất cả kênh USB/Wi-Fi. Kết luận áp dụng code đã audit và các API có bằng chứng. Khả năng ngoài phạm vi trên vẫn chưa xác định. [Source audit](01-current-architecture-audit.md) · [Protocol evidence](03-coredevice-protocol-research.md).

| Câu hỏi | Kết quả |
|---|---|
| Thao tác Lock có đạt mục tiêu? | Không có chứng cứ. CoreDevice mô phỏng Power/Lock, WDA gửi lệnh khóa. Apple mô tả side button khóa iPhone, có thể hiện AOD. Trạng thái video/HID sau lock trong lab chưa đo. |
| Apple iPhone Mirroring chứng minh gì? | Apple có phiên tương tác được ủy quyền trên Mac trong khi iPhone khóa tại chỗ và user có thể kết thúc. Tài liệu không khẳng định panel power state ở mọi trạng thái, không công bố codec/endpoint tương đương cho iDock Windows. [R01](17-evidence-and-references.md#r01) |
| DisplayService có độc lập với loại màn hình? | iDock nhận HEVC qua media session và chọn logical display. Có thể quan sát frame và input bình thường trên những máy đủ điều kiện nhưng sự độc lập khỏi physical power **UNKNOWN** khi chưa thử trên iPhone. |
| HID có cần màn hình On? | Upstream mô tả authentication gate phụ thuộc phiên media active. Điều kiện panel On riêng và wake behavior khi media còn active **UNKNOWN**. Gửi XPC thành công không đủ chứng minh thao tác đến app. |
| Có restore an toàn sau crash? | Backend hiện tại không có restore panel. Một mode mới cần readback, authority, timeout/expiry và local override thật. Host không gửi được lệnh khi mất link, Windows sleep hoặc tiến trình đã chết. |
| Fallback nào phù hợp? | Giảm độ sáng **thủ công** qua Control Center hoặc Settings. Có thể chọn Auto-Lock dài hơn nếu phù hợp và trả lại sau phiên. Đây là thay đổi luminance/timer, không thực hiện panel off hoặc bảo đảm không khóa. |
| Có số liệu pin/FPS không? | **NOT MEASURED**. Kế hoạch tách thiết bị/panel, capture, decode/present và input end-to-end. [Perf](10-performance-power-analysis.md) |

## Điều kiện cho lần xem xét tiếp theo

T01/P1 yêu cầu capability có nguồn hợp lệ, quyền dùng trên profile cụ thể, readback panel, restore/expiry và owner consent trên iPhone 14 Pro. Nếu không có, dừng ở báo cáo và fallback manual. Nếu có, thực hiện P2 với restore ngắn an toàn, kiểm frame và HID, no-wake/local wake, recovery, hot swap và soak. [8 PoC](11-proof-of-concept-plan.md) · [Conditional tasks](14-implementation-task-specs.md).

Audit chỉ tạo 20 tài liệu trong thư mục này. Không có PoC trên thiết bị, thay đổi runtime, dependency hoặc publish do audit thực hiện. Code phân phối, UI, tests và kế hoạch production readiness tồn tại trong workspace là phần riêng. [Danh mục](README.md) · [Handoff](18-ai-implementation-handoff.md).
