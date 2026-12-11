# Quyết định kỹ thuật đề xuất

Những quyết định dưới đây là đề xuất có gate. Owner chưa chọn backend hoặc duyệt implementation.

| ID | Quyết định | Lý do / trạng thái | Revisit trigger |
| --- | --- | --- | --- |
| ADR-CD01 | Chọn CoreDevice USB đầu tiên, offer stock, native audio default-off | E03/E04/E13. Không lệ thuộc AirPlay cho native path | A02–A05 prove alternative + owner quyết định |
| ADR-CD02 | Khóa codec từ config + meaningful PCM, never PT-only | E07/E11/E12. Upstream strong comparator, local A01 chưa đủ | New iOS/mode/cipher hoặc track fingerprint biến đổi |
| ADR-CD03 | Tái sử dụng CPAL shared/AudioOutput, modernize ring ownership | E09 node sẵn kiểm trên Realtek. CPU/callback isolation | A07/A08 show clock or endpoint notification unavailable |
| ADR-CD04 | Audio RTP handoff bounded ngoài HEVC path, G2 trước product | E08, R03/R04/R05. Maintain liveness với decoder disabled | A09 cho thấy RX contention ngay cả với bounded handoff |
| ADR-CD05 | G4 xác minh origin, audio master có bounded present hold | E10/E17. Keep independent khi qualified endpoint/anchor absent | Drift/latency conflict cần owner chọn ưu tiên |
| ADR-CD06 | 1 codec trong RC ban đầu, fallback video/HID | E12–E15. Reduce code paths and support matrix | Alternate passes own A03–A05/G2 and distribution |
| ADR-CD07 | FFmpeg native libav no LD-SBR lab reference, FDK/rust variant có legal gate | E11/E14. No binding/production codec approval yet | A06 SBR/transport gap hoặc mới có permitted option |
| ADR-CD08 | One EXE plus named OS prerequisites, do not vendor OS components | E02/E15. Actual public binary release separate legal gate | A10 requires sidecar → reevaluate core scope or backend |
| ADR-CD09 | Tách build/runtime gates, capture local selective | E15, R12/R16. Product telemetry metadata-only | Approved diagnostics option and retention policy |
| ADR-CD10 | Tiếp tục `MIT OR Apache-2.0` cho iDock-owned code, no assumed third-party clearance | User OSS goal and E01/E14/E15 | Owner requests license change separately |

**Phương án bị loại ở vòng này**. Chọn Opus từ PT hoặc từ behavior downstream transcode. Đọc nó như AAC-LC qua ADTS. Copy code/cookie peer thẳng vào iDock. Bundling stock Windows codec DLL. Ship FFmpeg/Python/ffplay sidecar. Ép WASAPI exclusive. Dựng audio output thứ hai hoặc thay GPU renderer để thêm audio. Đồng bộ bằng first-packet arrival/clock rate đơn lẻ. Rollback toàn worktree để làm sạch checkpoint. Các phương án thay đổi phạm vi như fork native package hoặc sạch AirPlay khỏi build có thể được owner đánh giá ở phiên riêng. [Codec](08-codec-feasibility-matrix.md) · [Architecture](12-native-audio-engine-architecture.md) · [Approval](28-implementation-approval-checklist.md).
