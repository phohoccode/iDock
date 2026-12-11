# Báo cáo kết luận

**CONDITIONAL GO** cho PoC sau phê duyệt. Các bằng chứng trên Windows và dữ liệu CoreDevice đủ để đầu tư vào xác minh default stream. Codec, clock origin, tác động khi phát thực tế và quyền phát hành còn là các gate độc lập. Tài liệu này cùng [blueprint](12-native-audio-engine-architecture.md), [PoCs](18-live-device-poc-plan.md), [roadmap](21-implementation-roadmap.md) và [checklist](28-implementation-approval-checklist.md) là bộ deliverable audit.

| Câu hỏi | Trả lời |
| --- | --- |
| 1. Native Audio khả thi? | Khả thi kỹ thuật có điều kiện. E03/E04 xác minh iDock nhận audioSystemOutput RTP, E11 có decode/playback ở triển khai khác và E09 có Windows output sẵn. Cần G2/G3 để nối production pipeline. |
| 2. Codec xác nhận chắc chắn? | **Chưa. Probable AAC-ELD-480 AOT39, 48 kHz stereo**, HYPOTHESIS E12. L939 mode8 + matched silence upstream mạnh hơn cadence/prefix. Thiếu complete active AUs/ASC validation/PCM iDock. |
| 3. Opus? | UNKNOWN. Standards và decoder có, chưa có bằng chứng DisplayService iPhone chọn Opus. Browser Opus transcode của Yard xảy ra phía host. A03 chỉ khi có candidate. |
| 4. LPCM? | UNKNOWN. Nếu sender phát đúng PCM, đây là route nhẹ nhất về dependency/license, nhưng cần proof sample format và MTU/USB. |
| 5. AAC-LC? | Có thể decode qua Windows AAC MFT hoặc Symphonia nếu xác nhận AOT2 và framing. Chưa có offer/PCM chứng minh CoreDevice chọn AAC-LC ở iDock. |
| 6. AAC-ELD bắt buộc? | Là ứng viên default có nhiều bằng chứng nhất. Tính bắt buộc, các mode khác và fallback UNKNOWN. |
| 7. Decoder Rust phù hợp? | Không chọn production decoder trong audit. Cho ELD, FFmpeg native no LD-SBR làm reference cô lập có peer tests, FDK hoặc FDK Rust port sau review cho coverage. Chỉ chọn sau A06/A10a và clearance. Nếu LC verified, thử WMF hoặc Symphonia LC theo Windows matrix. Opus verified dùng libopus reference. |
| 8. License/patent? | Có. Bộ mã AAC, điều kiện FDK, license/provenance của FFmpeg/Rust port, AAC patents theo lãnh thổ và use. LGPL/FairPlay/DDI HOLD đang có phải xử lý ở exact release artifact. |
| 9. Một `idock.exe`? | Hai phiên bản `dist/idock.exe` được đọc đầu và cuối audit đều PASS PE (22.242.304 và 22.265.856 byte). LPCM, static Opus, WMF/Symphonia LC là con đường có thể. ELD có phương án static về kỹ thuật và cần pháp lý, dependency graph và clean Windows validation. |
| 10. Ảnh hưởng video? | Có nguy cơ từ scheduling/CPU/USB và shared telemetry, thêm hold khi sync. Bounded handoff ngoài HEVC và A09 benchmark là blocker release. |
| 11. A/V sync khả thi? | Có điều kiện với verified sender origin + endpoint clock. RTCP pin hiện chỉ giữ middle NTP. 24/48 kHz và cùng session chưa cho cross-origin. A08 là gate. Independent nếu owner duyệt. |
| 12. Reuse gì? | CoreDevice negotiated session/audio socket/RTP parser/RTCP control, SessionEpoch, telemetry, ring và AudioOutput/CPAL, WMF pool/scheduler. AvSync logic cần input contract mới. |
| 13. Xây gì? | Audio descriptor, bounded RTP/AU handoff, renderer-independent jitter, codec adapter duy nhất, frame-safe PCM/resampler, device lifecycle, common clock map, controls/telemetry và tests. |
| 14. PoCs bắt buộc? | A01 full, A06 nếu ELD hoặc A03/A04/A05 nếu chọn codec tương ứng, A07, A09a/A10a trước integration gate và A09/A10 full trước release. A08 trước sync. A02 nếu cần điều chỉnh offer để chọn codec. |
| 15. Critical path? | T01→T02→T04/G2→ingress/decoder/PCM/output→T10→T14/A09→T15→T16/A10→T17. T11 có A08/G4 nếu release yêu cầu sync. Legal quyết định duration của ELD & release lane. [Graph](22-task-dependency-graph.md). |
| 16. Phương án rủi ro thấp? | T01 và A01 với offer stock, retain video/HID path, CPAL Shared. Dò codec thay thế chỉ dựa trên nguồn và approval. LPCM được ưu tiên nếu thực tế hỗ trợ ổn định. Khi không có codec được duyệt, giữ video/HID. |
| 17. Owner cần duyệt gì? | Baseline/dirty wireless checkpoint và scope lab, quyền capture/retention, có thử đổi offer không, decoder/legal cho A06 và ship, output/platform/independent-vs-synced, giải quyết HOLD và one-EXE scope. [28](28-implementation-approval-checklist.md). |
| 18. Bắt đầu từ đâu? | Sau prompt riêng: T01 Baseline & Checkpoint, tiếp theo T02/A01 default offer. Không nhảy vào T05 decoder integration. |

