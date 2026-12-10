# 22 · Finding và risk register

32 finding. Critical 4 · High 21 · Medium 6 · Low 1 · Informational 0. Severity đo ảnh hưởng tới việc phát hành, hoạt động và dữ liệu. Priority dùng để xếp việc. VERIFIED xác nhận mệnh đề từ code, công cụ hoặc nguồn nêu tại finding. Hành vi ở môi trường khác ghi INFERRED, HYPOTHESIS, NOT TESTED, BLOCKED hoặc NOT APPLICABLE đúng phạm vi. Critical là blocker hoặc tác động toàn ứng dụng. High là luồng chính, release integrity hoặc dữ liệu. Medium là degradation/support. Low là sai lệch giới hạn.

| ID | Finding | Severity | Priority |
|---|---|---|---|
| [F01](#f01) | HEVC môi trường bị coi như unit test | Critical | P0 |
| [F02](#f02) | Khám phá và kích hoạt MFT bị gộp lỗi | High | P1 |
| [F03](#f03) | Import Media Foundation có thể chặn startup | Critical | P0 |
| [F04](#f04) | Chưa chứng minh đường hardware decode | High | P1 |
| [F05](#f05) | E802 có thể PASS giả và báo fallback chưa có | High | P1 |
| [F06](#f06) | Decoder fail bị xử lý như tunnel drop | High | P1 |
| [F07](#f07) | Có thể chọn nhầm thiết bị khi hot swap | High | P1 |
| [F08](#f08) | Chưa có timeout theo frame hữu dụng và cleanup nhất quán | High | P1 |
| [F09](#f09) | GPU probe và đường render không cùng tiêu chí | High | P1 |
| [F10](#f10) | Chọn video và fallback giữa lối vào chưa đồng nhất | High | P1 |
| [F11](#f11) | Thông số media và tính năng input quảng bá vượt phạm vi | Medium | P3 |
| [F12](#f12) | Probe USB/Apple/WDA thiếu bằng chứng chức năng | Medium | P2 |
| [F13](#f13) | Firewall fix khác preview và kiểm tra mDNS hời hợt | High | P2 |
| [F14](#f14) | Nguồn DDI biến động và cache không có kiểm chứng | High | P1 |
| [F15](#f15) | Pairing secrets và vòng đời chưa được bảo vệ rõ | High | P2 |
| [F16](#f16) | Diagnostic JSON và log có thể lộ dữ liệu | High | P2 |
| [F17](#f17) | Network trust policy chưa được cấu hình theo tính năng | High | P2 |
| [F18](#f18) | MSRV thực tế lệch README, toolchain chưa pin | High | P0 |
| [F19](#f19) | Resource compiler có thể fail im lặng | High | P0 |
| [F20](#f20) | Release script có side effect và có thể chọn artifact cũ | High | P0 |
| [F21](#f21) | Dispatch ghi ref trước khi qua gate | Critical | P0 |
| [F22](#f22) | Workflow có quyền ghi rộng và action ref có thể đổi | High | P0 |
| [F23](#f23) | Installer upgrade và PATH thiếu ownership | Medium | P2 |
| [F24](#f24) | Thiếu gate chữ ký, notice và kiểm chứng artifact | High | P0 |
| [F25](#f25) | LGPL shairplay chưa có hồ sơ phân phối | Critical | P0 |
| [F26](#f26) | COM/FFI và frame geometry có giả định lifetime/kích thước | High | P1 |
| [F27](#f27) | Config, ảnh và resource path không độc lập CWD | Medium | P2 |
| [F28](#f28) | Có advisory match trong đồ thị khóa | High | P0 |
| [F29](#f29) | Metric và giới hạn hiệu năng chưa đủ để gate | Medium | P4 |
| [F30](#f30) | Routes phụ thuộc máy sạch chưa được chạy làm gate | High | P0 |
| [F31](#f31) | Tài liệu release và claim capability đã lệch | Low | P3 |
| [F32](#f32) | Mở GUI thiếu error channel trước khi Hub tạo được | Medium | P3 |

## F01

**HEVC môi trường bị coi như unit test** · Critical · P0 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/src/wmf.rs`](../../../crates/idock-video/src/wmf.rs#L645) · `initializes_real_windows_media_foundation_hevc_mft; release.ps1:100`.
- Bằng chứng và vấn đề: Windows cfg và expect yêu cầu HEVC MFT thật. Public release job fail tại bước gộp, log người dùng cho thấy test panic.
- Nguyên nhân: Thiết kế suite không có selector theo capability.
- Ảnh hưởng: Test abort trước build/package.
- Đề xuất: Tách smoke fixture capability-aware khỏi suite portable và yêu cầu strict trong lab. Phạm vi: video, CI.

## F02

**Khám phá và kích hoạt MFT bị gộp lỗi** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/src/wmf.rs`](../../../crates/idock-video/src/wmf.rs#L49) · `create_decoder_mft / new_codec`.
- Bằng chứng và vấn đề: Enumeration lọc HEVC→NV12; HRESULT và activation errors bị bỏ. Có fallback CLSID chỉ H.264.
- Nguyên nhân: Dùng một lỗi cho lỗi enum, không có candidate và activation thất bại.
- Ảnh hưởng: Không phân biệt thiếu codec và implementation lỗi. Setup nhầm hoặc reconnect vô ích.
- Đề xuất: Giữ HRESULT từng candidate, phân biệt discovery/activate/configure/fixture. Phạm vi: video, diagnostics.

## F03

**Import Media Foundation có thể chặn startup** · Critical · P0 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/src/wmf.rs`](../../../crates/idock-video/src/wmf.rs#L148) · `MFStartup / check_media_foundation_hw_decode`.
- Bằng chứng và vấn đề: PE GNU local import mfplat.dll trực tiếp. Doctor kiểm tra file sau khi process đã chạy.
- Nguyên nhân: WMF liên kết eager vào EXE chung.
- Ảnh hưởng: Trên máy thiếu DLL tương ứng, OS loader có thể chặn cả GUI, CLI, demo và WDA. Chưa thử trên N sạch.
- Đề xuất: Dời API media bắt buộc ra ranh giới lazy và xác minh import graph + startup máy thiếu MF. Phạm vi: video, cli, packaging.

## F04

**Chưa chứng minh đường hardware decode** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/src/wmf.rs`](../../../crates/idock-video/src/wmf.rs#L64) · `create_decoder_mft / drain_one_output`.
- Bằng chứng và vấn đề: Ưu tiên sync, có async unlock nhưng dùng polling ProcessOutput. Không có D3D11 device manager và surface decode được xác nhận.
- Nguyên nhân: Enumeration được dùng như bằng chứng hardware.
- Ảnh hưởng: Khi chỉ có async MFT, init/decode có thể lỗi hoặc chạy khác dự kiến. Claim hardware thiếu peer evidence.
- Đề xuất: Ưu tiên native sync đã probe, PoC async/DXVA riêng, đo actual acceleration. Phạm vi: video.

## F05

**E802 có thể PASS giả và báo fallback chưa có** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-diagnostics/src/checks.rs`](../../../crates/idock-diagnostics/src/checks.rs#L723) · `check_media_foundation_hw_decode`.
- Bằng chứng và vấn đề: Chỉ kiểm tra mfplat.dll và msmpeg2vdec.dll. Không có probe HEVC hay thử decode.
- Nguyên nhân: Dựa vào sự tồn tại file và string tĩnh.
- Ảnh hưởng: Doctor không dự báo được lỗi, hỗ trợ chẩn đoán sai.
- Đề xuất: Thay bằng projection từ registry, codec tách theo stage, JSON versioned. Phạm vi: diagnostics, video.

## F06

**Decoder fail bị xử lý như tunnel drop** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-cli/src/hotswap.rs`](../../../crates/idock-cli/src/hotswap.rs#L211) · `RunningPump::spawn / spawn_hotswap_supervisor`.
- Bằng chứng và vấn đề: Pump chuyển mọi kết quả sang oneshot (), vòng reconnect chờ 1.2 s và lặp. CoreDevice stream có thể mở trước decoder.
- Nguyên nhân: Không có typed exit và retry budget.
- Ảnh hưởng: Thiếu codec bị retry vô hạn, Hub không báo thao tác phù hợp.
- Đề xuất: Phân loại PermanentCapability / TransientTransport, preflight, finite retry và cleanup. Phạm vi: cli, ios, video.

## F07

**Có thể chọn nhầm thiết bị khi hot swap** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-cli/src/hotswap.rs`](../../../crates/idock-cli/src/hotswap.rs#L414) · `find_usb_device`.
- Bằng chứng và vấn đề: Nếu UDID ưu tiên không còn, fallback về USB đầu tiên.
- Nguyên nhân: Identity binding bị bỏ trong reconnect.
- Ảnh hưởng: Nguy cơ chiếu hoặc điều khiển iPhone khác khi máy có nhiều thiết bị.
- Đề xuất: Exact match, chỉ dùng AutoBest cho chọn ban đầu; yêu cầu thao tác user nếu đổi máy. Phạm vi: cli, ios.

## F08

**Chưa có timeout theo frame hữu dụng và cleanup nhất quán** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-ios/src/coredevice_stream.rs`](../../../crates/idock-ios/src/coredevice_stream.rs#L701) · `RTP loop / MjpegVideoSource::run / UsbPortForwarder`.
- Bằng chứng và vấn đề: Audio nhận cập nhật last_rx_at. MJPEG waits next chunk, không có no-frame watchdog; TCP copy tasks tách khỏi accept loop.
- Nguyên nhân: Liveness transport khác tiến độ video và owner của resource bị phân tán.
- Ảnh hưởng: Video đứng nhưng session vẫn tồn tại, stop/retry không đồng nhất.
- Đề xuất: Deadlines first-frame/frame, scope cancel/join, reset thời gian sau resume. Phạm vi: ios, video, cli.

## F09

**GPU probe và đường render không cùng tiêu chí** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-window/src/hub.rs`](../../../crates/idock-window/src/hub.rs#L236) · `HubGpuSurface::create / GpuRenderer::new / E801`.
- Bằng chứng và vấn đề: Doctor enumerate all, Hub/phone thử Vulkan/DX12, request_device sau khi chọn adapter. Surface Lost/Outdated được reconfigure.
- Nguyên nhân: Thiếu kiểm tra surface/device/present và vòng phục hồi device.
- Ảnh hưởng: Máy driver cũ hoặc VM có adapter mà Hub/mirror vẫn lỗi hoặc thoát.
- Đề xuất: Probe dùng cùng policy, tiếp tục backend khác sau lỗi init, recovery device có giới hạn. Phạm vi: window, diagnostics, cli.

## F10

**Chọn video và fallback giữa lối vào chưa đồng nhất** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-cli/src/main.rs`](../../../crates/idock-cli/src/main.rs#L900) · `run_device_mirror / CliHubCallbacks::start_mirror`.
- Bằng chứng và vấn đề: AirPlay và MJPEG ghi cùng frame channel trong CLI auto/airplay, GUI native không có WDA. AirPlay GUI defaults không lấy config.
- Nguyên nhân: Ownership một nguồn frame không được đảm bảo. Fallback được viết riêng theo entry.
- Ảnh hưởng: Hình/tên backend lẫn nhau hoặc mở cửa sổ đen; fallback trên GUI và CLI khác nhau.
- Đề xuất: Session planner chung, một nguồn active, explicit fallback và UX xác nhận đổi backend. Phạm vi: cli, window, video.

## F11

**Thông số media và tính năng input quảng bá vượt phạm vi** · Medium · P3 · VERIFIED

- Vị trí và symbol: [`crates/idock-ios/src/coredevice_stream.rs`](../../../crates/idock-ios/src/coredevice_stream.rs#L198) · `char_to_hid_usage / clipboard; AirPlay SilentAudioHandler; Hub Settings`.
- Bằng chứng và vấn đề: ASCII và clipboard stub; audio không nối, UI FPS không điều khiển stream thật.
- Nguyên nhân: Ui/config chung cho capability theo backend.
- Ảnh hưởng: Thiết lập khó hiểu, copy có thể ghi chuỗi rỗng vào clipboard desktop.
- Đề xuất: Gắn feature flags theo backend và mô tả giới hạn; giữ WDA Unicode/clipboard. Phạm vi: ios, input, window, video.

## F12

**Probe USB/Apple/WDA thiếu bằng chứng chức năng** · Medium · P2 · VERIFIED

- Vị trí và symbol: [`crates/idock-diagnostics/src/checks.rs`](../../../crates/idock-diagnostics/src/checks.rs#L71) · `check_apple_mobile_device_service / check_wda_endpoint`.
- Bằng chứng và vấn đề: AMDS parse tasklist/sc text; WDA installed bundle hay HTTP 2xx được PASS. Không probe MJPEG thực.
- Nguyên nhân: Process, driver, Trust và endpoint bị đánh đồng.
- Ảnh hưởng: Sai hướng dẫn trên Store/iTunes hoặc máy đã cài WDA hết hạn.
- Đề xuất: SCM/SetupAPI + usbmuxd/Lockdown probe riêng; tách installed/ready. Phạm vi: diagnostics, ios.

## F13

**Firewall fix khác preview và kiểm tra mDNS hời hợt** · High · P2 · VERIFIED

- Vị trí và symbol: [`crates/idock-diagnostics/src/checks.rs`](../../../crates/idock-diagnostics/src/checks.rs#L570) · `check_mdns_and_firewall / apply_fix`.
- Bằng chứng và vấn đề: Bind UDP ephemeral không đo mDNS; presence rule theo tên. Fix hardcode 7000/7100, không scope app/LocalSubnet. shairplay không dùng mirror_port hiện tại.
- Nguyên nhân: Preview, capability và apply có nguồn cấu hình khác nhau.
- Ảnh hưởng: Mở phạm vi lớn hoặc không đúng cổng. Có thể báo ready khi không nhận được.
- Đề xuất: Typed action theo listener thực tế, least privilege, rõ pre/post verify và rollback. Phạm vi: diagnostics, video, window.

## F14

**Nguồn DDI biến động và cache không có kiểm chứng** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-ios/src/ddi.rs`](../../../crates/idock-ios/src/ddi.rs#L14) · `ensure_cached_file / mount_ddi_auto`.
- Bằng chứng và vấn đề: Tải raw main bên thứ ba, đọc nonempty cache, buffer toàn bộ và ghi thẳng, cache theo hai folder chung. Đường Cryptex gọi `TSSRequest::send` từ idevice 0.1.68 với URL khởi tạo HTTP plaintext. [E07](23-evidence-and-references.md#e07).
- Nguyên nhân: Thiếu provenance, pinned digest/size/version và atomic write.
- Ảnh hưởng: Cache hỏng/stale, memory spike, không dự đoán offline và có dữ liệu TSS request trên mạng trước ticket validation. Quyền phân phối asset và trạng thái transport runtime chưa xác minh.
- Đề xuất: Chọn nguồn hợp lệ, manifest version/digest, limit/stream/atomic, xác minh device/build. Đánh giá endpoint HTTPS được Apple/upstream hỗ trợ và giữ xác minh ticket. Phạm vi: ios, diagnostics.

## F15

**Pairing secrets và vòng đời chưa được bảo vệ rõ** · High · P2 · VERIFIED

- Vị trí và symbol: [`crates/idock-ios/src/wireless.rs`](../../../crates/idock-ios/src/wireless.rs#L54) · `pair_wireless_over_usb / load_saved_wireless_pairings`.
- Bằng chứng và vấn đề: Lưu .rppairing.plist và .meta.json theo user data; wrapper không có explicit DPAPI/ACL/atomic/revoke. Metadata có host/IP/UDID.
- Nguyên nhân: Local file storage không có schema bảo vệ và xóa do user điều khiển.
- Ảnh hưởng: Tiết lộ nếu backup/export sai hoặc cùng user đọc. Mức ACL thực tế chưa đo.
- Đề xuất: Threat model, DPAPI current user/ACL verify, atomic migration, forget pair và export allowlist. Phạm vi: ios, core, diagnostics.

## F16

**Diagnostic JSON và log có thể lộ dữ liệu** · High · P2 · VERIFIED

- Vị trí và symbol: [`crates/idock-diagnostics/src/model.rs`](../../../crates/idock-diagnostics/src/model.rs#L100) · `redacted / redact_sensitive / MockInputBackend::type_text`.
- Bằng chứng và vấn đề: Chỉ mask summary/details theo token; tên thiết bị, IPv6, path, credential và IP có punctuation có thể lọt. Mock log plaintext typed input.
- Nguyên nhân: Redaction sau format và log capture không có allowlist.
- Ảnh hưởng: Báo cáo chia sẻ chứa thông tin cá nhân. devices/inspect JSON raw khác doctor.
- Đề xuất: Allowlist structured data, no key/token fields, test privacy gauntlet, export chủ động. Phạm vi: diagnostics, input, cli, ios.

## F17

**Network trust policy chưa được cấu hình theo tính năng** · High · P2 · INFERRED

- Vị trí và symbol: [`crates/idock-video/src/airplay.rs`](../../../crates/idock-video/src/airplay.rs#L188) · `RaopServer::builder / WdaInputBackend`.
- Bằng chứng và vấn đề: Chỉ cấu hình tên, MAC, port và handlers. WDA qua LAN dùng HTTP. Receiver có device_id mặc định cố định.
- Nguyên nhân: Chưa có explicit listener policy/validation và tài liệu trust boundary.
- Ảnh hưởng: Phơi receiver hoặc nội dung điều khiển trên LAN không tin cậy tùy upstream, firewall và cấu hình. Cần đo bind/access.
- Đề xuất: Opt-in AirPlay, scope mạng, xác nhận peer theo upstream, ưu tiên WDA USB loopback. Phạm vi: video, input, cli.

## F18

**MSRV thực tế lệch README, toolchain chưa pin** · High · P0 · VERIFIED

- Vị trí và symbol: [`README.md`](../../../README.md#L78) · `workspace.package / release toolchain`.
- Bằng chứng và vấn đề: README nói 1.82+. GNU metadata khai báo shairplay 1.94, image/plist/time 1.88. Workflow dùng stable trôi.
- Nguyên nhân: Không có MSRV policy và toolchain pin end-to-end.
- Ảnh hưởng: Clone mới có thể fail hoặc mỗi run có artifact khác.
- Đề xuất: Chốt Rust/MinGW/ISCC và kiểm tra locked, fresh cache & stale cache. Phạm vi: workspace, CI.

## F19

**Resource compiler có thể fail im lặng** · High · P0 · VERIFIED

- Vị trí và symbol: [`crates/idock-cli/build.rs`](../../../crates/idock-cli/build.rs#L6) · `main / windres / IDOCK_EXPORT_ICO_PATH`.
- Bằng chứng và vấn đề: windres được tìm qua PATH, lỗi ghi ICO/RC hoặc status fail bị bỏ. Không phân nhánh GNU/MSVC Windows.
- Nguyên nhân: Thiếu target-aware resource contract.
- Ảnh hưởng: Build có thể thành công với PE thiếu metadata hoặc dùng object sai format.
- Đề xuất: Tách tool theo target, release báo lỗi rõ, test PE + Unicode paths. Phạm vi: cli, build, installer.

## F20

**Release script có side effect và có thể chọn artifact cũ** · High · P0 · VERIFIED

- Vị trí và symbol: [`scripts/release.ps1`](../../../scripts/release.ps1#L90) · `Get-Process / Stop-Process / exeSrc / stage`.
- Bằng chứng và vấn đề: Dừng mọi process *idock*, stage dùng thư mục cố định, mặc định target path; setup optional dù release yêu cầu.
- Nguyên nhân: Build/package/version/git trộn chung và không có output manifest bất biến.
- Ảnh hưởng: Gián đoạn thiết bị, stale file và thiếu setup; split build/package và output mới.
- Đề xuất: Package từ đường dẫn artifact explicit, bỏ process kill, fail thiếu file bắt buộc. Phạm vi: packaging, CI.

## F21

**Dispatch ghi ref trước khi qua gate** · Critical · P0 · VERIFIED

- Vị trí và symbol: [`.github/workflows/release.yml`](../../../.github/workflows/release.yml#L44) · `prepare-release / build-and-publish`.
- Bằng chứng và vấn đề: Commit version, push main/tag trước build. none/custom bằng version hiện tại dùng tag sẵn. Không thấy concurrency/approval/ref collision check.
- Nguyên nhân: Version và publish không có candidate transaction.
- Ảnh hưởng: Build fail để lại tag/version; race, checkout ref cũ hoặc phát hành sai version.
- Đề xuất: Dispatch manual, candidate immutable, gates trước atomic protected ref/publish, idempotency. Phạm vi: CI, release scripts.

## F22

**Workflow có quyền ghi rộng và action ref có thể đổi** · High · P0 · VERIFIED

- Vị trí và symbol: [`.github/workflows/release.yml`](../../../.github/workflows/release.yml#L25) · `permissions / checkout / action-gh-release`.
- Bằng chứng và vấn đề: contents:write toàn workflow, @v4/@stable/@v2, cache trong job publish, không thấy environment gate.
- Nguyên nhân: Không chia trust boundary build/sign/publish.
- Ảnh hưởng: Third-party action hoặc build có quyền vượt nhu cầu.
- Đề xuất: Pin SHA, read-only build, protected signing/publish job, artifact attest. Phạm vi: CI.

## F23

**Installer upgrade và PATH thiếu ownership** · Medium · P2 · VERIFIED

- Vị trí và symbol: [`packaging/windows/idock.iss`](../../../packaging/windows/idock.iss#L62) · `[Tasks] / AddToUserPath / RemoveFromUserPath / [Run]`.
- Bằng chứng và vấn đề: Tasks không unchecked. Uninstall xóa PATH theo vị trí mà không theo dõi entry do installer thêm. Allow override admin trong script HKCU. Không có downgrade policy.
- Nguyên nhân: Scope/profile và ownership chưa rõ.
- Ảnh hưởng: Mất entry có sẵn, mixed-user upgrade, files in use và downgrade chưa được kiểm chứng.
- Đề xuất: Per-user canonical, PATH opt-in có ownership, policy version và upgrade test. Phạm vi: installer.

## F24

**Thiếu gate chữ ký, notice và kiểm chứng artifact** · High · P0 · VERIFIED

- Vị trí và symbol: [`.github/workflows/release.yml`](../../../.github/workflows/release.yml#L148) · `Publish GitHub Release / release.ps1 staging/checksums`.
- Bằng chứng và vấn đề: Hash được sinh nhưng workflow không kiểm tra integrity/signature hoặc smoke. PE local NotSigned. Package chỉ README/LICENSE dự án.
- Nguyên nhân: Tính toàn vẹn chưa gắn với publisher/artifact set.
- Ảnh hưởng: Không có chuỗi tin cậy hoặc chứng cứ fresh install.
- Đề xuất: Sign final EXEs/uninstaller, verify SHA/attest/version và missing files fail. Phạm vi: CI, installer.

## F25

**LGPL shairplay chưa có hồ sơ phân phối** · Critical · P0 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/Cargo.toml`](../../../crates/idock-video/Cargo.toml#L19) · `shairplay 0.13.0 / release.ps1 staging`.
- Bằng chứng và vấn đề: Resolved shairplay LGPL-3.0-or-later, source/README khai báo FairPlay có provenance cần thẩm tra. PE dùng Rust link thường; stage không có notice/source/relink plan.
- Nguyên nhân: Coi mọi dependency được bao phủ bởi giấy phép workspace.
- Ảnh hưởng: Chặn phát hành thương mại đến khi xác định compliance và quyền liên quan.
- Đề xuất: Legal review bản kết hợp và FairPlay, chuẩn bị phương án compliance hoặc thay chủ động theo ADR. Phạm vi: video, packaging, product.

## F26

**COM/FFI và frame geometry có giả định lifetime/kích thước** · High · P1 · VERIFIED

- Vị trí và symbol: [`crates/idock-video/src/wmf.rs`](../../../crates/idock-video/src/wmf.rs#L139) · `unsafe impl Send / new_codec / drain_one_output / crop_nv12_planes`.
- Bằng chứng và vấn đề: COM init trước MFStartup chưa guard; raw COM arrays/buffers, recursion ở stream change, input/output math. Crop fallback có thể trả raw thiếu theo geometry.
- Nguyên nhân: Ownership COM và invariant frame chưa biểu diễn ở type boundary.
- Ảnh hưởng: Nguy cơ teardown sai, leak, frame lỗi hoặc panic trước input hỏng.
- Đề xuất: Thread-confined RAII, checked layout, bounded format changes, stride/offset tests. Phạm vi: video, window.

## F27

**Config, ảnh và resource path không độc lập CWD** · Medium · P2 · VERIFIED

- Vị trí và symbol: [`crates/idock-core/src/config.rs`](../../../crates/idock-core/src/config.rs#L86) · `config_path / save / save_screenshot / configure_vietnamese_fonts`.
- Bằng chứng và vấn đề: Fallback relative directory, ghi config trực tiếp, ảnh lưu CWD; font hardcoded C:\\Windows\\Fonts.
- Nguyên nhân: Không có platform path policy và write protocol.
- Ảnh hưởng: Shortcut/Program Files/Unicode hoặc mạng profile dễ lỗi; config bị mất khi write interrupted.
- Đề xuất: Known Folder PathBuf/var_os, atomic save, Pictures/custom picker, font fallback hợp lệ. Phạm vi: core, window, ios.

## F28

**Có advisory match trong đồ thị khóa** · High · P0 · VERIFIED

- Vị trí và symbol: [`Cargo.lock`](../../../Cargo.lock#L1) · `OSV querybatch / Cargo target GNU metadata`.
- Bằng chứng và vấn đề: 608 version registry được tra, sáu package match. Có cảnh báo crypto, lru unsound và maintenance. Chi tiết E06.
- Nguyên nhân: Không có advisory gate hoặc target/feature triage trong workflow.
- Ảnh hưởng: Độ ảnh hưởng theo call path chưa xác minh. Có risk runtime và maintainability.
- Đề xuất: SBOM, kiểm tra reachability, xử lý bản vá hoặc waiver có hạn và owner. Phạm vi: workspace, CI.

## F29

**Metric và giới hạn hiệu năng chưa đủ để gate** · Medium · P4 · VERIFIED

- Vị trí và symbol: [`crates/idock-core/src/telemetry.rs`](../../../crates/idock-core/src/telemetry.rs#L97) · `record_frame / reconnect_count / watch latest`.
- Bằng chứng và vấn đề: frames_rendered tăng ở decode và return; FPS cửa sổ 0.5s, counter drop/reconnect chưa đầy đủ, không có fixtures/present/input-to-photon.
- Nguyên nhân: Decode FPS được dùng như render metric.
- Ảnh hưởng: Không đối chiếu regression, chất lượng và stall chính xác.
- Đề xuất: Tách stage counters và instrument benchmark theo environment pin. Phạm vi: core, video, window, cli.

## F30

**Routes phụ thuộc máy sạch chưa được chạy làm gate** · High · P0 · VERIFIED

- Vị trí và symbol: [`scripts/release.ps1`](../../../scripts/release.ps1#L99) · `test --workspace --lib / packaging`.
- Bằng chứng và vấn đề: Có unit, 2 native init tests và screenshot ignore; không có fixture decode hay installer/clean Windows/physical test pipeline.
- Nguyên nhân: Build PASS bị dùng như đại diện product readiness.
- Ảnh hưởng: Không có chứng cứ install, Trust, USB/Wi-Fi, AirPlay/codec hàng thật.
- Đề xuất: Ma trận lab, fixture deterministic, signed artifact smoke và manual gates. Phạm vi: QA, CI, installer.

## F31

**Tài liệu release và claim capability đã lệch** · Low · P3 · VERIFIED

- Vị trí và symbol: [`README.md`](../../../README.md#L23) · `README / Architecture / CHANGELOG / release notes`.
- Bằng chứng và vấn đề: HEAD mới đã sửa tên ZIP và bỏ audio WASAPI khỏi danh sách. Claim iOS/60 FPS/hardware và tài liệu TUI/kiến trúc vẫn đi xa hơn bằng chứng. Version tag v0.2 trước AirPlay HEAD.
- Nguyên nhân: Docs không sinh từ feature evidence/release manifest.
- Ảnh hưởng: Support gặp bước sai và claim chất lượng thiếu test.
- Đề xuất: Tài liệu feature matrix theo artifact/ref, notes giới hạn được xác minh. Phạm vi: docs, release.

## F32

**Mở GUI thiếu error channel trước khi Hub tạo được** · Medium · P3 · VERIFIED

- Vị trí và symbol: [`crates/idock-cli/src/main.rs`](../../../crates/idock-cli/src/main.rs#L1) · `main / HubApp::resumed`.
- Bằng chứng và vấn đề: GUI subsystem Windows, tracing stderr, Hub tạo lần đầu có thể log lỗi và exit event loop; không có diagnostic UI không GPU.
- Nguyên nhân: Thông báo khởi động phụ thuộc cùng renderer có thể fail.
- Ảnh hưởng: Người dùng double click thấy không có gì khi driver/GPU lỗi.
- Đề xuất: Fallback dialog Win32 tối thiểu, current user log sanitized, CLI doctor headless. Phạm vi: cli, window, diagnostics.

## Rủi ro còn mở sau thiết kế

- Runner image và registration vắng có thể đồng thời che lỗi MFT khác. T01/T02 giữ hai tầng evidence.
- Chọn native lazy boundary hay helper process phụ thuộc PoC kỹ thuật và khả năng duy trì một EXE. T04.
- FairPlay/DDI và codec patent cần quyết định của chủ dự án dựa trên tư vấn chuyên trách. T03, T09.
- GPU/USB trong VM không đại diện desktop, test vật lý vẫn bắt buộc cho claim USB, Wi-Fi và latency. T12, T14.
- Fallback WDA thay đổi friction, chất lượng và quyền điều khiển. Luồng người dùng phải nói rõ lựa chọn, giữ thiết lập đã có. T06/T11.
