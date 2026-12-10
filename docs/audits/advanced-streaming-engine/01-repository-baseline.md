# 01 — Repository baseline

Ngày khảo sát 2026-12-10 (Asia/Saigon). HEAD c7cb068dd86273c15f833cf821f55faf7e0a2ae4, nhánh main theo origin/main, workspace 0.2.0, Windows 11 Home build 26300, target x86_64-pc-windows-gnu. Toolchain đã có 1.100.1 GNU theo [rust-toolchain.toml](../../../rust-toolchain.toml). Baseline chức năng là working tree đã đọc tại thời điểm khảo sát. HEAD không đại diện cho các file chưa commit. Các thay đổi ngoài audit bao gồm Cargo, Rust, CI/release, installer, fixtures, tài liệu và scripts. Tải lại working tree cho thấy các thay đổi song song trong Production Readiness, gồm registry/manifest, Hub, decoder và hotswap. Hai snapshot cuối có cùng SHA-256 cho 120 path đã sửa hoặc chưa track ngoài audit; git diff --check exit 0.

| Layer | Phiên bản pin hoặc phạm vi |
|---|---|
| Transport | idevice 0.1.68, provenance commit d32c8189c51c2789496b0768039419c3705498c3, Tokio 1.54.1 |
| AirPlay | shairplay 0.13.0, provenance commit 6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2 |
| Decode | Windows bindings 0.58.0/0.54.0, Media Foundation từ hệ thống, zune-jpeg 0.4.21 trực tiếp |
| Display | wgpu 24.0.5, winit 0.30.13, egui 0.31.1 |
| Audio | CPAL 0.15.3 trực tiếp, Symphonia 0.6.1 và Rubato 3.0.0 transitively |

Nguồn phiên bản [workspace](../../../Cargo.toml), [lockfile](../../../Cargo.lock), [evidence](26-evidence-and-references.md#e01).

| Hạng mục Production Readiness | Thực tế quan sát |
|---|---|
| T01–T05 | Native fixtures/strict schema, toolchain/CI, SBOM/notice workflow, dynamic System32 WMF, typed decoder và geometry đã có trong cây làm việc. Kiểm thử full workspace gặp lỗi biên dịch trong phiên audit. |
| T06–T08 | CapabilityRegistry, CLI/Hub preflight, same-device recovery budget và route riêng theo session mode có code. Kết quả physical/clean Windows còn thiếu. |
| T09–T12 | Phân phối vẫn HOLD trong approval manifest. GPU probe/renderer fallback, phân loại lỗi, bộ đếm stage và harness đã xuất hiện một phần. Chưa gán trạng thái hoàn thành theo task. |
| T13–T14 | Evidence nghiệm thu cuối, kiểm thử máy sạch và iPhone vẫn phải bổ sung. |

Kế thừa [baseline cũ](../production-readiness/01-repository-baseline.md), [dependency](../production-readiness/03-dependency-inventory.md), [decoder](../production-readiness/06-video-decoder-research.md), [capability](../production-readiness/05-capability-detection-architecture.md), [performance](../production-readiness/15-performance-impact-analysis.md), [ADR](../production-readiness/17-architecture-decisions.md), [roadmap](../production-readiness/19-implementation-roadmap.md), [release gate](../production-readiness/18-production-release-gates.md), [handoff](../production-readiness/24-ai-implementation-handoff.md).

Đính chính phạm vi codec. Builder upstream cũng có descriptor AVC trong offer, cùng HEVC và ladder cố định. CoreDevice trong iDock hiện chỉ có đường depacketize/decode HEVC. Khả năng nhận AVC thực tế và quyền điều chỉnh encoder vẫn UNKNOWN. Mở rộng capability registry và TelemetryTracker hiện có. Lỗi compile, codec clean Windows và các release gate cũ vẫn do Production Readiness theo dõi. [Bằng chứng builder](26-evidence-and-references.md#r02).

Các phép đo cũ ghi trong [baseline](../../perf/baseline.md) gồm CLI startup và fixture codec kích thước nhỏ. Đo fixture kết hợp khởi tạo/giải mã; kết quả phụ thuộc binary, driver và test runner. E2E, 90/120 native và audio continuity NOT TESTED. Xem [test log](26-evidence-and-references.md#e03).

