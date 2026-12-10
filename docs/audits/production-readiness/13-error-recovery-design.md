# 13 · Recovery và error taxonomy

Hiện `IdockError` có chuỗi `Video`, `Input`, `Window`, `Wda` và `Protocol {stage,message}`. `RunningPump` gửi kết thúc không mang loại lỗi. CoreDevice watchdog 7 giây theo RTP/RTCP cả audio. Video hữu dụng có thể ngừng dù vẫn nhận audio. WDA reconnect có backoff 250–3000 ms nhưng vòng ngoài không giới hạn, thiếu read/no-frame watchdog. `GpuRenderer::render` reconfigure Surface Lost/Outdated và chưa có full recreate device. Hub closures chạy trên worker và hoàn thành qua event proxy, cần token theo generation. [F06–F10](22-risk-register.md#f06).

```text
SessionFault = { code, class, scope, stage, generation, retry_hint, safe_args }
FaultClass = CapabilityMissing | UnsupportedFormat | SetupRequired | Permission
           | TransportTransient | DeviceDisconnected | DecoderFailed
           | GraphicsLost | CorruptFrame | Cancelled | Internal
PumpExit = Stopped | Fault(SessionFault)
```

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Preflight
  Preflight --> NeedsAction : capability/setup/peer invalid
  Preflight --> Starting : providers eligible
  Starting --> Streaming : valid first frame and input readiness
  Starting --> Recovering : retryable failure
  Streaming --> Recovering : no usable frame, link or GPU lost
  Streaming --> Switching : matched peer on alternate transport
  Switching --> Starting : old route revoked, new generation
  Recovering --> Starting : retry token within budget
  Recovering --> NeedsAction : budget spent or permanent error
  NeedsAction --> Preflight : explicit retry/setup complete
  Preflight --> Stopping : cancel
  Starting --> Stopping : cancel
  Streaming --> Stopping : close
  Recovering --> Stopping : close
  Switching --> Stopping : close
  Stopping --> Idle : resources joined
```

## Control flow

1. Commander accepts one active session per window. Registry evaluates host+feature+device generation and binds selected UDID internally. Capabilities missing prevent tunnel start, user choices remain responsive. First frame deadline starts after negotiated decode, startup deadline includes auth/TSS/WDA as separate phases. Initial proposed guards 8 s no valid frame after start, HID/video explicit caps; calibrate on device lab. Do not count RTCP as video progress.
2. Consider `LinkLost` known target: try same device on another ready transport according to policy. Keep input paused while stale display, annotate last frame, reject stale frame/event by generation, release active touch before switch or cancel. If target gone and other devices present, never auto-select replacement. Upgrades to USB verify identity/probe new path before old teardown as protocol permits one DisplayService session; rollback to previous healthy transport only after teardown conflict resolved.
3. An isolated corrupt frame increments counter, requests one throttled keyframe. Persistent incompatible type or repeated decode errors → typed failure with codec/profile, failover within same format if plan permits. If HEVC missing or permanent init, show setup/capability fallback immediately. For MJPEG no frame after bounded timeout, reconnect only if transport class. For graphics Lost/Outdated reconfigure, full device lost recreate once then limited mode. Render last good window frame if safe.
4. Retry exponential with jitter proposed 250 ms → up to 4 s, max 4 attempts or a 20 s overall interactive recovery budget (calibrate). Pause on sleep, invalidate host/network/device and preserve cancellation on resume. Keep an event-triggered explicit recheck available after terminal state. A retry triggered by new proven device state increments session generation and has its own bounded budget. No infinite retry/sleep loops.
5. Scope each USB accept and copy task, CoreDevice audio/video/worker, AirPlay receiver, decoder COM handles, renderer and window. Stop cancels first, drains bounded queue, releases touch, joins (deadline), drops socket/COM teardown on correct apartment, records timeout, detaches only documented non-cancellable work with bounded concurrency. No UI wait on COM/disk/network. Refactor spawn/stop owners rather than add global supervisor on top. 
6. UI/CLI report stage updates with a single source of truth. Error stage id retained for cache decisions and doctor, output sanitized. `probe-stream` FAIL on no valid frame or init error, warn only for early stop requested by user. See [T06–T08](20-implementation-task-specs.md#t06) and [test plan](21-validation-test-plan.md).
