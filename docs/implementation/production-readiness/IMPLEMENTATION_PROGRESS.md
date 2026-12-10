# Implementation Progress (T01–T14)

Quy ước trạng thái: `NOT STARTED` · `IN PROGRESS` · `IMPLEMENTED` · `VERIFIED` · `BLOCKED` · `DEFERRED`.

## Summary Table

| Task | Title | Priority | Related Findings | Related ADRs | Status | Notes |
|---|---|---|---|---|---|---|
| T01 | Tách kiểm thử WMF và dựng schema kết quả native | P0 | F01, F02, F30 | ADR-05, ADR-06 | **VERIFIED** | Portable suite tách khỏi WMF; strict H.264 & HEVC fixture decode PASS |
| T02 | Đóng toolchain và resource contract GNU | P0 | F18, F19, F20, F22 | ADR-06, ADR-10 | **VERIFIED** | `rust-toolchain.toml`, `rust-version = "1.94"`, `build.rs` fail-hard + Unicode, `verify-build-env.ps1`, `ci.yml` |
| T03 | Review AirPlay/DDI rights và khóa supply-chain triage | P0 | F14, F22, F24, F25, F28 | ADR-04, ADR-06 | **BLOCKED** | SBOM (429 crates), `THIRD-PARTY-NOTICES.txt`, full `LICENSE-APACHE`, OSV triage, fail-closed gate **IMPLEMENTED & VERIFIED**; mở khóa phát hành công khai bị **BLOCKED** chờ Owner/Legal duyệt F25/F14 |
| T04 | Isolate WMF khỏi loader startup và đánh giá N | P0 | F03, F05, F19, F32 | ADR-01, ADR-07, ADR-10 | **IMPLEMENTED** | PoC `WmfPlatform` dynamic System32 load thành công: `idock.exe` **0 direct import `mfplat.dll`**; kiểm thử sạch trên Windows 11 N VM (V03) vẫn **BLOCKED** |
| T05 | Native decoder contract, typed stage và frame geometry | P1 | F02, F04, F05, F26, F29 | ADR-01, ADR-03, ADR-05 | **VERIFIED** | `DecoderProbe`, candidate iteration, RAII COM/buffer guards, bounded stream-change loop, checked NV12 crop, corrupt-NAL resilience & real H.264/HEVC decode PASS |
| T12 | Đo baseline thật và định nghĩa regression budget | P4 (early) | F04, F08, F26, F29 | ADR-01, ADR-06, ADR-08 | **IMPLEMENTED** | Tách `frames_ingressed`/`frames_decoded`/`frames_presented` + p95; `measure-idock.ps1` & `docs/perf/baseline.md`; dedicated hardware perf lab (G09) vẫn **BLOCKED** |
| T06 | Registry cùng session planner cho GUI/CLI/TUI | P1 | F05, F09, F10, F12, F32 | ADR-02, ADR-03, ADR-08 | **VERIFIED** | `CapabilitySnapshot`, `CapabilityRegistry`, `session_plan.rs`; Doctor E801/E802 & GUI/CLI preflight dùng chung nguồn chân lý |
| T07 | Recovery budget, input identity và cleanup | P1 | F06, F07, F08, F29 | ADR-08 | **IMPLEMENTED** | Typed `PumpExit`/`FaultClass`, exact-UDID guard (F07), bounded retry budget (4 lần/20s), video-only watchdog, scoped TCP forwarder cancel; physical 2-phone V09 vẫn **BLOCKED** |
| T08 | Một producer cho mỗi mirror, GPU recovery và backend actions | P1 | F04, F08, F09, F10, F11, F29, F32 | ADR-01, ADR-02, ADR-08 | **IMPLEMENTED** | Single frame producer per window (F10), GPU Vulkan→DX12 `request_device` fallback (F09), `ProbeStream` fail-on-0-frames, clipboard guard (F11), Win32 `MessageBoxW` fallback (F32); real-device V08/V11 vẫn **BLOCKED** |
| T09 | PoC decoder alternative, format và negotiation | P1 (Pending) | F02, F04, F10, F25, F29 | ADR-01, ADR-02, ADR-04 | **DEFERRED** | ADR-01 async DXVA & ADR-02 bundled HEVC đang `Pending`; không triển khai trước khi có phê duyệt Owner |
| T10 | Hardening paths, pairing, DDI và firewall | P2 | F12, F13, F14, F15, F16, F17, F27 | ADR-03, ADR-04, ADR-09 | **VERIFIED** | `platform_paths.rs` + `atomic_write_file`, `wifi-forget`, DDI 128 MiB streaming cap & `IDOCK_DDI_LOCAL_DIR`, LocalSubnet firewall preview==exec, per-host AirPlay MAC, plaintext WDA warning, allowlist redaction gauntlet |
| T11 | First launch, Doctor UX và report schema | P3 | F05, F11, F12, F13, F16, F31, F32 | ADR-03, ADR-07, ADR-09 | **VERIFIED** | `DiagnosticReport` v2 (`idock.diagnostic_report.v2`) tương thích ngược CLI cũ, `COMPATIBILITY.md`, đồng bộ `README.md` đúng bằng chứng, Win32 startup fallback dialog |
| T13 | Stage immutable, installer per-user và pipeline publish | P0 | F19, F20, F21, F22, F23, F24, F25, F30 | ADR-04, ADR-06, ADR-07, ADR-10 | **IMPLEMENTED** | Manual-only `release.yml` (pinned SHAs, read-only build, protected publish env, zero premature tag), `release.ps1` (no wildcard kill, unique stage, Cargo JSON bin), per-user `idock.iss` + owned PATH, `validate-release-artifacts.ps1`; ký số Authenticode & ISCC/clean-VM V12 vẫn **BLOCKED** |
| T14 | Run release validation và đóng gate bằng chứng | P0 | F01, F03, F07, F24, F25, F28, F29, F30, F31 | ADR-05, ADR-06, ADR-07 | **BLOCKED** | Toàn bộ kiểm thử cục bộ + rehearsal release **PASS**; Release Gates G02/G04/G06/G07/G09/G10 còn **BLOCKED** do thiếu Clean VM, Physical iPhone, Legal sign-off & Code Signing cert |

