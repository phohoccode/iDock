# iDock · Physical Display-Off Mirroring

**Final Research Gate: NO-GO với kiến trúc iDock hiện tại.** Audit đọc iDock 0.2.0 ở HEAD `c7cb068` và upstream `idevice 0.1.68`. Các client dùng được cho media/capture và HID chưa có đường điều khiển nguồn panel kèm readback và restore đã được chứng minh. Nút Power/Lock và brightness không thể làm bằng chứng panel Off. Thiết kế trong bộ tài liệu chỉ được dùng sau feasibility gate. [Kết luận](19-final-research-report.md) · [Handoff](18-ai-implementation-handoff.md).

| File | Phạm vi |
|---|---|
| [README.md](README.md) | Mục lục và loại bằng chứng |
| [01-current-architecture-audit.md](01-current-architecture-audit.md) | Code As-Is và routes video/input |
| [02-ios-display-architecture.md](02-ios-display-architecture.md) | Trạng thái panel, lock, compositor và capture |
| [03-coredevice-protocol-research.md](03-coredevice-protocol-research.md) | RSD, RemoteXPC, DisplayService, HID và ranh giới quyền |
| [04-apple-mirroring-research.md](04-apple-mirroring-research.md) | Apple iPhone Mirroring và scrcpy |
| [05-technical-feasibility-matrix.md](05-technical-feasibility-matrix.md) | So sánh A–E |
| [06-architecture-decisions.md](06-architecture-decisions.md) | 6 quyết định kiến trúc |
| [07-screen-off-session-design.md](07-screen-off-session-design.md) | State machine và provider contract có điều kiện |
| [08-display-restoration-recovery.md](08-display-restoration-recovery.md) | Lifecycle, local override và lỗi offline |
| [09-ui-ux-design.md](09-ui-ux-design.md) | Control Hub, cửa sổ mirror, copy và flags có điều kiện |
| [10-performance-power-analysis.md](10-performance-power-analysis.md) | Phương pháp đo điện, video, input và nhiệt |
| [11-proof-of-concept-plan.md](11-proof-of-concept-plan.md) | 8 bài thử và điểm dừng |
| [12-compatibility-matrix.md](12-compatibility-matrix.md) | Profile iPhone/Windows và tuyến kết nối |
| [13-implementation-roadmap.md](13-implementation-roadmap.md) | Dependency order và feasibility gates |
| [14-implementation-task-specs.md](14-implementation-task-specs.md) | 7 task có acceptance và rollback |
| [15-validation-test-plan.md](15-validation-test-plan.md) | 10 case xác minh và regression |
| [16-risk-register.md](16-risk-register.md) | 12 rủi ro và điều kiện xử lý |
| [17-evidence-and-references.md](17-evidence-and-references.md) | Baseline, upstream, nguồn Apple và test status |
| [18-ai-implementation-handoff.md](18-ai-implementation-handoff.md) | Handoff và prompt dùng lại |
| [19-final-research-report.md](19-final-research-report.md) | Kết luận và fallback |

## Cách đọc kết quả

- **VERIFIED** gắn nguồn và phạm vi cụ thể. Thông số Apple và code client không chứng nhận native display-off trên iPhone 14 Pro.
- **FEASIBLE WITH CONDITIONS** chỉ dùng cho hành vi được phép khi đủ điều kiện. Fallback hiện là chỉnh độ sáng/Auto-Lock thủ công.
- **REQUIRES POC** cần bài xác minh được phép. **UNSUPPORTED** là không có route phù hợp trong phạm vi đã đọc. **UNKNOWN** là thiếu evidence kết luận về behavior.
- **NOT TESTED**, **BLOCKED** và **NOT MEASURED** không được tính là PASS. Audit hoàn thành ở giai đoạn tài liệu. T01/P1 là đầu mối nghiên cứu tiếp nếu có nguồn hợp lệ và được phép dùng thiết bị.
