# 23 — Task specifications

File hiện có ghi như basename và crate, đối chiếu [source map](02-current-streaming-architecture.md) và [references](26-evidence-and-references.md#e02). Proposed names chỉ là interface/file file để triển khai trong phase sau. Test IDs ở [validation](24-validation-test-plan.md). Trạng thái các task là thiết kế, chưa implement.

## T01

- **Task ID** — T01
- **Task title** — Stage metrics and baseline
- **Priority** — P0
- **Related findings** — [S01](25-risk-register.md#s01), [S03](25-risk-register.md#s03), [S04](25-risk-register.md#s04), [S10](25-risk-register.md#s10), [S23](25-risk-register.md#s23)
- **Related ADRs** — [A01](20-architecture-decisions.md#a01), [A07](20-architecture-decisions.md#a07), [A13](20-architecture-decisions.md#a13)
- **Dependencies** — —
- **Prerequisites** — Pin working snapshot and run current test suite; P01 plan
- **Existing files** — telemetry.rs (idock-core), video.rs (idock-core), coredevice.rs / airplay.rs / mjpeg.rs (idock-video), lib.rs / gpu.rs (idock-window)
- **Proposed files** — No new file required; tests in existing modules
- **Functions** — TelemetryTracker::{record_ingress,record_frame,record_present}, VideoFrame, PhoneWindow::poll_latest_frame, GpuRenderer::render
- **Structs / Interfaces** — FrameMeta, RenderOutcome, StageMetricSample (proposed)
- **Implementation requirements** — Replace submit proxy with typed outcomes and counters; put ingress bytes and sequential complete-unit IDs at parser boundary; carry optional source timestamps without changing decoding behavior; timestamp host spans; use cheap bounded samples, compute quantiles off hot path, export safe schema; run optical baseline when lab available.
- **Out-of-scope changes** — No codec behavior, new driver, or slider changes.
- **Technical constraints** — Count reconfigure/duplicate separately, use same clock for local intervals; unknown fields structured; detailed trace sampling bounded and off by default.
- **Test requirements** — V01–V03/V17; P01 optical after device slot.
- **Performance requirements** — Instrumentation overhead is a paired A/B budget from P01.
- **Acceptance criteria** — Known synthetic media counts exact across overflow/repeat/reconfigure; source unknown stays absent; successful workspace and telemetry schema checks; baseline capture method reproducible.
- **Rollback procedure** — Flag trace collection off, preserve original snapshot adapter.
- **Estimated complexity** — Medium
- **Verification requirements** — Code-ready. Optical validation requires lab.

## T02

- **Task ID** — T02
- **Task title** — Backend capabilities, ownership and epoch
- **Priority** — P0
- **Related findings** — [S16](25-risk-register.md#s16), [S17](25-risk-register.md#s17), [S18](25-risk-register.md#s18)
- **Related ADRs** — [A05](20-architecture-decisions.md#a05), [A11](20-architecture-decisions.md#a11), [A14](20-architecture-decisions.md#a14)
- **Dependencies** — [T01](23-implementation-task-specs.md#t01)
- **Prerequisites** — Production Readiness session mode/registry baseline
- **Existing files** — session_plan.rs / session_recovery.rs / hotswap.rs / gui_backend.rs (idock-cli), capability.rs / video.rs (idock-core), registry.rs (idock-diagnostics)
- **Proposed files** — No new top-level crate; may add session_epoch.rs to idock-core
- **Functions** — SessionMode, CapabilityRegistry, RunningPump, SwappableInputBackend, evaluate_preflight
- **Structs / Interfaces** — SessionEpoch, BackendCaps/CapabilityEvidence, TypedStreamFault (proposed)
- **Implementation requirements** — Keep single active producer/peer per epoch, epoch-tagged media/control, monotonic generation comparison; bind metadata capabilities to endpoint/driver/iOS; add cancel/join propagator and cache invalidation; keep watch compatibility.
- **Out-of-scope changes** — No duplicate supervisor or registry, no protocol mutation.
- **Technical constraints** — Startup probe async, unknown distinct from unsupported; only one current generation; no raw peer ID in logs.
- **Test requirements** — V02/V05/V15/V17 incl stale sender simulation.
- **Performance requirements** — Cancel/reprobe bounded and off UI.
- **Acceptance criteria** — Old frames/audio/input never commit after generation bump; known failures retain existing fallback; windows close returns while worker drains; same peer guard tested.
- **Rollback procedure** — Feature gate new envelope internally and retain route planner.
- **Estimated complexity** — High
- **Verification requirements** — Code-ready after T01.

## T03

- **Task ID** — T03
- **Task title** — Codec-safe queues and decoded shedding
- **Priority** — P1
- **Related findings** — [S02](25-risk-register.md#s02), [S07](25-risk-register.md#s07), [S26](25-risk-register.md#s26)
- **Related ADRs** — [A02](20-architecture-decisions.md#a02)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — AU/PTS provenance and fixture setup; design P02
- **Existing files** — coredevice_stream.rs (idock-ios), coredevice.rs / airplay.rs / mjpeg.rs (idock-video), video.rs (idock-core)
- **Proposed files** — Optional media_queue.rs in idock-video; co-locate codec-specific logic
- **Functions** — CoreDeviceHevcVideoSource, start_coredevice_mirror_over_tunnel, DecodeMsg, MjpegVideoSource
- **Structs / Interfaces** — CompressedUnit + Discontinuity, DecodedDropReason (proposed)
- **Implementation requirements** — Budget AU count, bytes and age; prioritize verified config/refresh and epoch; define overload flag separate channel or atomic; flush/restart from clean boundary, discard stale decoded frames using existing watch; shed complete JPEGs safely before decode.
- **Out-of-scope changes** — No arbitrary HEVC reference drops or transport rewrite.
- **Technical constraints** — Bounded enqueue without UI/callback blocking, whitelisted verified refresh only, no sender retry storm.
- **Test requirements** — V03/V04/V15, P02 fixture loss/burst/late-join.
- **Performance requirements** — P95 frame age down outside noise within fidelity and output budgets.
- **Acceptance criteria** — Queue budget never exceeded, config recovery fixture plays clean; stage counters diagnose drop; decoded latest policy under config flag.
- **Rollback procedure** — Restore default watch/queue behavior flag, keep diagnostics.
- **Estimated complexity** — High
- **Verification requirements** — Protocol-specific refresh stays gated; lab P02.

## T04

- **Task ID** — T04
- **Task title** — Ordered HID and input continuity
- **Priority** — P1
- **Related findings** — [S05](25-risk-register.md#s05), [S18](25-risk-register.md#s18)
- **Related ADRs** — [A02](20-architecture-decisions.md#a02), [A14](20-architecture-decisions.md#a14)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — Mock event trace and paired device availability for sign-off
- **Existing files** — lib.rs (idock-window), input.rs (idock-core), coredevice_stream.rs (idock-ios), hotswap.rs (idock-cli), wda.rs (idock-input)
- **Proposed files** — Optional input_dispatch.rs in idock-window
- **Functions** — PhoneWindow input handler, InputBackend, LiveTouchCmd, SwappableInputBackend
- **Structs / Interfaces** — OrderedInputEnvelope/Barrier (proposed)
- **Implementation requirements** — Produce edge events in order on UI then serial worker, coalesce Move only adjacent same pointer and epoch; ensure Up/KeyUp handling on close/handoff, timeout detach and no replay; record queue time and ack semantics.
- **Out-of-scope changes** — No undocumented HID or change to key mapping.
- **Technical constraints** — Cap moves and edges, nonblocking UI; safe cancel and release best effort; no typed content export.
- **Test requirements** — V05/V15/V17, physical drag/swipe/key hold/role swap.
- **Performance requirements** — Input-to-photon compare under concurrent video; no p99 regress outside budget.
- **Acceptance criteria** — Synthetic trace has exact edge order and no stuck pressed state; no stale action after epoch reset; phone effect verified separately.
- **Rollback procedure** — Disable dispatch experiment and retain tested baseline input route.
- **Estimated complexity** — High
- **Verification requirements** — Code-ready after T02; physical validation.

## T05

- **Task ID** — T05
- **Task title** — Frame-ready presentation scheduler
- **Priority** — P1
- **Related findings** — [S03](25-risk-register.md#s03), [S07](25-risk-register.md#s07), [S11](25-risk-register.md#s11)
- **Related ADRs** — [A01](20-architecture-decisions.md#a01), [A02](20-architecture-decisions.md#a02), [A07](20-architecture-decisions.md#a07)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — T01 render outcome schema, Windows winit test
- **Existing files** — lib.rs / gpu.rs / hub.rs (idock-window)
- **Proposed files** — No new file required
- **Functions** — PhoneWindow::poll_latest_frame, GpuRenderer::{render,upload_frame}
- **Structs / Interfaces** — FrameReadyNotifier, PresentModePolicy (proposed)
- **Implementation requirements** — Coalesce producer notifications with pending-bit handshake and wake recheck; maintain redraw for chrome, submit only newest eligible media identity; count repeats and reconfigure; compare Mailbox/FIFO and play deadline. Close watcher on cancellation.
- **Out-of-scope changes** — No GUI rewrite or custom graphics engine.
- **Technical constraints** — Stay on winit owner, no hot spin and no submit of stale generation.
- **Test requirements** — V03/V06/V10, P02/P07, resize/minimized/surface loss.
- **Performance requirements** — Meet fixture frame-time/quality within gate; avoid needless same frame upload.
- **Acceptance criteria** — Deterministic notification test forbids missed wake; repeat redraw and lost surface counted correctly; baseline render parity.
- **Rollback procedure** — Disable scheduler flag and fallback existing event loop.
- **Estimated complexity** — Medium
- **Verification requirements** — Code-ready after T02.

## T06

- **Task ID** — T06
- **Task title** — WMF/D3D decoder and reduced-copy trials
- **Priority** — P2
- **Related findings** — [S06](25-risk-register.md#s06), [S07](25-risk-register.md#s07), [S20](25-risk-register.md#s20)
- **Related ADRs** — [A03](20-architecture-decisions.md#a03), [A04](20-architecture-decisions.md#a04)
- **Dependencies** — [T03](23-implementation-task-specs.md#t03), [T05](23-implementation-task-specs.md#t05)
- **Prerequisites** — P03 design, exact MFT/driver/backend capability
- **Existing files** — wmf.rs / wmf_platform.rs / decoder.rs (idock-video), gpu.rs (idock-window)
- **Proposed files** — Possible native_surface.rs within idock-video, contingent on PoC
- **Functions** — WmfVideoDecoder::new_codec_detailed, decode_annex_b_typed, GpuRenderer::upload_frame
- **Structs / Interfaces** — DecodeOwner/NativeSurfaceLease (proposed)
- **Implementation requirements** — Benchmark sync first; async mode properly handles MFT events/output; build D3D-aware same-adapter path behind flag only if P03 supports it; enforce lifetime/geometry/color and fallback.
- **Out-of-scope changes** — No renderer change, no automatic codec install.
- **Technical constraints** — Treat MFT presence/hardware separately; support NV12 and validated formats; no GPU handle aliasing.
- **Test requirements** — V06/V07/V18, P03 including GPU removal/color validation.
- **Performance requirements** — Copy/CPU/latency win beyond baseline noise; no quality regression.
- **Acceptance criteria** — Evidence from hardware counters, pixel fixtures, fence and stable dynamic format. CPU path survives unsupported interop.
- **Rollback procedure** — Disable interop and restore synchronous WMF bytes.
- **Estimated complexity** — High
- **Verification requirements** — Production implementation BLOCKED by P03 for async/interop; baseline tracing viable.

## T07

- **Task ID** — T07
- **Task title** — Encoder capability and safe negotiation
- **Priority** — P2
- **Related findings** — [S08](25-risk-register.md#s08), [S09](25-risk-register.md#s09)
- **Related ADRs** — [A05](20-architecture-decisions.md#a05), [A06](20-architecture-decisions.md#a06)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — Pin WDA runtime; protocol docs and P04 controlled lab
- **Existing files** — wda.rs (idock-input), wda_launcher.rs / coredevice_stream.rs (idock-ios), airplay.rs (idock-video), session_plan.rs (idock-cli)
- **Proposed files** — Possible backend_quality.rs in idock-cli after feasibility
- **Functions** — WdaInputBackend, start_coredevice_mirror_over_tunnel, AirPlayReceiver, evaluate_preflight
- **Structs / Interfaces** — QualityRequest, ChangePlan, ObservedQuality (proposed)
- **Implementation requirements** — Read-only cap first. In WDA PoC snapshot settings, change single documented knob, watch media/effect and rollback. For Core/AirPlay no new setters until confirmation; support typed verified-state result for later policy.
- **Out-of-scope changes** — No private opcodes, guessed SETUP fields or audio routing.
- **Technical constraints** — Auth same-peer, bounds for values, 1 command in flight and idempotent rollback.
- **Test requirements** — V08/P04; preserve baseline with missing API & changed versions.
- **Performance requirements** — Measure operation/outage and effective applied quality, no hidden restart.
- **Acceptance criteria** — Cap says exact knob live/restart/unknown distinct, ACK + effects verified and rollback proven.
- **Rollback procedure** — Disable setter and write old valid setting if applicable.
- **Estimated complexity** — Medium
- **Verification requirements** — Read-only ready after T02. Live source BLOCKED by P04.

## T08

- **Task ID** — T08
- **Task title** — Adaptive policy and profiling
- **Priority** — P2
- **Related findings** — [S09](25-risk-register.md#s09), [S10](25-risk-register.md#s10), [S19](25-risk-register.md#s19)
- **Related ADRs** — [A05](20-architecture-decisions.md#a05), [A06](20-architecture-decisions.md#a06), [A13](20-architecture-decisions.md#a13)
- **Dependencies** — [T03](23-implementation-task-specs.md#t03), [T07](23-implementation-task-specs.md#t07)
- **Prerequisites** — P01 pressure counters. P04 required only for source actions
- **Existing files** — telemetry.rs / config.rs (idock-core), hotswap.rs (idock-cli), mjpeg.rs (idock-video)
- **Proposed files** — adaptive_quality.rs in idock-cli (proposed)
- **Functions** — TelemetryTracker, RecoveryBudget, MjpegVideoSource
- **Structs / Interfaces** — PressureClass, RollingSignals, QualityDecision (proposed)
- **Implementation requirements** — Deterministic hysteresis controller per epoch, min/max user target, cooldown/dwell/gear step and rollback. Simulate link/decode/render pressure and bound host fallback. Only issue source action when T07 evidenced.
- **Out-of-scope changes** — No bitrate claim for resize or host shedding.
- **Technical constraints** — Saturating counters, duration budget, hold unknown/mixed, no source operation in background without active opt-in profile.
- **Test requirements** — V08/V09/P05 congestion and recovery.
- **Performance requirements** — Measure oscillation, improvement, visual impact and outage.
- **Acceptance criteria** — Pure simulation deterministic and no restart loop; qualified real profile visible and effective verified.
- **Rollback procedure** — Disable Auto and use Balanced/Manual baseline.
- **Estimated complexity** — High
- **Verification requirements** — Host-only after caps; source actions BLOCKED pending P04/P05.

## T09

- **Task ID** — T09
- **Task title** — Native high-FPS proof and scheduler qualification
- **Priority** — P2
- **Related findings** — [S01](25-risk-register.md#s01), [S03](25-risk-register.md#s03), [S11](25-risk-register.md#s11), [S12](25-risk-register.md#s12)
- **Related ADRs** — [A01](20-architecture-decisions.md#a01), [A07](20-architecture-decisions.md#a07), [A12](20-architecture-decisions.md#a12)
- **Dependencies** — [T03](23-implementation-task-specs.md#t03), [T05](23-implementation-task-specs.md#t05)
- **Prerequisites** — P06/P07 on iPhone/Windows; T06 optional if throughput needed
- **Existing files** — coredevice_stream.rs (idock-ios), coredevice.rs / airplay.rs (idock-video), telemetry.rs (idock-core), lib.rs / gpu.rs (idock-window)
- **Proposed files** — Only replay fixture and test support if required
- **Functions** — VideoFrame/proposed FrameMeta, run_airplay_decoder_loop, GpuRenderer
- **Structs / Interfaces** — FpsEvidence, PresentWitness (proposed)
- **Implementation requirements** — Use real packet timestamps and content markers, map distinct stages and source IDs, instrument presented/optical. Run fixture 90/120 and capture P06, one effective gating entry per measured topology.
- **Out-of-scope changes** — No fps duplication/interpolation, arbitrary encoder request or ProMotion inference.
- **Technical constraints** — Duplicate/content-static distinctions and high-refresh fallback; test VFR/power/thermal.
- **Test requirements** — V10/V11, P06/P07.
- **Performance requirements** — Pass sustained approved band with measured display and bounded latency.
- **Acceptance criteria** — Same tuple source and display evidence; unsupported or no measurement hides live control.
- **Rollback procedure** — Unexpose High Refresh flag; baseline present mode.
- **Estimated complexity** — High
- **Verification requirements** — Native feature BLOCKED by P06/P07.

## T10

- **Task ID** — T10
- **Task title** — Authorized audio discovery
- **Priority** — P2
- **Related findings** — [S13](25-risk-register.md#s13), [S14](25-risk-register.md#s14), [S21](25-risk-register.md#s21)
- **Related ADRs** — [A08](20-architecture-decisions.md#a08), [A09](20-architecture-decisions.md#a09)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — Pinned shairplay, audio fixture, approved owner test scope
- **Existing files** — airplay.rs (idock-video), coredevice_stream.rs (idock-ios), capability.rs (idock-core)
- **Proposed files** — No production file for discovery; possible test-only module
- **Functions** — SilentAudioHandler/SilentAudioSession, start_coredevice_mirror_over_tunnel
- **Structs / Interfaces** — AudioFormatObservation/AudioSourceEvidence (proposed)
- **Implementation requirements** — Use supported callbacks to observe format and provenance, match video peer and route; confirm RTCP-vs-media via legitimate metadata. Mark WDA unavailable. Capture counters only.
- **Out-of-scope changes** — No unapproved dedicated app, media interception, protected sources or private chat/call capture.
- **Technical constraints** — Opt-in test, separate detailed logs, honor audit HOLD and upstream timing.
- **Test requirements** — V12/P08; audio model/unit tests.
- **Performance requirements** — Measure callback and upstream jitter ownership.
- **Acceptance criteria** — Backend matrix includes observed codec/PCM/layout/clock policy and routing evidence or explicit unknown.
- **Rollback procedure** — Use SilentAudioHandler and clear aggregate traces.
- **Estimated complexity** — Medium
- **Verification requirements** — Research after T02; production lane BLOCKED by P08 and approval.

## T11

- **Task ID** — T11
- **Task title** — Endpoint playback and resilience
- **Priority** — P2
- **Related findings** — [S14](25-risk-register.md#s14), [S15](25-risk-register.md#s15)
- **Related ADRs** — [A08](20-architecture-decisions.md#a08), [A09](20-architecture-decisions.md#a09), [A10](20-architecture-decisions.md#a10)
- **Dependencies** — [T10](23-implementation-task-specs.md#t10)
- **Prerequisites** — P08 source qualified, P09 playback validation plan
- **Existing files** — audio.rs / airplay.rs (idock-video), config.rs (idock-core)
- **Proposed files** — Optional audio_endpoint.rs in idock-video
- **Functions** — AudioOutput::open/push_pcm_i16; AirPlayReceiver callback
- **Structs / Interfaces** — AudioEndpointOwner/PcmChunk/RingWatermark (proposed)
- **Implementation requirements** — Validate sample rate/layout, construct typed output callback via CPAL shared, bounded frame ring, gain/ramp/mute, device/default watch; separate decode/resample and callback; close on errors and preserve video.
- **Out-of-scope changes** — No new runtime install or exclusive default.
- **Technical constraints** — No lock/alloc/network in endpoint callback; false silence safely not overwrite unrelated route.
- **Test requirements** — V12/V13/V15/P09.
- **Performance requirements** — Callback execution and tails are within measured device I/O budget, no extra duplicate buffer.
- **Acceptance criteria** — Format fallback, removal/mute/resume returns only valid peer and audio-only degraded state; no audio burst after restore.
- **Rollback procedure** — Disable audio sink, reset effective endpoint state.
- **Estimated complexity** — High
- **Verification requirements** — Production BLOCKED until qualified source plus P09 and compliance.

## T12

- **Task ID** — T12
- **Task title** — A/V sync and drift policy
- **Priority** — P2
- **Related findings** — [S04](25-risk-register.md#s04), [S16](25-risk-register.md#s16)
- **Related ADRs** — [A01](20-architecture-decisions.md#a01), [A11](20-architecture-decisions.md#a11), [A13](20-architecture-decisions.md#a13)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02), [T11](23-implementation-task-specs.md#t11)
- **Prerequisites** — P08/P09 and verified sender/PCM clock anchors
- **Existing files** — audio.rs / airplay.rs (idock-video), telemetry.rs / video.rs (idock-core), lib.rs (idock-window)
- **Proposed files** — Optional av_sync.rs in idock-core
- **Functions** — AudioOutput, run_airplay_decoder_loop, VideoFrame, PhoneWindow
- **Structs / Interfaces** — ClockFit, SyncStatus, SyncPolicy (proposed)
- **Implementation requirements** — Keep epoch-tagged anchors/sample index/timestamp, fit drift and reject discontinuities, calculate scheduled video and resampler correction under cap. Rate-limit holds, fallback independent when clock invalid.
- **Out-of-scope changes** — No naive timestamp subtraction or guarantee for unsourced audio.
- **Technical constraints** — Generation reset on any endpoint/stream changes; preserve UI latency and audio privacy.
- **Test requirements** — V02/V14/P10.
- **Performance requirements** — Audio offset, drift, max hold and latency budget negotiated via lab.
- **Acceptance criteria** — Flash/tone calibrated and measured offset within fixed budget, recovery bounded; appropriate confidence labels.
- **Rollback procedure** — Disable sync policy, keep independent volume/mute.
- **Estimated complexity** — High
- **Verification requirements** — BLOCKED by validated anchors/P10.

## T13

- **Task ID** — T13
- **Task title** — Profiles, diagnostics and settings
- **Priority** — P3
- **Related findings** — [S04](25-risk-register.md#s04), [S11](25-risk-register.md#s11), [S22](25-risk-register.md#s22), [S24](25-risk-register.md#s24)
- **Related ADRs** — [A12](20-architecture-decisions.md#a12), [A13](20-architecture-decisions.md#a13)
- **Dependencies** — [T02](23-implementation-task-specs.md#t02)
- **Prerequisites** — T01 schema; feature gates required for concrete controls
- **Existing files** — hub.rs / lib.rs (idock-window), config.rs / telemetry.rs (idock-core), gui_backend.rs (idock-cli), model.rs (idock-diagnostics)
- **Proposed files** — No new settings crate
- **Functions** — HubBackendCallbacks, IdockConfig, TelemetrySnapshot, PhoneWindow
- **Structs / Interfaces** — RequestedProfile, EffectiveProfile, SafeExport (proposed)
- **Implementation requirements** — Add capability-aware profile row inside Hub, prefs migration, effective reason. Use overlay reading bounded snapshot, export allowlist and no implicit upload. Show only enabled policies.
- **Out-of-scope changes** — No toolbar proliferation; no concurrent design rewrite.
- **Technical constraints** — Persist request, check current caps each start; redact upstream faults at boundary.
- **Test requirements** — V01/V17/V19 testing legacy settings, mute/endpoint missing and locked capability.
- **Performance requirements** — Overlay overhead sampled off UI hot path.
- **Acceptance criteria** — Unsupported cross combinations impossible, unknown metrics display dash/reason, no content/secrets in export.
- **Rollback procedure** — Feature flag hides new labels, preserves schema defaults.
- **Estimated complexity** — Medium
- **Verification requirements** — Diagnostic shell ready after T02; optional controls gated.

## T14

- **Task ID** — T14
- **Task title** — Recovery and combined stress
- **Priority** — P2
- **Related findings** — [S17](25-risk-register.md#s17), [S18](25-risk-register.md#s18), [S19](25-risk-register.md#s19), [S25](25-risk-register.md#s25), [S26](25-risk-register.md#s26)
- **Related ADRs** — [A02](20-architecture-decisions.md#a02), [A14](20-architecture-decisions.md#a14)
- **Dependencies** — [T03](23-implementation-task-specs.md#t03), [T04](23-implementation-task-specs.md#t04), [T05](23-implementation-task-specs.md#t05)
- **Prerequisites** — Baseline lane; only include optional feature paths after qualification
- **Existing files** — hotswap.rs / session_recovery.rs / gui_backend.rs (idock-cli), coredevice_stream.rs (idock-ios), audio.rs / airplay.rs / mjpeg.rs (idock-video), gpu.rs (idock-window)
- **Proposed files** — Possible fixture test under affected crate only; reuse existing recovery modules
- **Functions** — RunningPump, RecoveryBudget, classify_pump_error, GpuRenderer::render
- **Structs / Interfaces** — FaultScope, RecoveryAction (proposed)
- **Implementation requirements** — Bound reconnect for partial failure/sleep/hot switch, valid-frame liveness by stage, no reset on HTTP success or RTP marker alone, prioritize cancellation and close walk, one peer per route and generation; add fault injector in test-only path.
- **Out-of-scope changes** — No auto connect different peer or install drivers.
- **Technical constraints** — Permanent and retryable errors distinguished; release HID/audio resources, no sync park UI.
- **Test requirements** — V06/V13/V15/V16, P11.
- **Performance requirements** — No crash/leaks/stale input, max retry durations recorded.
- **Acceptance criteria** — Disconnect/resume/close returns bounded result, partial audio recovery preserves video, stress parity.
- **Rollback procedure** — Disable experimental branch; preserve safety restrictions and baseline budget.
- **Estimated complexity** — High
- **Verification requirements** — Baseline after T03–T05; combined optional feature stresses after approvals.

## T15

- **Task ID** — T15
- **Task title** — Performance, privacy and release certification
- **Priority** — P0
- **Related findings** — [S21](25-risk-register.md#s21), [S22](25-risk-register.md#s22), [S23](25-risk-register.md#s23)
- **Related ADRs** — [A03](20-architecture-decisions.md#a03), [A08](20-architecture-decisions.md#a08), [A09](20-architecture-decisions.md#a09), [A13](20-architecture-decisions.md#a13)
- **Dependencies** — [T13](23-implementation-task-specs.md#t13), [T14](23-implementation-task-specs.md#t14)
- **Prerequisites** — Clean Windows/device lab, owner legal/distribution decision. Legal review can start independently.
- **Existing files** — distribution-approval.json (docs/release), existing native_media.rs fixtures (idock-video), verify-build-env.ps1 (scripts); document evidence references
- **Proposed files** — Optional versioned measurement manifest under existing docs/perf after implementation authorization
- **Functions** — Release approval schema, native_media tests, TelemetryTracker
- **Structs / Interfaces** — ResultManifest with exact build/topology (proposed)
- **Implementation requirements** — Run base G01/G02/G07/G08 and conditional gates, publish sanitized lab matrices and approved budgets; verify licenses, SBOM, overrides and signed artifact; hand off remaining unsupported cases.
- **Out-of-scope changes** — No release/push or change third-party distribution terms without approval.
- **Technical constraints** — Keep HOLD until cleared, no data export to third parties, privacy checks with synthetic secrets fixture.
- **Test requirements** — V16–V20 and existing Production Readiness gates.
- **Performance requirements** — Baseline replay + paired comparative traces, transparent NOT TESTED.
- **Acceptance criteria** — All applicable gate evidence recorded, unresolved optional feature behind flag, baseline cert pinned.
- **Rollback procedure** — Do not promote artifact, revert approved feature flags if regressions.
- **Estimated complexity** — High
- **Verification requirements** — Evidence review ready, release certification BLOCKED by applicable lab/legal gates.

