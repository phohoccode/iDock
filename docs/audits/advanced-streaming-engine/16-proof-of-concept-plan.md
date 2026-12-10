# 16 — Proof of concept

Mọi PoC ở trạng thái NOT TESTED. Setup, duration và phương pháp là đề xuất, cần ghi actual result, build/topology, protocol evidence và test data đã redact khi chạy ở giai đoạn implementation. [Bench](15-benchmark-methodology.md), [validation](24-validation-test-plan.md).

## P01

**Objective** — Latency instrumentation.

**Technical hypothesis** — Cùng clock host và optical có thể chia E2E thành đoạn local và phần không quan sát được.

**Prerequisites / Required hardware / Required software** — T01, camera tốc độ cao/LED, iPhone đã pair, Windows + PresentMon/ETW hợp lệ.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Đo 5×120s USB/Wi-Fi, optical tap/scroll, inject wrap và reordered PTS qua replay. So ingress→decode→publish→submit→optical với QPC, báo CI và unknown. Ghi baseline Balanced.

**Pass criteria** — Mọi đoạn có đơn vị, clock, epoch/provenance, chống số âm sai miền; camera cho E2E lặp lại trong uncertainty.

**Fail criteria** — Cross-clock subtraction, surface reconfigure tăng unique presented, camera calibration sai.

**Safety constraints / Recovery procedure** — Chỉ dùng stimulus tổng hợp, đóng export/trace và trả Balanced.

**Verification status** — NOT TESTED.

## P02

**Objective** — Bounded queue and latest frame.

**Technical hypothesis** — Tách compressed dependency và decoded shedding giảm P95 frame age ở overload.

**Prerequisites / Required hardware / Required software** — T02/T03/T05, HEVC/H.264 reference fixtures hợp lệ, JPEG, một iPhone và máy GPU.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Replay bursts, queue overflow chèn config/IDR, fragment gap, stall renderer; log age/bytes/drop reason, decoder validity, optical tap và reopen.

**Pass criteria** — Queue không vượt quota, decoded stale bỏ đúng và reference losses phục hồi bounded. Tail giảm ngoài noise theo gate.

**Fail criteria** — Corruption sau drop không được đánh dấu, config mất, memory tăng, regress edge/cadence.

**Safety constraints / Recovery procedure** — Dùng fixtures hợp lệ; thu hồi queue policy flag, giữ sync baseline.

**Verification status** — NOT TESTED.

## P03

**Objective** — Hardware decoder and reduced copy.

**Technical hypothesis** — D3D-aware MFT và reuse hạ input/output copies với format hợp lệ.

**Prerequisites / Required hardware / Required software** — P01/P02, T06, Windows 10/11 có codec, iGPU/dGPU, same LUID tools, NV12/P010 fixtures nếu eligible.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Baseline CPU copies, thử sync MF knob, async owner, GPU shared surface từng capability; trace engine, surfaces, color bars, resize/rotate, device loss.

**Pass criteria** — Claim giới hạn đúng cấu hình, robust có/không DXGI, error/fallback, gain ngoài noise và visual constraint.

**Fail criteria** — Device hang, color/stride sai, incoherent fence, unsupported present advertised.

**Safety constraints / Recovery procedure** — Không thay driver trên máy chính; release shared resources và chọn CPU/NV12 baseline.

**Verification status** — NOT TESTED.

## P04

**Objective** — Video parameter negotiation.

**Technical hypothesis** — Knob WDA version pin có thể đổi hiệu quả, Core/AirPlay cần evidence trước khi thử.

**Prerequisites / Required hardware / Required software** — T07, runner authorized, test target, iPhone paired, USB/Wi-Fi lab.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Ghi version/settings GET và stream live. Dùng API documented đổi một knob WDA, quan sát actual JPEG size/cadence/goodput; lặp có/không restart được tài liệu hóa. Core/AirPlay chỉ đọc transcript/pinned implementation đến khi có authoritative verified contract.

**Pass criteria** — ACK cùng effective result và rollback qua snapshot; classify live/restart/no control, từng backend.

**Fail criteria** — ACK mà wire sai, stream cần thao tác undocumented, regression input/video.

**Safety constraints / Recovery procedure** — Chỉ dùng operation được phép; snapshot và restore settings, baseline lại stream.

**Verification status** — NOT TESTED.

## P05

**Objective** — Adaptive controller under pressure.

**Technical hypothesis** — Rolling metrics phân loại link, decoder và renderer, thay một bậc kiểm soát được.

**Prerequisites / Required hardware / Required software** — P01/P02, T08, P04 nếu test source, network lab, fixture stress decode/GPU.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — 5×120s mỗi profile, degrade/recover controlled Wi-Fi, add CPU/GPU pressure riêng rồi combined; observe reason, transitions, quality, queue depth, tail.

**Pass criteria** — Gate theo noise thật; hysteresis/cooldown tránh oscillation, policy không fake source adaptation; rollback khi change failed.

**Fail criteria** — Sess restart lặp, degrade wrong domain, trễ/tail hoặc resource ngoài cap.

**Safety constraints / Recovery procedure** — Lab traffic only, dừng shaping, restore Manual/Balanced.

**Verification status** — NOT TESTED.

## P06

**Objective** — Native high-FPS source.

**Technical hypothesis** — Có thể có sustained >60 source unique frames cho topology cụ thể.

