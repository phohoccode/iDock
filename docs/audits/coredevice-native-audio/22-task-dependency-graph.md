# Dependency graph và critical path

```mermaid
flowchart TD
    G0["G0 · Owner phê duyệt phạm vi"] --> T01["T01 · Baseline"]
    T01 --> T02["T02 · A01 capture-ready / G1"]
    T01 --> A07["A07 · Endpoint lab / G3"]
    T02 --> T03["T03 · A02 và A03–A05 theo bằng chứng"]
    T02 --> T04["T04 · A01 full / A06 nếu ELD + A09a/A10a / G2"]
    T03 -. "Nếu chọn codec thay thế" .-> T04
    T02 --> SR["A08 · SR & origin lab"]
    T04 --> T05["T05 · Decoder"]
    T04 --> T06["T06 · RTP ingest"]
    T05 --> T07["T07 · Jitter"]
    T06 --> T07
    T05 --> T08["T08 · PCM ring/resampling"]
    T08 --> T09["T09 · WASAPI"]
    A07 --> T09
    T07 --> T10["T10 · Lifecycle"]
    T09 --> T10
    SR --> A08["A08 · Full playback sync lab / G4"]
    T04 --> A08
    A07 --> A08
    A08 --> T11["T11 · Đồng bộ sản phẩm"]
    T10 --> T11
    T10 --> T12["T12 · Frontends"]
    T10 --> T13["T13 · Recovery"]
    T11 -. "Khi quảng cáo sync" .-> T14["T14 · A09 candidate / G5"]
    T12 --> T14
    T13 --> T14
    T14 --> T15["T15 · Regression"]
    T15 --> T16["T16 · Full A10 / G6"]
    T16 --> T17["T17 · RC và quyết định owner"]
```

| Gate | Khi nào | Pass điều kiện | Nếu fail |
| --- | --- | --- | --- |
| G0 | Trước T01/đụng lab runtime | Owner duyệt audit, scope, worktree và model capture [28](28-implementation-approval-checklist.md) | Dừng audit ở report |
| G1 | T02, trước codec trials | A01 capture-ready với offer mặc định, timed fixture, metadata/full AUs, custodian | Chỉ tiếp tục evidence instrumentation được duyệt |
| G2 | Trước product T05–T10 | A01 full hoặc A03/A04/A05 cho selected variant với cùng chuẩn AC02. A06 nếu ELD. Preflight của A09 cho bounded drain và của A10 cho linkage path. Dependency exact/version và quyền dùng ở scope implementation có owner/legal review | No product integration của codec đó, thử nhánh đã được approval hoặc giữ observer |
| G3 | Trước product T09/T10 | A07 audible PCM, basic timing/device recovery, chọn CPAL/direct theo evidence | Fix/test playback isolate |
| G4 | Trước T11 | A08 two-leg full: sender origin verified, playback/hardware ground truth and AC08 | Independent only với chấp thuận. Runtime Locked unavailable |
| G5 | T14 trước full T15/T16 | A09 final on candidate measured, AC09/AC10, 10 s/60 s/5/30 min | Tối ưu có evidence hoặc disable feature |
| G6 | T16 trước T17 | A10 full sạch + license/notice/SBOM + clean host, resolve applicable HOLD và có quyết định owner trước rollout | Không phát hành candidate |

**Critical path default ELD**. T01 → T02 → T04 (A06 và approval có thể là thời gian chờ dài nhất) → nhánh dài hơn giữa T05/T08/T09 và T05+T06/T07 → T10 → nhánh dài hơn giữa T11 nếu sync in scope và T12/T13 → T14 → T15 → T16 → T17. A10 quyền phân phối là blocker độc lập. Các trường hợp chọn alternative thêm T03→T04, không ép nhánh này cho default.

**Song song sau gate phù hợp**. T02 và A07 synthetic có thể song song sau T01. A08 SR leg có thể lấy cùng capture A01. Full A08 dùng harness không cần production T10. T05/T06 song song sau descriptor review G2. T07/T08 song song khi contracts sẵn. T12/T13 và phần độc lập T11 có thể song song sau T10, nhưng T14 không score synced branch nếu G4/T11 thiếu. Không dùng T14 hoặc T16 để lách short preflight G2.
