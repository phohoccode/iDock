# 07 · Screen-Off Session thiết kế có điều kiện

**Concept Pending.** Mã hiện tại không có provider. Tên method dưới đây là contract nội bộ dự kiến, không phải Apple protocol, service hoặc opcode. Làm việc với `idock-core` / diagnostics hiện có, `CoreDeviceMirrorSession` và `spawn_hotswap_supervisor` thay vì tạo vòng lặp trên UI. [Decision](06-architecture-decisions.md#adr-03).

```mermaid
stateDiagram-v2
  [*] --> DisplayStateUnknown
  DisplayStateUnknown --> Unsupported : no qualified capability
  DisplayStateUnknown --> DisplayOn : verified panel On and session authorized
  DisplayOn --> EnteringDisplayOff : explicit user intent and preflight
  EnteringDisplayOff --> DisplayOffActive : panel Off and fresh video plus input proof
  EnteringDisplayOff --> DisplayStateUnknown : readback missing or stale
  EnteringDisplayOff --> RestoringDisplay : cancel with owned live lease
  EnteringDisplayOff --> RecoveryRequired : possible mutation and no safe channel
  DisplayOffActive --> RestoringDisplay : user stop or recoverable fault
  DisplayOffActive --> DisplayStateUnknown : auth or epoch changes
  RestoringDisplay --> DisplayOn : verified prior On state
  RestoringDisplay --> RecoveryRequired : deadline or transport loss
  DisplayStateUnknown --> RecoveryRequired : possible outstanding owned change
  RecoveryRequired --> DisplayOn : verified local or authorized restore
  RecoveryRequired --> DisplayStateUnknown : owner no longer reachable
  Unsupported --> DisplayStateUnknown : new profile after recheck
```

`DisplayOn` chỉ set khi host thực sự quan sát được panel On, dù normal mirror được phép chạy khi panel Unknown. Model `DisplayStateUnknown` mang last-known và staleness nhưng UI không giữ nhãn Off ở snapshot mới. Khi user wake bằng nút vật lý, kết thúc lease và báo DisplayOn nếu observation xác nhận. Nếu iOS đã khóa, ngừng gửi input, chỉ tiếp tục khi auth thông thường và xác nhận lại. Device/off scope không tự chuyển theo `Arc<dyn InputBackend>`.

## Trách nhiệm và nơi gắn vào

| Vai trò đề xuất | Tái sử dụng và đầu vào | Đầu ra |
|---|---|---|
| DisplayCapabilityDetector | Provider trên `idock-ios`; reuse inspect/RSD cho discovery hints, không dùng profile hiện tại làm proof. Registry/Doctor theo thiết kế production readiness. | State support, profile/route/permission, exact evidence TTL, require optional capability separately. |
| DisplayPowerController | Provider đã qua P1, gắn đúng peer/epoch, dùng owner control plane trong session khi hợp lệ. | Desired state request + operation result và readback, không toggle. Không có provider impl ở baseline. |
| ScreenOffSessionManager | Supervisor control task tại `idock-cli` dùng selection/session generation hiện có và lifecycle signal | Một owner/device, serialize operations, event snapshot watch, deadlines, cancellation và explicit priority restore. |
| DisplayStateObserver | Functional query/event đã chứng minh semantics, panel identity, auth lifecycle | Verified/Unknown/NotApplicable với monotonic revision, deadline, scope và source. Không suy từ màu hay media status. |
| StreamContinuityMonitor / InputContinuityMonitor | Reuse RTP/HEVC metrics, `VideoFrame::frame_seq`, submit/present, input paths. Có separate proof test app có state thấy được. | Independent signal `TransportLive`, `CaptureAdvancing`, `Presenting`, `InputSent`, `InputEffectVerified`. Runtime chỉ báo khả năng thực sự quan sát được. |
| DisplayRestorationManager | Shared session teardown, cancellation owner, device scoped lease. | `RestoredVerified`, `OwnerOverride`, `Unconfirmed` hoặc `RecoveryRequired`. [Recovery](08-display-restoration-recovery.md). |

```text
SessionKey = { peer_identity, logical_generation, transport_epoch, provider_profile }
PanelObservation = { panel: On | Off | Unknown, revision, observed_at, proof_kind }
Support = Unsupported | Unknown(reason) | Ready { exact_profile, verified_contract }
CapabilityProvider = discover(scope), observe_panel(scope), acquire_lease(scope, deadline),
                     request_owned_state(lease, expected_revision, desired, deadline),
                     restore_owned_state(lease, expected_revision, deadline), release(lease)
Continuity = { last_media_at, last_fresh_frame_at, last_presentation_at,
               input_stage, last_verified_effect_at?, authorized }
```

## Điều kiện và xử lý

1. Preflight trên normal session đã có frame mới và input trong ngữ cảnh user-authorized. Xác minh peer, panel On, restore channel/lease expiry, no blocked auth và operator consent. Không mutate khi state đang Off từ người dùng hoặc không biết prior state. Nếu input effect chỉ đo được trong lab, production phải hiển thị riêng phần không đo được. Chỉ profile đã có phép đo input effect/wake trong lab và đủ runtime health có thể hiển thị state Off; không quảng cáo input được xác nhận từng thao tác trong mọi app.
2. Lệnh nội bộ `enter_off` nhận idempotency key và dựa generation. Request ack chỉ báo send/accept. Phải đọc lại panel Off fresh trên đúng revision, frame mới có bằng chứng capture + present và testing preflight về input. Nếu thấy stale frame, revoke Off label ngay và gọi restore có quyền. Injected input do người dùng, không tự kick demo gestures vào phiên production. 
3. Cache support theo iOS build + model + provider version + DDI state + transport + permission context. Invalidate khi disconnect/re-pair/route change/sleep/resume/lock/reboot. Không dùng TTL để cho phép control tiếp nếu peer generation đã đổi. Lease renewal guarded, lock không override.
4. Timeout hữu hạn và cancel propagate từng task theo stage. Chọn budget từ [performance](10-performance-power-analysis.md) và PoC. Khi có request in flight không rõ kết quả, quan sát trước rồi restore owned state. Không gửi Off lần nữa vì socket ACK mất. Pause pending touch/keyboard; release down/up khi kênh cũ vẫn được phép, drop events không thể xác nhận. Khóa dispatch với cùng epoch, không reissue sau reconnect.
5. Hot switch USB↔Wi-Fi không mặc định bảo toàn trạng thái. Có thể mất stream khi pump mới tiếp quản. Mặc định planned switch restore trước rồi handoff, require explicit new request. Chỉ bật live carry nếu P7 chứng minh same peer, lease authority chuyển được và no frame/input security regression. Trong forced disconnect, pause input, retry theo exact peer và bounded supervisor mới. Không thử trên device fallback đầu tiên. 
6. Shutdown gửi restore request trước khi dừng DisplayService/decoder/tunnel. GUI nonblocking, báo quá hạn. Lease hết hạn/device reset dùng iOS-side guarantee **nếu xác minh**. Nếu đường restore dựa host-only, no ship true panel-off. [T03–T06](14-implementation-task-specs.md#t03).