**Prerequisites / Required hardware / Required software** — T09/P01, iPhone 14 Pro và 60 Hz control, valid paired backend, app test time-coded.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Hiển thị marker hợp lệ, optical iPhone nếu cần, capture only metadata/replay owned stimulus; đếm complete AUs/unique source frames theo clock; lặp iOS/power/thermal/USB/Wi-Fi.

**Pass criteria** — Đạt band đã định cho 90/120 sustained unique với provenance, source proof riêng từng tuple; báo distribution nếu VFR.

**Fail criteria** — Mốc synthetic, timestamp duplicates, chỉ panel Hz, chỉ một burst hoặc missing provenance.

**Safety constraints / Recovery procedure** — Không probe private commands; dừng high-motion nếu nhiệt vượt lab criteria, trả preset cũ.

**Verification status** — NOT TESTED.

## P07

**Objective** — Desktop high-FPS presentation.

**Technical hypothesis** — Host có thể present sustained 90/120 unique frames, độc lập source live.

**Prerequisites / Required hardware / Required software** — T05/P01, T09, fixture unique, monitor 60/120/144+, iGPU/dGPU, ETW/camera.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Feed timestamped fixture, edge timeout/surface retry, compare decoded→submitted→presented→optical/frame-time. Kết hợp P06 sau source pass.

**Pass criteria** — Sustained unique display rate theo target band, trace bắt duplicate/drop và escape jitter; host-only verdict với fixture.

**Fail criteria** — Đếm redraw/dup là native, refresh cap sai, queue age tăng vô hạn.

**Safety constraints / Recovery procedure** — Tắt experimental scheduling, chọn profile trước đó.

**Verification status** — NOT TESTED.

## P08

**Objective** — Discover legitimate audio payload and clock.

**Technical hypothesis** — AirPlay PCM có thể cùng mirror peer; CoreDevice offer có thể khác audio playback thực tế.

**Prerequisites / Required hardware / Required software** — T10, approved lab shairplay build, test tone/flash, paired iPhone, Windows per-backend.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Record only format/packet counts/timestamps/provenance and derive timing. Test AirPlay AP modes, mute, route, flush/multiple peers; Core only observe verified control/data topology. WDA confirm absence.

**Pass criteria** — Document peer-linked sample format, timing quality, routing, privacy; candidate qualified hoặc unavailable/unknown.

**Fail criteria** — Silent callback, mixed peer, codec/clock unknown hoặc unapproved source. Không cho playback feature pass nếu safety/legal thiếu.

**Safety constraints / Recovery procedure** — Dừng test receiver, drop buffered PCM, giữ video; không dùng protected content.

**Verification status** — NOT TESTED.

## P09

**Objective** — Windows audio playback.

**Technical hypothesis** — CPAL WASAPI shared và bounded PCM có thể đáp ứng continuity với format match.

**Prerequisites / Required hardware / Required software** — P08/T11, Windows 10/11/N VM cho smoke và máy thật, USB/headset/built-in endpoints, synthetic PCM.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Tone+silence after end, switch default/explicit, remove, sleep/resume, device invalidation, buffer underrun/overrun. Đo callback duration, loopback latency, dropout và memory.

**Pass criteria** — No unbounded lock or buffering in callback, format/channel đúng, recover hoặc degrade video-only; audio score theo baseline gate.

**Fail criteria** — Crackle do conversion/overrun, old endpoint output leakage, video crash hoặc audio route to wrong endpoint.

**Safety constraints / Recovery procedure** — Mute/dừng local endpoint, restore default/navigator settings đã ghi.

**Verification status** — NOT TESTED.

## P10

**Objective** — A/V synchronization.

**Technical hypothesis** — Shared-clock anchors đủ tốt cho sync có delay trần và recovery.

**Prerequisites / Required hardware / Required software** — P08/P09/T12, flash+tone cùng timebase, audio interface hoặc camera/loopback calibrated.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — Measure mode offset signed, drift across long clips, quality/transport/endpoint reset/epoch. Compare audio master vs bounded independent.

**Pass criteria** — A/V error/residual trong gate đã phê duyệt, no late replay, bypass rõ khi mapping unavailable.

**Fail criteria** — Cross-clock arithmetic, fake sync label, over budget video hold, discontinuity lặp.

**Safety constraints / Recovery procedure** — Về independent/muted; flush ring và clock anchors.

**Verification status** — NOT TESTED.

## P11

**Objective** — Combined stress.

**Technical hypothesis** — Nhánh đã feasibility pass hoạt động chung với bounded resource/cancel.

**Prerequisites / Required hardware / Required software** — T14/T15, tất cả PoC áp dụng cho topology, Windows clean VM + lab thiết bị/monitor/endpoint thật.

**Proposed implementation scope** — Dùng fixture/probe ở task liên quan, cờ lab mặc định tắt. Không mở control UI công khai trước gate PoC.

**Test procedure / Measurement methodology** — 1h per profile, 4h representative, cold/start, loss/thermal/rotation/quality switch/endpoint switch/transport, pending modes marked out of scope. Measure queues, resource slope, tail and pairing identity.

**Pass criteria** — Existing gates PASS, profiles truthful, no crash/unbounded leaks/retry or lost key edges, quality/gain acceptance per run.

**Fail criteria** — Bất kỳ applicable gate fail; giả PASS bằng omit scenario.

**Safety constraints / Recovery procedure** — Tắt optional feature flags riêng, verify baseline smoke rồi thu trace đã redact.

**Verification status** — NOT TESTED.

