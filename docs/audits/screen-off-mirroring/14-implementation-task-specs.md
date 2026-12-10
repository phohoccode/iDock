# 14 · Task specifications có điều kiện

Sai phạm lớn nhất là biến draft thành tính năng dù provider chưa tồn tại. Mọi tên API bên dưới thuộc Rust internal interface dự kiến. Trạng thái các task triển khai T03–T07 là **BLOCKED/Pending** theo [C0/C1](13-implementation-roadmap.md). Các file ghi là dự kiến, chưa tạo.

## T01
### Feasibility dossier và read-only capability survey
- **Phạm vi** — SO01–SO04, ADR-01/02. `idock-ios/src/inspect.rs::inspect_usb_device` và RSD probe, `coredevice_stream.rs::start_coredevice_mirror_over_tunnel`, upstream pinned `DisplayServiceClient`, `get_media_stream_server_status`. Không sửa code. Đầu ra là synopsis tài liệu ở [evidence](17-evidence-and-references.md) nếu có nghiên cứu mới.
- **Công việc** — Recheck iOS build/service scope từ tài liệu và lab được phép. Chỉ method read-only xác định, kết quả metadata redacted. Ghi permission, verified On/Off semantics, independent restore/expiry/ownership. Kiểm actual authenticated same peer. Handle timeout, no service, authorization denied và ambiguous fields như Unknown tương ứng.
- **Acceptance** — P1 có bằng chứng chỉnh panel **và** readback/restore hoặc giữ NO-GO với lý do cụ thể. Cấm send unknown command hoặc ép unlock. Rollback chỉ đóng probe connection. Vin vào Developer Mode/DDI như grant không đủ.
- **Điểm duyệt** — Owner cung cấp iPhone 14 Pro lab có thời gian và consenting operator; protocol docs đáng tin, không phải “đã thấy tên endpoint”.

## T02
### Baseline và dụng cụ đo normal mirror
- **Phạm vi** — SO04/SO05/SO11. `TelemetryTracker::record_frame`, `CoreDeviceHevcVideoSource::run`, `GpuRenderer::render`, `probe-stream` và `InputBackend`. Proposed harness ngoài source sản phẩm, fixture của dự án dùng trước khi thu vật lý.
- **Công việc** — Tạo measurement sheet [performance](10-performance-power-analysis.md) và run baseline chỉ khi owner cho phép. So RTP/AU, frame present, app counter và input effect; do control windows and phone state separately. Nếu làm instrumentation ở implementation scope, reuse counters avoid hot allocations, không đưa plaintext contents. Có synthetic stale frame and no-input setup checks. Không tác động app đang dùng.
- **Acceptance** — Baseline cho từng profile USB/Wi-Fi được chọn và có bằng chứng input tới app. Profile thiếu thiết bị ghi chưa đo. Tách decode và present. Rollback phần instrumentation và giữ nguyên source ngoài task.
- **Dependency** — Có thể bắt đầu baseline panel On song song T01 khi consent, không cho phép P2 nếu T01 chưa pass.

## T03
### Candidate display provider và proof primitive
- **Phạm vi** — ADR-01/03, SO01/SO03/SO06. `idock-ios/src/coredevice_stream.rs::CoreDeviceMirrorSession`, `inspect.rs::LiveDeviceProfile`, `idock-core/src/error.rs`. Dự kiến `idock-ios/src/display_power.rs` chỉ sau khi P1 đạt và authorizes PoC. Metadata types có thể ở `idock-core/src/display_state.rs` nếu nhiều crates dùng.
- **Công việc** — Dựng PoC ngoài runtime path trước. Provider typed query/set desired state, verified scope + TTL, owned lease and CAS semantics như [design](07-screen-off-session-design.md). No support → RejectBeforeMutation. Nếu yêu cầu timeout sau mutation → UnknownAfterRequest, no retries of Off, readback/recovery. Wire command lại **chỉ** theo tài liệu được duyệt. Tích hợp stable adapter sau C1 và kiểm exact iOS profile.
- **Acceptance** — P2 physical readback + app active, P6 early restore fallback, then P3–P6 all required. Simulate fail stage separate and test cancellation, stale revision and replay. Claim Off chỉ sau positive proof. App no additional requirements unapproved.
- **Rollback** — Provider opt-in build gated, revert adapter and feature invisibility, verify no outstanding lease/panel mutation. Nếu only power-toggle path, reject.
- **Dependency** — T01, T02, owner consent. Không triển khai speculative opcode, jailbreak, companion entitlement.

