# 25 — Findings and risk register

26 findings: HIGH 18, MEDIUM 7, CRITICAL 1. Severity phản ánh hậu quả trong scope. VERIFIED thường là xác minh source, không đại diện end-to-end. INFERRED biểu thị tác động suy từ code, NOT TESTED biểu thị bằng chứng physical/performance còn thiếu. S21 kế thừa release hold hiện có.

## S01

### Timestamp provenance bị mất

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-video/src/airplay.rs:294](../../../crates/idock-video/src/airplay.rs#L294), IdockAirPlayVideoSession::on_video; run_airplay_decoder_loop.
- **Evidence** — VideoPacket có timestamp, bridge truyền payload và decoder tăng 166667 ticks mỗi packet xử lý. CoreDevice chỉ chuyển Vec AU.
- **Root cause** — Thiếu metadata envelope.
- **Impact** — Không suy latency/source FPS hoặc A/V offset từ hai clocks.
- **Proposed solution** — Giữ source ticks/domain/epoch và tách PTS synthetic.
- **Related ADR / Related task** — [A01](20-architecture-decisions.md#a01), [A07](20-architecture-decisions.md#a07); [T01](23-implementation-task-specs.md#t01), [T09](23-implementation-task-specs.md#t09).

## S02

### Overflow có thể mất reference/config

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-ios/src/coredevice_stream.rs:883](../../../crates/idock-ios/src/coredevice_stream.rs#L883), start_coredevice_mirror_over_tunnel; DecodeMsg trong idock-video/airplay.rs.
- **Evidence** — Core mpsc(16) try_send full bỏ AU và yêu cầu IDR có throttle khi biết peer; AirPlay queue 24 chứa config và data, callback try_send full.
- **Root cause** — Drop policy theo capacity chứ chưa phân loại codec dependencies.
- **Impact** — Reference gap, visual corruption hoặc stall đến refresh.
- **Proposed solution** — Bounded queue + typed discontinuity, clean access point, P02.
- **Related ADR / Related task** — [A02](20-architecture-decisions.md#a02); [T03](23-implementation-task-specs.md#t03).

## S03

### Present counter nhận cả lần không có present

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-window/src/lib.rs:802](../../../crates/idock-window/src/lib.rs#L802), PhoneWindow redraw; GpuRenderer::render.
- **Evidence** — record_present dựa Result Ok; surface resize/reconfigure có thể return Ok sớm, redraw có thể dùng lại frame.
- **Root cause** — Không phân loại outcomes/unique identity.
- **Impact** — Presented FPS/latency không đại diện DWM hoặc màn hình.
- **Proposed solution** — RenderOutcome và unique IDs, trace PresentMon/optical.
- **Related ADR / Related task** — [A01](20-architecture-decisions.md#a01), [A07](20-architecture-decisions.md#a07); [T01](23-implementation-task-specs.md#t01), [T05](23-implementation-task-specs.md#t05), [T09](23-implementation-task-specs.md#t09).

## S04

### Chi phí đo và phần trăm sai scope

- **Severity / Verification status** — MEDIUM / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-core/src/telemetry.rs:141](../../../crates/idock-core/src/telemetry.rs#L141), TelemetryTracker::record_frame; compute_p95.
- **Evidence** — Mutex, Vec copy/sort cho p95, mix scopes ingress/decoded.
- **Root cause** — Aggregation trên hot path và sample denominator khác giữa backend.
- **Impact** — CPU/tail risk và so sánh sai giữa backend.
- **Proposed solution** — Bounded sample, off-thread quantiles, explicit denominator.
- **Related ADR / Related task** — [A13](20-architecture-decisions.md#a13); [T01](23-implementation-task-specs.md#t01), [T12](23-implementation-task-specs.md#t12), [T13](23-implementation-task-specs.md#t13).

## S05

### Input edges thiếu thứ tự xuyên tầng

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-ios/src/coredevice_stream.rs:550](../../../crates/idock-ios/src/coredevice_stream.rs#L550), LiveTouchCmd; PhoneWindow winit dispatch.
- **Evidence** — Unbounded touch queue; coalesce Move gặp Down có thể dùng point như Move. GUI spawn các event riêng.
- **Root cause** — Không có ordered envelope/barrier per epoch.
- **Impact** — Click/drag có thể sai hoặc mất edge khi backlog/handoff.
- **Proposed solution** — One ordered lane, coalesce move only, releases bounded.
- **Related ADR / Related task** — [A02](20-architecture-decisions.md#a02), [A14](20-architecture-decisions.md#a14); [T04](23-implementation-task-specs.md#t04).

## S06

### Hardware và async MFT chưa có nghiệm thu

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-video/src/wmf.rs:313](../../../crates/idock-video/src/wmf.rs#L313), WmfVideoDecoder::new_codec_detailed; decode_annex_b_typed.
- **Evidence** — Candidate được enumerate/activate, path copy NV12 và synchronous ProcessInput/Output.
- **Root cause** — Presence probe không chứng minh hardware; async contract cần event pump.
- **Impact** — Software fallback hoặc selected MFT fail; load cao chưa đo.
- **Proposed solution** — WMF baseline, benchmark và event-driven candidate P03.
- **Related ADR / Related task** — [A03](20-architecture-decisions.md#a03), [A04](20-architecture-decisions.md#a04); [T06](23-implementation-task-specs.md#t06).

## S07

### Latest output chưa có deadline và upload accounting

- **Severity / Verification status** — MEDIUM / INFERRED.
- **Affected component / Source file / Symbol** — [idock-window/src/lib.rs:372](../../../crates/idock-window/src/lib.rs#L372), PhoneWindow::poll_latest_frame; GpuRenderer::upload_frame.
- **Evidence** — watch coalesces; persistent textures reused nhưng CPU upload Q submit, no age metadata.
- **Root cause** — Frame readiness/backpressure tách biệt và no stage timestamps.
- **Impact** — Potential late/duplicate presentation; chưa đo waste.
- **Proposed solution** — Frame-ready scheduler, one pending wake + freshness quota.
- **Related ADR / Related task** — [A02](20-architecture-decisions.md#a02), [A04](20-architecture-decisions.md#a04); [T03](23-implementation-task-specs.md#t03), [T05](23-implementation-task-specs.md#t05), [T06](23-implementation-task-specs.md#t06).

## S08

### CoreDevice encoder control chưa có bằng chứng

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-ios/src/coredevice_stream.rs:321](../../../crates/idock-ios/src/coredevice_stream.rs#L321), start_coredevice_mirror_over_tunnel; upstream build_screen_media_blob_with_fls.
- **Evidence** — Offer pin có AVC/HEVC + static ladder, route iDock HEVC-only; không thấy live setters/answer-driven codec routing.
- **Root cause** — Protocol offer khác quyền cập nhật encoder runtime.
- **Impact** — Quality source knob/AVC fallback chưa xác nhận.
- **Proposed solution** — Capability read-only và P04; no guessed operations.
- **Related ADR / Related task** — [A05](20-architecture-decisions.md#a05), [A06](20-architecture-decisions.md#a06); [T07](23-implementation-task-specs.md#t07).

## S09

### WDA settings upstream chưa được drive từ iDock

- **Severity / Verification status** — MEDIUM / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-input/src/wda.rs](../../../crates/idock-input/src/wda.rs), WdaInputBackend; MjpegVideoSource.
- **Evidence** — iDock route điều khiển HTTP và nhận JPEG. Tài liệu upstream có FPS/scale/quality.
- **Root cause** — No settings negotiation/effective result tracking trong route.
- **Impact** — Adaptive source chỉ là candidate theo runner.
- **Proposed solution** — Versioned P04 with observation and rollback.
- **Related ADR / Related task** — [A05](20-architecture-decisions.md#a05), [A06](20-architecture-decisions.md#a06); [T07](23-implementation-task-specs.md#t07), [T08](23-implementation-task-specs.md#t08).

## S10

### Decoder-associated bytes chưa phải link capacity

- **Severity / Verification status** — MEDIUM / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-core/src/telemetry.rs:141](../../../crates/idock-core/src/telemetry.rs#L141), TelemetryTracker::record_frame.
- **Evidence** — Encoded bytes gắn với processed frame, không đủ include transport headers/lost units.
- **Root cause** — Scope/counters không cùng layer.
- **Impact** — Misclassify bottleneck and harmful source adjustment.
- **Proposed solution** — Đo ingress, payload rates, queue dwell, separate loss/RTT.
- **Related ADR / Related task** — [A05](20-architecture-decisions.md#a05), [A13](20-architecture-decisions.md#a13); [T01](23-implementation-task-specs.md#t01), [T08](23-implementation-task-specs.md#t08).

## S11

### Config FPS live chưa wired

- **Severity / Verification status** — MEDIUM / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-core/src/config.rs:41](../../../crates/idock-core/src/config.rs#L41), IdockConfig::target_fps; MockVideoSource.
- **Evidence** — Config target FPS áp mock/demo. Live đường đã đọc không gửi target FPS tương ứng.
- **Root cause** — Shared setting chưa có backend semantics.
- **Impact** — Unsupported selection và demo misleading.
- **Proposed solution** — Backend caps, label đúng input/source/local/panel.
- **Related ADR / Related task** — [A07](20-architecture-decisions.md#a07), [A12](20-architecture-decisions.md#a12); [T05](23-implementation-task-specs.md#t05), [T09](23-implementation-task-specs.md#t09), [T13](23-implementation-task-specs.md#t13).

## S12

### Native 90/120 source/present chưa chứng minh

- **Severity / Verification status** — HIGH / NOT TESTED.
- **Affected component / Source file / Symbol** — [idock-window/src/gpu.rs:390](../../../crates/idock-window/src/gpu.rs#L390), GpuRenderer::new; transport/media sources.
- **Evidence** — Readme/OS có high Hz potential; chưa có unique stream capture/present lab và raw source counter path hoàn chỉnh.
- **Root cause** — Physical sample và provenance thiếu.
- **Impact** — Không cơ sở release Native 90/120.
- **Proposed solution** — P06/P07 per tuple, optical/ETW validation.
- **Related ADR / Related task** — [A07](20-architecture-decisions.md#a07); [T09](23-implementation-task-specs.md#t09).

## S13

### CoreDevice audio offer thiếu đường decode/playback

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-ios/src/coredevice_stream.rs:321](../../../crates/idock-ios/src/coredevice_stream.rs#L321), start_coredevice_mirror_over_tunnel.
- **Evidence** — Setup audio có, loop nhận RTCP; không thấy expose audio payload PCM.
- **Root cause** — Route implementation video-focused.
- **Impact** — Không biết codec, audio routing, timestamps.
- **Proposed solution** — P08 read-only media evidence, typed capability.
- **Related ADR / Related task** — [A08](20-architecture-decisions.md#a08), [A09](20-architecture-decisions.md#a09); [T10](23-implementation-task-specs.md#t10).

## S14

### AirPlay PCM discard

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-video/src/airplay.rs:246](../../../crates/idock-video/src/airplay.rs#L246), SilentAudioHandler; SilentAudioSession.
- **Evidence** — AudioSession::audio_process nhận &[f32] nhưng empty.
- **Root cause** — Receiver intentionally silent.
- **Impact** — Có upstream PCM path chưa tạo playback iDock.
- **Proposed solution** — P08/P09 same-peer + CPAL endpoint lane.
- **Related ADR / Related task** — [A08](20-architecture-decisions.md#a08); [T10](23-implementation-task-specs.md#t10), [T11](23-implementation-task-specs.md#t11).

## S15

### Audio endpoint stub không hoàn chỉnh

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-video/src/audio.rs](../../../crates/idock-video/src/audio.rs), AudioOutput::open; push_pcm_i16.
- **Evidence** — Default config với f32 callback, Mutex<VecDeque>, i16 conversion, no endpoint switch.
- **Root cause** — Stub not integrated; assumptions type/path.
- **Impact** — Glitch, format mismatch, stale output khi device removed.
- **Proposed solution** — Shared CPAL patch after gate, typed formats, prealloc ring.
- **Related ADR / Related task** — [A10](20-architecture-decisions.md#a10); [T11](23-implementation-task-specs.md#t11).

## S16

### Chưa có shared A/V clock

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-video/src/airplay.rs:409](../../../crates/idock-video/src/airplay.rs#L409), run_airplay_decoder_loop; upstream AudioSession::audio_process.
- **Evidence** — Video synthetic cadence; PCM callback hiện không có timestamp ràng buộc chunk.
- **Root cause** — Không có verified sender anchor delivered to application.
- **Impact** — Không xác nhận lip sync; drift across switches.
- **Proposed solution** — P08/P10, independent playback with explicit label.
- **Related ADR / Related task** — [A11](20-architecture-decisions.md#a11); [T02](23-implementation-task-specs.md#t02), [T12](23-implementation-task-specs.md#t12).

## S17

### AirPlay peer lifetime chưa cô lập tại watch sink

- **Severity / Verification status** — HIGH / INFERRED.
- **Affected component / Source file / Symbol** — [idock-video/src/airplay.rs:272](../../../crates/idock-video/src/airplay.rs#L272), IdockAirPlayVideoHandler::video_init.
- **Evidence** — New session tạo thread và clone sink; seq local bắt đầu lại.
- **Root cause** — Ownership generation chưa explicit ở video bridge.
- **Impact** — Có thể nhận stale/ambiguous seq từ peer cũ; concurrency chưa đo.
- **Proposed solution** — Bind one peer/epoch, invalidate old senders.
- **Related ADR / Related task** — [A14](20-architecture-decisions.md#a14); [T02](23-implementation-task-specs.md#t02), [T14](23-implementation-task-specs.md#t14).

## S18

### Hot switching chưa đủ contract media/input end-to-end

- **Severity / Verification status** — HIGH / INFERRED.
- **Affected component / Source file / Symbol** — [idock-cli/src/hotswap.rs:194](../../../crates/idock-cli/src/hotswap.rs#L194), spawn_hotswap_supervisor; RunningPump; SwappableInputBackend.
- **Evidence** — Same-peer guard/retry thêm gần đây; epoch không xuyên mọi frame/task/input/audio callback.
- **Root cause** — Per-lane resources và cancellation semantics rời rạc.
- **Impact** — Recovery race or stuck keys under switching/sleep; lab pending.
- **Proposed solution** — Single owner + typed fault/reset + bounded join.
- **Related ADR / Related task** — [A14](20-architecture-decisions.md#a14); [T02](23-implementation-task-specs.md#t02), [T04](23-implementation-task-specs.md#t04), [T14](23-implementation-task-specs.md#t14).

## S19

### Inner UDP không xác nhận outer low-latency QoS

- **Severity / Verification status** — MEDIUM / INFERRED.
- **Affected component / Source file / Symbol** — [idock-ios/src/wireless.rs](../../../crates/idock-ios/src/wireless.rs), RemotePairing tunnel route; spawn_hotswap_supervisor.
- **Evidence** — USB uses proxy/stream, Wi-Fi TLS-PSK stream; inner media UDP.
- **Root cause** — Queue/transport encapsulation.
- **Impact** — HOL và priority impact require transport A/B.
- **Proposed solution** — Measure per-layer before any socket or scheduling tweaks.
- **Related ADR / Related task** — [A05](20-architecture-decisions.md#a05), [A14](20-architecture-decisions.md#a14); [T08](23-implementation-task-specs.md#t08), [T14](23-implementation-task-specs.md#t14).

## S20

### GPU surface interop chưa có proof

- **Severity / Verification status** — HIGH / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-window/src/gpu.rs:614](../../../crates/idock-window/src/gpu.rs#L614), GpuRenderer::upload_frame; WmfVideoDecoder::drain_one_output.
- **Evidence** — CPU NV12 upload và shader, không thấy native surface sharing.
- **Root cause** — D3D11 to wgpu bridge/fence/color not implemented.
- **Impact** — Copy CPU budget và format risk, cannot claim zero-copy.
- **Proposed solution** — Same-LUID proof P03 with fallback.
- **Related ADR / Related task** — [A04](20-architecture-decisions.md#a04); [T06](23-implementation-task-specs.md#t06).

## S21

### Phân phối hiện có HOLD

- **Severity / Verification status** — CRITICAL / VERIFIED.
- **Affected component / Source file / Symbol** — [docs/release/distribution-approval.json](../../../docs/release/distribution-approval.json), Artifact approval and notices.
- **Evidence** — Hold entries cho LGPL shairplay, FairPlay provenance và DDI sourcing. Patent assessment independent.
- **Root cause** — Owner legal/source approval chưa có trong manifest.
- **Impact** — Feature payload/installer promotion phải tuân gate có sẵn.
- **Proposed solution** — T15 legal review; no codec DLL bundle from audit.
- **Related ADR / Related task** — [A08](20-architecture-decisions.md#a08), [A09](20-architecture-decisions.md#a09); [T10](23-implementation-task-specs.md#t10), [T15](23-implementation-task-specs.md#t15).

## S22

### Mở rộng logging có nguy cơ lộ media/input

- **Severity / Verification status** — HIGH / INFERRED.
- **Affected component / Source file / Symbol** — [idock-diagnostics/src/model.rs](../../../crates/idock-diagnostics/src/model.rs), Existing diagnostics redaction; TelemetryTracker::record_error.
- **Evidence** — Có redaction và test; MjpegVideoSource::run log stream_url và upstream errors, TelemetryTracker::record_error nhận string. Future traces làm scope tăng thêm.
- **Root cause** — Increased scope has no metrics-specific allowlist yet.
- **Impact** — Privacy exposure nếu export includes contents/identity.
- **Proposed solution** — Only aggregate fields, redact tested boundaries.
- **Related ADR / Related task** — [A13](20-architecture-decisions.md#a13); [T13](23-implementation-task-specs.md#t13), [T15](23-implementation-task-specs.md#t15).

## S23

### Thiếu baseline thiết bị thật

- **Severity / Verification status** — HIGH / NOT TESTED.
- **Affected component / Source file / Symbol** — [docs/perf/baseline.md](../../../docs/perf/baseline.md), Baseline plan and perf harness.
- **Evidence** — Historic startup/codec fixtures. Audit lib tests pass on later snapshot, no optical/audio/source benchmarks.
- **Root cause** — No instrumented, controlled physical run.
- **Impact** — Không đặt verified gains/SLA/feature certifications.
- **Proposed solution** — T01 measure then T15 clean/device/release evidence.
- **Related ADR / Related task** — [A01](20-architecture-decisions.md#a01), [A11](20-architecture-decisions.md#a11); [T01](23-implementation-task-specs.md#t01), [T15](23-implementation-task-specs.md#t15).

## S24

### Audio preference chưa có hiệu lực runtime

- **Severity / Verification status** — MEDIUM / VERIFIED.
- **Affected component / Source file / Symbol** — [idock-core/src/config.rs:43](../../../crates/idock-core/src/config.rs#L43), IdockConfig::enable_audio; AudioOutput.
- **Evidence** — Default true hiện không nối đến real audio endpoints.
- **Root cause** — Setting exists ahead of playback feature.
- **Impact** — Upgrade could unexpectedly enable sound if bind directly.
- **Proposed solution** — Version semantics, explicit opt-in/capability-aware controls.
- **Related ADR / Related task** — [A12](20-architecture-decisions.md#a12); [T13](23-implementation-task-specs.md#t13).

## S25

### WDA reconnect budget có thể reset trước first valid JPEG

- **Severity / Verification status** — HIGH / VERIFIED source; physical behavior NOT TESTED.
- **Affected component / Source file / Symbol** — [idock-video/src/mjpeg.rs:74](../../../crates/idock-video/src/mjpeg.rs#L74), MjpegVideoSource::run.
- **Evidence** — HTTP success resets consecutive_failures/backoff; read timeout per HTTP chunk. Chuỗi HTTP 200 rồi đứng, hoặc chunk garbage liên tục, có thể không xác lập first valid frame.
- **Root cause** — Control-channel success và byte progress đang được dùng thay media progress.
- **Impact** — Recovery có thể kéo dài hoặc quay vòng mà không hiện live video. Chưa có số liệu thiết bị thực.
- **Proposed solution** — Dùng first-valid-frame deadline và rolling valid-frame liveness; reset budget sau interval stable, đo test V04/V15.
- **Related ADR / Related task** — [A14](20-architecture-decisions.md#a14); [T14](23-implementation-task-specs.md#t14).


## S26

### CoreDevice marker liveness không chứng minh decoder tiến triển

- **Severity / Verification status** — HIGH / VERIFIED source; physical behavior NOT TESTED.
- **Affected component / Source file / Symbol** — [idock-ios/src/coredevice_stream.rs:874](../../../crates/idock-ios/src/coredevice_stream.rs#L874), start_coredevice_mirror_over_tunnel; CoreDeviceHevcVideoSource::run.
- **Evidence** — last_video_rx_at tăng khi RTP marker; decode Err phần lớn log rồi tiếp tục, first frame state chỉ đổi khi publish thành công. try_send full có FIR retry throttle.
- **Root cause** — Watchdog kiểm tra ingress marker, không quan sát validated decoder output.
- **Impact** — Nếu nguồn còn gửi marker trong khi MFT không xuất frame, mất hình có thể không kích hoạt recovery đúng scope.
- **Proposed solution** — Tách last RTP/AU/decoded/published progress, typed consecutive decode policy; preserve clean access point và bounded restart.
- **Related ADR / Related task** — [A02](20-architecture-decisions.md#a02), [A14](20-architecture-decisions.md#a14); [T03](23-implementation-task-specs.md#t03), [T14](23-implementation-task-specs.md#t14).

