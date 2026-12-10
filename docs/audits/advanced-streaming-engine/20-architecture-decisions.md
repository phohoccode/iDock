# 20 — Architecture decision records

ACCEPTED áp dụng cho design constraint, không attestation runtime. PENDING POC không triển khai thành production feature trước evidence. PROPOSED chỉ triển khai theo roadmap có flag/checkpoint. Các lựa chọn bị bác bỏ gồm bỏ compressed AU tùy ý, giả FPS bằng interpolation, đổi protocol tùy ý và rewrite renderer.

## A01

### Clock/provenance for latency

**Decision status** — ACCEPTED.

- **Context** — Tracker has coarse counters and synthetic time.
- **Problem** — Comparable times across source/host and present stages are missing.
- **Available alternatives** — Host monotonic + provenance + optical; bare source PTS; CPU submit proxy.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R01](26-evidence-and-references.md#r01), [R12](26-evidence-and-references.md#r12)
- **Advantages** — Stage attribution and comparable paired tests; explicit unknown.
- **Disadvantages** — Optical and anchors require lab.
- **Performance impact** — Bounded sampler and external measurement.
- **Compatibility impact** — Works with or without source clocks.
- **Licensing impact** — No runtime package required.
- **Decision** — Adopt domains/epoch schema and inter-stage correlation. Report optical alongside host timings.
- **Required PoC** — P01
- **Rollback strategy** — Disable sampler; retain counters and field compatibility.

## A02

### Codec-safe bounded queues

**Decision status** — PROPOSED.

- **Context** — CoreDevice/AirPlay compressed queues and latest watch exist.
- **Problem** — Overflow can lose ref/config or input order.
- **Available alternatives** — Codec-aware recovery; drop arbitrary AU; unbounded queue.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R01](26-evidence-and-references.md#r01)
- **Advantages** — Bounded memory and stale decoded shedding.
- **Disadvantages** — Temporarily waits for clean access point.
- **Performance impact** — Potential age reduction; prove with P02.
- **Compatibility impact** — Preserve AVC, HEVC, MJPEG behavior.
- **Licensing impact** — No added codec link.
- **Decision** — Keep ordered compressed/reference units, recover on lost config/ref; use latest decoded. Prioritize ordered HID edges.
- **Required PoC** — P02
- **Rollback strategy** — Restore queue preset and recovery code behind flag.

## A03

### Decoder strategy

**Decision status** — ACCEPTED.

- **Context** — WMF typed decode and native probe present.
- **Problem** — MFT availability can differ from performance or hardware operation.
- **Available alternatives** — WMF first; FFmpeg; alternate pack; sync/async MFT.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R06](26-evidence-and-references.md#r06)
- **Advantages** — Reuse deployed OS path and error taxonomy.
- **Disadvantages** — Latency/hardware depend on host.
- **Performance impact** — Pending real CPU/GPU measurements.
- **Compatibility impact** — Require current capability checks for HEVC/AVC.
- **Licensing impact** — No bundled HEVC/FFmpeg from this decision.
- **Decision** — Keep WMF baseline; evaluate low-delay and async via P03.
- **Required PoC** — P03
- **Rollback strategy** — Use sync CPU-output baseline.

## A04

### GPU interop

**Decision status** — PENDING POC.

- **Context** — CPU bytes→wgpu Y/UV/RGBA.
- **Problem** — Copy cost and interop feasibility unmeasured.
- **Available alternatives** — CPU upload; reduced copy D3D11 surfaces; renderer rewrite.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R06](26-evidence-and-references.md#r06), [R07](26-evidence-and-references.md#r07)
- **Advantages** — Reduced copies possible with verified handles.
- **Disadvantages** — Adapter, fence and format complexity.
- **Performance impact** — Measure copy/latency/color/runtime.
- **Compatibility impact** — Keep current wgpu backends and CPU path.
- **Licensing impact** — System APIs only if viable.
- **Decision** — Prove same-adapter/format/fence before selection; no rewrite.
- **Required PoC** — P03
- **Rollback strategy** — Release shared handles and use CPU upload.

## A05

### Adaptive quality ownership

**Decision status** — PROPOSED.

- **Context** — Telemetry gives coarse backend stats; profile not applied.
- **Problem** — Receiver congestion vs local bottleneck unknown.
- **Available alternatives** — Host-only adapt; source action through cap; unconditionally change quality.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R02](26-evidence-and-references.md#r02), [R04](26-evidence-and-references.md#r04)
- **Advantages** — Clear user semantics and guard rails.
- **Disadvantages** — No upstream bitrate reduction without source caps.
- **Performance impact** — Tune cooldown and measurement overhead.
- **Compatibility impact** — Capability-driven per tuple.
- **Licensing impact** — No new dependency.
- **Decision** — Layered pressure controller gated by demonstrated actions.
- **Required PoC** — P04/P05
- **Rollback strategy** — Disable Auto, hold Manual/Balanced.

## A06

### Runtime renegotiation

**Decision status** — PENDING POC.

- **Context** — Static CoreDevice offer, WDA settings upstream, AirPlay sender-driven.
- **Problem** — No live iDock verification across routes.
- **Available alternatives** — Live WDA tested; bounded controlled restart; freeze knob.
- **Evidence** — [R02](26-evidence-and-references.md#r02), [R04](26-evidence-and-references.md#r04), [R05](26-evidence-and-references.md#r05)
- **Advantages** — ACK+verify prevents stale UI claims.
- **Disadvantages** — Reconfig graph and peer A/B lab.
- **Performance impact** — Measure outage and keyframe cost.
- **Compatibility impact** — Per codec/backend/iOS/runner support.
- **Licensing impact** — No undocumented commands or bundled tools.
- **Decision** — Check WDA first then independently prove authorized source actions.
- **Required PoC** — P04
- **Rollback strategy** — Rollback previous supported setting or keep baseline.

## A07

### Native high-FPS scheduling

**Decision status** — ACCEPTED.

- **Context** — Mock FPS setting and synthetic AirPlay timing.
- **Problem** — Display Hz/decoded/unique/present get conflated.
- **Available alternatives** — Unique source+optical or ETW; renderer counters only; interpolation.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R03](26-evidence-and-references.md#r03), [R12](26-evidence-and-references.md#r12)
- **Advantages** — Prevent false FPS claims.
- **Disadvantages** — Needs real devices/monitor.
- **Performance impact** — Optimize host only according to P07.
- **Compatibility impact** — Topology-dependent; non-native modes retained.
- **Licensing impact** — No codec stack added.
- **Decision** — Require P06 and P07; no native label until both verified.
- **Required PoC** — P06/P07
- **Rollback strategy** — Hide high-refresh profile; retain ordinary scheduling.

## A08

### Audio backend

**Decision status** — PENDING POC.

- **Context** — SilentAudioHandler and CoreDevice audio offer; WDA JPEG.
- **Problem** — No finished playback or same-peer audio timing.
- **Available alternatives** — AirPlay PCM first; CoreDevice verify later; WDA absence.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R02](26-evidence-and-references.md#r02), [R05](26-evidence-and-references.md#r05)
- **Advantages** — Uses existing callback.
- **Disadvantages** — Upstream mode/routing/legal unknown.
- **Performance impact** — Buffer/routing and latency lab.
- **Compatibility impact** — Version/peer audio-video ownership gate.
- **Licensing impact** — Distribution HOLD applies.
- **Decision** — Candidate AirPlay PCM, accept after P08 and approval.
- **Required PoC** — P08/P09
- **Rollback strategy** — Mute/path off; video unaffected.

## A09

### Audio codec

**Decision status** — PENDING POC.

- **Context** — PCM upstream is accessible, no direct codec chosen.
- **Problem** — External format/profile unknown for CoreDevice.
- **Available alternatives** — Accept upstream PCM; MF AAC; ALAC/PCM in upstream; FFmpeg candidate.
- **Evidence** — [R05](26-evidence-and-references.md#r05), [R08](26-evidence-and-references.md#r08), [R11](26-evidence-and-references.md#r11)
- **Advantages** — Avoid duplicate decoder and packaging.
- **Disadvantages** — Unknown profile mismatch; patent review.
- **Performance impact** — Benchmark workload with real format.
- **Compatibility impact** — Probe AAC MFT per target; do not assume ELD.
- **Licensing impact** — Associated codec patent and LGPL review.
- **Decision** — Pass PCM through where already decoded; choose no new decoder pending P08.
- **Required PoC** — P08/P09
- **Rollback strategy** — Video-only on unsupported audio format.

## A10

### Windows audio output

**Decision status** — PROPOSED.

- **Context** — Unused CPAL AudioOutput uses Mutex and default config.
- **Problem** — Format handling, callback and hot switch missing.
- **Available alternatives** — CPAL WASAPI shared; direct event WASAPI; exclusive.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R08](26-evidence-and-references.md#r08), [R09](26-evidence-and-references.md#r09)
- **Advantages** — Reuse existing dep, user endpoint mixer.
- **Disadvantages** — Shared latency and clock exposure vary.
- **Performance impact** — Event-driven ring, isolate and measure.
- **Compatibility impact** — Available format endpoint/runtime probe.
- **Licensing impact** — No new binaries in CPAL path.
- **Decision** — Start shared CPAL, seek direct WASAPI only if P09 proves need.
- **Required PoC** — P09
- **Rollback strategy** — Disable playback module and restore default behavior.

## A11

### A/V synchronization

**Decision status** — PENDING POC.

- **Context** — Video synthetic ticks and PCM no PTS.
- **Problem** — Shared clock/delay unknown.
- **Available alternatives** — Audio master; video master; external time; independent.
- **Evidence** — [R01](26-evidence-and-references.md#r01), [R05](26-evidence-and-references.md#r05), [R08](26-evidence-and-references.md#r08)
- **Advantages** — Bounded delay and explicit clock validity.
- **Disadvantages** — Possible no reliable anchors.
- **Performance impact** — Hold cap, drift correction and resync measured.
- **Compatibility impact** — Fallback video independent always available.
- **Licensing impact** — No extra codec or content permission.
- **Decision** — Independent when no anchor; choose sync strategy after P10.
- **Required PoC** — P08/P10
- **Rollback strategy** — Move to independent or mute and reset clock.

## A12

### Profiles and capability UI

**Decision status** — PROPOSED.

- **Context** — Settings fields and default modes already exist.
- **Problem** — Unsupported source choices would be misleading.
- **Available alternatives** — Capability aware; static knobs; stable minimal default.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R02](26-evidence-and-references.md#r02), [R04](26-evidence-and-references.md#r04)
- **Advantages** — Simple UI with requested/effective split.
- **Disadvantages** — Policies needed per allowed action.
- **Performance impact** — No extra UI per-frame polling.
- **Compatibility impact** — Legacy settings migration safe.
- **Licensing impact** — No bundled changes.
- **Decision** — Balanced default; enable profiles only where effective policy differs.
- **Required PoC** — P02/P05/P07/P09
- **Rollback strategy** — Hide optional profiles, persist existing schema.

## A13

### Measurement and diagnostics ownership

**Decision status** — ACCEPTED.

- **Context** — Telemetry hot-path lock and metrics conflation.
- **Problem** — Overhead plus sensitive export risks.
- **Available alternatives** — Extend TelemetryTracker/doctor; new parallel system; raw event traces.
- **Evidence** — [E02](26-evidence-and-references.md#e02), [R12](26-evidence-and-references.md#r12)
- **Advantages** — Shared truthful counters and safe export.
- **Disadvantages** — Schema migration and sampled detail.
- **Performance impact** — Bounded work and overhead baseline.
- **Compatibility impact** — Missing metrics labeled by confidence.
- **Licensing impact** — No raw payload or secret redistribution.
- **Decision** — Version structured allowlist, snapshot cadence off hot path.
- **Required PoC** — P01/P11
- **Rollback strategy** — Feature flag detailed telemetry and preserve old metrics.

## A14

### Session failure/recovery

**Decision status** — PROPOSED.

- **Context** — RecoveryBudget, same peer, swap and watcher already used.
- **Problem** — Multiple producers and partial failure may leak old frames/input.
- **Available alternatives** — Epoch with bounded owner; global reconnect; independent supervisor duplicate.
- **Evidence** — [E02](26-evidence-and-references.md#e02)
- **Advantages** — Short scoped restart and recover by capability.
- **Disadvantages** — Epoch/fault contract requires tests.
- **Performance impact** — Bounded reconnect and cleanup off UI.
- **Compatibility impact** — One session identity; no route invention.
- **Licensing impact** — Avoid launching unapproved services.
- **Decision** — Extend current supervisor, generation and close/fault subtype.
- **Required PoC** — P02/P11
- **Rollback strategy** — Return one backend and original safe supervisor route.

