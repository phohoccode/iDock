# 18 · AI Implementation Handoff

**Trạng thái lúc bàn giao là NO-GO cho Physical Display-Off trên kiến trúc đang có.** Chỉ T01 nghiên cứu có thể tiếp tục khi có evidence/cấp quyền mới, T02 đo normal baseline khi chủ thiết bị cho phép. Ý tưởng T03–T07 không phải backlog được tự động triển khai. Fallback manual có thể giao thành task riêng với nhãn giảm độ sáng hoặc giữ màn hình sáng lâu hơn.

## Context

Workspace iDock 0.2.0, baseline `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`. CoreDevice Zero-WDA qua USB/Wi-Fi, RSD và RemoteXPC, RTP HEVC đến WMF NV12 và wgpu Windows, Universal HID/Indigo native. WDA dùng MJPEG + signed runner, AirPlay chỉ xem. Existing Lock action không cung cấp panel power. Audit đọc working tree có thay đổi liên quan native media tests/CI/toolchain ngoài đề tài, giữ mọi thay đổi từ các công việc khác. Làm lại `git status` và xem delta liên quan trước khi bắt đầu. [Baseline](01-current-architecture-audit.md).

## Reading order

1. [Final report](19-final-research-report.md) → [current architecture](01-current-architecture-audit.md) → [state taxonomy](02-ios-display-architecture.md) → [CoreDevice source](03-coredevice-protocol-research.md) → [Apple comparison](04-apple-mirroring-research.md).
2. [Feasibility](05-technical-feasibility-matrix.md) → [risk register](16-risk-register.md) → [source index](17-evidence-and-references.md) → [ADRs](06-architecture-decisions.md).
3. [PoC](11-proof-of-concept-plan.md) → [compatibility](12-compatibility-matrix.md) → [roadmap](13-implementation-roadmap.md) → [tasks](14-implementation-task-specs.md) → [validation](15-validation-test-plan.md).
4. Chỉ đọc conditional implementation specs để lập kế hoạch sau gate. [Session/ownership](07-screen-off-session-design.md) · [recovery](08-display-restoration-recovery.md) · [UX](09-ui-ux-design.md) · [power/perf](10-performance-power-analysis.md).

## Execution và checkpoints

- **C0** đối chiếu repo và evidence, tiếp tục T01, xác nhận có API documented/được cấp quyền cho physical panel Off/readback/restore. Absence hoặc Unknown → nói rõ lý do, dừng ở NO-GO. User có thể yêu cầu hướng dẫn manual.
- **C1** cấp phép riêng để dùng iPhone 14 Pro cho P1 live và baseline T02, consent cho mutation thật chỉ sau P1 và khi local safe recovery đã thử. Setup đã có: lấy allowlisted facts. Không tự thay thiết bị, quyền hay pairing. Xác minh P2–P6 evidence thực rồi mới đề xuất tích hợp.
- **C2** dùng provider scope đã được duyệt, T03 → T04/T05. Giữ normal mirror, crop/NV12/HEVC, control latency, existing Lock mappings, GUI palette và account/local takeover. No source rewrite. Không tăng retry vô hạn hoặc giả wake permissions.
- **C3/C4** T07 P7/P8 và regression trên profile tham gia, T06 controls/flags khi qualified. Stable CI, threshold từ đo thật, UI không báo Off nếu state Unknown hoặc chỉ đen/dim. Release authorization riêng. 
- **Definition of Done** — mỗi task có scope version, test evidence hoặc blocker, explicit consent, error/recovery typed and tested, không rơi vào locked unsafe state, không lộ dữ liệu, không regress ordinary mirror. Physical Off cần proof phần cứng và output mới, native input effect, no wake trong scope, restore và same-peer continuity theo contract. Độ ổn định đo trên artifact exact.

## Prompt chuyển giao

> Tiếp nhận iDock từ `docs/audits/screen-off-mirroring/18-ai-implementation-handoff.md`. Đọc theo thứ tự trong tài liệu và xác nhận ref, Cargo.lock cùng những chỉnh sửa đang có. Quyết định hiện tại là NO-GO cho Physical Display-Off với CoreDevice/AirPlay/WDA hiện có. Nếu người dùng cung cấp bằng chứng capability được phép mới, bắt đầu T01/P1 và lập hồ sơ điều kiện tắt, readback và khôi phục trên đúng iOS build. Không thử opcode/command chưa xác minh, không dùng Lock, độ sáng 0 hoặc màn đen để tuyên bố Off, không vượt qua cơ chế xác thực hoặc thay cấu hình thiết bị khi chưa được phép. Trước P2 phải có khôi phục an toàn tại chỗ. Giữ pipeline HEVC/Native HID, UI và dữ liệu user. Chỉ triển khai task sau khi qua checkpoint và có phạm vi triển khai rõ. Ghi kết quả thực nghiệm riêng với inference, giữ Unknown/Blocked khi thiếu nguồn. Không tự commit, push, release hay đóng gói dependency mới. Nếu gate chưa mở, bàn giao kết quả chứng cứ và hướng dẫn giảm sáng thủ công.
