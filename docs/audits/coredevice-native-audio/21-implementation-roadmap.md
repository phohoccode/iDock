# Roadmap triển khai T01–T17

Buffer estimates là **ngày kỹ sư**, với lab Windows/iPhone sẵn, chưa tính owner/legal/phê duyệt hoặc chờ thiết bị. Mỗi PR một thay đổi có thể đảo, default flags off. `core`, `ios`, `video`, `cli`, `window`, `tui`, `diagnostics`, `input` tương ứng `crates/idock-*`. Các path module tương lai là đề xuất. Gate definitions ở [22](22-task-dependency-graph.md), PoC protocol ở [18](18-live-device-poc-plan.md), test pass criteria ở [23](23-acceptance-criteria.md).

## T01 — Baseline & Checkpoint

- **Objective / scope**. Ghi HEAD/patch dirty và phân tách artifact có nguồn xác định. Chọn profile USB và support matrix gốc, reserve lab capture và build staging.
- **Prereq / gate / deps**. G0 owner audit approval, no PoC dependency.
- **Crate / file / proposed change**. Workspace manifest/lock/CI/dist, `cli/hotswap.rs`, `ios/{wireless,lib}.rs` đọc để fingerprint. Tạo evidence manifest/approved worktree. Owner chọn source Wi-Fi, chưa commit/push mặc định.
- **Acceptance / test**. AC01, PE+SHA, full baseline suite, enable/disable conditions, record fixture ownership và build tools. 10 s baseline and dry telemetry setup.
- **Risk / rollback / effort**. R14. Giữ snapshot/restore riêng branch lab, bỏ staging tạm theo owner. Thấp, 0,5–1 ngày.

## T02 — Codec Identification

- **Objective / scope**. A01 default offer, retrieve ASC/RTCP/header/sequence, raw AU. Split capture-ready rồi full identification với reference backend ở T04.
- **Prereq / gate / deps**. T01, permission capture user-controlled content. G1 là output, không cần decoder bên thứ ba cho capture.
- **Crate / file / changes**. `ios/coredevice_stream.rs` lab-only get status/answer and capture. `cli/main.rs` lab probe surface nếu cần.
- **Acceptance / test**. 3 runs link metadata↔RTP and ≥1.000 consecutive valid AUs đủ kiểm PCM. Checksum/redaction, raw dump safe. Complete AC02 qua T04.
- **Risk / rollback / effort**. R01/R16. Revert probe hook, erase transient capture theo retention đã duyệt. Vừa, 1–2 ngày.

## T03 — Negotiation Research

- **Objective / scope**. A02 bitmask observations, A03–A05 chỉ khi candidate có bằng chứng. Không yêu cầu lập bảng mọi bit để tiến default lane.
- **Prereq / gate / deps**. T02 G1, owner approve isolated mutation cho từng nhóm. Codec license review trước decode candidate.
- **Crate / file / changes**. Lab offer wrapper ở `ios/coredevice_audio.rs` hoặc upstream patch riêng ngoài registry, `cli/main.rs` lab flags. Luôn chạy A/B/A với revert.
- **Acceptance / test**. AC03 cho từng codec verified, ghi outcomes unknown/rejected, exhausted target OS/gates có phạm vi.
- **Risk / rollback / effort**. R02/R14. Tear down, restore stock. Cao, 2–5 ngày nếu có candidate. Có thể defer cả lane.

## T04 — Codec Feasibility PoC

- **Objective / scope**. Decode fixture của T02 (A06 nếu default ELD), đóng A01 full. So candidate từ T03 nếu có. A10 technical linking/size/licensing preflight, A09a drain/coexistence preflight cho kiến trúc.
- **Prereq / gate / deps**. T02 G1. T03 chỉ khi chọn codec thay thế. Review dependency/patent cho lab trước A06. G2 do T04 chốt cùng owner.
- **Crate / file / changes**. Harness cô lập bằng approved decoder, không merge product manifest. `video/audio.rs` đọc để compare PCM interface, scripts PE dùng artifact riêng.
- **Acceptance / test**. AC02/03 selected codec, A10 preflight GNU x64 link + no sidecar path và license strategy, A09a không nghẽn drain/HID, approval exact backend before production.
- **Risk / rollback / effort**. R01/R10/R11/R12. Bỏ lab route/decoder không qua gate, giữ default observer. Cao, 2–5 ngày.

## T05 — Decoder Integration

- **Objective / scope**. Một verified codec adapter, raw config handling, PCM ownership, reset/PLC contracts. Không ship second decoder nếu gate chưa đạt.
- **Prereq / gate / deps**. G2 T04 gồm selected codec, technically viable package và approval policy. T03 nếu route alternate.
- **Crate / file / changes**. `video/audio/{decoder,mod}.rs` (hoặc module bố trí phù hợp), `video/Cargo.toml`, workspace `Cargo.toml/lock` chỉ sau authorization. `core/audio_types.rs` format contract.
- **Acceptance / test**. AC02/04, decoder vector + active RTP replay, output accounting, negative fuzz seed, CI GNU locked, disable feature.
- **Risk / rollback / effort**. R10/R11/R12. Unlink dependency và adapter flag/revert. Cao, 2–4 ngày.

