# 26 — Evidence and references

Truy cập 2026-12-10 (Asia/Saigon). Source line anchors theo working tree trong phiên audit; tên symbol là locator bền khi line drift. VERIFIED có evidence source/document/run như ghi. INFERRED là suy luận được kiểm thử sau. HYPOTHESIS dùng cho PoC. NOT TESTED là chưa chạy bằng chứng runtime; BLOCKED khi dependency/lab/evidence thiếu; NOT APPLICABLE khi stage không thuộc đường đó.

## E01

**Baseline** — [Cargo workspace](../../../Cargo.toml), [lockfile](../../../Cargo.lock), [toolchain](../../../rust-toolchain.toml), [prior baseline](../production-readiness/01-repository-baseline.md), [implementation progress](../../implementation/production-readiness/IMPLEMENTATION_PROGRESS.md), [validation history](../../implementation/production-readiness/VALIDATION_RESULTS.md). Git HEAD c7cb068dd86273c15f833cf821f55faf7e0a2ae4, main, dirty và thay đổi đồng thời; Rust x86_64-pc-windows-gnu. Cargo lock registry checksums cố định, Git SHA của upstream bên dưới đến từ metadata .cargo_vcs_info.json của tarball theo version, không phải Git dependencies.

## E02

**Source map** — [setup, HID and RTP](../../../crates/idock-ios/src/coredevice_stream.rs#L321), [Wi-Fi pairing](../../../crates/idock-ios/src/wireless.rs), [USB forwarder](../../../crates/idock-ios/src/forwarder.rs), [CoreDevice decoder adapter](../../../crates/idock-video/src/coredevice.rs), [WMF decoder](../../../crates/idock-video/src/wmf.rs#L313), [platform loader](../../../crates/idock-video/src/wmf_platform.rs), [AirPlay bridge](../../../crates/idock-video/src/airplay.rs#L246), [MJPEG](../../../crates/idock-video/src/mjpeg.rs), [AudioOutput](../../../crates/idock-video/src/audio.rs), [WDA input](../../../crates/idock-input/src/wda.rs), [visual surface/texture](../../../crates/idock-window/src/gpu.rs#L614), [mirror Winit](../../../crates/idock-window/src/lib.rs#L372), [Hub](../../../crates/idock-window/src/hub.rs), [config](../../../crates/idock-core/src/config.rs), [tracker](../../../crates/idock-core/src/telemetry.rs), [capability](../../../crates/idock-diagnostics/src/registry.rs), [preflight](../../../crates/idock-cli/src/session_plan.rs), [hotswap](../../../crates/idock-cli/src/hotswap.rs#L194), [fault taxonomy](../../../crates/idock-cli/src/session_recovery.rs), [distribution](../../release/distribution-approval.json). See [finding line refs](25-risk-register.md).

## E03

**Observed tests** — process-local CARGO_TARGET_DIR outside repo. Command: rustup run 1.100.1-x86_64-pc-windows-gnu cargo test --locked --offline --workspace --lib. Lượt đầu exit 1 E0433 (pollster trong registry.rs dòng 69). Manifest sau đó có pollster.workspace. Lượt hai exit 1 E0277 ở hub.rs dòng 2277 (PathBuf với Display). Source sau đó dùng path.display(). Lượt ba exit 0: 26 passed, 0 failed, 1 ignored (screenshot). Core 5, diagnostics 4, input 1, ios 2, tui 0, video 11, window 3. Không có API/hardware performance validation trong kết quả này. Các lượt chạy có source drift đồng thời, dùng command result của từng snapshot riêng và không suy trạng thái CI/release.

**Full workspace** — rustup run 1.100.1-x86_64-pc-windows-gnu cargo test --locked --offline --workspace, exit 0. 32 passed, 0 failed, 3 ignored under default selection (2 explicit MFT lanes và 1 screenshot). CLI 4, thư viện 26, integration 2; doc tests từ workspace không có test cases. Manifest warnings báo unused dependency aes, ctr, mdns-sd trong idock-video. Không thay manifest để xử lý warning trong audit.

**Native smoke** — Strict policy, rustup run 1.100.1-x86_64-pc-windows-gnu cargo test --locked --offline -p idock-video --test native_media -- --ignored --nocapture. Windows dev host, 2 passed, 0 failed, 2 filtered out. Both reports stage fixture_verify, candidate count 1 per codec, outcome pass, 64×64; H.264 2 frames and 95 ms, HEVC 1 frame and 77 ms. Elapsed includes fixture verification/init/decoder and is not a baseline or hardware acceleration result. Reports and build outputs in OS temp.

Existing [native MFT fixtures](../../../crates/idock-video/tests/native_media.rs) là integration lane, [old baseline](../../perf/baseline.md) đo startup/WMF fixture, [startup script](../../../scripts/measure-idock.ps1) đo --version. E2E, renderer-to-photon, source-native FPS, sound và adaptive renegotiation benchmarks của audit này NOT TESTED.

## E04

**Protocol/runtime boundaries** — iPhone, display/driver, iOS private service output, actual negotiated mode, DRM, playback endpoint latency và A/V clock đòi hỏi controlled physical lab. Repo/source chỉ xác minh đường code. Không thực hiện PoC, thay cấu hình iPhone hoặc gửi lệnh private. PoC docs nêu hypothesis và hardware prereqs.

## E05

**Deliverable verification** — Kiểm tra danh sách đúng 30 Markdown, 467 liên kết nội bộ tới file/heading/line, 26 Finding IDs có tham chiếu hai chiều với tasks, 14 ADR IDs, 15 task specs với acceptance criteria, 11 PoC có trạng thái NOT TESTED, 20 validation IDs, 8 gates và DAG 21 edges khớp giữa task specs và roadmap. Scan tài liệu cho secret/private-key/user-path literals. Git scope trong audit chỉ có 30 file Markdown mới. Hai snapshot cuối có cùng hashes cho 120 path ngoài audit đã dirty/untracked, HEAD giữ nguyên, git diff --check exit 0.

## R01

[RFC 3550 RTP/RTCP July 2003](https://www.rfc-editor.org/rfc/rfc3550), [RFC 7798 HEVC RTP March 2016](https://www.rfc-editor.org/rfc/rfc7798). RTP timestamp/sequence/report pairing, packetization/reassembly, HEVC ref/loss handling. Từng extension của wire iDock phải verified riêng trước áp dụng.

## R02

[idevice 0.1.68 crate](https://crates.io/crates/idevice/0.1.68), [pinned negotiation.rs](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/display_stream/negotiation.rs). Code cache version này có build_screen_media_blob_with_fls, AVC PT123, HEVC PT100, write_blob_tail và transport builders. Đây là upstream implementation, không phải giao thức Apple chính thức hoặc quyền đặt encoder runtime.

## R03

[Apple ProMotion developer guidance](https://developer.apple.com/documentation/quartzcore/optimizing-iphone-and-ipad-apps-to-support-promotion-displays), [iPhone 14 Pro tech specs](https://support.apple.com/en-us/111849). Panel adaptive refresh up to 120Hz và app preferred frame pacing; không đưa capture encoder rates cho backend iDock.

## R04

[Appium XCUITest Driver 12.22 settings](https://appium.github.io/appium-xcuitest-driver/12.22/reference/settings/#mjpegserverframerate), [Appium MJPEG source docs](https://github.com/appium/appium-xcuitest-driver/blob/master/docs/guides/mjpeg.md). Settings FPS 1–60, default 10, scale percent và screenshot quality. Không suy ra runner iDock pin hoặc video recording endpoints có cùng cap/control path.

## R05

[shairplay 0.13.0 registry](https://crates.io/crates/shairplay/0.13.0), [commit provenance](https://github.com/metaneutrons/shairplay-rust/tree/6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2/src/raop). Pinned sources src/raop/video.rs và types.rs: VideoPacket timestamp và AudioHandler/AudioSession PCM callback, AP1/AP2 tham chiếu đường xử lý khác. Need same-session clock/routing evidence trên thiết bị; AirPlay của Apple không public cam kết third-party A/V behavior riêng.

## R06

[MF_LOW_LATENCY](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-low-latency), [async MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/asynchronous-mfts), [D3D11 video decoding](https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation). Attribute request không chứng minh acceptance, event-based processing và DXGI device-manager conditions.

## R07

[wgpu SurfaceConfiguration 24.0.5](https://docs.rs/wgpu/24.0.5/wgpu/type.SurfaceConfiguration.html), [winit Window 0.30.13](https://docs.rs/winit/0.30.13/winit/window/struct.Window.html). Surface max latency là hint, request_redraw coalesces, support và compositor result tùy backend. Pinned locally for actual APIs.

## R08

[Windows low latency audio](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/low-latency-audio), [MMDevice](https://learn.microsoft.com/en-us/windows/win32/coreaudio/mmdevice-api), [IAudioClock](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nn-audioclient-iaudioclock), [IMMNotificationClient](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immnotificationclient), [AAC Decoder MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/aac-decoder), [Windows N Media Feature Pack](https://support.microsoft.com/en-us/windows/media-feature-pack-for-windows-n-8622b390-4ce6-43c9-9b42-549e5328e407). Support profile/endpoint per host check.

## R09

[CPAL 0.15.3](https://docs.rs/cpal/0.15.3/cpal/). Windows audio abstraction, device enumeration and typed sample format. In-process callback lifecycle/notifications need probe on iDock pinned build.

## R10

[Apple ReplayKit](https://developer.apple.com/documentation/replaykit), [Apple AirPlay guide](https://support.apple.com/en-us/102661). User-mediated app/broadcast/mirroring APIs and restrictions. No evidence that protected/call/mic/system scopes are equivalent or supported by iDock.

## R11

[FFmpeg legal](https://ffmpeg.org/legal.html), [shairplay licensing upstream](https://github.com/metaneutrons/shairplay-rust/tree/6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2), [current artifact approval](../../release/distribution-approval.json), [prior supply audit](../production-readiness/16-security-licensing-audit.md). Review exact build feature/linkage, applicable license and patent obligations; research is not clearance.

## R12

[Intel PresentMon](https://github.com/GameTechDev/PresentMon). ETW present timeline and metrics. Distinguish submitted, compositor presented and photons via calibration, and own counter semantics.

