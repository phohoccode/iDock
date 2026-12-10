# 17 · Architecture Decision Records

Status Recommended đề nghị triển khai sau audit trong phạm vi task. Pending yêu cầu kết quả PoC hoặc quyền phân phối trước khi chốt. Cost S/M/L theo scope kỹ thuật, không là estimate ngày. Mỗi validation gắn với [test plan](21-validation-test-plan.md).

## ADR-01
### Ưu tiên decoder native đã kiểm tra · Recommended
- Context/current/problem: GPU renderer nhận NV12, WMF ưu tiên sync nhưng gộp enum, activation và label hardware. H.264/HEVC có requirements khác. [F02](22-risk-register.md#f02), [F04](22-risk-register.md#f04).
- Alternatives/feasibility: giữ WMF sync ở first production pass, thêm đúng async D3D11/DXVA sau PoC, Direct D3D12 hoặc software library là những đường riêng. CoreDevice offer HEVC.
- Compatibility/performance: giữ decoded pixels/stride/PTS, cùng renderer. Hardware claim yêu cầu frame evidence. Startup probing lazy và bounded, native performance chưa đo.
- Security/licensing/cost: MFT OS-managed, FFI thread confinement, no DLL copy. M; hardware L. Reject chọn transform đầu tiên qua enum như bằng chứng hardware.
- Decision/trade-offs: expose candidates và typed stage; chọn supported synchronous path theo codec/profile, khi queue stream đổi chỉ thử lại candidate được phép. Nếu chỉ có async, current implementation phải báo unsupported format/pending path thay vì lock-up.
- Preconditions/validation: T01 fixture harness, T04 import strategy, then T05 real frames and strict no fake PASS. Async DXVA selection Pending.

## ADR-02
### Thiếu HEVC dùng feature fallback, bundled HEVC Pending
- Context/current/problem: CoreDevice đã negotiate HEVC. WDA MJPEG riêng và AirPlay H.264/HEVC phụ thuộc peer. Không có fallback decoder bundled. [F10](22-risk-register.md#f10).
- Alternatives/feasibility: HEVC MFT khác cùng format, Store setup, WDA nếu đủ điều kiện, AirPlay view only khi có codec được gửi. FFmpeg/libde265 PoC nếu product cần offline và pháp lý cho phép. Reject hứa CoreDevice đổi sang H.264, OpenH264 xử lý HEVC hoặc tự tải codec.
- Compatibility/performance: session type changes quality/HID semantics. Offer explicit choices; no silent fallback from real-time HID to WDA. Test quality and resource budgets before approval.
- Security/licensing/cost: M for planner, L for bundle. Signature, SBOM, codec patents and LGPL obligations if bundled. HEVC Extension qua kênh chính thức.
- Decision/trade-offs: use same native codec when possible, clear feature limited state when absent. Preserve single app UX, bundle candidate pending based on evidence.
- Preconditions/validation: V06/V07 and V11/V16, T09 PoC; actual media profile FFI tests and packet evidence.

## ADR-03
### Mở rộng Doctor thành projection của capability registry · Recommended
- Context/current/problem: doctor file-existence E802, adapters E801 và other probes disagree with actual startup. [F05](22-risk-register.md#f05), [F09](22-risk-register.md#f09), [F12](22-risk-register.md#f12).
- Alternatives/feasibility: existing per-crate providers + single registry vs second service/duplicate probing. Reject duplicate systems. Dependency injection avoids cycle.
- Compatibility/performance: keep E-codes/legacy JSON projection, versioned v2, lazy singleflight and expiry. Raced result gated by generation.
- Security/licensing/cost: low data, read-only checks, safe messages, no extra deps. M.
- Decision/trade-offs: typed status fits multiple modes, requires orchestration change. Unknown remains distinct. 
- Preconditions/validation: T05 stage data, T06 contract, validate unsupported/absent/timeout/active profile mismatch.

## ADR-04
### System-managed setup và licensed distribution · Recommended / release legal Pending
- Context/current/problem: DDI mutable external paths, bundled shairplay LGPL. No HEVC or Apple redist proof. [F14](22-risk-register.md#f14), [F25](22-risk-register.md#f25).
- Alternatives/feasibility: official user setup, approved offline package via IT, bundled third-party eligible only after rights. Reject automated codec/driver installation and arbitrary binary downloads.
- Compatibility/performance: offline feature subsets acceptable if user approves; package smaller, lazy assets. DDI cache keyed/integrity verified.
- Security/licensing/cost: signatures/hash, approved vendor/license review, explicit setup. M excluding legal or replacement. 
- Decision/trade-offs: separate installation of system packages, freeze AirPlay ship rights until legal resolution.
- Preconditions/validation: owner approves licensing route and DDI source, V03/V15, no mismatched artifacts.

## ADR-05
### Native checks tách suite với strict lab · Recommended
- Context/current/problem: Windows platform bool treated as HEVC presence. [F01](22-risk-register.md#f01), [F30](22-risk-register.md#f30).
- Alternatives/feasibility: preinstall codec per ephemeral job (unreliable licensing/profile); ignore blanket (loses coverage); separate portable and explicit native fixture. Chọn cách cuối.
- Compatibility/performance: default pass on base runner compatible build; native job exact required capability profile and separate duration. Limits setup runtime in CI.
- Security/licensing/cost: only controlled test assets; no imported proprietary binaries. S–M.
- Decision/trade-offs: named skip with reason only if optional absence proven. Broken/inconclusive never evidence PASS. Lab mandatory for claims.
- Preconditions/validation: T01 V04–V07, run synthetic unit plus strict positive/negative on prepared machines.

## ADR-06
### Hosted build, trusted lab, manual publication · Recommended
- Context/current/problem: mutable runner, elevated workflow permissions, refs pushed before checks. [F21](22-risk-register.md#f21), [F22](22-risk-register.md#f22).
- Alternatives/feasibility: all self-hosted (maintenance and PR trust problem); all hosted (physical features unproved); hybrid. Pin image label, actual version and tools. No new auto release.
- Compatibility/performance: hosted reproducible inputs, physical validation parallel with packaging, fixed workload metric across revisions.
- Security/licensing/cost: exact-SHA builds, protected environments, scoped credential, lab isolate. M–L.
- Decision/trade-offs: immutable candidate signed once, publish after gates, use state records for retry/race. Adds lab/manual checkpoint worth reproducible results.
- Preconditions/validation: protected rules/permissions/signing approval, mocked rerun and collision/integrity checks, V13.

## ADR-07
### Installer per-user với prerequisites theo tính năng · Recommended / PE isolation Pending
- Context/current/problem: lowest + admin override, PATH ownership and eager mfplat. [F03](22-risk-register.md#f03), [F23](22-risk-register.md#f23).
- Alternatives/feasibility: bundle MF/Apple rejected; lazy explicit load inside exe vs signed native helper/proxy vs declare MF hard OS prerequisite. Lazy import preferred if safe and robust; commitments pending PoC. Helper changes portable size/contract and isolation.
- Compatibility/performance: flow offline enough for ready options, no silent startup crash. Basic CLI and UI degraded on no MF; CPU overhead of helper evaluated.
- Security/licensing/cost: verify loader policy and Authenticode, choose default nonadmin, preserve data. M for installer, M–L for native boundary.
- Decision/trade-offs: keep Inno and portable, stage signed verified dlls only when approved, no system changes during onboarding. If T04 fails, owner must narrow support transparently or choose helper. 
- Preconditions/validation: T04 and V03 prove missing-mfplat startup, V12 install/upgrade/uninstall.

## ADR-08
### Session modes typed recovery theo generation · Recommended
- Context/current/problem: current EOF decoder triggers link loop. Multiple video producers, potentially wrong device. [F06](22-risk-register.md#f06)–[F10](22-risk-register.md#f10).
- Alternatives/feasibility: rewrite orchestrator rejected. Extend `hotswap.rs` + CLI/Hub planning, common typed phases and input ownership. Optional process isolation later if COM can't cancel.
- Compatibility/performance: same peer and current frame retention, caps on transition time, no extra hot frame copies. 
- Security/licensing/cost: Identity bound, scoped cleanup, no alternate peer automatically, no license added. M–L.
- Decision/trade-offs: stable unified planner and bounded retries, GUI gets exact stop reason and fallback. 
- Preconditions/validation: T06 mode table, V08–V11 and dedicated tests for lifecycle, user cancellation and no stale updates.

## ADR-09
### Redaction structurally by allowlist · Recommended
- Context/current/problem: token-format redaction and temporary logging. [F16](22-risk-register.md#f16).
- Alternatives/feasibility: expand regex only rejected; typed safe facts with JSON schema and compatibility projection. 
- Compatibility/performance: interop transitional export version, bounded events, requests sourced onsite. M.
- Security/licensing/cost: minimize data, offline export, no automatic outbound report. No deps before review.
- Decision/trade-offs: diagnostics own rendering and safe export. Runtime detailed HRESULT controlled.
- Preconditions/validation: synthetic seeded sensitive fields and V14; cannot read raw key to verify redaction.

## ADR-10
### GNU release target trước MSVC · Recommended tạm thời
- Context/current/problem: GNU local release path current; MSVC rc/linker/resources not evidenced, advertised 1.82 contradicted. [F18](22-risk-register.md#f18), [F19](22-risk-register.md#f19).
- Alternatives/feasibility: same pinned GNU, add parallel MSVC validation with proper SDK, switch if loader/resource/signing quality proven. Reject assumed equivalence.
- Compatibility/performance: compare PE imports/Minimum OS/bytes, same runtime metrics. Pin MSRV if actually tested.
- Security/licensing/cost: validate compiler and resource supply chain. GNU S–M, migration M. VC redist based exclusively on import evidence.
- Decision/trade-offs: preserve GNU build contract, test MSVC independently before release change.
- Preconditions/validation: T02/V01/V02 and T04 if target selection changes delay-loading feasibility.
