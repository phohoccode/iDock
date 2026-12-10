# 20 · Task specification

Mọi task dưới đây là đề xuất để triển khai **sau khi kết thúc audit**. Các file mới chỉ là tên dự kiến. Verify baseline, không reset working tree, giữ mode/UX hiện có theo scope được phê duyệt. Các mã V trong [validation plan](21-validation-test-plan.md) và G trong [release gates](18-production-release-gates.md) là acceptance cross-references. Principles chung: typed errors, bounded timeout/cancel, dữ liệu private không log, no public release without confirmation, no new dependency if review missing.

## T01

**Task ID:** T01.  
**Title:** Tách kiểm thử WMF và dựng schema kết quả native  
**Priority:** P0  
**Related Findings:** F01 F02 F30  
**Related ADRs:** ADR-05 ADR-06  
**Objective:** Dựng CI deterministic và retain strict validation.  
**Current Behavior:** Platform cfg chạy các test new_codec có expect trước build.  
**Expected Behavior:** Default unit suite độc lập codec; native lane báo Missing/InitFail/DecodeFail/Unknown theo contract.  
**Prerequisites:** Snapshot hiện tại, reproducible GNU target, pháp lý fixture synthetic.  
**Dependencies:** —  
**Affected Crates:** idock-video; scripts; CI  
**Existing Files:** crates/idock-video/src/wmf.rs, scripts/release.ps1, .github/workflows/release.yml  
**Proposed New Files:** crates/idock-video/tests/native_media.rs, tests/fixtures/media/manifest.json, scripts/test-native-media.ps1  
**Functions/Symbols:** initializes_real_windows_media_foundation_{hevc,h264}_mft, crop_nv12_planes, NativeTestOutcome  
**Implementation Steps:** Di chuyển environment init assertions vào explicit test target, giữ crop/parser test ở unit. Tạo result schema và fixture manifest. Test harness nhận structured provider state; trước T05, khi detector cũ gộp lỗi phải ghi Unknown hoặc FAIL strict. Đăng ký native report step và gate count/expected disposition. Tách build/test khỏi packaging, ghi runner context public-safe. Sau T05 dùng cùng decoder probe.  
**Technical Constraints:** Không thêm HEVC extension lên hosted để làm test qua. Giữ H.264 và HEVC native test suites.  
**Error Handling:** Absent proven + optional → SKIP reason; candidate error → FAIL; Unknown → INCONCLUSIVE advisory/FAIL required.  
**Edge Cases:** MF DLL vắng, MFT present with init failure, decoder output None, codec available software only, missing fixture, timeout.  
**Security Requirements:** Fixture synthetic/licensed, hash, no iPhone capture or package installation.  
**Performance Requirements:** Hosted timeout per subprocess; paired measurements dùng lab.  
**Testing Requirements:** V04–V07. Fault injections per stage. Strict native chạy có fixture, không depend code fake để chứng minh thực.  
**Acceptance Criteria:** Default suite PASS on clean hosted without HEVC; reports skip and status accurately; strict missing/broken failures checked, both codecs have proper lane.  
**Regression Risks:** Suite bỏ sót test native hoặc alias PASS giả.  
**Rollback Strategy:** Rollback harness layout với strict lane còn giữ. Nếu không có lab, candidate stays blocked.  
**Out of Scope:** Runtime decoder replacement and installing codecs.  
**Open Questions:** Runner ImageVersion của sự cố cũ chưa biết. Ai cung cấp strict host?  

## T02

**Task ID:** T02.  
**Title:** Đóng toolchain và resource contract GNU  
**Priority:** P0  
**Related Findings:** F18 F19 F20 F22  
**Related ADRs:** ADR-06 ADR-10  
**Objective:** Build từ clone mới cài đúng bộ tools và metadata.  
**Current Behavior:** Floating stable, windres PATH, failure ignored, README 1.82.  
**Expected Behavior:** Exact inputs, release target validated, PE icon/version mandatory.  
**Prerequisites:** GNU baseline local và build metadata.  
**Dependencies:** T01 phối hợp selectors; T13 dùng profile.  
**Affected Crates:** workspace, idock-cli, CI  
**Existing Files:** Cargo.toml, Cargo.lock, README.md, crates/idock-cli/build.rs, scripts/release.ps1  
**Proposed New Files:** rust-toolchain.toml, scripts/verify-build-env.ps1, .github/workflows/ci.yml  
**Functions/Symbols:** build.rs::main, VERSIONINFO, IDOCK_EXPORT_ICO_PATH  
**Implementation Steps:** Pin tested Rust and GNU compiler/linker/ISCC versions, prove minimum supported. Use locked commands and explicit target. Resource tool per CARGO_CFG_TARGET_ENV (GNU required, MSVC separate PoC), fail release if icon/resource/link flags wrong. Validate PE version and import list and output from cargo messages. Tidy release README tool prereqs.  
**Technical Constraints:** No dependency updates unrelated to task. Valid SemVer components fit u16 PE. Unicode path and spaces handled.  
**Error Handling:** Actionable missing/incompatible tool or unexpected lockfile delta.  
**Edge Cases:** Paths accented UTF-16, custom target dir, no windres, stale ICO and resource mismatch.  
**Security Requirements:** Verify origin/signature, allowlist tool paths, no simple PATH injection in signing lane.  
**Performance Requirements:** Cold/warm build report, cache key compiler/target/profile. No runtime perf change.  
**Testing Requirements:** V01 V02, scratch clones, deliberate tool absence, compare PE resources and versions.  
**Acceptance Criteria:** Pinned GNU toolchain builds debug and release on two fresh contexts, invalid versions fail strict parsing, and unrelated lockfile entries stay fixed.  
**Regression Risks:** MSVC regression, resource path encoding.  
**Rollback Strategy:** Keep GNU stable previous pinned tuple and release block for unverified fallback.  
**Out of Scope:** MSVC default migration or automatic install.  
**Open Questions:** Minimum Rust actually shipped and hosted runner chosen by owner/evidence.  