---

## Detailed Task Evidence

### T01 — Tách kiểm thử WMF và dựng schema kết quả native (`VERIFIED`)
- **Files changed:** `crates/idock-video/Cargo.toml`, `crates/idock-video/src/lib.rs`, `crates/idock-video/src/wmf.rs`, `crates/idock-video/src/native_test_schema.rs`, `crates/idock-video/tests/native_media.rs`, `tests/fixtures/media/manifest.json`, `tests/fixtures/media/synthetic_64x64_h264.h264`, `tests/fixtures/media/synthetic_64x64_hevc.h265`, `scripts/test-native-media.ps1`.
- **Implementation summary:** Di chuyển 2 bài kiểm thử WMF thật ra khỏi unit suite mặc định sang `tests/native_media.rs` (`#[ignore]` lane riêng); dựng schema `idock.native_media_test.v1` và bộ đánh giá strict/advisory; tạo 2 fixture Annex-B I_PCM tổng hợp 100% thuần chuẩn (MIT/Apache-2.0, có SHA-256) cho H.264 và HEVC; viết `scripts/test-native-media.ps1` kiểm đếm số lượng test chạy và fail closed khi thiếu codec bắt buộc hoặc init/decode lỗi.
- **Build & Test results:** `cargo test --locked --workspace --lib` PASS (26 passed, 0 failed, 1 ignored, 0 phụ thuộc WMF); `cargo test --locked -p idock-video --test native_media` PASS (2 portable tests, 2 ignored); `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` PASS (H.264: 2 frames 64×64; HEVC: 1 frame 64×64, Y=180±2, U=128±2, V=128±2).
- **Acceptance criteria:** Đạt 100% tiêu chí T01.
- **Verification limitations:** Chưa chạy trên GitHub hosted runner không có HEVC (được cấu hình trong `.github/workflows/ci.yml`).

