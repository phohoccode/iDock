# 18 — Failure recovery

Reuse [session_recovery.rs](../../../crates/idock-cli/src/session_recovery.rs), [hotswap](../../../crates/idock-cli/src/hotswap.rs), capability preflight và current VideoSource faults. Typed fault mang stage/code/transport/generation/retryability và safe details. Tránh retry toàn phiên trên lỗi audio hoặc user cancellation. Bắt đầu từ RecoveryBudget hiện tại, clamp after startup/first-valid-media và keep rolling consecutive budget, backoff exponential có bounded jitter, manual recheck bằng user action. UI cập nhật effective state qua snapshot.

~~~mermaid
stateDiagram-v2
  Idle --> Preflight
  Preflight --> Starting: supported
  Preflight --> Limited: prerequisites
  Starting --> Active: valid output
  Starting --> Recovering: retryable
  Active --> Limited: audio/host degrade
  Limited --> Active: revalidated
  Active --> Recovering: route/decoder/surface lost
  Recovering --> Starting: budget permits
  Recovering --> Limited: exhausted or unsupported
  Active --> Closing: cancel
  Limited --> Closing: cancel
  Recovering --> Closing: cancel
  Closing --> Idle: joined
~~~

| Failure | Hành vi |
|---|---|
| Corrupt compressed/overflow/reorder, codec mismatch | Mark discontinuity, preserve trusted config, request verified clean refresh hoặc bounded restart, drop invalid output. Unsupported cache per generation and offer WDA/demo if eligible. |
| GPU lost, resize/timeout, sleep/resume | Reconfigure transients, explicit no-submit, device/surface owner reinit budget, fallback CPU-copy path if renderer still compatible; cancel/reprobe on resume. |
| Audio decode/unsupported/endpoint removal/underrun | Silence and fade, reset audio-only queue/clock, Follow default reopen or prompt explicit device. Spike is diagnostic, repeated events degrade; retain video. |
| USB removal/Wi-Fi down/hot switch | Freeze input dispatch and release if old route reachable, cancel and retire generation. Same-peer compare before swap. Drop old AU/PCM and separate controller warm-up. Restart strict budget, no replay of input. |
| Congestion or CPU pressure | Trigger bounded controller recommendation; no reconnect per window. Keep pin if backend quality knob is unverified. |
| Change rejected/timestamp jump/unsupported FPS | Rollback accepted config by epoch, re-prime when format changed; relabel effective cadence and sync unavailable. |
| Thermal/power change on iPhone | Observe measured cadence/resource shifts; degrade host, disable high refresh claim after recheck. Phone thermal status only if proven source. |
| Shutdown | Cancel closes socket/task/callback, release input when possible, stop audio first, quiesce renderer resources. Join off UI with deadline, no assurance of remote release if path gone. |

Display last frame with reconnect label/fade according to existing UX patterns, never present stale peer as live. Watchdog đề xuất theo valid published frame, RCTL heartbeat riêng. Hiện CoreDevice marker có thể tiến trong khi MFT không xuất frame, WDA HTTP 200 có thể reset budget dù chưa nhận JPEG hợp lệ. [S25](25-risk-register.md#s25), [S26](25-risk-register.md#s26). Metrics/counters update retry and recovery reasons. [A14](20-architecture-decisions.md#a14).

