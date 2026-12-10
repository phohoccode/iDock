# 22 — Roadmap

Baseline tests trước edit và before feature performance comparison. Liệt kê task theo upstream evidence và optional branches. Chi tiết [specs](23-implementation-task-specs.md).

~~~mermaid
flowchart LR
  T01 --> T02
  T02 --> T03
  T02 --> T04
  T02 --> T05
  T03 --> T06
  T05 --> T06
  T02 --> T07
  T07 --> T08
  T03 --> T08
  T03 --> T09
  T05 --> T09
  T02 --> T10
  T10 --> T11
  T11 --> T12
  T02 --> T12
  T02 --> T13
  T03 --> T14
  T04 --> T14
  T05 --> T14
  T13 --> T15
  T14 --> T15
~~~

| Lane | Order/checkpoint |
|---|---|
| Stage 0 | T01 first executable. P01, pin baseline build/log, freeze metric semantics before frontier. T02 extend capability, session identity/cancellation. |
| Stage 1 | T03/T04/T05 parallel after T02. P02 and controls regression with physical phone. |
| Stage 2 | T06 P03 after T03/T05. Flagged CPU path and PoC, not hard requirement for native media if baseline capacity proves enough. |
| Stage 3 | T07 protocol/workload discovery, WDA first. T08 after T07/T03, host-only mode can proceed with explicit read-only cap. Live knobs wait P04. |
| Stage 4 | T09 depends stage 1 and P01; stage 2 optional throughput aid. No High Refresh user-facing until P06/P07. |
| Stage 5 | T10 legal/evidence discovery in parallel after T02. T11/T12 gated P08–P10, no direct source probing beyond evidence. |
| Stage 6 | T13 default diagnostics profile shell, optional controls only appropriate G03–G06. T14 base resilience then each qualified additional branch. |
| Stage 7 | T15 certification for enabled features, existing distribution review early in parallel. |

Critical path T01→T02→T03/T05→T14→T15. T04 needed for input correctness and base release. T13→T15 in parallel after T02. Mandatory gates Production Readiness still run. Feature completion branches T08, T09, T12 feed corresponding acceptance and certificates; optional work pending has no hard edge into baseline-only certification. Device, endpoint, Windows lab and compliance owner slots reserved separately. Stop with evidence after P01, P04, P06, P08, P10 and before release; acceptance numeric margins and legal decision by owner.