### T02 — Đóng toolchain và resource contract GNU (`VERIFIED`)
- **Files changed:** `rust-toolchain.toml`, `Cargo.toml`, 8× `crates/*/Cargo.toml`, `crates/idock-cli/build.rs`, `scripts/verify-build-env.ps1`, `.github/workflows/ci.yml`, `README.md`.
- **Implementation summary:** Pin `1.100.1` (`x86_64-pc-windows-gnu`), khai báo `rust-version = "1.94"` đồng bộ toàn workspace; nâng cấp `build.rs` tách nhánh `gnu`/`msvc`, kiểm SemVer `u16`, chạy `windres` với `current_dir = OUT_DIR` tránh lỗi Unicode/dấu cách và fail-hard khi thiếu `windres`; thêm `verify-build-env.ps1` kiểm PE metadata + direct imports; thêm `ci.yml` read-only với pinned action commit SHAs.
- **Build & Test results:** `verify-build-env.ps1` PASS trên cả debug và release; negative test `IDOCK_WINDRES=nonexistent-windres-tool` trả mã thoát 101 đúng kỳ vọng; Unicode export path PASS (`88878` bytes).
- **Verification limitations:** `rustfmt`/`clippy` không cài sẵn trên host dev (đã được bắt buộc trong `ci.yml`); MSVC PoC ngoài phạm vi GNU release mặc định.

### T03 — Review AirPlay/DDI rights và khóa supply-chain triage (`BLOCKED` — Technical Complete, Legal Hold Active)
- **Files changed:** `scripts/generate-sbom-and-compliance.ps1`, `docs/release/distribution-approval.json`, `docs/release/third-party-policy.md`, `THIRD-PARTY-NOTICES.txt`, `LICENSE-APACHE`.
- **Implementation summary:** Sinh CycloneDX 1.5 SBOM (429 external crates cho `x86_64-pc-windows-gnu`), sinh `THIRD-PARTY-NOTICES.txt`, khôi phục toàn văn Apache-2.0 trong `LICENSE-APACHE`, lập hồ sơ triage 6 package / 7 nhóm advisory OSV, và triển khai fail-closed compliance gate chặn phát hành công khai chừng nào `shairplay` (LGPL-3.0 + FairPlay) và DDI chưa có quyết định phê duyệt pháp lý từ Owner.
- **Test results:** `generate-sbom-and-compliance.ps1 -WriteNotices` PASS; `-EnforceReleaseGate` FAIL CLOSED chính xác với 3 blockers (F25 LGPLv3, F25 FairPlay, F14 DDI).
- **Remaining blocker:** B01 — cần Owner/Legal phê duyệt trước khi mở khóa G06.

### T04 — Isolate WMF khỏi loader startup và đánh giá N (`IMPLEMENTED` — PE Verified, Clean N VM Blocked)
- **Files changed:** `Cargo.toml`, `crates/idock-video/src/wmf_platform.rs`, `crates/idock-video/src/wmf.rs`, `crates/idock-video/src/lib.rs`, `.github/workflows/ci.yml`.
- **Implementation summary:** Thực hiện PoC nạp động `mfplat.dll` bằng `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)` + `GetProcAddress` cho 6 hàm `MFStartup`/`MFShutdown`/`MFTEnumEx`/`MFCreateMediaType`/`MFCreateMemoryBuffer`/`MFCreateSample`. Giữ nguyên kiến trúc 1 file `idock.exe` duy nhất!
- **Build & Test results:** `objdump -p target\x86_64-pc-windows-gnu\release\idock.exe` xác nhận **27 direct DLL imports, 0 `mfplat.dll`** (`verify-build-env.ps1 -ForbidImports mfplat.dll` PASS); unit test `system32_loader_distinguishes_missing_library_and_missing_export` PASS; strict native H.264/HEVC decode qua `WmfPlatform` PASS; CLI startup giảm từ 126.43 ms xuống **77.36 ms** (~39% nhanh hơn).
- **Verification limitations:** B02 — chưa thử khởi chạy thực tế trên clean Windows 11 N VM (V03).

