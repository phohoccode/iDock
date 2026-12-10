# iDock — Advanced Streaming Engine Audit

Audit kiến trúc + blueprint, snapshot Windows ngày 2026-12-10. Có cơ hội giảm overhead tại máy nhận và thay đổi policy theo capability. Chưa có cơ sở triển khai 90/120 FPS native hay điều chỉnh encoder CoreDevice/AirPlay. AirPlay playback là audio candidate gần nhất, cần lab và bản phân phối đã phê duyệt. Bắt đầu với [T01](23-implementation-task-specs.md#t01) ở phase triển khai riêng.

| Feature | Research gate | Điều kiện |
|---|---|---|
| Ultra-Low Latency | CONDITIONAL GO | P01/P02, baseline P95/P99, ordered HID/codec integrity |
| Adaptive Video Quality | CONDITIONAL GO | Host-scope tự thích ứng; P04/P05 để thêm source control WDA. CoreDevice/AirPlay runtime control chưa kết luận. |
| Native 90/120 FPS | INCONCLUSIVE | P06 real source và P07 unique desktop present chung tuple |
| Real-Time Audio | CONDITIONAL GO | AirPlay PCM P08/P09 và compliance; A/V sync P10. CoreDevice audio chưa kết luận; WDA route không có audio. |

Phát hiện ưu tiên cao gồm timestamp AirPlay synthetic và present counter ([S01](25-risk-register.md#s01), [S03](25-risk-register.md#s03)), compressed reference loss và input ordering ([S02](25-risk-register.md#s02), [S05](25-risk-register.md#s05)), source controls unknown ([S08](25-risk-register.md#s08)), và HOLD kế thừa ([S21](25-risk-register.md#s21)). Chưa đo hiệu năng E2E, native FPS, audio hoặc A/V hardware trong đợt audit. [Kết quả kiểm thử và giới hạn](26-evidence-and-references.md#e03).

## Thứ tự đọc

[Executive](00-executive-summary.md) → [Baseline](01-repository-baseline.md) → [As-is](02-current-streaming-architecture.md) → [Findings](25-risk-register.md) → [ADR](20-architecture-decisions.md) → [Roadmap](22-implementation-roadmap.md) → [Tasks](23-implementation-task-specs.md) → [Test plan](24-validation-test-plan.md) → [Handoff](27-ai-implementation-handoff.md). Xem [Production Readiness](../production-readiness/README.md) cho các điều kiện build/installer/codec/release.

## Document index

| Tài liệu | Mục đích |
|---|---|
| [README](README.md) | Index và điểm bắt đầu |
| [00-executive-summary](00-executive-summary.md) | Kết luận và mức khả thi |
| [01-repository-baseline](01-repository-baseline.md) | Working tree và Production Readiness |
| [02-current-streaming-architecture](02-current-streaming-architecture.md) | Pipeline thực tế |
| [03-end-to-end-latency-analysis](03-end-to-end-latency-analysis.md) | Latency budget và clocks |
| [04-low-latency-mode-research](04-low-latency-mode-research.md) | Queue/decoder/input |
| [05-adaptive-video-quality-research](05-adaptive-video-quality-research.md) | Capability và controller |
| [06-native-high-fps-research](06-native-high-fps-research.md) | Native và host FPS |
| [07-audio-streaming-research](07-audio-streaming-research.md) | Nguồn audio/endpoint |
| [08-audio-video-synchronization](08-audio-video-synchronization.md) | A/V clocks |
| [09-transport-network-analysis](09-transport-network-analysis.md) | USB/Wi-Fi/AirPlay/WDA |
| [10-decoder-gpu-optimization](10-decoder-gpu-optimization.md) | WMF/D3D11/wgpu |
| [11-cpu-memory-optimization](11-cpu-memory-optimization.md) | CPU, GPU và memory |
| [12-unified-streaming-engine-design](12-unified-streaming-engine-design.md) | Ownership, interfaces, state |
| [13-streaming-profiles-ui-ux](13-streaming-profiles-ui-ux.md) | Profiles và capability UX |
| [14-streaming-diagnostics-design](14-streaming-diagnostics-design.md) | Overlay và privacy |
| [15-benchmark-methodology](15-benchmark-methodology.md) | Methodology |
| [16-proof-of-concept-plan](16-proof-of-concept-plan.md) | 11 PoC |
| [17-compatibility-matrix](17-compatibility-matrix.md) | Hardware/backend matrix |
| [18-failure-recovery-design](18-failure-recovery-design.md) | Faults và recovery |
| [19-security-licensing-audit](19-security-licensing-audit.md) | Security/supply/license |
| [20-architecture-decisions](20-architecture-decisions.md) | 14 ADR |
| [21-performance-targets-release-gates](21-performance-targets-release-gates.md) | 8 performance gates |
| [22-implementation-roadmap](22-implementation-roadmap.md) | Task dependency graph |
| [23-implementation-task-specs](23-implementation-task-specs.md) | 15 task specs |
| [24-validation-test-plan](24-validation-test-plan.md) | 20 validation cases |
| [25-risk-register](25-risk-register.md) | 26 findings |
| [26-evidence-and-references](26-evidence-and-references.md) | Source, runs, references |
| [27-ai-implementation-handoff](27-ai-implementation-handoff.md) | Engineer handoff |
| [28-final-audit-report](28-final-audit-report.md) | Báo cáo cuối |

