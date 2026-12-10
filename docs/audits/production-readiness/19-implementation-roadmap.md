# 19 · Roadmap theo quan hệ phụ thuộc

| Priority | Tasks | Kết quả và thứ tự |
|---|---|---|
| P0 blockers | T01, T02, T03, T04, T13, T14 | T01 test semantics mở đường CI. T02 toolchain/PE contract làm song song T03 licensing/security triage. T04 loader PoC cần target và clean VM. T13 release transaction/installer structural phát triển song song khi input contract ổn. T14 gates kiểm whole candidate trước publish. |
| P1 critical runtime | T05, T06, T07, T08, T09 | T05 typed decoder/immutable fixtures sau T01. T06 registry+planner phụ thuộc outcome T04/T05. T07 session lifetime và T08 source/renderer fallback dựa trên types. T09 PoC decoder/negotiation tách, không chặn MVP nếu hỗ trợ mode đã chấp nhận. |
| P2 compatibility | T04, T06, T10, T13, T14 | Probes/installer/prerequisites/screens clean. Technical dependency over priority labeling. T10 secrets/paths/DDI phase sau policy evidence, làm song song T07 khi interfaces đủ. |
| P3 UX/support | T11 | Tổ chức UI và doctor, shareable report, Help và docs. Tách state projection phụ thuộc T06/T10, triển khai copy khi mới có type contract. |
| P4 hardening | T12, T14 | Metrics instrumentation trước thay decoder pipeline ở T08, baseline layout và human acceptance. Strict toolchain/security updates định kỳ T02/T03/T13. |

```mermaid
flowchart LR
  T01 --> T05 --> T06 --> T07 --> T08 --> T14
  T02 --> T04 --> T06
  T02 --> T13 --> T14
  T03 --> T10 --> T11 --> T14
  T06 --> T11
  T06 --> T10
  T04 --> T13
  T03 --> T13
  T05 --> T09
  T03 --> T09
  T12 --> T08
  T12 --> T14
```

**Critical path** từ T01/T02 qua T04/T05 → T06 → T07/T08 → T14, đồng thời T03 → T13 → T14. Nếu quyền AirPlay hoặc DDI chưa chốt, owner chọn điều kiện hoặc phạm vi trước khi build candidate phân phối. Giữ T09 ngoài critical path cho tới khi owner yêu cầu offline HEVC/more hardware. T12 lấy baseline sớm, metrics woven into T07/08, không đợi đóng gói.

## Điểm xác minh

- C0 baseline và repro — T01 portable lane không cần HEVC, strict absence/init/decode cases, public CI exact SHA/image reconcile. T02 signed-input build từ clean path.
- C1 thiết kế media/loader — T04 chạy missing-MF binary trên Windows sạch, T05 fixture verify ở lab. Owner chốt one EXE hoặc helper nếu lazy route không đạt, hỗ trợ N/Win10 theo evidence.
- C2 hardware/runtime — T07 exact-device recovery, T08 UI availability + actual frame/interaction, LAN/iPhone/USB/power/driver, PoC accelerated/software. Chưa xong C2 không claim modes tương ứng.
- C3 distribution — T03 license/advisory owner sign-off, registry/installer flows T10/T13 và clean signed artifact smoke. Owner chọn cert/environment approvals và scope. 
- C4 release decision — T14 bằng chứng candidate SHA + windows/device/quality support matrix, không bỏ qua mandatory. T09 chỉ đưa vào roadmap thực hiện khi PoC/clearance PASS.