## T03

**Task ID:** T03.  
**Title:** Review AirPlay/DDI rights và khóa supply-chain triage  
**Priority:** P0  
**Related Findings:** F14 F22 F24 F25 F28  
**Related ADRs:** ADR-04 ADR-06  
**Objective:** Make distribution authorization, notices and SBOM review gate concrete.  
**Current Behavior:** shairplay LGPL with default FairPlay, sparse notices, mutable refs and known advisory matches.  
**Expected Behavior:** Packaged candidate only when license and reachability resolved, separate signer trust.  
**Prerequisites:** Evidence E06/E07, exact pinned sources, owner/legal.  
**Dependencies:** —; gate T09 T10 T13  
**Affected Crates:** workspace, video, ios, packaging  
**Existing Files:** crates/idock-video/Cargo.toml, Cargo.lock, Cargo.toml, LICENSE-APACHE, scripts/release.ps1  
**Proposed New Files:** THIRD-PARTY-NOTICES.txt, docs/release/third-party-policy.md, CI-generated SBOM and approval record  
**Functions/Symbols:** shairplay features, idevice DDI paths, dependency review job  
**Implementation Steps:** Review exact shairplay library and FairPlay provenance. Record combined work linkage and §4 obligations and full license texts. Validate DDI source and permitted use/redistribution. Run OSV/RustSec/deny scan by target; triage code reach and platform flags; obtain approval for exact distribution policy.  
**Technical Constraints:** Pending legal stops public ship. No dependency purge, reconfigure AirPlay or redistribute asset without owner decision.  
**Error Handling:** Unresolved license/security provenance = blocking, invalid input ref bail.  
**Edge Cases:** If forced disable AirPlay, explicit build profile and unchanged claims only where qualified. Optional linked code still audited even UI off.  
**Security Requirements:** No signing keys in CI build. Findings limited to defensive remediation/triage.  
**Performance Requirements:** Measure artifact delta for notice/source/helper. Do not introduce load cost until chosen.  
**Testing Requirements:** V15, signed content manifest includes source and license of distributed components.  
**Acceptance Criteria:** Release evidence covers LGPL/FairPlay/DDI/patent scope, seven advisory groups triaged, mismatch between staged assets and approval fails gate.  
**Regression Risks:** Turning off FairPlay can break existing AirPlay sessions. License text alone cannot close rights.  
**Rollback Strategy:** Freeze publish; retain previous working release with versioned compliance evidence.  
**Out of Scope:** Legal advice, changing upstream algorithms or modifying dependencies in audit.  
**Open Questions:** Commercial jurisdiction, AirPlay availability tradeoff, signing provider and legal reviewer.  

## T04

