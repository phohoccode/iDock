# Validation Results (V01–V16 & G01–G10)

> Mọi trạng thái dưới đây chỉ ghi `PASS` khi đã thực thi trực tiếp với bằng chứng đo được trên mã nguồn sau triển khai. Kết quả máy phát triển KHÔNG được dùng để thay thế Clean Windows VM, Physical iPhone, Code Signing Authority hay Legal Sign-off.

## Validation Cases (V01–V16)

| ID | Scope | Status | Evidence / Notes |
|---|---|---|---|
| V01 | Locked GNU build, fmt/clippy, portable unit+integration | **PARTIAL PASS** | Local GNU `1.100.1` `--locked` debug/release build + 26 workspace lib tests + 4 CLI tests + 2 portable `native_media` tests **PASS** (0 warnings). `rustfmt`/`clippy` chưa cài trên dev host (đã khóa bắt buộc trong `ci.yml`). Hosted CI run chưa kích hoạt (không tự push). |
| V02 | Tool absence, Unicode/space paths, PE resource metadata | **PASS (Local GNU)** | `IDOCK_WINDRES=nonexistent-windres-tool` fail rõ ràng (exit 101); `IDOCK_EXPORT_ICO_PATH` tới thư mục tiếng Việt/có dấu cách PASS (88,878 bytes); Release PE `ProductName=iDock`, `CompanyName=phohoccode`, `FileVersion=0.2.0.0`, `ProductVersion=0.2.0` PASS. |
| V03 | Clean Windows 11 N & standard VM (no MF / post-MFP) | **BLOCKED** | **Local PE proof PASS:** `objdump -p` xác nhận `idock.exe` có **0 direct import `mfplat.dll`** (27 DLL imports) và `WmfPlatform::try_load_system32_library` phân biệt chính xác `LibraryNotFound` vs `ExportMissing`. Chưa có pristine Windows 11 N VM để chạy end-to-end. |
| V04 | Portable suite independence & fake provider negative tests | **PASS** | `cargo test --locked --workspace --lib` (26 passed, 0 WMF dependency) + `cargo test --locked -p idock-video --test native_media` (manifest SHA-256 + strict/advisory fault-injection matrix) + `registry_propagates_absent_hevc_and_unknown_distinctly` **PASS**. |
| V05 | Native probe Missing/Activation/Decode/Unknown & strict lanes | **PARTIAL PASS** | Local Windows 11 host (có H.264 + HEVC MFT): strict lane PASS cả H.264 & HEVC với `DecoderProbe` dùng chung; fault-injection Missing/InitFail/DecodeFail/Unknown PASS. Host B (thiếu HEVC) và Host C (thiếu MF) thực tế cần lab VM. |
| V06 | Real AVC/HEVC synthetic fixture decoding & geometry | **PASS** | Real WMF H.264 MFT (2 frames 64×64, Y=180±2, U=128±2, V=128±2) và real WMF HEVC MFT (1 frame 64×64, Y=180±2, U=128±2, V=128±2) + corrupt NAL resilience + checked NV12 stride/crop/odd/truncated unit tests **PASS**. |
| V07 | Strict iGPU/dGPU native acceleration & Main10 profiles | **BLOCKED** | Yêu cầu strict native hardware lab riêng (chưa đo D3D11/DXVA hardware decode; `acceleration_evidence` báo trung thực `unknown`). |
| V08 | Physical iPhone USB setup, Trust, DDI, HID, WDA | **BLOCKED** | Thiếu iPhone vật lý kết nối vào môi trường test. |
| V09 | Physical 2-phone USB↔Wi-Fi hot-swap & peer binding | **BLOCKED** | Deterministic unit tests exact-UDID binding (`exact_identity_guard_never_switches_to_different_usb_device`), permanent fault non-retry, và bounded 4-attempt recovery budget **PASS**; kiểm thử 2 iPhone vật lý **BLOCKED**. |
| V10 | Synthetic stalled sources, GPU DeviceLost, cancel/cleanup | **PARTIAL PASS** | Code hardening & unit tests recovery/timeout/cancel hoàn tất; kiểm thử hardware driver GPU DeviceLost lab còn **BLOCKED**. |
| V11 | Private LAN AirPlay & WDA modes, firewall preview | **BLOCKED** | AirPlay TXT test, firewall preview==exec LocalSubnet unit test & single-producer refactor **PASS**; kiểm thử iPhone trên LAN thật **BLOCKED**. |
| V12 | Signed per-user installer/ZIP upgrade/uninstall/PATH | **BLOCKED** | Portable ZIP rehearsal + `validate-release-artifacts.ps1` (6 files, exact EXE SHA-256 match, no traversal) **PASS**; Inno Setup (`ISCC.exe`), Authenticode cert và clean standard-user Windows VM **BLOCKED**. |
| V13 | Rehearsal CI release transaction & failure safety | **PARTIAL PASS** | Local rehearsal `release.ps1 -PackageOnly` PASS; `-RequireComplianceGate` FAIL CLOSED đúng kỳ vọng; `release.yml` cấu trúc read-only + manual dispatch + tag collision check hoàn chỉnh. Chưa chạy live trên GitHub Actions (không tự push/tag). |
| V14 | Privacy gauntlet & allowlist report redaction | **PASS** | `privacy_gauntlet_redacts_ipv6_paths_emails_urls_and_keys` + `redacts_udid_and_private_ip_only` PASS; Release `idock.exe doctor --json` xác nhận `schema_version=idock.diagnostic_report.v2`, `redacted=true`, `<LAN-IP>` được ẩn. |
| V15 | SBOM, OSV/RustSec triage, LGPL/FairPlay/DDI provenance | **PARTIAL PASS / BLOCKED** | SBOM CycloneDX 1.5 (429 crates), `THIRD-PARTY-NOTICES.txt`, full `LICENSE-APACHE`, OSV triage 6 packages / 7 groups và fail-closed gate **PASS**; phê duyệt pháp lý Owner cho `shairplay`/FairPlay/DDI vẫn **BLOCKED**. |
| V16 | Baseline performance & regression budget (A/A, A/B) | **PARTIAL PASS / BLOCKED** | Local Release PE micro-benchmark (`measure-idock.ps1`, 3 warmup + 15 samples): `CLI --version` p50=77.36ms, p95=92.18ms, p99=92.18ms (cải thiện ~39% so với 126.43ms/158.67ms E05 nhờ bỏ eager `mfplat.dll`). Full hardware perf lab (60fps/input-to-photon) vẫn **BLOCKED**. |

