# 24 · AI Implementation Handoff

## Project context

iDock 0.2.0 là workspace Rust tám crate, Windows x64 GNU active, một GUI/CLI/TUI executable, CoreDevice RTP HEVC + HID qua USB/Wi-Fi, WDA/MJPEG compatibility, AirPlay chỉ xem, wgpu renderer, Doctor 8 lớp và Inno release. Reference HEAD `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`. Khởi đầu audit ở `15c49fc35490e095c718a5bc0f367262be1981d9`, 10 file chưa commit gồm manifest/lock, GUI/WMF và screenshot đã được đưa vào HEAD mới mà hash giống hệt. README cũng cập nhật. Trước mỗi task kiểm lại Git và giữ toàn bộ user changes nếu mới phát sinh. Tag `v0.2.0` là bản lịch sử khác HEAD.

Giữ Control Hub hiện tại, UI tiếng Việt và design Lucide, tùy chọn CLI/TUI và WDA/demo, crop/stride NV12 và orientation, CoreDevice native latency và USB↔Wi-Fi, cửa sổ nổi và pairing on-disk migration, keep-user-data installer and portable workflow. Các giới hạn hiện tại gồm audio chưa nối, HID ASCII/clipboard stub, real-device support và hardware decode chưa đo. [Baseline](01-repository-baseline.md).

## Quy tắc triển khai

- Mở rộng crate/trait/provider hiện có. Giữ cơ chế và dữ liệu tương thích cũ. Không rewrite GUI, đổi giao thức Apple tùy ý hoặc dựng probe/diagnostics trùng lặp.
- Giữ media quality, crop/range/PTS và measured latency budgets. Không biến lỗi có capability thành skip/PASS. Nhà phát triển phải chứng minh actual decoding và exact device recovery. Không đề xuất tăng performance bằng chất lượng kém hơn nếu user chưa chấp thuận.
- Không tự commit, push, tag, cài runtime/codec hoặc phát hành. New dependency chỉ sau review version/features/licenses/runtime/security/size và owner chấp thuận cho task. Không triển khai ADR Pending. OS/driver/Store actions phải có consent đúng scope.
- T01 sửa test architecture, không hạ coverage. T03 licensing rejection chặn phân phối. T04 stop nếu chưa có clean VM proof. T14 publish checkpoint riêng, chỉ dùng manual dispatch với target version rõ.

## Reading order và execution

1. [Executive summary](00-executive-summary.md) → [baseline](01-repository-baseline.md) → [RCA](02-root-cause-analysis.md) → [evidence](23-evidence-and-references.md) → [risk register](22-risk-register.md).
2. [ADRs](17-architecture-decisions.md) → [roadmap](19-implementation-roadmap.md) → [task specs](20-implementation-task-specs.md) → [validation](21-validation-test-plan.md) → [release gates](18-production-release-gates.md). Đọc các design tương ứng trước khi bắt đầu từng task.
3. C0: bắt đầu T01, có thể triển khai T02/T03 song song khi được yêu cầu. Đo baseline T12 sớm. C1: T04 PoC + T05 native validation, xác nhận scope trên Windows sạch. C2: T06 → T07 → T08, strict codec và physical device. C3: T10 → T11 và T13 theo dependencies, owner license/signing adjudication. C4: T14 G01–G10 và manual approval. T09 là PoC pending, chỉ khởi động khi có authorization và prerequisite thực sự.
4. Đọc các mode-specific docs: [detection](05-capability-detection-architecture.md), [decoder](06-video-decoder-research.md), [recovery](13-error-recovery-design.md), [distribution](09-installer-distribution-audit.md), [CI](11-cicd-architecture.md), [security](16-security-licensing-audit.md), [compatibility](12-windows-compatibility-matrix.md).

## Definition of Done

- Task scope and code paths meet spec. Related F/ADR/V/G links point to updated design and evidence. Build locked, required feature tests PASS in the required lanes, and every skip has a recorded reason.
- Guard compatibility of normal entrypoints and user configs. No material regression in performance or media quality against real baseline. Re-run smoke and review unsafe and security/license implications. Exactly documented manual checks with evidence or clearly scoped blocker.
- Physical evidence for advertised hardware/codec/USB/Wi-Fi functionality, clean Windows evidence for supported installer and limited modes, verified provenance for artifact. Approved gates belong to exact source/artifact, no hidden fallback policy or extra feature.
- All facts in report have status and next owner when needed. Finish task only after requested outcomes verified, update technical docs within implementation scope.

## Prompt dùng ngay

> Bạn là Rust Engineer tiếp nhận iDock 0.2.0. Đọc `docs/audits/production-readiness/24-ai-implementation-handoff.md` và follow reading order ở đó. Xác nhận HEAD thực tế, so với baseline c7cb068 và bảo toàn mọi thay đổi mới của người dùng. Kiểm tra findings/ADR tại các symbol liên quan trước khi chỉnh. Không audit lại các mệnh đề đã chốt nếu code và bằng chứng không thay đổi. Bắt đầu T01 trong `20-implementation-task-specs.md`, theo dependency graph để thực hiện các task tiếp theo chỉ trong phạm vi người dùng cho phép. Không kéo dependency mới trước review, không rewrite, giữ Rust/GNU/UI hiện có, không thay protocol/bundling hoặc chất lượng ngoài quyết định đã được phê duyệt. Không bỏ lỗi để đạt PASS. Chạy các case V phù hợp và build/test theo từng nhóm. Ghi exact ref, target, pass/fail/skip/unknown và nguồn chứng cứ. Dừng ở C0–C4 khi thiếu quyền hoặc thiết bị, Windows sạch, benchmark, legal/signing hay manual validation cần thiết. Không thực hiện ADR Pending. Không tự commit, push, tạo tag, cài thành phần hệ thống hoặc phát hành. Chốt từng task bằng acceptance criteria, tác động regression và bằng chứng, kèm các mục chưa hoàn thành thay vì báo PASS giả.