**Task ID:** T04.  
**Title:** Isolate WMF khỏi loader startup và đánh giá N  
**Priority:** P0  
**Related Findings:** F03 F05 F19 F32  
**Related ADRs:** ADR-01 ADR-07 ADR-10  
**Objective:** App can open diagnostics and permitted features without MF.  
**Current Behavior:** PE directly imports mfplat.dll.  
**Expected Behavior:** Lazy failure at feature preflight, suitable error before streaming.  
**Prerequisites:** T02 target matrix, Windows N snapshot with MF absent.  
**Dependencies:** T02; T05 integrate at interface.  
**Affected Crates:** video, cli, diagnostics  
**Existing Files:** crates/idock-video/src/wmf.rs, crates/idock-cli/src/main.rs, crates/idock-diagnostics/src/checks.rs  
**Proposed New Files:** PoC crates/idock-video/src/wmf_platform.rs or separately reviewed crates/idock-media-host (pending)  
**Functions/Symbols:** WmfPlatform::try_load, StartupFailure; MFStartup and related imported exports  
**Implementation Steps:** Inventory all imports and retained link symbols; test native function table secure System32 dynamic loading or validated target delay-load failure handling. Compare signed companion helper with bounded IPC if one EXE strategy fails. Feature factory returns typed error before opening treatment. Rebuild PE and check transitive startup dependencies. Verify actual GUI, CLI and demo/WDA on N before and after MFP (with restart).  
**Technical Constraints:** Do not edit system dirs to simulate missing DLL, no insecure basename search. Do not choose helper/delay loading until PoC documented.  
**Error Handling:** LibraryNotFound vs export missing vs access denied vs MFStartup HRESULT; show stage without crash.  
**Edge Cases:** MSVC/GNU differences, user without admin, MF DLL partly present, driver-triggered dynamic imports.  
**Security Requirements:** System32-only loading, no bundled Windows DLL, helper signed installation in trust boundary.  
**Performance Requirements:** Load lazily; compare startup on MF vs no MF and IPC overhead if applicable.  
**Testing Requirements:** V03 V05. Negative test in actual absent runtime OS and positive codec feature.  
**Acceptance Criteria:** PE startup dependency closure excludes mandatory MF or alternate validated distribution. Same artifact starts GUI/CLI on no MF with clear feature limitations.  
**Regression Risks:** COM functions could be lost or timing drift, helper breaks standalone.  
**Rollback Strategy:** Revert runtime code and restrict OS scope explicitly with owner approval; release blocked until decision.  
**Out of Scope:** Software HEVC bundle or changing install system policy.  
**Open Questions:** Can GNU implement reliable lazy loading of all imports with current bindings?  

## T05

**Task ID:** T05.  
**Title:** Native decoder contract, typed stage và frame geometry  
**Priority:** P1  
**Related Findings:** F02 F04 F05 F26 F29  
**Related ADRs:** ADR-01 ADR-03 ADR-05  
**Objective:** Reliable probe/runtime decoder based on one factory and true output.  
**Current Behavior:** Enumeration and activation collapse, init PASS without output.  
**Expected Behavior:** Verified candidate, typed failures, safe frame layout and decoder worker lifecycle.  
**Prerequisites:** T01 native suite. T04 loader interface before integration.  
**Dependencies:** T01; T04 integration; T12 baseline inputs.  
**Affected Crates:** video, window, core  
**Existing Files:** crates/idock-video/src/wmf.rs, coredevice.rs, airplay.rs in same src, crates/idock-window/src/gpu.rs  
**Proposed New Files:** crates/idock-video/src/decoder.rs (if needed), fixtures from T01  
**Functions/Symbols:** new_codec, create_decoder_mft, configure_types, drain_one_output, crop_nv12_planes, DecoderProbe  
**Implementation Steps:** Return EnumEvidence/ActivationFailure per candidate, iterate configure failures, distinguish synchronous from asynch unsupported. Use RAII for MF/COM arrays/locks on thread. Validate arithmetic/stride/visible dimensions/actual byte length and finite format changes. Use bounded async if approved separately. Reuse decoder initialization for preflight and fixture; split format info from active decode acceleration.  
**Technical Constraints:** No color/crop regression, no unconditional unsafe Send for COM wrapper, no undisclosed P010 assumption.  
**Error Handling:** Typed Missing/Unknown/Init/Format/Decode, first valid sample required; preserve HRESULT and budget.  
**Edge Cases:** Odd widths/stride, stream change malformed, no MFT registered, transform discovered but configuration rejected, canceled decode.  
**Security Requirements:** Bounds and ownership re-review, no raw data in events, input limits; avoid loading arbitrary transform module from user paths.  
**Performance Requirements:** Keep decoder thread distinct and queue bounded, report copies, fixture benchmarks vs baseline.  
**Testing Requirements:** V05–V07 V16. Control environment verify same output data, do not classify HW by GPU present.  
**Acceptance Criteria:** Existing frame geometry tests PASS, real AVC/HEVC fixture on strict host PASS, structured failures for injected cases and observed native missing.  
**Regression Risks:** MFT compatibility/crop/rotation or decoder worker shutdown.  
**Rollback Strategy:** Keep legacy factory behind internal dev-only toggle during trial; production requires verified candidate.  
**Out of Scope:** Software HEVC and undocumented protocol negotiation.  
**Open Questions:** Native async/D3D11 design and required GPU profile remain pending.  

## T06

