# PoC lab A01–A10

Tất cả là kế hoạch sau phê duyệt. Artifacts ở lab worktree riêng, build output ở staging riêng, không sửa registry, giữ offer mặc định ngoài trial A02–A05 được duyệt. T01 chốt SHA, host/GPU/driver, iPhone model/iOS build, route và fixture do owner kiểm soát. Mỗi test có run ID và log redacted, PCAP/full payload retained local với ACL và thời hạn sau approval, cùng termination có kiểm chứng. Nếu stop không đóng session, đối chiếu status, retry stop có giới hạn và kết thúc trial. Timeout dưới đây là per trial trừ khi ghi rõ. [Gates](22-task-dependency-graph.md) · [Acceptance](23-acceptance-criteria.md).

## PoC-A01 — Codec identification

- **Objective/Hypothesis**. Xác nhận source, format và fingerprint của offer mặc định. H: mode 8 phát ELD-480 48 kHz stereo raw AU.
- **Prerequisite / source / deps**. T01, USB paired awake iPhone 14 Pro và máy Windows. Lab-only instrumentation trong `coredevice_stream.rs` hoặc approved reference client để giữ raw answer/status, RTP headers và full AU, không đổi negotiation. Dùng stack sẵn có để capture. Review riêng reference decoder trước bước decode, A06 nếu ELD. Có thể hoàn thành **A01 capture-ready** trước khi cho phép decoder lab.
- **Procedure / device**. Phiên 10 s silence + 30 s synthetic L/R tone + 10 s owned clip, 3 run độc lập. Ghi get support/status sau cả audio/video start, schema variant, seq/SSRC/source/RTCP, metadata và exact ASC nếu có. Đo unwrapped {cadence, rate}, check framing và negative controls [07](07-codec-identification-evidence.md). Device awake, play/pause/reconnect có chủ đích.
- **Evidence / pass / fail**. Ready khi có aligned metadata + các full active/silent sequences và fixture khớp. Full PASS khi metadata/provenance độc lập + frame accounting và PCM meaningful AC02. Failure nếu chỉ prefix, chỉ silence, ASC/config không rõ hoặc decode sai. Timeout ≤2 phút/run.
- **Risk / rollback / next**. R01/R16, stop, tắt capture, giữ bản mã băm local. Nếu thiếu metadata, inspect answer wrapper/type/fields, dùng reference confirmation thứ hai từ cùng fixture. Giữ Probable nếu không đủ.

## PoC-A02 — Audio bitmask mapping

- **Objective/Hypothesis**. Xác định liệu field 3/4 là bitmap codec, priority/fallback thay đổi theo mask/iOS. H: có ít nhất một trial mask làm thay đổi format chứng minh được.
- **Prerequisite / source / deps**. A01 capture-ready, owner duyệt mutation lab, một candidate bit/base control có lý do và thiết bị lab. Add opt-in builder override ở lab dependency patch hoặc app offer fixture, không sửa registry. Plist/protobuf/idevice hiện có.
- **Procedure / device**. Baseline A → một bit B hoặc single-candidate có lý do → default A, 3 lần. Lưu stderr/status và raw offer diff. Test remove/re-add, mixed pair cho priority khi hai codecs đã rõ. Dùng cùng iOS, clip, cáp và timeout, thêm OS build khác nếu có.
- **Evidence / pass / fail**. Pass từng mapping khi metadata/PCM chọn đúng lặp lại, default post-trial trở lại baseline. Negative controls phân biệt ignored/rejected/executed. Fail mapping nếu PT đổi đơn thuần hoặc không có PCM/provenance. Timeout 30 s/offer, tối đa 3 tries/case.
- **Risk / rollback / next**. R02/R04. Stop cả stream, restore default và validate video/HID. Nếu không xác minh được, kết thúc bit đó với UNKNOWN. Tiếp tục default path.

## PoC-A03 — Opus negotiation

- **Objective/Hypothesis**. Kiểm iPhone phát Opus thật khi offer có candidate hợp lệ. H: selected PT mapping và raw Opus frames khớp.
- **Prerequisite / source / deps**. A02 candidate Opus có provenance hoặc tài liệu cùng service/build, approval mutation. Dùng lab builder A02, raw parser và libopus reference đã duyệt.
- **Procedure / device**. Offer control A/B/A với clipping-safe stereo tone, capture exact negotiated mode, raw RTP TOC, ptime, channels/48k ticks. Decode PCM, loss injection offline/test vector PLC nếu cần. Test acceptance ba lần trên iOS matrix khả dụng.
- **Evidence / pass / fail**. PASS khi Opus bitstream giải hợp lệ thành stimulus qua reference, sender phát trực tiếp, verify stream duration từ packet. Fail ignored/rejected/fallback non-Opus, hoặc downstream transcode. Timeout 30 s/session.
- **Risk / rollback / next**. R02/R03, stop/restore default. Nếu fail, nêu build/offer đã thử, giữ Opus unavailable cho case đó, chuyển candidate có evidence.

