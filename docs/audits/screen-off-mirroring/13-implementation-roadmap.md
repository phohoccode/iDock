# 13 · Roadmap theo feasibility gate

Mọi số T/P là công việc cho giai đoạn sau theo quyền được cấp. **Hiện dừng trước implementation screen-off.** [Decision](06-architecture-decisions.md#adr-01).

```mermaid
flowchart TD
  Read["T01 / P1: tài liệu, permission, inventory read-only"] --> Fact{Provider hợp lệ}
  Fact -->|Chưa có| Stop["NO-GO: giữ mirror thường, hướng dẫn giảm sáng"]
  Fact -->|Có evidence và owner cho phép| Lab["T02: normal baseline và bộ đo"]
  Lab --> Proof["P2 và restore ngắn, P3–P6"]
  Proof --> Safe{Đủ proof và recovery}
  Safe -->|Không| Stop
  Safe -->|Có| Integrate["T03 provider + T04 session + T05 restoration"]
  Integrate --> Verify["T07: P7/P8, regression và security"]
  Verify --> UX["T06 UI/CLI theo scope đã xác minh"]
  UX --> RC["T07: certify đúng candidate / owner duyệt"]
```

| Cổng | Phụ thuộc | Việc có thể song song | Tiêu chí dừng |
|---|---|---|---|
| C0 · Capability | T01, P1, signed/auth scope tài liệu, runtime read-only nếu user cho phép | D/E help dossier có thể giao riêng khi user muốn. Normal baseline T02 có thể tiến hành trên thiết bị được cho phép, không chứng minh Off | Không thấy write/read/restore hoặc phải đoán service, dừng toàn bộ thay đổi Off. |
| C1 · Prototype | P1 approved + owner consent + T02 measurement. T03-PoC có thể dùng workspace lab riêng, dependency review riêng | Xác lập metrics, fixture tests cho stale frames và input effects. Chuẩn bị checker synthetic từ exact peer invariants | P2 không có power evidence hoặc P6 fail restoration/manual override thì dừng. Không demo bằng dim/lock. |
| C2 · Runtime | Scope C1 từng profile, T03 production adapter → T04/T05, readiness/fatal errors của production readiness | T04 state và T05 restoration adapter chia interface. Hạn chế WDA/AirPlay, Windows software decode và app partial không chặn normal mode | No integration khi transport ownership không xác định, no frame/input proof hoặc không dọn residual lease. |
| C3 · Lab and UX | P7/P8 với candidate; UX chỉ công bố scope đã qua, T06 và T07 recheck final | Visual review, same peer/failure drills, Windows baseline/no-codec regression | Handoff không đủ continuity → chỉ công bố restore và reconnect rõ, hoặc chỉ enable trên route đã kiểm nếu owner đồng ý. |
| C4 · Acceptance | P1–P8 relevant, full validation matrix và release gate từ audit trước | Ghi copy/known limitations, per-profile lifecycle và permission review | Any required case fails means no enable for that profile. Owner quyết định cung cấp mode hay chỉ giữ hướng dẫn. |

Critical path là **T01 → evidence và cấp quyền → C1 → T03/T04/T05 → C3**. Chưa có provider thì thiết kế bảo toàn làm tài liệu cho lần đánh giá mới. Không tạo API công khai vô hiệu hay retrofit toàn bộ architecture chỉ để giữ một blueprint chưa có thêm bằng chứng.