**Task ID:** T06.  
**Title:** Registry cùng session planner cho GUI/CLI/TUI  
**Priority:** P1  
**Related Findings:** F05 F09 F10 F12 F32  
**Related ADRs:** ADR-02 ADR-03 ADR-08  
**Objective:** Preflight and consistent mode eligibility across entrypoints.  
**Current Behavior:** Hub CoreDevice start and CLI fallback duplicate. Doctor independent checkers.  
**Expected Behavior:** Component provider statuses produce one planned backend and clear actions.  
**Prerequisites:** T04 boundary, T05 codec/probe contract.  
**Dependencies:** T04 T05  
**Affected Crates:** core, diagnostics, cli, ios, window  
**Existing Files:** crates/idock-core/src/config.rs, error.rs; crates/idock-diagnostics/src/checks.rs; crates/idock-cli/src/main.rs, gui_backend.rs; crates/idock-window/src/hub.rs  
**Proposed New Files:** crates/idock-core/src/capability.rs, crates/idock-diagnostics/src/registry.rs, crates/idock-cli/src/session_plan.rs  
**Functions/Symbols:** CapabilityKey/State, Probe, Registry::request_recheck, FeatureDecision, evaluate_preflight, HubBackendCallbacks  
**Implementation Steps:** Implement scoped typed model and adapters to existing inspect/wireless/usbmuxd and probe/renderer. Use deadlines, async worker, generation TTL and invalidation. Define mode policy replace duplicated branching and avoid side effects for status. Wire doctor projection and Hub events. Keep CLI options wda-url/wifi/udid defaults. Preserve one frame owner per plan.  
**Technical Constraints:** Unknown distinct from unsupported, mode optional cannot block startup. No network probe mutates OS.  
**Error Handling:** Map denied/timeouts to Unknown and provide retry. Repeated warnings aggregated; preflight missing codec gives safe actions.  
**Edge Cases:** Lost device while probing, stale Wi-Fi metadata, graphics unavailable, explicit --wifi with cable present, multi-device concurrency.  
**Security Requirements:** Read-only profiles, alias in reports, local trust only and no setup from probe.  
**Performance Requirements:** Cache singleflight, amortize targeted probe, avoid stale read under driver/device changes.  
**Testing Requirements:** V04 V05 V08 V09. Fake provider edge cases and real selected host checks.  
**Acceptance Criteria:** For one capability snapshot, doctor and planner report same outcome. Hub shows actionable limit and never launches unsupported black video.  
**Regression Risks:** Entry option precedence and statuses in TUI.  
**Rollback Strategy:** Keep existing options and additive adapters; revert entrypoints before deleting provider layer.  
**Out of Scope:** UI design polish, signing, external decoder.  
**Open Questions:** Windows support minimum from owner and T04.  

## T07

**Task ID:** T07.  
**Title:** Recovery budget, input identity và cleanup  
**Priority:** P1  
**Related Findings:** F06 F07 F08 F29  
**Related ADRs:** ADR-08  
**Objective:** Keep reliable same-device recovery and avoid leaks.  
**Current Behavior:** EOF indistinct, retries forever, fallback first USB other device.  
**Expected Behavior:** Typed pump result and bounded owner-driven retry with peer binding.  
**Prerequisites:** T06 plan and T05 typed errors.  
**Dependencies:** T06  
**Affected Crates:** cli, ios, video, core  
**Existing Files:** crates/idock-cli/src/hotswap.rs; crates/idock-ios/src/coredevice_stream.rs, forwarder.rs, wireless.rs; crates/idock-video/src/mjpeg.rs  
**Proposed New Files:** crates/idock-cli/src/session_recovery.rs only if isolated pure state logic  
**Functions/Symbols:** RunningPump, find_usb_device, spawn_hotswap_supervisor, PumpExit, FaultClass  
**Implementation Steps:** Replace oneshot unit with typed result. Bind exact device identity; no fallback to first enumerated after start. Track first/last valid video and input readiness, not audio packets. Detect sleep, close/abort child connectors, increment generation before accepting frames from next pump. Budget backoff with jitter, cancel and park terminal pending user action. Implement scoped shutdown handles.  
**Technical Constraints:** One active turn/session. Preserve last frame safely and mark stale, prevent input leak between generations.  
**Error Handling:** Permanent capability errors no reconnect. Transport reuse with same peer, timer and bounded retry.  
**Edge Cases:** Multi-device replug, touch pressed during switch, net flap/audio-packet-only, stale frame, shutdown during connect and noninterruptible COM trap.  
**Security Requirements:** Enforce identity against saved records, no key in diagnostics and explicit reader cancellation.  
**Performance Requirements:** Saturating bounded queues, no extra data plane allocations outside affected copying and timer.  
**Testing Requirements:** V08 V09 V10 V16 with fake clock and physical iPhone set.  
**Acceptance Criteria:** No command sent to different device, retry stops at budget, both after unplug/replug and all cancellation phases, active resource counts return to idle.  
**Regression Risks:** Race with script current tests, HUD connectivity misleading.  
**Rollback Strategy:** Feature flag for new recovery stages only during development; never roll back identity guard.  
**Out of Scope:** Adding iOS management functions.  
**Open Questions:** Calibrate retry/first frame budget from lab.  

## T08