### T05 — Native decoder contract, typed stage và frame geometry (`VERIFIED`)
- **Files changed:** `crates/idock-video/src/decoder.rs`, `crates/idock-video/src/wmf.rs`, `crates/idock-video/src/coredevice.rs`, `crates/idock-video/src/airplay.rs`, `crates/idock-video/tests/native_media.rs`.
- **Implementation summary:** Tạo `DecoderError`, `CandidateAttempt`, `DecoderProbe`; duyệt hết ứng viên MFT ghi nhận HRESULT theo từng stage; RAII `ComMfSession`/`MftActivateArray`/`MediaBufferLock`; thay đệ quy `MF_E_TRANSFORM_STREAM_CHANGE` bằng vòng lặp có giới hạn (`MAX_STREAM_CHANGES=4`); `crop_nv12_planes_checked` kiểm tra toán học tràn số/chẵn/biên; kiểm thử chịu lỗi dữ liệu hỏng (V06); `CoreDeviceHevcVideoSource` chỉ chuyển `Streaming` khi có frame hợp lệ đầu tiên; `AirPlayReceiver` không đoán bừa H.264 trước `AvcC`/`HvcC`.
- **Test results:** 11/11 unit tests `idock-video` PASS; strict native H.264 & HEVC fixture + corrupt NAL test PASS.

### T12 — Đo baseline thật và định nghĩa regression budget (`IMPLEMENTED`)
- **Files changed:** `crates/idock-core/src/telemetry.rs`, `crates/idock-window/src/lib.rs`, `crates/idock-video/src/coredevice.rs`, `crates/idock-video/src/mjpeg.rs`, `scripts/measure-idock.ps1`, `docs/perf/baseline.md`.
- **Implementation summary:** Tách `frames_ingressed`, `frames_decoded`, `frames_presented`, `present_ms`, `decode_p95_ms` (ring buffer 128 mẫu), `first_frame_ms`, `acceleration_mode`; tạo harness `measure-idock.ps1` dùng `Process::Start` + `WaitForExit`.
- **Results:** Telemetry unit test PASS; Release PE `CLI --version` p50=77.36ms, p95=92.18ms, p99=92.18ms (dev host). Dedicated perf lab (G09) vẫn BLOCKED.

### T06 — Registry cùng session planner cho GUI/CLI/TUI (`VERIFIED`)
- **Files changed:** `crates/idock-core/src/capability.rs`, `crates/idock-core/src/lib.rs`, `crates/idock-diagnostics/Cargo.toml`, `crates/idock-diagnostics/src/registry.rs`, `crates/idock-diagnostics/src/checks.rs`, `crates/idock-diagnostics/src/lib.rs`, `crates/idock-cli/src/session_plan.rs`, `crates/idock-cli/src/gui_backend.rs`, `crates/idock-cli/src/main.rs`.
- **Implementation summary:** Dựng `CapabilitySnapshot` & `evaluate_feature_decisions` (chỉ đề xuất WDA/MJPEG khi `WdaRunner` là `Available`), `CapabilityRegistry` có TTL & injectable `MediaCapabilityProvider`; thay E802 file-check giả bằng `DecoderProbe`; đồng nhất E801 GPU probe với `request_device()` trên Vulkan→DX12; gắn `ensure_host_preflight` vào cả GUI Hub, CLI `connect`, và `probe-stream`.
- **Test results:** Unit tests capability/registry/session_plan PASS; Release `idock.exe doctor --json` xuất `schema_version=idock.diagnostic_report.v2`, 10 checks, 11 capabilities, 6 decisions nhất quán.

### T07 & T08 — Recovery budget, input identity, cleanup & Single producer / GPU fallback (`IMPLEMENTED`)
- **Files changed:** `crates/idock-cli/src/session_recovery.rs`, `crates/idock-cli/src/hotswap.rs`, `crates/idock-cli/src/main.rs`, `crates/idock-cli/src/gui_backend.rs`, `crates/idock-ios/src/coredevice_stream.rs`, `crates/idock-ios/src/forwarder.rs`, `crates/idock-video/src/mjpeg.rs`, `crates/idock-window/src/gpu.rs`, `crates/idock-window/src/hub.rs`, `crates/idock-window/src/lib.rs`, `crates/idock-core/src/input.rs`, `crates/idock-input/src/mock.rs`, `crates/idock-input/src/wda.rs`.
- **Implementation summary:** Typed `PumpExit`/`FaultClass` (không reconnect lỗi capability vĩnh viễn F06), exact-UDID guard (không chuyển nhầm iPhone thứ hai F07), `RecoveryBudget` (tối đa 4 lần / 20s), video-only RTP watchdog (F08), MJPEG 10s read timeout & max 6 retries, scoped shutdown trong `UsbPortForwarder`, single frame producer per mirror window (F10), GPU Vulkan→DX12 fallback qua `request_device` (F09), `ProbeStream` fail khi 0 frame, `supports_clipboard()` bảo vệ clipboard PC (F11), Win32 `MessageBoxW` khi mở GUI thất bại (F32).
- **Test results:** 4/4 `idock-cli` bin tests PASS; toàn bộ workspace build & unit tests PASS. Physical iPhone V08/V09/V11 vẫn BLOCKED (B03).

