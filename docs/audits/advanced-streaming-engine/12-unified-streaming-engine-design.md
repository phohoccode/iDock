# 12 — Unified streaming engine

Owner hiện có nằm ở CLI launch/Hub callbacks + hotswap, video implementations, capability registry và TelemetryTracker. Mở rộng trách nhiệm ở đây. Có một media owner per selected peer/mode trong mỗi epoch. Giữ contract VideoSource và watch để tương thích một thời gian, packet metadata/versioned tại boundary, tiếp tục public modes hiện có.

~~~mermaid
flowchart LR
  C["CLI or Control Hub"] --> S["Existing SessionMode / supervisor: state + epoch"]
  S --> R["CapabilityRegistry / preflight"]
  S --> B["Backend adapter"]
  B --> V["bounded compressed media → decoder owner"]
  V --> RND["watch + frame-ready → PhoneWindow"]
  B --> A["optional bounded PCM/decode → audio endpoint"]
  V --> T["TelemetryTracker"]
  A --> T
  S --> T
  T --> Q["quality policy / recommendation"]
  Q --> S
  A --> SY["optional clock mapping"]
  SY --> RND
  C --> I["ordered input lane"]
  I --> B
~~~

~~~rust
// Pseudocode. Names are proposed.
struct MediaId { epoch: u64, sequence: u64 }
enum Stamp { SourceTicks { clock_id: u32, ticks: i64, hz: u32 },
             HostMonotonic, Synthetic, Unavailable }
struct FrameMeta { id: MediaId, pts: Stamp, dts: Option<Stamp>, flags: FrameFlags }
trait StreamingBackendControl {
    fn declared_caps(&self) -> BackendCaps;
    fn validate_change(&self, request: QualityRequest) -> Result<ChangePlan, StreamFault>;
}
// Commit uses only the backend's verified operation, one in-flight per epoch.
enum RenderOutcome { NewFrameSubmitted(MediaId), Repeated, SurfaceRetry, Lost, NoFrame }
~~~

Session control user commands via bounded channel with high-priority cancel, state Idle→Preflight→Starting→Active/Degraded→Recovering→Closing. Init and release outside UI and callback. Per-segment ownership: compressed AU moved, decoded Arc immutable, GPU submission owner on render thread, per-device audio stream retains ring and endpoint callback. Device I/O/WMF/PCM workers report typed events with epoch; old events discarded. Parent cancels and bounded join then one recovery/retry according to budget. Keep stable default profiles until measurements.

Quality controller monitors pressure and proposes one change; supervisor checks caps, budget and fresh epoch, verify effective result then publish UI. High-FPS path gates codec throughput, queue age, source evidence and output mode. Audio may be absent; sync cannot force unconditional video wait. Diagnostics samples stay bounded and publish snapshot at coarse cadence. [Profiles](13-streaming-profiles-ui-ux.md), [recovery](18-failure-recovery-design.md).