**Task ID:** T08.  
**Title:** Một producer cho mỗi mirror, GPU recovery và backend actions  
**Priority:** P1  
**Related Findings:** F04 F08 F09 F10 F11 F29 F32  
**Related ADRs:** ADR-01 ADR-02 ADR-08  
**Objective:** Frame/input ownership and transparent degradation instead of black panel.  
**Current Behavior:** CLI AirPlay/MJPEG co-produce; Hub fails GPU init early, stub features visible.  
**Expected Behavior:** Selected source only, usable fallback per mode and surface recovery.  
**Prerequisites:** T06 planner, T07 generation, T12 performance baseline.  
**Dependencies:** T06 T07 T12  
**Affected Crates:** cli, window, video, input  
**Existing Files:** crates/idock-cli/src/main.rs, gui_backend.rs; crates/idock-window/src/hub.rs, gpu.rs, lib.rs; crates/idock-video/src/airplay.rs  
**Proposed New Files:** No new crate. Optional renderer_recovery.rs if isolates pure decision logic  
**Functions/Symbols:** run_device_mirror, GpuRenderer::new/render, HubGpuSurface::create, probe-stream, InputBackend capability flags  
**Implementation Steps:** Choose exact route from plan, launch valid input/decoder, introduce first-frame readiness event. Route manual AirPlay view-only after codec negotiation, separate WDA UI compatibility route. Ensure GPU tries next backend on request_device/configure failure; handle surface errors vs device reset. Preserve crop, layout and shortcuts; disable unsupported controls by capability. Return CLI failure if zero frames.  
**Technical Constraints:** Current orientation/crop changes preserved. No automatic switching to different functionality without user plan.  
**Error Handling:** Map listen failure, no decoder, black frame timeout, device lost/recreate exhaustion.  
**Edge Cases:** AirPlay codec late config, network port busy, simulated missing adapter, device lost after sleep, stale watcher, no clipboard.  
**Security Requirements:** Explicit listener scope, no development fake input accepted as physical apply.  
**Performance Requirements:** Dedicated GPU recovery budget. Test no frame pacing regressions or QoS degrade implicit.  
**Testing Requirements:** V06 V10 V11 V16. Match mode telemetry to source, present actual frame and input states.  
**Acceptance Criteria:** No shared competing frame writers. Decoder/present failure creates UX state, no hanging black mirror, version of bind and GPU evidence kept.  
**Regression Risks:** Older drivers, transition rendering, aspect/orientation and box layout.  
**Rollback Strategy:** Restore stable wgpu backend selection behind local feature during trial. Keep one-producer contract.  
**Out of Scope:** Full GUI rewrite, audio implementation, unapproved HEVC alternative.  
**Open Questions:** Approve default WDA/disabled AirPlay behavior if license not resolved.  

## T09

**Task ID:** T09.  
**Title:** PoC decoder alternative, format và negotiation  
**Priority:** P1 nghiên cứu · Pending  
**Related Findings:** F02 F04 F10 F25 F29  
**Related ADRs:** ADR-01 ADR-02 ADR-04  
**Objective:** Make evidence for future decoder choice without production integration.  
**Current Behavior:** Native WMF and MJPEG only; no evidence CoreDevice AVC.  
**Expected Behavior:** Candidate decision record with compatibility, size, quality, performance, legal + maintenance.  
**Prerequisites:** T03 rights review and T05 fixture. Host CPU/GPU profiles selected.  
**Dependencies:** T03 T05 T12  
**Affected Crates:** video, ios (research), window (visual validation)  
**Existing Files:** crates/idock-video/src/wmf.rs, airplay.rs; crates/idock-ios/src/coredevice_stream.rs  
**Proposed New Files:** PoC artifacts in isolated scratch workspace, attach reproducible report to ADR; no production new files before approval  
**Functions/Symbols:** Decoder candidate comparator; VideoFrame metadata; shairplay::VideoHandler  
**Implementation Steps:** Benchmark WMF sync vs D3D11 aware/async and software FFmpeg/libde265 legally available fixture builds. Inspect config permissions, H.264 AirPlay advertisement feasibility on controlled devices, record actually negotiated codec. Validate NV12/HDR policy and quality. Reject CoreDevice H.264 until actual offer+parser+device proof. Return to decision owner.  
**Technical Constraints:** No automatic download/redistribution; feature/protocol changes require ADR clearance.  
**Error Handling:** Explicit out-of-scope and fail safely at unsupported profiles or missing equipment.  
**Edge Cases:** No HEVC runtime, older iGPU, disconnect before codec frame, small/corrupt fixture, event pipeline stalls.  
**Security Requirements:** Signed source/pinned build, host isolation, consent and no personal recording/tunnel dump.  
**Performance Requirements:** Use baseline budgets and exact codec/profile. Measure measured-on-device metrics and package bytes.  
**Testing Requirements:** V06 V07 V11 V16 with synthetic and lab fixtures, no new required libs in candidate until reviewed.  
**Acceptance Criteria:** Matrix contains actual measurements, independent legal prerequisites and explicit choose/defer decision. Pending stays pending until clearance.  
**Regression Risks:** Changing codec can regress device compatibility/colors/latency.  
**Rollback Strategy:** Discard sandbox candidate, no prod change.  
**Out of Scope:** Delivery of FFmpeg or enabling HEVC negotiation.  
**Open Questions:** Business need for offline HEVC, jurisdictions, approved maintenance capacity.  

