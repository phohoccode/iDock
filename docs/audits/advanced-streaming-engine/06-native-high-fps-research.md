# 06 — Native high FPS

**INCONCLUSIVE** đối với 90/120 FPS native. ProMotion là refresh rate biến thiên của panel; Apple hướng dẫn app frame cadence, điều đó không chứng minh capture, encoder hoặc transport. iPhone 14 Pro là ứng viên lab, cần so Low Power Mode, nhiệt, app workload, iOS version, hướng màn hình và USB/Wi-Fi. [R03](26-evidence-and-references.md#r03).

| Backend/device cohort | 30 FPS | 60 FPS | 90 FPS | 120 FPS | Evidence bổ sung |
|---|---|---|---|---|---|
| CoreDevice USB, iPhone 14 Pro/ProMotion | REQUIRES POC | REQUIRES POC | UNKNOWN | UNKNOWN | P06: parse AU timestamp và nội dung độc lập, actual offer/answer, video cadence. |
| CoreDevice Wi-Fi, ProMotion | REQUIRES POC | REQUIRES POC | UNKNOWN | UNKNOWN | P06 lặp riêng theo tunnel và nhiễu link. |
| CoreDevice USB/Wi-Fi, iPhone 60 Hz | REQUIRES POC | REQUIRES POC | UNKNOWN | UNKNOWN | Chứng minh capture thực tế, không suy từ refresh. |
| AirPlay, từng model/iOS | REQUIRES POC | REQUIRES POC | UNKNOWN | UNKNOWN | Tách timestamp sender với PTS synthetic. |
| WDA, từng runner/iOS | FEASIBLE WITH CONDITIONS | FEASIBLE WITH CONDITIONS | UNSUPPORTED theo settings version tham chiếu | UNSUPPORTED theo settings version tham chiếu | FPS WDA target tối đa 60 theo tài liệu phiên bản, actual delivery chưa xác minh. |
| Mock iDock | VERIFIED cấu hình code | VERIFIED cấu hình code | VERIFIED cấu hình code | VERIFIED cấu hình code | Fixture host, không phải kết quả capture hoặc presented FPS. |

Host hiện dùng event-driven winit, watch coalescing, wgpu Mailbox hoặc FIFO với latency hint. Không thấy cap fixed 60 ở đường decode CoreDevice. Comment wireless nhắc HEVC 60fps và native HID 120Hz, cần phân biệt với runtime measurement và video source cadence. PTS AirPlay bước 60 là nhãn thời gian giả, không đo/giới hạn chu kỳ nguồn. target_fps config có hiệu lực trên demo/mock, không thấy đẩy cho live encoder. CPU wakeup/COM blocking, texture upload, DWM, mixer và monitor có thể giới hạn throughput. Hub timer khác mirror scheduling.

P06 dùng time-coded animation và provenance source/encoded/received/decoded/unique/submitted/presented/optical. Tách repeated content trong scene static, packet per frame, decode reordering và frame duplicated theo source sequence/timestamp cùng controlled stimulus. P07 dùng fixture 90/120 unique rows trên màn hình tương ứng, ETW/PresentMon và high-speed camera. Báo actual monitor Hz, VSync/VRR mode, DWM presented vs discarded, quantify repeat/drop, p95 cadence jitter. Source PASS và host PASS cùng topology mới cho hiển thị High Refresh Rate. Variable FPS giữ distribution theo thời gian, không dùng maximum instantaneous sample làm nhãn. [S11–S12](25-risk-register.md#s11).