## Production Release Gates (G01–G10)

| Gate | Class | Status | Exact Evidence / Blocker |
|---|---|---|---|
| **G01** | Mandatory | **PARTIAL PASS** | Local locked GNU debug/release build + 32 portable tests PASS; chờ xác nhận run `ci.yml` (`fmt`/`clippy`) trên hosted runner sau khi Owner push. |
| **G02** | Mandatory | **BLOCKED** | PE direct import closure đã loại bỏ `mfplat.dll` (verified), nhưng cần chạy smoke trên clean Windows 11 N & standard VM không có dev tools (B02). |
| **G03** | Hardware-specific | **PARTIAL PASS** | Strict H.264 & HEVC real decode fixture PASS trên máy Windows 11 cục bộ (64×64 NV12 verified); cần chạy lại trên dedicated lab matrix (iGPU/dGPU). |
| **G04** | Hardware-specific | **BLOCKED** | Cần physical iPhone (2 thiết bị) xác minh CoreDevice USB/Wi-Fi, HotSwap, HID, WDA, AirPlay (B03). |
| **G05** | Mandatory | **PARTIAL PASS** | SBOM, OSV 7-group triage, pinned GitHub Action SHAs, redaction gauntlet & FFI RAII hoàn tất; lưu ý `rsa 0.9.10` cần review gắn cùng F25 trước ship. |
| **G06** | Mandatory & Manual | **BLOCKED** | `shairplay 0.13.0` (LGPL-3.0-or-later + FairPlay) và DDI source đang ở trạng thái fail-closed HOLD chờ Owner/Legal phê duyệt (B01). |
| **G07** | Mandatory | **BLOCKED** | `idock.iss` per-user + owned PATH + `validate-release-artifacts.ps1` đã xong; thiếu Authenticode signing cert, ISCC build và clean VM install/upgrade/uninstall smoke (B02/B04). |
| **G08** | Mandatory | **PARTIAL PASS** | `artifact-manifest.json`, `SHA256SUMS.txt`, `COMPATIBILITY.md`, `RELEASE_NOTES.md`, manual-only `release.yml` đã hoàn tất & rehearsal PASS; chờ chạy thực trên candidate được phê duyệt. |
| **G09** | Conditional/hardware | **BLOCKED** | Local micro-benchmark không hồi quy (nhanh hơn 39%); chưa có dedicated perf lab baseline & input-to-photon budget approval. |
| **G10** | Manual | **BLOCKED** | Cần explicit Owner approval trên exact signed RC sau khi đóng G01–G09. |

**Release Readiness Verdict:** **CHƯA ĐỦ ĐIỀU KIỆN PHÁT HÀNH PRODUCTION (NOT PRODUCTION READY)** — toàn bộ công việc kỹ thuật có thể thực thi cục bộ đã hoàn tất và vượt kiểm thử, nhưng 6 release gates bên ngoài (`G02`, `G04`, `G06`, `G07`, `G09`, `G10`) còn đang `BLOCKED` chờ Clean VM, Physical iPhone lab, Code Signing, và Legal/Owner sign-off.