## T10

**Task ID:** T10.  
**Title:** Hardening paths, pairing, DDI và firewall  
**Priority:** P2  
**Related Findings:** F12 F13 F14 F15 F16 F17 F27  
**Related ADRs:** ADR-03 ADR-04 ADR-09  
**Objective:** User data safe, setup accurately scoped and recoverable.  
**Current Behavior:** Relative/CWD paths, raw cache file, unscoped rule, raw metadata and weak redaction.  
**Expected Behavior:** Atomic verified setup and storage, consent-driven actions and sanitized report data source.  
**Prerequisites:** T03 rights/source selection, T06 capability/action storage contract.  
**Dependencies:** T03 T06  
**Affected Crates:** core, ios, cli, diagnostics, window  
**Existing Files:** crates/idock-core/src/config.rs; crates/idock-ios/src/wireless.rs, ddi.rs; crates/idock-diagnostics/src/checks.rs, fix.rs; crates/idock-window/src/lib.rs  
**Proposed New Files:** crates/idock-core/src/platform_paths.rs, crates/idock-ios/src/pairing_store.rs if migration needs isolation  
**Functions/Symbols:** IdockConfig::load_or_default/save, ensure_cached_file, apply_fix, save_screenshot, WirelessPairingMeta  
**Implementation Steps:** Define Known Folder paths and atomic writes, preserve/copy verified old data, add secret ACL/DPAPI strategy with owner permission and explicit forget. DDI use owner-approved manifest/pin/digest and bounded stream, key by iOS build, trust TSS independently. Separate pure probe and typed user action with exact firewall preview, admin and LocalSubnet scope. Use generated actions only, audit backup/log/export.  
**Technical Constraints:** No destructive migration, no automatic elevation, no unapproved Apple/Store downloads. Verify upstream and Apple support for TSS over TLS before changing transport, and retain ticket verification.  
**Error Handling:** Show permission denied, offline/ticket missing, integrity mismatch and pending restart separately. Failed write leaves previous valid data.  
**Edge Cases:** Access denied, long/Unicode paths, incomplete/corrupt cache, link or reparse path, two writers, existing user firewall policy.  
**Security Requirements:** DPAPI key never in reports, least privilege ACL, source signing/digest, preserve key lifetime. No execute command from config.  
**Performance Requirements:** No network at startup, stream DDI not full buffer if upcoming API permits, measured memory cap.  
**Testing Requirements:** V03 V08 V11 V12 V14 V15 synthetic seeds and signal sizes.  
**Acceptance Criteria:** TSS/DDI rejected when assets not proven, paired settings import still work, firewall action exact/consented, no raw pairing/host secrets in outputs.  
**Regression Risks:** Migration corrupts current WDA/paired setup, LAN rule becomes overly strict.  
**Rollback Strategy:** Keep migration read-old/create-new and app data backup protections, disable risky setup action.  
**Out of Scope:** Add codec/driver installers, insecure plaintext key migration.  
**Open Questions:** Official lawful DDI source, user explicit security policies and DPAPI compatibility.  

## T11

