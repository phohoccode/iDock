# 27 — AI implementation handoff

## Context and boundaries

iDock v0.2.0, main, HEAD c7cb068dd86273c15f833cf821f55faf7e0a2ae4, Rust 1.100.1 GNU. Workspace source/deps/CI/docs đang thay đổi đồng thời với công việc Production Readiness. Giữ changes người dùng và xác nhận HEAD/working tree/test lại trước edit. Existing route: CoreDevice USB/Wi-Fi through idevice + WMF HEVC + HID, AirPlay receiver through shairplay + WMF AVC/HEVC (audio silent handler), WDA HTTP JPEG + W3C, GPU wgpu/winit ring latest và Hub bằng egui. Reuse registry, preflight, hotswap, RecoveryBudget, TelemetryTracker, VideoSource và existing window. [Baseline](01-repository-baseline.md), [As-is](02-current-streaming-architecture.md).

## Reading order

1. [README](README.md), [baseline](01-repository-baseline.md), [as-is](02-current-streaming-architecture.md), [evidence](26-evidence-and-references.md).
2. [Findings](25-risk-register.md) và [accepted/pending ADRs](20-architecture-decisions.md), [unified design](12-unified-streaming-engine-design.md).
3. [Roadmap DAG](22-implementation-roadmap.md), [task specs](23-implementation-task-specs.md), [validation](24-validation-test-plan.md), [gates](21-performance-targets-release-gates.md).
4. [Bench](15-benchmark-methodology.md), [PoCs](16-proof-of-concept-plan.md), [matrix](17-compatibility-matrix.md), xem feature research trước task của nhánh đó.
5. [Production Readiness handoff](../production-readiness/24-ai-implementation-handoff.md), [gates](../production-readiness/18-production-release-gates.md), [compliance](19-security-licensing-audit.md).

ACCEPTED A01/A03/A07/A13 cho instrumentation semantics, WMF baseline, truthful FPS và diagnostics. PENDING POC A04/A06/A08/A09/A11. PROPOSED A02/A05/A10/A12/A14. S21 legal hold được chuyển tiếp nguyên trạng.

## First executable task and dependency DAG

**T01 — Stage metrics and baseline.** Mở telemetry.rs, video.rs, bridge video sources và GpuRenderer::render (Result Ok chưa đồng nghĩa new frame submit). Thêm monotonic marks/identity/outcomes có schema, theo dõi p95 off hot path, không đổi decoder. Existing tests rồi fixture/synthetic, ghi đúng NOT TESTED nếu chưa có optical lab. Revise budget với baseline thực trước T03/T05.

T01→T02; T02→T03/T04/T05/T07/T10/T13; T03+T05→T06/T09; T03+T07→T08; T10→T11; T02+T11→T12; T03–T05→T14; T13+T14→T15. Optional qualification edges vào profile/cert decisions, không buộc implement optional lane để giữ baseline. [Roadmap](22-implementation-roadmap.md).

| Quyền tiến hành | Tasks và evidence |
|---|---|
| Bắt đầu ngay khi phase code được giao | T01, legal/evidence review phần đọc của T15. |
| Sau dependency code | T02–T05, T07 read-only, T08 host-only, T13 diagnostics/settings shell, T14 baseline. T04/T14 cần physical sign-off. |
| PoC prerequisite | T06 async/D3D interop; T07/T08 source controls; T09 native; T10 evidence discovery for audio; T11 playback gate; T12 shared-clock sync. |
| Cần iPhone/monitor/endpoint thật | P01/P04/P06/P07/P08/P09/P10/P11 cho claims liên quan, clean Windows VM/physical cho prior gates. |
| Cần protocol/legal evidence | CoreDevice/AirPlay runtime source controls, >60 source, CoreDevice audio payload, AirPlay shared timing, distribution HOLD. WDA audio unavailable theo đường hiện giờ. |

## Validation checkpoints and completion

Chạy frozen workspace/strict fixture kèm logs per lane, input regression, performance baseline/AB và physical/clean Windows. Dừng sau P01 để chốt time/measurement schema và numeric margin, P04 để chốt supported knobs, P06+P07 để chứng minh native, P08/P10 để phê duyệt source/clock, và trước promotion để xem distribution. Definition of done: task acceptance đạt, rollback verified, no known regressions vượt budget, status/evidence cập nhật, pending case vẫn flag off. Chỉ dùng thiết bị đã cấp quyền và owned stimuli. Thiếu evidence báo BLOCKED/NOT TESTED.

## Ready-to-use implementation prompt

> Thực hiện T01 trước theo docs/audits/advanced-streaming-engine/23-implementation-task-specs.md. Đọc tài liệu theo thứ tự trong 27-ai-implementation-handoff.md. Kiểm tra HEAD/branch/working tree, source drift, công việc Production Readiness và kết quả test trên snapshot hiện tại. Giữ nguyên những thay đổi người dùng. Đối chiếu các entry points và model hiện có, tái sử dụng TelemetryTracker, VideoSource, hotswap, CapabilityRegistry, WMF và winit/wgpu. Theo DAG chỉ làm task được giao khi prerequisites đủ. Không rewrite GUI hoặc protocol, không sử dụng lệnh private chưa xác minh, không tăng latency/chất lượng regress ngoài budget, không giả native FPS hoặc test PASS. Không thêm dependency khi chưa có ADR và review phân phối; không tự ý commit, push, release. Chạy test sau từng nhóm và giữ output chứng minh stage claims. Dừng ở checkpoint yêu cầu physical iPhone, clean Windows, clock/codec proof, baseline hoặc legal. Nếu thiếu điều kiện ghi rõ trạng thái và giữ feature flag tắt. Báo test commands, số kết quả, build/topology, evidence và thay đổi theo task IDs. Chỉ nghiên cứu lại khi baseline code đổi hoặc source evidence hết áp dụng.

