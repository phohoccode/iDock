# iDock CoreDevice Native Audio

Audit kỹ thuật và blueprint ngày 11/12/2026. Baseline `04bf039a93fa1c50cb5ec62a4be5d8b1f5446f28` trên `main`. Hai file source đã có thay đổi khi audit bắt đầu, và ba file source có diff Wi-Fi so với baseline. Một thao tác Git ngoài phiên audit đã đưa các thay đổi này vào `70eb4aa` trong khi báo cáo đang được hoàn tất. **CONDITIONAL GO** cho PoC sau phê duyệt. Bắt đầu ở T01, tiếp theo A01 với offer mặc định. [Kết luận và 18 câu hỏi](27-final-audit-report.md) · [Checklist phê duyệt](28-implementation-approval-checklist.md).

| # | Tài liệu | # | Tài liệu |
| --- | --- | --- | --- |
| 00 | [Chỉ mục](00-README.md) | 15 | [Đồng bộ A/V](15-av-synchronization-blueprint.md) |
| 01 | [Tóm tắt](01-executive-summary.md) | 16 | [Hiệu năng](16-performance-impact-analysis.md) |
| 02 | [Baseline và sổ bằng chứng](02-current-project-state.md) | 17 | [Risk register](17-regression-risk-register.md) |
| 03 | [Media hiện tại](03-existing-media-architecture-audit.md) | 18 | [PoC A01–A10](18-live-device-poc-plan.md) |
| 04 | [Audio hiện tại](04-existing-audio-infrastructure-audit.md) | 19 | [Chiến lược test](19-testing-strategy.md) |
| 05 | [Giao thức](05-coredevice-audio-protocol-research.md) | 20 | [Benchmark A/B](20-benchmark-methodology.md) |
| 06 | [Bitmask](06-audio-payload-bitmask-analysis.md) | 21 | [Roadmap T01–T17](21-implementation-roadmap.md) |
| 07 | [Nhận diện codec](07-codec-identification-evidence.md) | 22 | [Đồ thị và gates](22-task-dependency-graph.md) |
| 08 | [Ma trận codec](08-codec-feasibility-matrix.md) | 23 | [Acceptance](23-acceptance-criteria.md) |
| 09 | [Thư viện decoder và audio](09-decoder-library-evaluation.md) | 24 | [Quyết định kỹ thuật](24-technical-decision-record.md) |
| 10 | [License và patent](10-licensing-and-patent-audit.md) | 25 | [Câu hỏi và blocker](25-open-questions-and-blockers.md) |
| 11 | [Một EXE](11-single-exe-distribution-audit.md) | 26 | [Handoff cho AI](26-ai-implementation-handoff.md) |
| 12 | [Kiến trúc tích hợp](12-native-audio-engine-architecture.md) | 27 | [Báo cáo cuối](27-final-audit-report.md) |
| 13 | [Luồng và bộ đệm](13-threading-and-buffering-design.md) | 28 | [Phê duyệt](28-implementation-approval-checklist.md) |
| 14 | [WASAPI](14-wasapi-playback-design.md) | 29 | [Kết quả 32-bit Audio Payload Scan](29-audio-payload-32bit-scan-results.md) |

**Phân loại**. `VERIFIED` là dữ liệu gốc hoặc hành vi mã nguồn xác minh trực tiếp trong phạm vi nêu. `DOCUMENTED` là chuẩn, mã upstream hoặc báo cáo lịch sử có nguồn. `INFERRED` là hệ quả có cơ sở. `HYPOTHESIS` là giả thuyết cần thử. `UNKNOWN` là thiếu bằng chứng. `BLOCKED` là thiếu điều kiện hoặc quyền để qua gate. **Probable** mô tả độ tin cậy cao của giả thuyết AAC-ELD, vẫn mang nhãn `HYPOTHESIS` ở phạm vi iDock. Mã E01–E18, locator và bước xác minh nằm ở [02](02-current-project-state.md#sổ-bằng-chứng). Ngưỡng trong blueprint là mục tiêu đề xuất. `PASS` lịch sử và phép kiểm mới có phạm vi riêng.