## PoC-A04 — LPCM negotiation

- **Objective/Hypothesis**. Kiểm iPhone phát định dạng LPCM có overhead phù hợp. H: tone phẳng raw signed PCM với declared Fs/channels/depth/layout/endian.
- **Prerequisite / source / deps**. A02 candidate LPCM hợp lý hoặc spec, authorized mutation. Lab parse converter hiện có, không decoder library. Windows endpoint A07 nếu nghe.
- **Procedure / device**. Gain-limited ramp, mono và tone L/R khác nhau, silence, kiểm byte layout, expected values và samples per timestamp, RTP extensions/padding, ptime/MTU + fragmentation trace. A/B/A ba lần, thử 60 s nếu candidate qua short.
- **Evidence / pass / fail**. PASS khi metadata + exact signal, payload size/MTU budget hợp lệ và no RTP fragmentation loss dưới workload. Xác minh offline trước WASAPI. Fail nếu không có provenance/format hoặc overhead/USB gây video/HID degrade. Timeout 30 s acceptance, 60 s extension.
- **Risk / rollback / next**. R02/R03/R05. Restore default và đối chiếu counters. Nếu fail do MTU, thử ptime đã được tài liệu hỗ trợ sau duyệt, nếu không ghi unsupported.

## PoC-A05 — AAC-LC negotiation

- **Objective/Hypothesis**. Xác nhận AOT2 được sender phát và decode raw AU/validated framing bằng AAC-LC backend.
- **Prerequisite / source / deps**. A02 candidate AOT2 có căn cứ, owner approval. Lab MFT Windows hoặc Symphonia pin 0.6.1 đã review. Reuse trial builder, thêm lab-only ASC capture/decoder.
- **Procedure / device**. A/B/A, 3 run stereo clip, validate ASC/GASpecificConfig length/channels, check 1024/960 PCM frame length và expected timing, try normal Win10/11 then N with/without MF. Compare LC reference nếu boot matrix fail.
- **Evidence / pass / fail**. PCM non-clipped correlation and AOT2 metadata AC02, runtime Win support recorded. Fail absent metadata/profile or decoder error/other codec, OS missing is a host-specific failure. Timeout 45 s/session.
- **Risk / rollback / next**. R01/R02/R11/R12. Restore stock offer, close MFT, preserve log. If fails, evaluate default ELD or opt-out path. No heuristic ADTS override.

## PoC-A06 — AAC-ELD decoding

- **Objective/Hypothesis**. Decode A01 full AUs theo observed ASC/framing, kiểm output 480 vs 512 và applicability của FFmpeg/FDK/Rust options.
- **Prerequisite / source / deps**. A01 capture-ready. Owner + legal approval rõ dependency/version/use ở lab trước mọi build/use A06. FFmpeg native no LD-SBR reference ưu tiên, FDK nếu variant/reference cần và đã duyệt. Harness cô lập đọc local fixture, không wire integration. Có thể dùng AudioToolbox reference trên Mac lab với quyền phù hợp.
- **Procedure / device**. Decode offline capture audio của owner (device chỉ cần active nếu bổ sung fixtures). So silence, left/right independent tone và audio thực, retained original ASC + approved adapter override. Check PCM count, reset, loss, priming, SoX/analysis independent reference nếu available. Negative AOT/AU/512, cap runtime/length.
- **Evidence / pass / fail**. ≥1.000 AU valid trong run tone/clip, 480 mẫu/kênh 48 kHz và audio spectral/channel gates AC02. No persistent clipping, missing/extra sample, bounded decoder CPU/RAM. Mismatch, SBR unsupported, wrong rate/frame, unapproved rights hoặc malformed crash → fail/blocked. Timeout 2 phút/run, 3 run.
- **Risk / rollback / next**. R01/R10/R12. Không đưa dep vào product manifests, huỷ isolate theo giữ artifacts đã duyệt. Nếu fail FFmpeg LD-SBR, thử FDK sau review, giữ no native production nếu mọi backend fail.

## PoC-A07 — WASAPI playback