## T04
### Session ownership, video/input evidence, hot switching
- **Phạm vi** — SO04/SO07–SO09, ADR-03. `idock-cli/src/hotswap.rs::RunningPump`, `spawn_hotswap_supervisor`, `find_usb_device`, `SwappableInputBackend`; `gui_backend.rs::start_usb_mirror/start_wifi_mirror`; `main.rs::launch_coredevice_window`; `idock-core/src/telemetry.rs`. Dự kiến `idock-cli/src/display_session.rs` cho pure coordination nếu không thể gom trong supervisor.
- **Công việc** — Enforce exact peer and generation in Off mode, phân loại pump exit typed, gate transition theo first usable frame, disable stale event replays. State subscription qua existing Tokio watch, không dispatch input khi recovery. Route current generic input trait giữ nguyên nếu có decorator/callback, không mở thêm kênh daemon. First-frame/ready/capture/HID event timing separate, async cancel no UI wait. Planned handoff restores first unless proven carry.
- **Acceptance** — Same peer across switch, stale/down events không sang epoch mới, video/watch stalling independent of RTCP; P7 và V03/V04/V06. Renderer/dedicated WMF normal paths unchanged. Rollback disable screen-off sessions, keep normal mirror. Không làm mất guard chọn đúng thiết bị khi đã sửa.
- **Dependency** — T03 typed provider, T05 lease protocol, production-readiness recovery prerequisites (ghi lại backlog riêng).

## T05
### Safe restore và cancellation
- **Phạm vi** — SO06/SO10, ADR-04. `CoreDeviceMirrorSession::stop_tx`, `RunningPump::stop_cleanly`, `PhoneWindow::shutdown`, `HubEvent`, `launch_coredevice_window`. Reuse `display_session.rs` đề xuất cùng T04. Không tạo separate sleep-blocker/always-on service.
- **Công việc** — Route restore reason, one in-flight idempotent operation, cancellation and ordering trước media stop. Implement authorized lease expiry theo provider. Recheck peer/generation/ownership after awake, manual local wake wins. Handle crash/offline hardware assumption as separate verified provider behavior. Phân biệt `RestoredVerified`, `Unconfirmed` và `OwnerOverride`, warn user no raw identities.
- **Acceptance** — P6 negative pass gồm process kill và link loss, no guarantee beyond measured scope. V05 timings measured, no indefinite close or force Off after wake. Emergency default reverts route to normal and owner aware. Rollback disable feature and allow natural lease expiry/manual recovery, no state guesses.
- **Dependency** — T03 restore primitive, T04 session model. Không chuyển GUI state thành success trước readback.

## T06
### UX, CLI và Doctor theo capability
- **Phạm vi** — ADR-05/06, SO01/SO05/SO09, `crates/idock-window/src/hub.rs::UiIntent/draw_ios_devices_tab`, `ios_ui.rs::IosIcon`, `lib.rs::PhoneWindow::handle_event`; `cli/main.rs::Commands::Connect` (alias `mirror`), `MirrorWindowOptions`, `IdockConfig`, `DiagnosticReport`. Alias phải giữ. Proposed UI module chỉ khi giúp tránh duplicate CTA.
- **Công việc** — Khi đủ gate, `idock mirror --screen-off` là explicit ask, fails before mutation nếu unsupported/unknown. `--restore-display` nên chỉ tồn tại nếu có ý nghĩa bổ sung. Restore on clean close là mặc định, flag có thể redundant; chốt trước khi thêm. No implicit persist across device/lease. GUI disabled/help when unsupported, per-user opt-in and shortcut conflict checks. Doctor record verified_state/source_age, platform/transport/profile alias và reason, skip when optional.
- **Acceptance** — V01/V02/V07. Missing flag keeps ordinary flow, exit code and user message truthful, no extra sensor/log data, popup accessible. No editable default Auto-Off trước trial success. Undo by hiding/removing feature and maintaining normal flags. 
- **Dependency** — D/E manual help tách biệt có thể giao nếu user yêu cầu. T06 implementation có controls chỉ sau T03–T05, initial P7/P8 và owner. Không thêm public flags đang bất khả dụng.

## T07
### Validation, regression và release scope
- **Phạm vi** — SO08/SO11/SO12, ADR-06. Tests ở crates sở hữu behavior, đề xuất fake provider unit tại `display_session.rs`, optional lab procedures hiện có. Dùng `idock-video/tests/native_media.rs` khi trở thành baseline được xác minh cho host decode. Không sửa workflow chỉ để bù missing device.
- **Công việc** — Chạy V01–V10 trên exact artifact, verify device/transport positives/negatives, auth policy, benchmark A/A và A/B, process crash/physical restore, validate event ordering and report privacy. Gắn case với evidence và build/feature profile, có owner acceptance trước enable.
- **Acceptance** — P1–P8 theo profile, test pass/fail/blocked rõ; phạm vi compatibility nhỏ có chứng cứ, release note ghi gap/wake/latency rõ. Thiếu test real không thay bằng mock. Nếu QA thiếu scope hoặc power gain chưa đo, báo unverified. Prevent production opt-in nếu không đạt.
- **Rollback** — Remove from capability allowlist, preserve ordinary mirrored session. Future review sau iOS/driver/API changes, no auto-update pairing state.
