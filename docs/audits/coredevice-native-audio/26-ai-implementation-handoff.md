# Handoff thực hiện cho AI coding agent

**Trạng thái**. Audit hoàn tất, `CONDITIONAL GO`, chờ prompt implementation riêng. Không đánh dấu task PoC/production PASS từ tài liệu thiết kế. Initial HEAD `04bf039a93fa1c50cb5ec62a4be5d8b1f5446f28`. Workspace dirty về Wi-Fi, đọc [02](02-current-project-state.md) và [27](27-final-audit-report.md) để phân biệt start/end. Không restore hoặc overwrite file user đang sửa. Current dist EXE SHA `40ac31dbabc4b5839ac972696e11ee83ca8ad8d1212e2cc15a55eaf229d38f1c`.

## Đồng bộ lại ngữ cảnh

1. Đọc [tổng kết](27-final-audit-report.md), [sổ bằng chứng](02-current-project-state.md#sổ-bằng-chứng), [ADR](24-technical-decision-record.md), [approval](28-implementation-approval-checklist.md), và instructions workspace. `git status --short --branch`, `git rev-parse HEAD`, `git diff --stat`, hash dist/lock, đọc manifest của run gần nhất nếu đã có.
2. Các facts quan trọng. Audio RTP/PT101/mode8/cipher0 hệ thống đã thấy từ log, active delta480 và silence fingerprint. ELD probable cho iDock, Opus/LPCM/LC chưa biết. Video decoder hardware staging readback/data pool, no true zero-copy. CPAL Shared ring/owner có và P09 PASS ngắn. `AvSyncEngine` thuần chưa nối production, epoch + rates không cấp origin. Engine chỉ có observer cho CoreDevice. Unresolved legal: FDK/AAC, peer provenance, shairplay/FairPlay và DDI.
3. Bắt đầu T01 sau approval, T02 A01 capture-ready với offer hiện có. T03 only permission + evidence. T04/A06 active decode và A09a/A10a preflights. Pháp lý trước ELD decoder test. CPAL A07 có thể chạy cùng baseline fixture riêng. A08 SR-only trước full lab, không nối T11 khi clock origin chưa qua G4.
4. Chọn task duy nhất theo [roadmap](21-implementation-roadmap.md) và [graph](22-task-dependency-graph.md). Branch/worktree lab tách repo đang bẩn, không registry edits, không đổi stock negotiation, không thu broad packet content. Product source/deps chỉ sau G2 và trong authorization. Git commit/push/release chỉ khi owner chỉ định. Build staging không đè dist, no cache deletion.
5. Reuse [transport/lifecycle](03-existing-media-architecture-audit.md), [AudioOutput](04-existing-audio-infrastructure-audit.md) và [architecture/interface](12-native-audio-engine-architecture.md), forge no clock. Phát theo intended route. Unknown/degraded audio không làm hỏng video/HID. Không auto-AirPlay. Feature-off original path.
6. Validate từng bước theo [A01–A10](18-live-device-poc-plan.md) và [AC01–AC12](23-acceptance-criteria.md). Tests tiered, raw run storage riêng ACL, không paste status secrets. [Benchmark](20-benchmark-methodology.md) giữ A/B cùng workload và fixed artifact. [Risk register](17-regression-risk-register.md). STOP mỗi unresolved gate và ghi bằng chứng cần thêm.
7. Sau mỗi session ghi release-safe Markdown progress trong đích owner duyệt gồm current Git SHA/patch, task/gate PASS/FAIL/BLOCKED, exact commands and exits, device/host matrix, run IDs/hashes, checked assumptions, tests skipped, next authorized action, approval decisions and open failures. Khi đổi model đọc progress mới nhất rồi thực hiện task đầu chưa đạt đủ prerequisites thay vì thực hiện lại audit.

## Reference map

- [Codec decision matrix](08-codec-feasibility-matrix.md), [decoder/dependency](09-decoder-library-evaluation.md), [license](10-licensing-and-patent-audit.md), [one-file](11-single-exe-distribution-audit.md).
- [Thread memory/recovery](13-threading-and-buffering-design.md), [WASAPI](14-wasapi-playback-design.md), [clock mapping](15-av-synchronization-blueprint.md).
- [Open questions Q01–Q10](25-open-questions-and-blockers.md), [rejected routes and reasons](24-technical-decision-record.md), [kiểm thử production](19-testing-strategy.md).