- **Objective/Hypothesis**. Giữ CPAL Shared hiện tại, chứng minh audible PCM, callback continuity và recovery.
- **Prerequisite / source / deps**. T01, Windows + wired Realtek, USB headset/Bluetooth optional, offline synthetic PCM. Lab-only endpoint selection/clock/ring instrumentation nếu cần. CPAL sẵn, loopback hoặc interface độc lập.
- **Procedure / device**. Run existing ignored P09 làm preflight. Phát tone stereo và ramp có headroom ở 48/44,1 kHz, record loopback/audio cable, đổi default, unplug/replug, thử invalid endpoint, mute/volume, inject underrun, 10/60 s run. Không cần iPhone.
- **Evidence / pass / fail**. PCM đúng sample rate/kênh, steady no underrun ở nominal controlled run, transitions no unexpected output hoặc stale samples, recovery ≤2 s từ route ready, timestamp evidence có uncertainty. Fail audio inaudible/click/stale/unbounded/callback blocks. Timeout 5 phút per endpoint case.
- **Risk / rollback / next**. R08/R09. Stop audio, restore selected OS default nếu lab đổi. Nếu thiếu metric notify/clock, test direct WASAPI narrow adapter sau approval và giữ Shared.

## PoC-A08 — A/V clock synchronization

- **Objective/Hypothesis**. Hai streams có sender timebase chung hoặc explicit verified mapping, endpoint clock đủ chính xác cho lip-sync.
- **Prerequisite / source / deps**. T01 + A01 capture-ready cho RTCP-only leg, codec A01 full + A07 cho playback leg. Lab report parser full SR/SDES both channels và callback timestamp/present marker. Photon + tone synchronized recorder hoặc photodiode/electrical loopback. No dependency mới ngoài tool lab approved.
- **Procedure / device**. iPhone play loop flash/click, capture ≥3 valid pairs/stream và ≥5 min drift. Repeat startup, stop/resume, USB reconnect, VFR rotation. Compare affine mapping vs optical ground truth, replay missing SR, SSRC switch, skew +/−.
- **Evidence / pass / fail**. Pass khi anchor domain shared with proof, p95 residual ≤5 ms, offset/drift/relock AC08, video hold capped. Fail nếu origin unknown, fit chỉ dựa arrival, stale lock hay measurement uncertainty quá cao. Timeout 10 phút/run.
- **Risk / rollback / next**. R07/R17. Force independent, disable hold. Nếu fail mapping, owner duyệt independent playback với UI label hoặc dừng scope sync.

## PoC-A09 — Performance coexistence

- **Objective/Hypothesis**. Video 60 FPS/DXVA/pool và HID 120Hz-designed pacing giữ dưới A/B budgets.
- **Prerequisite / source / deps**. T01, trước T06 có **preflight** lab dry drain/decoder harness để kiểm kiến trúc, sau T13 cần actual feature candidate, A01 codec, A07, A08 chỉ khi bật sync. Tối thiểu ETW/counters và harness telemetry approved. Source thay đổi lab/candidate theo [roadmap](21-implementation-roadmap.md).
- **Procedure / device**. USB paired iPhone, matched A/B [20](20-benchmark-methodology.md), 10/60s/5/30 min, motion/tone/game, repeated HID and wired unplug. Measure Wi-Fi/handoff regression cả khi audio off. Verify liveness khi mute, overload decoder và endpoint absent.
- **Evidence / pass / fail**. AC09/AC10 all budgets, paired deltas, telemetry and GPU transfer proof. Any DXVA unexpected fallback, starving HID, unbounded allocation, repeated crash or settled audio drop beyond gates fails. Timeout 35 phút/trial gồm soak, abort nếu unsafe state.
- **Risk / rollback / next**. R03–R06/R14/R15/R18. Audio flag off, giữ existing binary path. Isolate copy/queue/wakeups, rerun same A/B.

## PoC-A10 — Single EXE distribution

- **Objective/Hypothesis**. Approved codec candidate chạy one EXE trên clean Windows với OS-owned prerequisites, BOM và import contract rõ.
- **Prerequisite / source / deps**. A01/codec candidate và lab approval, T01. **Preflight** standalone linking và licenses trên narrow build trước T05, **full** release candidate sau T15. Existing release tooling chạy staging. Native toolchain/bundled deps chính xác theo A10.
- **Procedure / device**. Build GNU locked off/on, compare size and SHA/imports/runtime DLL, clean Windows 10/11/N with/without MF, no PATH toolchain. Diagnostics offline, live USB where paired/DDI authorized, missing endpoint and mute. Test notices/source provision compliant route.
- **Evidence / pass / fail**. AC12, exact SBOM/config+licenses, unattended clean boot, actual codec playback on supported host. Any unexpected DLL/process/codec pack, license hold, bad PE or no degraded behavior fails appropriate stage. Timeout 20 phút per clean image smoke, up to 60 phút build/image with cold cache.
- **Risk / rollback / next**. R11/R12/R16. Quarantine artifacts, keep baseline EXE. Choose feature-off build, supported OS route, different decoder or legal path.