[Evidence E01–E18](02-current-project-state.md#sổ-bằng-chứng) · [pymobiledevice3 reference](https://github.com/doronz88/pymobiledevice3/releases/tag/v11.71.0) · [Windows AAC profile support](https://learn.microsoft.com/en-us/windows/win32/medfound/aac-decoder) · [Patent program](https://www.via-la.com/licensing-programs/aac/).

## Phép kiểm thực hiện trong audit

| Kiểm tra | Kết quả và giới hạn |
| --- | --- |
| Locked Windows GNU workspace library + CLI tests | 55 lib + 5 CLI PASS. Hai ignored ở library (WASAPI native và screenshot), WASAPI chạy riêng bên dưới. Đã kiểm lại sau khi thấy diff Wi-Fi cập nhật. |
| Native media suite thường + strict | 2 tests portable PASS. Strict `--include-ignored`: 5/5 PASS gồm 2 fixtures synthetic 64×64 (H.264/HEVC, 2 NV12 frames mỗi codec) và P03 GPU. Tổng portable 62 hiện tại, so với 61 trong báo cáo lịch sử. Checkout hiện có thêm test wireless. |
| P03 existing synthetic native GPU | Intel UHD, reduced-copy 500/500 frames mỗi codec, dxva_bound true. Lần chạy strict cùng các fixture, H.264 avg/p95 1,392/3,464 ms và HEVC 3,451/8,702 ms. Đây là số đo 64×64 debug, lịch sử P03 nhanh hơn và phép chạy này không kiểm soát concurrency/hardware conditions để suy regression. Không dùng so trực tiếp với 8,72/9,58 ms từ live iPhone. |
| Existing P09 muted WASAPI test | PASS trên Realtek, 48 kHz stereo, occupancy snapshot 8,0 ms, counters 0/0 lúc lấy mẫu. Test 0,60 s, dùng silence và mute, không chứng minh nghe thật/endpoint switching hoặc E2E latency. |
| Live iPhone evidence | Đối chiếu log gốc E03–E05 và historical metrics E06. Trong phiên có log append đồng thời PT101, delta480 và DXVA full-res, read-only được đối chiếu lại bằng prefix SHA. Không chạy lại live phone session/negotiation. Chưa có full active AUs, proof common clock hoặc comparable long-duration capture. |
| PE artifact | PASS metadata/imports trên cả SHA đầu phiên và SHA mới của artifact cập nhật đồng thời. Audit không ghi vào `dist`. [Hai fingerprint](11-single-exe-distribution-audit.md). Phân phối public và clean Windows vẫn BLOCKED/UNKNOWN. |
| Git / audit scope | Bắt đầu có diff `hotswap.rs` + `wireless.rs`. Trong phiên, worktree có thay đổi Wi-Fi đồng thời ngoài các file audit được ghi bởi phiên này: hai file ban đầu đổi tiếp và `idock-ios/src/lib.rs` thêm re-export wake. Không ghi/revert bất kỳ source file nào. Manifest và lockfile giữ SHA đầu kỳ. `dist/idock.exe` đổi SHA do công việc đồng thời ngoài audit, đã chạy lại PE trên artifact cuối. Lúc kết thúc, `main`/`origin/main` đã tới `70eb4aa` qua thao tác Git ngoài audit. Commit chứa ba file Wi-Fi nói trên và bộ tài liệu audit, còn các bổ sung kiểm cuối nằm trong working tree. HEAD và index ghi trong [02](02-current-project-state.md). |

Các lần chạy dùng `cargo test --locked --offline --workspace --lib --target x86_64-pc-windows-gnu`, `cargo test --locked --offline --bin idock --target x86_64-pc-windows-gnu` và `cargo test --locked --offline -p idock-video --test native_media --target x86_64-pc-windows-gnu`. Lane strict chạy thêm `IDOCK_NATIVE_MEDIA_POLICY=strict` và `-- --include-ignored --nocapture`. P09 chạy riêng với filter `native_wasapi_shared_endpoint_opens_plays_silence_and_closes_cleanly` và `-- --ignored --nocapture`.

Kiểm cuối đã đối chiếu đủ 29 file trong index, link nội bộ và anchor, số cột bảng, 17 task, 10 PoC, 7 gate và 12 acceptance criteria. Đồ thị task Mermaid có 21 node và 29 cạnh, không có chu kỳ. `git diff --check` thoát 0, index trống. Cả 29 file đã xuất hiện trong Git sau thao tác đồng thời. Diff còn lại chỉ ở Markdown audit và không có file untracked. [Danh sách 29 tài liệu](00-README.md) · [Vấn đề chưa xác minh](25-open-questions-and-blockers.md).

**Điểm dừng**. Báo cáo đã được lưu trong workspace. PoC thay đổi code/negotiation và dependency review chờ prompt riêng.
