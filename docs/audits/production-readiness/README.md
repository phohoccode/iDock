# iDock · Production Readiness Audit

Bộ tài liệu kỹ thuật ngày 2026-12-10 cho iDock 0.2.0. Baseline hiện hành `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`, source/lock của 10 file chỉnh sửa đầu audit khớp byte. Kết luận **chưa đủ bằng chứng để phát hành production**. Đọc [tổng quan](00-executive-summary.md) để ra quyết định và [AI Implementation Handoff](24-ai-implementation-handoff.md) để bàn giao.

| File | Nội dung |
|---|---|
| [README.md](README.md) | Mục lục và quy ước |
| [00-executive-summary.md](00-executive-summary.md) | Kết luận và blocker cho chủ dự án |
| [01-repository-baseline.md](01-repository-baseline.md) | Mốc Git, trách nhiệm crate và sơ đồ As-Is |
| [02-root-cause-analysis.md](02-root-cause-analysis.md) | Điều tra lỗi HEVC và độ chắc chắn |
| [03-dependency-inventory.md](03-dependency-inventory.md) | Các lớp dependency và detection |
| [04-environment-independence.md](04-environment-independence.md) | Toolchain, build, resources và path |
| [05-capability-detection-architecture.md](05-capability-detection-architecture.md) | Registry và provider contracts |
| [06-video-decoder-research.md](06-video-decoder-research.md) | Codec pipeline, lựa chọn và PoC |
| [07-dependency-management-design.md](07-dependency-management-design.md) | Lifecycle setup theo tính năng |
| [08-first-launch-ux-design.md](08-first-launch-ux-design.md) | First-launch wireframe và state |
| [09-installer-distribution-audit.md](09-installer-distribution-audit.md) | Installer, signing và artifact manifest |
| [10-testing-architecture.md](10-testing-architecture.md) | Test suites theo capability |
| [11-cicd-architecture.md](11-cicd-architecture.md) | As-Is/To-Be và manual release |
| [12-windows-compatibility-matrix.md](12-windows-compatibility-matrix.md) | Windows/VM/device compatibility |
| [13-error-recovery-design.md](13-error-recovery-design.md) | Recovery state machine |
| [14-diagnostics-design.md](14-diagnostics-design.md) | Mẫu lỗi, report schema, redaction |
| [15-performance-impact-analysis.md](15-performance-impact-analysis.md) | Evidence benchmark và budget |
| [16-security-licensing-audit.md](16-security-licensing-audit.md) | Advisory, license, threat review |
| [17-architecture-decisions.md](17-architecture-decisions.md) | 10 hồ sơ quyết định |
| [18-production-release-gates.md](18-production-release-gates.md) | Bằng chứng bắt buộc trước release |
| [19-implementation-roadmap.md](19-implementation-roadmap.md) | Thứ tự theo phụ thuộc và checkpoints |
| [20-implementation-task-specs.md](20-implementation-task-specs.md) | 14 task đủ điều kiện giao việc |
| [21-validation-test-plan.md](21-validation-test-plan.md) | 16 trường hợp validation |
| [22-risk-register.md](22-risk-register.md) | 32 finding và tồn dư |
| [23-evidence-and-references.md](23-evidence-and-references.md) | Nhật ký kiểm thử, nguồn code và tài liệu chính thức |
| [24-ai-implementation-handoff.md](24-ai-implementation-handoff.md) | Bàn giao và prompt triển khai |
| [25-final-audit-report.md](25-final-audit-report.md) | Báo cáo tổng kết |

## Quy ước bằng chứng

- F là finding trong 22, ADR là quyết định trong 17, T là task trong 20, V là test case trong 21, G là gate trong 18, E/R là nhật ký bằng chứng và reference trong 23.
- VERIFIED gắn với source/code/log cụ thể. INFERRED là hệ quả hợp lý chưa thử trên môi trường đó. HYPOTHESIS cần thử để xác định cơ chế. NOT TESTED là chưa chạy. BLOCKED có phụ thuộc ngoài khả năng audit. NOT APPLICABLE là không thuộc contract đang xét.
- Analysis và target acceptance tách phạm vi. Test init native không xác nhận giải mã thật, green build không đại diện cài đặt Windows sạch. Báo cáo này ghi kết quả đã thực hiện và kế hoạch cần triển khai.
