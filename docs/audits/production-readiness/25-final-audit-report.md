# 25 · Báo cáo kiểm toán cuối cùng

## Quyết định phát hành

**Chưa đủ điều kiện production.** Build và tests thư viện local PASS trên Windows 11 GNU có HEVC Extension. Điều đó không xác nhận clean install hay native video decode. Các gate cần physical iPhone, clean Windows, quyền phân phối và signed release vẫn mở. Public build job lịch sử fail trước publish. Không chấm điểm chung vì mỗi gate có điều kiện kiểm chứng riêng. [E02](23-evidence-and-references.md#e02) · [E04](23-evidence-and-references.md#e04) · [Gates](18-production-release-gates.md).

| # | Nội dung | Kết quả |
|---|---|---|
| 1 | Kiến trúc | Tám crate, GUI/CLI/TUI chung EXE, CoreDevice HEVC + HID, WDA MJPEG, AirPlay chỉ xem, wgpu và Doctor. [01](01-repository-baseline.md) |
| 2 | HEVC RCA | Test `#[cfg(windows)]` hard-requires transform. Error collapses enum/activation. Runner exact package state UNKNOWN. [02](02-root-cause-analysis.md) |
| 3 | Dependency ngầm | WMF eager import, native C/toolchain, UCRT/D3DCompiler, local font paths, Apple/AMFI/DDI/TSS và registry/cache behavior. [03](03-dependency-inventory.md) |
| 4 | Bắt buộc | Loader OS/runtime đúng target, renderer nếu mở GUI, Apple device setup và MFT phù hợp theo mode. [03](03-dependency-inventory.md) |
| 5 | Tùy chọn | HEVC theo backend, GPU acceleration theo driver, WDA input/pasteboard, LAN/AirPlay, Info flows. [05](05-capability-detection-architecture.md) |
| 6 | Bundling | EXE và assets hợp lệ với notices/signature. Rust/C bundles theo license. HEVC/Apple system binaries để vendor cung cấp. [16](16-security-licensing-audit.md) |
| 7 | User setup | Trust/Developer Mode, Apple Devices, paired Wi-Fi, DDI sạch, Store HEVC/MFP nếu thiếu, signed WDA nếu dùng. [07](07-dependency-management-design.md) |
| 8 | Dev environment | 1.82 không khớp manifests. Local GNU 1.100.1 PASS, cần pin công cụ/resources/lock. MSVC unverified. [04](04-environment-independence.md) |
| 9 | Windows matrix | N/no MF và máy thiếu HEVC là đối chứng bắt buộc nếu công bố hỗ trợ. Nhánh Windows 10 cần chốt SKU/servicing. [12](12-windows-compatibility-matrix.md) |
| 10 | CI/CD | Floating refs, broad permissions, version/tag before gate. Manual dispatch giữ lại, immutable candidate và signing/publish tách. [11](11-cicd-architecture.md) |
| 11 | Installer | Per-user có override admin, PATH ownership/upgrade thiếu evidence, no signatures/notice gate. Keep installer/signed portable artifacts qua clean smoke. [09](09-installer-distribution-audit.md) |
| 12 | Testing | 14 PASS + 1 ignored mỗi profile local, native chỉ init, không fixture. Cần strict lane và named skip chỉ đúng capability. [10](10-testing-architecture.md) |
| 13 | Security | Kiểm FFI lifetime và video bounds, identity check, data sharing/privacy, firewall và source integrity. OSV six packages matched. [16](16-security-licensing-audit.md) |
| 14 | Licensing | Shairplay LGPL, FairPlay provenance, DDI/codec rights, Rust font licenses. No automatic acceptance. [16](16-security-licensing-audit.md) |
| 15 | Target architecture | Registry + shared decoder capability, shared planner, one source/stream per session, typed recovery, progressive setup. [05](05-capability-detection-architecture.md) · [13](13-error-recovery-design.md) |
| 16 | ADRs | Native WMF first, system-managed deps, portable/strict lab, manual CI, per-user installer. Lazy MF boundary, async decoder/bundle pending PoC. [17](17-architecture-decisions.md) |
| 17 | Tasks | T01–T14 có file/symbol, dependencies, tests, acceptance criteria/rollback. [20](20-implementation-task-specs.md) |
| 18 | Critical path | T01/T02 → T04/T05 → T06 → T07/T08 → T14. T03 licensing/supply → T13 → T14 chạy song song. T12 baseline sớm. [19](19-implementation-roadmap.md) |
| 19 | PoC | MF absent startup, transform selection/fallback/profile/colors, graphics adapter/device-lost, signed per-user lifecycle, bundled software decode only pending business decision. [06](06-video-decoder-research.md) |
| 20 | Residual | Apple protocol/Store/OEM driver/lab variance, scope Win10, FairPlay legal, host graphics and identity race. [22](22-risk-register.md) |
| 21 | Chưa kiểm thử | Physical iPhone/wireless, clean N installer/offline/old GPU/current hosted runner native, strict decode fixtures, MSVC, release signing. Micro startup chỉ đo CLI version. [21](21-validation-test-plan.md) |
| 22 | Owner decisions | Chốt phạm vi Windows, legal AirPlay/DDI và codec/patent, chọn one-EXE/helper sau PoC, signing authority và acceptable known limitations, phê duyệt budgets khi có dữ liệu. [24](24-ai-implementation-handoff.md) |
| 23 | Readiness | Mandatory gates yêu cầu evidence cho đúng artifact revision, nên blocker chưa đóng. Local PASS được ghi nhận tách khỏi claim production. [18](18-production-release-gates.md) |
| 24 | Deliverables | 27 tài liệu, gồm README và 00–25. [Danh sách tài liệu](README.md) |

## Finding và việc tiếp theo

Critical 4 · High 21 · Medium 6 · Low 1 · Informational 0. Bốn Critical là [F01](22-risk-register.md#f01), [F03](22-risk-register.md#f03), [F21](22-risk-register.md#f21), [F25](22-risk-register.md#f25). T01 là task đầu tiên: tách WMF khỏi unit suite mặc định, báo từng stage và kiểm strict hardware fixture theo yêu cầu. [T01](20-implementation-task-specs.md#t01).

Mốc thực thi được bàn giao tại [AI Implementation Handoff](24-ai-implementation-handoff.md). Audit đối chiếu Git HEAD mới và hash 10 file có thay đổi ở đầu. Toàn bộ thay đổi do audit tạo là Markdown trong thư mục này. Các test và benchmark dùng output dành riêng ở thư mục tạm hoặc artifact có sẵn trên máy.
