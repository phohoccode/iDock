# 23 · Evidence và references

Ngày tra cứu 2026-12-10 (Asia/Saigon). R-source dùng làm contract của vendor, E-source là bằng chứng thực nghiệm hoặc code cục bộ. Bằng chứng tại thời điểm đọc có thể thay đổi theo Store, edition, driver, run image và manifest. Dùng liên kết pinned cho upstream source khi có.

## E01
### Baseline và drift
`git status --porcelain=v1 -b`, `git rev-parse HEAD`, `git log`, `git diff --stat`, `git tag`, `rg --files`, per-file SHA-256. HEAD đầu `15c49fc35490e095c718a5bc0f367262be1981d9`. HEAD cuối `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`. Tag v0.2.0 `43996a47332ca4bf442b0dc56021ee298c7ae6b0`. 10 hash của file user thay đổi tại đầu khớp ở HEAD cuối. README là thay đổi thêm do cập nhật Git trong audit. Code test source/lock khớp bytes được audit. Phiên bản Cargo vẫn 0.2.0. [Baseline](01-repository-baseline.md).

## E02
### Public GitHub run
[Dispatch run 48532499722](https://github.com/phohoccode/iDock/actions/runs/48532499722), dispatch SHA `f31d63f9372ebf8f5d3d50c4b0458093a939e612`, prepare successful, [build job 149103441698](https://github.com/phohoccode/iDock/actions/runs/48532499722/job/149103441698) fail tại Build, Test, Package và publish skipped qua public REST jobs endpoint. [Run 48497864594](https://github.com/phohoccode/iDock/actions/runs/48497864594) tag-triggered trước đó cũng failed theo API, lý do chưa xác minh. Log API của failed job trả HTTP 403. Đoạn panic HEVC/exit101 do người dùng cung cấp. Không gán chính xác runner snapshot, release checkout SHA hoặc package state nếu thiếu raw job log. [RCA](02-root-cause-analysis.md).

## E03
### Lock, dependencies, build metadata
`cargo metadata --offline --locked --format-version=1 --filter-platform x86_64-pc-windows-gnu`, `cargo tree --locked --offline --target x86_64-pc-windows-gnu -i <name>@<version>`, Python tomllib reading lock. 616 packages toàn lock, 608 registry, 8 workspace. GNU `resolve.nodes` 437. Direct version anchors `idevice 0.1.68`, `shairplay 0.13.0`, `wgpu 24.0.5`, `image 0.25.10`, `lucide-icons 1.89.0`, `windows 0.58.0` và transitive 0.54, `ring 0.17.14`. Cargo semantics cho MSRV use declared lower bound, not actual tool support. `shairplay` resolved features ap2/default/fairplay/resample/video, LGPL-3.0-or-later. Eguis bundled fonts license expression includes OFL/Ubuntu. [Inventory](03-dependency-inventory.md).

## E04
### Local build và tests
Windows 11 Home x64 build 26300, rustc `1.100.1`, host `x86_64-pc-windows-gnu`, MinGW GCC/windres available. Có Intel UHD iGPU, NVIDIA RTX 3050 Laptop và một adapter ảo. Microsoft.HEVCVideoExtension `2.5.48.0`, Apple Devices `1.1792.39682.0`. Chỉ ghi package presence theo account chạy, không ghi account. Không có chứng cứ desktop sạch. 

| Command | Exit | Observation |
|---|---|---|
| `cargo test --offline --locked --workspace --lib` | 0 | Debug 14 PASS, 0 FAIL, 1 ignore (screenshot generator). Native H.264/HEVC init cùng PASS |
| `cargo build --offline --locked --bin idock` | 0 | Debug bin GNU builds |
| `cargo test --release --locked --offline --workspace --lib` | 0 | Release 14 PASS, 0 FAIL, 1 ignore. Native H.264/HEVC init PASS |
| `cargo build --release --locked --offline --bin idock` | 0 | Release GNU build valid on development host |
| `objdump -p <fresh-release>/idock.exe` | 0 | Imports include `mfplat.dll`, `d3dcompiler_47.dll`, Windows GUI/COM/socket and UCRT API sets |
| Fresh Release `idock.exe --version` | 0 | `idock 0.2.0` |
| Fresh Release `idock.exe doctor --json` | 0 | `redacted=true`, E101/E102/E701/E801/E802 PASS, E201/E501/E601 WARN, E301/E401 SKIP. Thu mã và trạng thái, không lưu details. E802 PASS vẫn chỉ là file check |

Dùng `CARGO_TARGET_DIR` thư mục tạm của audit với cached dependencies, không dùng release script vì có side effects. Không có fixture decoding, package signing, installer run, iPhone test hoặc modification hệ thống. Outcome không so sánh release timings hay reproducibility. 

## E05
### Windows PE và perf mẫu
Fresh Release GNU PE **21,802,496 bytes**, SHA-256 `d1bd95060145f14722f77cbb4f1203fa1dcd0bbea6fb7a6e98963b308cbc0f45`, FileVersion `0.2.0.0`, ProductVersion `0.2.0`. PE direct imports `mfplat.dll`, `d3dcompiler_47.dll`, `dwmapi.dll`, `ole32.dll`, `bcrypt.dll`, API Set UCRT và OS GUI/socket libs. Không thấy WebView2/Apple library/FFmpeg/VC runtime DLL trong direct imports. Delay-load/dynamic modules chưa kiểm hết. Pre-existing `target/release/idock.exe` có SHA-256 khác, `0c4b6d7c085ec96051f3d80a58ed6f50b112d70d41cb9133f68c9f6b4d91115e`, cũng 21,802,496 bytes, Authenticode NotSigned, không có provenance gắn source. Hai hash khác nhau không đủ dữ kiện kết luận reproducibility. `dist` ZIP v0.1 là artifact cũ 7,981,917 bytes. Benchmark CLI `--version` 30 mẫu sau 5 lượt warm-up trên PE có sẵn, median 126.43 ms/p95 158.67 ms. [Giới hạn và kế hoạch đo](15-performance-impact-analysis.md).

## E06
### Advisory query
`POST https://api.osv.dev/v1/querybatch` với name/version public của 608 packages crates.io, chỉ metadata dependency công khai được gửi. Response count đối chiếu input count mỗi batch. Lấy `GET /v1/vulns/<id>` để dedup alias, xác nhận loại, affected range, withdrawn state và inspect inverse tree của GNU. Sáu package matches và bảy advisory groups. Không chạy cargo-audit cài mới, chưa kết luận call path bị ảnh hưởng. [Danh sách match](16-security-licensing-audit.md#advisory-snapshot).

## E07
### Source anchors cho codec/rights
- [idevice v0.1.68 `negotiation.rs`](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/display_stream/negotiation.rs), `build_screen_video_offer` và HEVC PT 100, đối chiếu crates.io source trong local cache. H.264 offer chưa được triển khai hay chứng minh.
- [idevice v0.1.68 `tss.rs`](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/tss.rs#L17), `TSS_CONTROLLER_ACTION_URL` có scheme HTTP. Cryptex path của iDock gọi `TSSRequest::send` trực tiếp. URL tải DDI của iDock dùng HTTPS, là đường riêng. [DDI](../../../crates/idock-ios/src/ddi.rs#L345).
- [shairplay 0.13.0 `README`](https://github.com/metaneutrons/shairplay-rust/blob/6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2/README.md) và [FairPlay provenance](https://github.com/metaneutrons/shairplay-rust/blob/6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2/docs/fairplay-provenance.md), đối chiếu crate metadata. Thẩm tra license không suy ra runtime iPhone support.
- [WMF selection](../../../crates/idock-video/src/wmf.rs#L49), [AirPlay receiver](../../../crates/idock-video/src/airplay.rs#L188), [CoreDevice offer](../../../crates/idock-ios/src/coredevice_stream.rs#L401), [Doctor file check](../../../crates/idock-diagnostics/src/checks.rs#L723), [Inno setup](../../../packaging/windows/idock.iss), [CI](../../../.github/workflows/release.yml).

## E08
### Blocked/Not tested
Không có quyền full Actions logs cho run E02. Chưa có clean Windows VM và signed setup artifacts, exact native GPU decode proof, iPhone/LAN run, old driver/real N edition, clean-host MSVC, release collision rehearsal, signer credentials và legal review. Có thể truy cập internet để đọc nguồn. Không kiểm thử bằng cách cài/gỡ codec, driver, runtime hoặc bật optional features trên host của người dùng.

## E09
### Final verification
Đủ 27 Markdown. Kiểm lần lượt liên kết file tương đối, heading anchors và số dòng tham chiếu. Đối chiếu 32 finding với 14 task, 10 ADR, 16 test case và 10 gate. Mỗi task có acceptance criteria và trường bắt buộc. Đọc lại quyết định Pending, readiness và báo cáo theo phạm vi bằng chứng. Quét định danh/key/token/path cá nhân theo mẫu, dữ liệu E04 chỉ ghi trạng thái. Git HEAD cuối `c7cb068`, `git diff HEAD` không có tracked change, staged diff rỗng, untracked chỉ có 27 Markdown audit. Hash 10 file đã chỉnh từ đầu đều khớp.

## R01–R12 · Nguồn vendor và upstream

| ID | Nguồn | Dùng cho |
|---|---|---|
| R01 | [MFTEnumEx](https://learn.microsoft.com/en-us/windows/win32/api/mfapi/nf-mfapi-mftenumex), [Async MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/asynchronous-mfts), [H.264 Decoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder) | Flags/filter/activation and codec behavior |
| R02 | [D3D11 with Media Foundation](https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation), [D3D12-aware MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-sa-d3d12-aware), [D3D11 WARP/features](https://learn.microsoft.com/en-us/windows/desktop/direct3d11/direct3d-11-1-features) | Actual GPU decoder verification |
| R03 | [Microsoft Media Feature Pack](https://support.microsoft.com/en-us/windows/experience/platform-variants/media-feature-pack-for-windows-n), [HEVC Video Extensions](https://apps.microsoft.com/detail/9nmzlz57r3t7) | Windows N optional feature and restart, official Store path, no redistribution inference |
| R04 | [Windows lifecycle](https://learn.microsoft.com/en-us/windows/release-health/supported-versions-windows-client), [Windows Sandbox](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/), [Hyper-V resource redirect](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/learn-more/use-local-resources-on-hyper-v-virtual-machine-with-vmconnect) | OS/VM matrix and limitations |
| R05 | [Apple Devices Windows](https://support.apple.com/en-mide/guide/devices-windows/mchl5ded2763/1.4/windows/10), [Apple Developer Mode](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device) | official setup context |
| R06 | [GitHub hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [runner-images](https://github.com/actions/runner-images), [Windows Server 2025 matrix source](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md) | Hosted image policy and history, not failed run image |
| R07 | [Build --locked](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [RustSec](https://github.com/RustSec/advisory-db), [OSV querybatch](https://google.github.io/osv.dev/post-v1-querybatch/) | resolution and advisory lookup |
| R08 | [Inno install mode](https://jrsoftware.org/inno-setup/documentation/topic_admininstallmode.htm), [Setup /LOG](https://jrsoftware.org/ishelp/index.php?topic=setupcmdline), [Inno SignTool](https://jrsoftware.org/inno-setup/documentation/topic_setup_signtool.htm) | install scope/log/signer |
| R09 | [FFmpeg legal](https://ffmpeg.org/legal.html), [GNU LGPLv3](https://www.gnu.org/licenses/lgpl-3.0.html), [libde265](https://github.com/strukturag/libde265), [Cisco OpenH264](https://github.com/cisco/openh264) | decoder choice and obligations, review exact terms before shipment |
| R10 | [DLL search order](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order), [Microsoft VC redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist), [SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool) | safe platform imports and signatures |
| R11 | [Actions security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions), [workflow triggers](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow), [artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) | pin actions, scopes, metadata and GITHUB_TOKEN trigger rules |
| R12 | [Microsoft 365/Windows ESU policy context](https://learn.microsoft.com/en-us/lifecycle/faq/windows), [Windows 10 ESU](https://www.microsoft.com/en-us/windows/extended-security-updates) | update/servicing scope by SKU and eligibility |