## T06 — RTP Audio Pipeline

- **Objective / scope**. Bounded validated ingest và authority metadata, expose transport-independent media units, RTCP full mapping fields nếu proven.
- **Prereq / gate / deps**. G2 T04. Có thể song song T05 sau shared descriptor chốt.
- **Crate / file / changes**. `ios/coredevice_stream.rs` và `ios/coredevice_audio.rs`, `core/{audio_types,session_epoch,telemetry}.rs`. `video/audio/depacketize.rs` nếu framing nằm ở media layer. Reuse parse and control paths.
- **Acceptance / test**. AC04/06, malformed/duplicate/padding/SSRC isolation. No video queue lock, no UDP receive stall trong overload replay.
- **Risk / rollback / effort**. R03/R04/R06/R10. Observer buffer bỏ qua khi flag off. Cao, 2–4 ngày.

## T07 — Jitter Buffer

- **Objective / scope**. Bounded reorder/late/loss policy, deadline and concealment invocation, adaptive jitter.
- **Prereq / gate / deps**. G2, T05 adapter contract và T06 packet/AU contract.
- **Crate / file / changes**. `video/audio/jitter.rs`, `core/telemetry.rs`. Giữ packet variants per negotiated framing, replay loop clock.
- **Acceptance / test**. AC04/05, wrap, out-of-order, bursts, duplicates, size and late-drop counters, operation stays bounded.
- **Risk / rollback / effort**. R03/R17. Tắt adaptive tuning riêng, giữ on/off route rollback. Vừa, 2–3 ngày.

## T08 — PCM Buffer

- **Objective / scope**. Siết producer ownership, frame alignment, explicit flush/reset and stateful PCM adaptation.
- **Prereq / gate / deps**. G2 T04 và T05 PCM format contract.
- **Crate / file / changes**. `video/audio.rs`, `video/audio/resample.rs`, optional dependency có approval nếu needed.
- **Acceptance / test**. AC05, wrap/overflow/underrun, multithreaded stress and converter phase, silent mute/no clicks, no callback alloc/lock.
- **Risk / rollback / effort**. R08/R17. Revert ring/adapter changes, disable new native path. Cao, 2–4 ngày.

## T09 — WASAPI Playback

- **Objective / scope**. Reuse CPAL Shared, default/explicit endpoint, event+clock sampling và reopen. Direct WASAPI theo decision gate.
- **Prereq / gate / deps**. G2 T04, A07 lab G3, PCM producer contract T08. Endpoint discovery dry PoC A07 song song T02/T04, chưa product-merge.
- **Crate / file / changes**. `video/audio.rs`, `video/audio/session.rs`, `core/audio_types.rs`. Add Win32 features chỉ nếu notify/clock unmet và được duyệt.
- **Acceptance / test**. AC07, device/loopback/scheduling evidence, audible output, async handling, ring ownership preserved.
- **Risk / rollback / effort**. R08/R09/R11. Disable endpoint enhancements/new path, keep shared output. Vừa–cao, 2–4 ngày.

## T10 — Audio Session Lifecycle

- **Objective / scope**. Attach worker graph, graceful stop, visibility and stale epoch isolation.
- **Prereq / gate / deps**. G2/G3, T06/T07/T08/T09.
- **Crate / file / changes**. `ios/coredevice_stream.rs`, `video/audio/session.rs`, `core/session_epoch.rs`, `cli/{hotswap,gui_backend,session_plan,session_recovery}.rs`. Feature-off bypass.
- **Acceptance / test**. AC06, repeated open/stop/hot-swap, Drop outside UI, no stale output or orphan session, ready/fail state events.
- **Risk / rollback / effort**. R04/R06/R14. Disconnect audio worker graph, giữ transport/control. Cao, 2–4 ngày.

## T11 — A/V Synchronization

- **Objective / scope**. Add shared-origin affine mapper, endpoint clocks, drift correction, capped schedule hold.
- **Prereq / gate / deps**. G4 A08 full lab evidence và T10. Nếu G4 fail, T11 deferred, release sync claims bị chặn, independent playback cần owner sign-off. RTCP-only A08 có thể đi song song T04.
- **Crate / file / changes**. `core/{av_sync,video,telemetry}.rs`, `ios/coredevice_audio.rs`, `video/audio/{resample,session}.rs`, `window/{lib,scheduler}.rs`.
- **Acceptance / test**. AC08, shared-domain evidence, skew/pause/VFR/reconnect, sync TTL, photons/loopback trace. Audio disabled/unknown has no extra hold.
- **Risk / rollback / effort**. R05/R07/R17. Disable scheduling/sync independently, retain sound in Independent only if approved. Cao, 4–7 ngày.

