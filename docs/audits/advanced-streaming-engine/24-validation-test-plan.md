# 24 — Validation test plan

Tất cả test case mới V01–V20 là thiết kế NOT TESTED. Existing tests được ghi riêng trong [evidence](26-evidence-and-references.md#e03). Freeze build, config và toolkit trước validation. Status per run: pass, fail, skip proven absence (advisory), blocked, not tested, inconclusive. Strict-required capability thiếu, init/decode thất bại hoặc unknown stricter phải fail. Dùng clean VM cho startup, physical Windows/iPhone cho GPU-native/input/optical. [Bench](15-benchmark-methodology.md), [matrix](17-compatibility-matrix.md).

| ID | Lớp / setup | Procedure và acceptance | Tasks/PoC/Gates |
|---|---|---|---|
| V01 | Portable unit, recorded trace | Counters/quantile schema source/decode/render/present unknown, version migration, per epoch; expected values fixture match. | T01/T13 P01 G01 |
| V02 | Temporal simulation + optical | Clock domains wrap/reorder/missing/anchor error; local monotonic duration valid; optical captures true response and uncertainty. | T01/T02/T12 P01/P10 G01/G06 |
| V03 | Compressed fixture + loss | Enqueue config+ref/fuzz/incomplete payload, bounded queues and recovery from verified random-access; no corrupted output declared. | T01/T03/T05 P02 G03 |
| V04 | Multipart JPEG replay | Multi-JPEG per chunk, fragmentation, corrupt data, latest independent JPEG, concurrent stall/timeout resets only on valid media. | T03 P02 G02/G03 |
| V05 | Mock then paired iPhone | Move burst, held modifiers, encoder load, hot swap, fast click order, release on close, old epoch refused. | T02/T04 P02/P11 G02/G03 |
| V06 | Windows GPU/surface | Minimize, resize, loss/reconfigure, multiple refresh/VRR configurations; no fake present, baseline returns. | T05/T06/T14 P03/P07 G03/G07 |
| V07 | Hardware iGPU/dGPU and WMF | Native fixtures, same LUID/fence/color/stride/dynamic geometry, decode engine evidence, CPU fallback restores. | T06 P03 G03 |
| V08 | WDA/authorized backend | Read caps/auth, apply one setting across live/restart, verify JPEG/media units, mis-ACK rollback and unavailable mode. | T07/T08 P04 G04 |
| V09 | Network/compute pressure | Replay pressure signals, lab Wi-Fi degrade/recover, enforce one change/cooldown/error TTL; confirm effective settings and no restart loop. | T08 P05 G04 |
| V10 | Windows identified high Hz | Timestamped unique fixture at 60/90/120, ETW + optical, duplicates and frames lost distinguished. | T05/T09 P07 G05 |
| V11 | Paired real source | iPhone 14 Pro and 60 Hz control per backend/power/numeric tuple; unique frames at source sustain claimed band, no synthetic PTS. | T09 P06 G05 |
| V12 | Paired audio test | Confirm same peer, channel/codec/route/clock, mute and no fallback for prohibited data; only synthetic owned audio. | T10/T11 P08 G06 |
| V13 | Windows endpoints | Format negotiation, switch/remove default/selected endpoint, shared mode, lapse, sample rate, underrun/overrun, video continues. | T11/T14 P09 G06/G07 |
| V14 | Flash/tone measurement | Same capture timebase, offset signed, soak drift, wrap/quality switch/sleep; within approved bound or label independent. | T12 P10 G06 |
| V15 | Supervisor resilience | USB/Wi-Fi losses/handoff, multiple peers, tolerance GPU/audio failure, cancel, sleep/restart, typed terminal errors. | T02–T04/T11/T14 P11 G02/G07 |
| V16 | Extended same topology | 1h per profile + 4h representative, no crash or unbounded resources/leak; steady-state resource slope and unknown reported. | T14/T15 P11 G07 |
| V17 | Privacy/export | Synthetic IDs/credentials/typed text/error strings, version allowlist, no raw screen/audio, no outbound export; missing labels. | T01/T02/T04/T13/T15 G08 |
| V18 | Windows clean/supply | Win10/11/N missing codec/DDI/audio device, installer and notices/SBOM/approval. Start demo/WDA where supported; typed unsupported. | T06/T15 G02/G08 |
| V19 | UX/CLI parity | Legacy settings persisted/requested/effective/unknown, disabled unsupported FPS/quality/audio, support flow on failure. | T13/T15 G02/G04/G06 |
| V20 | Frozen release run | Existing native media strict lane on designated host, workspace tests, prior distribution gates, physical baseline parity and artifact metadata. | T15 G01–G08 |

Scenarios that need device/codec must be reported distinctly from portable test design, no broad ignore/continue-on-error. Export head/build/os/gpu/io backend and capability reasons with test inputs sourced legally. Tiêu chí numeric từ [gates](21-performance-targets-release-gates.md).

