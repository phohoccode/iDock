# iDock · Production Readiness Implementation Tracking

Thư mục này theo dõi toàn bộ quá trình triển khai **Production Readiness Blueprint** dựa trên bộ tài liệu audit tại `docs/audits/production-readiness/` (không ghi đè tài liệu audit gốc).

## Baseline Verification

- **Git HEAD:** `c7cb068dd86273c15f833cf821f55faf7e0a2ae4` (khớp exact baseline `c7cb068`)
- **Branch:** `main`
- **Working tree ban đầu:** Sạch đối với tracked files; chỉ có thư mục untracked `docs/audits/`
- **Host environment (Dev machine):**
  - OS: Windows x64
  - Rust: `rustc 1.100.1 (20ddd0171 2026-11-25)` (`x86_64-pc-windows-gnu`)
  - Cargo: `cargo 1.100.1 (3acc79c0c 2026-11-05)`
  - MinGW GCC: `gcc.exe 16.2.0` (`x86_64-posix-seh-rev1`), `GNU windres 2.47.20260726`, `objdump.exe`
  - External tools not installed locally: `iscc` (Inno Setup), `ffmpeg`

## Files in this directory

| File | Mục đích |
|---|---|
| [README.md](README.md) | Tổng quan baseline và chỉ mục tài liệu triển khai |
| [IMPLEMENTATION_PROGRESS.md](IMPLEMENTATION_PROGRESS.md) | Trạng thái chi tiết từng task T01–T14, acceptance criteria, kết quả build/test |
| [VALIDATION_RESULTS.md](VALIDATION_RESULTS.md) | Kết quả thực thi các validation cases V01–V16 và Production Release Gates G01–G10 |
| [IMPLEMENTATION_DECISIONS.md](IMPLEMENTATION_DECISIONS.md) | Các quyết định kỹ thuật, PoC kết quả và đối chiếu ADR-01..ADR-10 |
| [BLOCKERS.md](BLOCKERS.md) | Danh sách các blocker môi trường, pháp lý, ký số, phần cứng và checkpoint cần owner quyết định |
| [REGRESSION_REPORT.md](REGRESSION_REPORT.md) | Theo dõi regression build, test, PE imports, tương thích CLI/GUI/TUI và hiệu năng |
| [CI_TOOLCHAIN_RECOVERY.md](CI_TOOLCHAIN_RECOVERY.md) | Nguyên nhân lỗi rustfmt trên runner, cấu hình đã sửa và kết quả kiểm chứng |