## T12 — GUI / CLI / TUI Integration

- **Objective / scope**. Controls transparent per backend/peer and diagnostics.
- **Prereq / gate / deps**. G2/G3, T10 config/events. A/V label depends T11 only for Locked.
- **Crate / file / changes**. `cli/{main,gui_backend}.rs`, `window/hub.rs`, `tui/lib.rs`, `core/{config,error_vi}.rs`, `diagnostics/{checks,model,registry}.rs`.
- **Acceptance / test**. AC11, old config, allow toggle/mute/volume/endpoint agree across UI, CLI flags/JSON contract, no hard dependencies on audio.
- **Risk / rollback / effort**. R13/R16. Hide capability UI via feature flag/config migration reversible. Vừa, 2–4 ngày.

## T13 — Error Recovery

- **Objective / scope**. Distinguish source, loss/silence, endpoint, decoder, clock and transport faults, bounded retry and local mute.
- **Prereq / gate / deps**. G2/G3, T10. Integrate G4/T11 timing reset only if applied.
- **Crate / file / changes**. `video/audio/{session,jitter}.rs`, `ios/coredevice_stream.rs`, `cli/session_recovery.rs`, `core/{error_vi,telemetry}.rs`.
- **Acceptance / test**. AC05–08, replay loss/reorder, malformed runtime, unplug while playing/mute, restore route and current peer, video watchdog and RTCP unaffected.
- **Risk / rollback / effort**. R04/R06/R09/R10. Degrade without auto-retry if reopen budget exceeded, recover video-only. Cao, 2–4 ngày.

## T14 — Performance Optimization

- **Objective / scope**. A09 A/B bottlenecks, reduce wakeups/copies/lock pressure, no unnecessary tuning.
- **Prereq / gate / deps**. T12/T13 functional path, T11 if enabled. Run 10/60s and 5/30 min, validate A09.
- **Crate / file / changes**. Hot branches `ios/coredevice_stream.rs`, `video/audio{.rs,/jitter.rs}`, `core/telemetry.rs`. `window/scheduler.rs` only if A08/A09 evidence. Preserve DXVA/pool.
- **Acceptance / test**. AC09/10, qualified measured stage/counters, no GPU fallback due audio, tune partition budget.
- **Risk / rollback / effort**. R03/R05/R15/R18. Revert tuning selectively with evidence and rerun. Cao, 2–5 ngày.

## T15 — Regression Testing

- **Objective / scope**. Full tests in [19](19-testing-strategy.md), compare baseline across supported frontends, transports and endpoint recoveries.
- **Prereq / gate / deps**. T12–T14, G5 A09 candidate constraints. Clock variant gates if enabled.
- **Crate / file / changes**. All affected crates and tests fixtures owned. `video/tests/native_media.rs`, `core` unit fixtures, current workflows plus approved matrix.
- **Acceptance / test**. AC04–AC11, heavy stress and snapshots. Failure triage distinguishes working-tree patch/baseline regressions.
- **Risk / rollback / effort**. R03/R05/R14/R18. Isolate offending commits, return candidate default-off. Cao, 3–5 ngày.

## T16 — Distribution Validation

- **Objective / scope**. Full A10 real candidate, clean Windows and legal/distribution approval.
- **Prereq / gate / deps**. T15/G5, positive A10 preflight from T04. G6 passes only with existing and new release holds resolved for proposed artifact.
- **Crate / file / changes**. `scripts/{verify-build-env,validate-release-artifacts,generate-sbom-and-compliance,release}.ps1`, `.github/workflows/{ci,release}.yml`, `docs/release/distribution-approval.json` only with documented owner clearance.
- **Acceptance / test**. AC12 clean matrix, signed artifacts if policy requires, checksum/native SBOM/static linkage, export source/notices, exact EXE route.
- **Risk / rollback / effort**. R11/R12. No public upload. Remove feature from artifact profile or evaluate approved route. Cao, 2–4 ngày kỹ thuật + legal lead time.

## T17 — Release Candidate

- **Objective / scope**. Evidence report for owner decision with approved rollout/support matrix, edge conditions and recovery.
- **Prereq / gate / deps**. T16 G6, T15 pass, explicit owner release approval, T11/G4 if advertising sync.
- **Crate / file / changes**. Release notes/checklist and versioning plan according to policy. Preserve candidate SHA/access, no automatic public publish.
- **Acceptance / test**. AC01–AC12 applicable, smoke on exact candidate, verify rollback off-build, optical evidence for sync claims, sealed BOM.
- **Risk / rollback / effort**. R11–R14. Keep prior artifact and native feature off if candidate not approved. Vừa, 1–2 ngày.