**Task ID:** T11.  
**Title:** First launch, Doctor UX và report schema  
**Priority:** P3  
**Related Findings:** F05 F11 F12 F13 F16 F31 F32  
**Related ADRs:** ADR-03 ADR-07 ADR-09  
**Objective:** Expose real feature availability and shareable local evidence.  
**Current Behavior:** Legacy 8 layers, toast-heavy failure, HW assertions and clipboard/IME claims.  
**Expected Behavior:** Quick Setup capability statuses and user choices, default safe JSON, accessible CLI on GPU fail.  
**Prerequisites:** T06 snapshot, T10 action contracts, T08 backend behavior.  
**Dependencies:** T06 T08 T10  
**Affected Crates:** diagnostics, core, cli, window, tui  
**Existing Files:** crates/idock-diagnostics/src/model.rs, checks.rs; crates/idock-window/src/hub.rs, ios_ui.rs; crates/idock-cli/src/main.rs, gui_backend.rs; crates/idock-tui/src/lib.rs; README.md  
**Proposed New Files:** Optional diagnostics/src/export.rs, UX fixtures in existing harness  
**Functions/Symbols:** DiagnosticReport::redacted, CheckStatus, HubEvent, draw_ios_devices_tab/draw_ios_doctor_tab, print_diagnostic_report  
**Implementation Steps:** Add versioned report projection and allowlist safe technical details; preserve old keys needed for CLI consumers. Implement first launch status and CTA review in existing GUI style. Bridge async recheck and lifecycle results to UI and TUI. Add Win32 minimal message/dialog startup failure for no UI surface. Update user docs from capability matrix.  
**Technical Constraints:** No full UI rewrite, preserve palette/shortcuts, keyboard focus, native view-only semantics. No personal data from plain messages.  
**Error Handling:** Display proper action tone for Unknown vs Unsupported vs Missing vs Permanent. Report export never contains unsafe debug fallback.  
**Edge Cases:** No phone, GPU init failure before first paint, Unicode device name, denied setup, DDI/capability stale, CLI detached from parent console.  
**Security Requirements:** Export only user-invoked. Coarse alias, no secret fields and no sending.  
**Performance Requirements:** Status updates coalesced, render responsive during blocked probes, limit on error retention.  
**Testing Requirements:** V08 V12 V14. UX DPI 100/150/200 and first launch scenario track.  
**Acceptance Criteria:** JSON test fixtures parse claimed fields, exact failure route visible with valid actions and no user data leaked, current UI work preserved.  
**Regression Risks:** Legacy doctor consumers, stale toast overlay, layout clipping.  
**Rollback Strategy:** Retain V1 schema migration/projection while fixing V2; keep corrected redaction mandatory.  
**Out of Scope:** Audio/video recording, GUI restyle.  
**Open Questions:** Owner confirms which backlog limitations to document vs resolve.  

## T12

**Task ID:** T12.  
**Title:** Đo baseline thật và định nghĩa regression budget  
**Priority:** P4, khởi động sớm  
**Related Findings:** F04 F08 F26 F29  
**Related ADRs:** ADR-01 ADR-06 ADR-08  
**Objective:** Measure before optimize and quantify release constraints.  
**Current Behavior:** record_frame counts decode as rendered, no confirmed hardware flag.  
**Expected Behavior:** Fixture and device metrics tied to exact binary and environment.  
**Prerequisites:** Lab machines/pinned drivers, synthetic fixtures and user consent for device run.  
**Dependencies:** Can start alongside T01/T02, feed T08/T09/T14  
**Affected Crates:** core, video, window, cli  
**Existing Files:** crates/idock-core/src/telemetry.rs, crates/idock-video/src/coredevice.rs, wmf.rs; crates/idock-window/src/gpu.rs, lib.rs; crates/idock-cli/src/main.rs  
**Proposed New Files:** scripts/measure-idock.ps1, docs/perf/baseline.md, QA synthetic clips when approved  
**Functions/Symbols:** TelemetryTracker::record_frame, frame_seq, present counters, input RTT, recovery event timestamps  
**Implementation Steps:** Write measurement schema for ingress/decode/present/drop and clock use. Capture baseline existing using nonintrusive local harness before runtime changes. Separate A/A noise and A/B paired runs, label process-only startup vs visible Hub, clean and loaded cases. Agree budgets from actual baseline. Gate budget once reviewed.  
**Technical Constraints:** No artificial 60FPS metrics and no baseline carry across materially different environments.  
**Error Handling:** Benchmark environment drift = invalid sample, missing lab evidence = blocked gate.  
**Edge Cases:** GPU wake/spin, fallback CPU mode, hot switch with stale frames, absence of output endpoint.  
**Security Requirements:** Consent captures only controlled test apps, safe counters no screen capture by default.  
**Performance Requirements:** Probe overhead bounded, no synchronization/contention in hot path; compare instrumentation on/off.  
**Testing Requirements:** V16 on fixed lab. Include watch dropped frames and rendered stage tests.  
**Acceptance Criteria:** Raw samples/count/generation context replayable, budgets approved and documented, no performance claim if not measured.  
**Regression Risks:** Instrumentation itself changes decode latency.  
**Rollback Strategy:** Use read-only external runner and turn off tracing bursts; keep schema stable.  
**Out of Scope:** Optimization without a measured regression.  
**Open Questions:** Input-to-photon apparatus and release performance tolerance owner.  

## T13

