# Checklist phê duyệt implementation

Trạng thái toàn bộ ô là **chờ quyết định**. Checklist runner chỉ sau prompt riêng của owner. **CONDITIONAL GO** cho PoC có scope, chưa phê duyệt implementation hay distribution.

## Duyệt trước T01/T02

- [ ] Chấp nhận audit, chọn baseline commit/patch Wi-Fi, cùng artifact staging tách `dist/idock.exe`. Cho phép snapshot cần thiết, nêu policy commit/push riêng nếu muốn.
- [ ] Chọn iPhone 14 Pro/iOS build đầu tiên, USB paired và lab Windows, cấp quyền dùng owned tone/silence/clip. Duyệt field capture, ACL/retention/redaction và việc giữ full AU bạn sở hữu.
- [ ] Chấp nhận chạy **offer mặc định** để hoàn thành T02/A01 capture-ready. Chọn scope phase đơn thuần `capture` hoặc gồm A07 synthetic shared playback.
- [ ] Nếu muốn codec thay thế, cho phép nhóm biến đổi offer lab A02–A05 có candidate và giới hạn, đồng ý luôn rollback mặc định. Không thay production offer theo checklist này.

## Duyệt trước A06 / G2

- [ ] Chọn FFmpeg native libav lab trên pinned build, hoặc FDK/AudioToolbox/Rust derivative với phạm vi tương ứng. Nhận văn bản owner/legal chấp thuận use, license source và patent scope phù hợp trước A06.
- [ ] Chấp nhận kết quả A01 full và A06/A03–A05 tương ứng, A09a/A10a preflight, chọn **đúng một** backend tích hợp. Duyệt chính xác dependency/license/version/link mode và việc cập nhật manifest/lock (nếu cần).
- [ ] Xác nhận Shared Mode CPAL, scope Windows/iOS/USB và no auto AirPlay. Duyệt direct WASAPI hoặc external resampler chỉ khi gate chứng minh cần.
- [ ] Chọn sync bắt buộc cho rollout hoặc cho phép independent được label chính xác nếu A08 chưa khóa. Chốt latency/offset/CPU/size budgets trong [AC](23-acceptance-criteria.md) và support cho Wi-Fi/Windows N theo evidence.

## Duyệt trước G6/T17

- [ ] A09 full trên candidate và regression pass theo [AC09/10](23-acceptance-criteria.md), A08/G4 nếu claim sync, A10 full sạch.
- [ ] Quyết định distribution per artifact, đóng các HOLD áp dụng cho shairplay LGPL/FairPlay và nguồn DDI, cùng patent/license codec. Duyệt notices, source provision, static/delay imports và OS prerequisites.
- [ ] Chấp nhận SHA candidate/on-off profile, signing nếu cần, release scope/rollback plan. Public publish, commit, push hoặc merge đi qua authorization riêng.

**Cổng dừng audit**. Chỉ có tài liệu trong thư mục audit được tác giả báo cáo ghi. Các file product thay đổi đồng thời đã được phát hiện và giữ lại. Xem xác minh [27](27-final-audit-report.md), [graph gates](22-task-dependency-graph.md), [questions](25-open-questions-and-blockers.md) và [handoff](26-ai-implementation-handoff.md).