### T09 — PoC decoder alternative (`DEFERRED`)
- Giữ nguyên trạng thái `DEFERRED` theo đúng ràng buộc không triển khai ADR Pending (ADR-01 async DXVA / ADR-02 bundled HEVC) khi chưa có yêu cầu và phê duyệt pháp lý từ Owner.

### T10 & T11 — Hardening paths/pairing/DDI/firewall & Doctor UX/docs (`VERIFIED`)
- **Files changed:** `crates/idock-core/src/platform_paths.rs`, `crates/idock-core/src/config.rs`, `crates/idock-ios/src/wireless.rs`, `crates/idock-ios/src/ddi.rs`, `crates/idock-ios/src/lib.rs`, `crates/idock-diagnostics/src/fix.rs`, `crates/idock-diagnostics/src/model.rs`, `crates/idock-video/src/airplay.rs`, `crates/idock-input/src/wda.rs`, `crates/idock-window/src/lib.rs`, `crates/idock-window/src/hub.rs`, `crates/idock-cli/src/main.rs`, `COMPATIBILITY.md`, `README.md`.
- **Implementation summary:** Đường dẫn độc lập CWD (`platform_paths.rs`) + ghi file nguyên tử `atomic_write_file`, `idock wifi-forget <udid>`, DDI streaming giới hạn 128 MiB + cache theo `ios_major` + `IDOCK_DDI_LOCAL_DIR`, preview==exec firewall rule giới hạn `LocalSubnet` & đúng cổng cấu hình, per-host locally-administered AirPlay MAC, cảnh báo WDA plaintext LAN, privacy redaction gauntlet (IPv6/paths/email/URL creds/key markers), `COMPATIBILITY.md` và cập nhật `README.md` đúng thực tế.
- **Test results:** Privacy gauntlet, firewall args/preview, atomic write & absolute paths unit tests PASS.

### T13 — Stage immutable, installer per-user và pipeline publish (`IMPLEMENTED`)
- **Files changed:** `packaging/windows/idock.iss`, `scripts/release.ps1`, `scripts/validate-release-artifacts.ps1`, `.github/workflows/release.yml`.
- **Implementation summary:** `release.yml` chỉ chạy manual `workflow_dispatch`, read-only build job, pinned action SHAs, không tạo commit/tag trước khi pass gate, tách job `publish-release` có `environment: production-release`; `release.ps1` bỏ `Stop-Process`, stage thư mục duy nhất mỗi lượt, lấy binary chính xác từ Cargo JSON, chạy `validate-release-artifacts.ps1`; `idock.iss` cố định per-user `PrivilegesRequired=lowest`, opt-in PATH có ownership key `OwnedPathEntry`, `CloseApplications=yes`.
- **Test results:** Rehearsal `release.ps1 -PackageOnly` + `validate-release-artifacts.ps1` PASS trên Release PE `21,939,200 bytes`; rehearsal `-RequireComplianceGate` FAIL CLOSED đúng kỳ vọng. ISCC cục bộ, chứng chỉ ký số và clean VM install V12 vẫn BLOCKED (B02/B04).

### T14 — Run release validation và đóng gate bằng chứng (`BLOCKED`)
- Đã chạy đầy đủ các kiểm thử thực thi được trên máy phát triển và đối chiếu toàn bộ Release Gates G01–G10 trong `VALIDATION_RESULTS.md`.
- **Kết luận trung thực:** Không tuyên bố iDock Production Ready khi các mandatory/hardware gates ngoài máy phát triển (G02, G04, G06, G07, G09, G10) chưa được xác minh.