**Task ID:** T13.  
**Title:** Stage immutable, installer per-user và pipeline publish  
**Priority:** P0  
**Related Findings:** F19 F20 F21 F22 F23 F24 F25 F30  
**Related ADRs:** ADR-04 ADR-06 ADR-07 ADR-10  
**Objective:** Wrap manual release around one signed candidate and fail closed.  
**Current Behavior:** Tag committed first, broad write, current installer can miss artifact and PATH ownership.  
**Expected Behavior:** Protected dispatch pipeline pins candidate gates, per-user install, no stale outputs.  
**Prerequisites:** T02 release config, T03 legal outputs, T04 PE policy, environment credentials approved.  
**Dependencies:** T01 T02 T03 T04. T14 required for public publishing.  
**Affected Crates:** cli build, CI, packaging  
**Existing Files:** scripts/release.ps1, scripts/generate-release-notes.ps1, packaging/windows/idock.iss, .github/workflows/release.yml  
**Proposed New Files:** scripts/validate-release-artifacts.ps1, .github/workflows/ci.yml from T02, optional isolated version/stage/sign scripts  
**Functions/Symbols:** ReleaseCandidateManifest, ResolveVersion, StageArtifactSet, AddToUserPath/RemoveFromUserPath  
**Implementation Steps:** Separate explicit candidate version/worktree/status from packager, allow only manual public publish. Validate committed ref/Changelog, fatal command/step failures, compile signing and data-preserving upgrade. Normalize/track PATH ownership including scope and preserve unrelated entries. Build once, sign EXE then package/sign installer/uninstaller, generate SHA/SBOM, verify before gated publish and idempotent resume.  
**Technical Constraints:** Any version mode explicit, no tag pushed by test path, no wildcard process kill, release manifest binds test and signed output, never attach local debug artifacts.  
**Error Handling:** Fail on missing ISCC/metadata/files/rights/signature, ref collision, invalid version, expired approval. Ref state reconciled on retry.  
**Edge Cases:** Pre-existing PATH and two users, in-use EXE, reinstall/downgrade, event concurrency and stale artifacts, signing timestamp outage.  
**Security Requirements:** Least privileges for job stages, actions full SHA, private credentials, secure signer, artifact integrity and audit trail.  
**Performance Requirements:** Comparable size vs baseline, avoid building twice, dedup stage SHA under reproducibility policy.  
**Testing Requirements:** V01 V02 V12 V13 V15 with isolated refs and controlled failures.  
**Acceptance Criteria:** No publish on concurrent/failed gates, all public artifacts same commit/version/digest, install/upgrade/uninstall verified on clean standard user, explicit approval gates.  
**Regression Risks:** CLI discovery, PATH behavior, release workflow docs/installer defaults.  
**Rollback Strategy:** Preserve last verified artifacts and manifest, suspend release rather than force tag rewrite; new patch if published mistake.  
**Out of Scope:** Actual public publish without approval, optional third-party setup.  
**Open Questions:** Secure sign service, CI provider features and protected ref policy.  

## T14

**Task ID:** T14.  
**Title:** Run release validation và đóng gate bằng chứng  
**Priority:** P0  
**Related Findings:** F01 F03 F07 F24 F25 F28 F29 F30 F31  
**Related ADRs:** ADR-05 ADR-06 ADR-07  
**Objective:** Decide readiness from exact artifact, not an ad hoc score.  
**Current Behavior:** No clean smoke/physical/native fixture evidence in workflow.  
**Expected Behavior:** G01–G10 evaluated per approved compatibility matrix.  
**Prerequisites:** T03 legal, T04, T08, T10, T11, T12, T13 outputs and suitable labs.  
**Dependencies:** T01–T08 T10–T13, T09 only when selected in that candidate.  
**Affected Crates:** QA, CI, packaging, documentation  
**Existing Files:** docs/audits/production-readiness/18-production-release-gates.md; .github/workflows/release.yml; release metadata artifacts  
**Proposed New Files:** Per-candidate validation reports and matrix linked from evidence artifact  
**Functions/Symbols:** GateEvidence, strict result, compatibility scope, protected approval  
**Implementation Steps:** Build candidate with source/target manifest; verify test counts and negative capabilities. Validate clean install/portable, real iPhone lifecycle, signed release SHA and needed performance. Record fail/skip reasons and compare to release notes. Escalate unresolved gate to owner. Run dry-run publish transaction in temporary refs rights approved, verify no mutation on fail.  
**Technical Constraints:** No fake pass or use unsupported host as proxy. Manual publish separate.  
**Error Handling:** Missing required capability/license/environment blocks claim or release, with explicit owner scope change.  
**Edge Cases:** Fresh host, two phones, offline/no MF/old GPU path, kernel/driver installation denied, signer unavailable, token revoked.  
**Security Requirements:** Ensure evidence sanitized, published proof/notes contain no sensitive info or hidden privilege grants.  
**Performance Requirements:** Performance only on same environment, approve known limits before batch.  
**Testing Requirements:** V01–V16 as scoped, require G01–G10 semantics.  
**Acceptance Criteria:** All Mandatory gates PASS, conditional gates PASS where triggered, scoped test evidence for hardware claims, owner signs exact RC.  
**Regression Risks:** Moving baseline and lost reproducibility.  
**Rollback Strategy:** Restore last verified installable version through normal procedure; no unsigned publish.  
**Out of Scope:** Actual release approval/deployment and implementing Pending outcome.  
**Open Questions:** Confirm desktop editions, physical test device coverage, signing access and acceptable feature limitations.
