# 03 — End-to-end latency

Độ trễ tiết diện hiện tại NOT TESTED. T01 thu thập theo generation, frame identity, timestamp host monotonic và loại evidence. Các khoảng đo bên dưới tạo budget thực nghiệm sau baseline, đơn vị ms, báo P50/P95/P99, khoảng tin cậy và số mẫu. Percentile từng đoạn không cộng trực tiếp thành percentile E2E. Giữ phép đo joint trace với đoạn trùng thời gian.

| Phase | Hai mốc và phương pháp | Điểm hiện tại/ẩn số |
|---|---|---|
| iOS input/capture | Trigger phần cứng → response ở màn hình iPhone bằng camera, controlled moving target và timecode | Không suy ra từ host. Cadence capture/VFR/GOP/B-frame UNKNOWN theo backend. |
| Encode | Device probe hợp lệ với marker capture→encoder output, hoặc để unavailable | SDP/metadata có thể cho format, không đủ để tách encode latency. |
| Transport | Timestamp ở thư viện/OS receive → AU/JPEG hoàn chỉnh → enqueue. RTT chỉ khi có echo/reply có ý nghĩa, cùng clock | Arrival spread, jitter proxy, sequence gaps, queue age. One-way cần clock mapping và bound. |
| Decoder | Enqueue→dequeue, submit→output tương ứng, output→publish | ProcessInput execution có thể kết thúc trước output. Tách cold MFT activation/dynamic formats với steady state, biểu diễn NoOutput. |
| GPU/display | Publish→UI observe→upload enqueue→submit→surface present→compositor/display evidence | Dùng wgpu timestamp nếu hỗ trợ, ETW/PresentMon và optical readout. Đo upload completion riêng khi có GPU marker. |
| Input host | winit event→dispatch→write/ack tùy backend | HID write completion không xác nhận iOS đã xử lý. WDA response là semantic RTT riêng. |
| Input-to-photon | Trigger vật lý/LED cùng high-speed camera với Windows; lặp vùng màn hình và quét panel | Báo độ phân giải camera, offset trigger, display phase, P95 và tail. |

RTP/PTS/PCR-like timeline và clock host là các miền khác nhau. Giữ clock domain tag, raw tick, frequency, epoch, frame ID và uncertainty. Host đo bằng Instant/QPC. Có sender-report hoặc anchor được xác minh thì fit affine offset/slope theo cửa sổ monotonic, kiểm tra residual, reset khi discontinuity. AirPlay hiện sinh PTS 166667 × 100 ns, bỏ timestamp thật; WDA JPEG có arrival stamp; CoreDevice đưa byte stream sang consumer. Giữ riêng duration decode, transport residence, capture-to-display, input-to-device và input-to-photon. Nếu nguồn không có mốc uy tín, optical cho tổng thời gian và gắn unavailable cho đoạn không quan sát được. [S01](25-risk-register.md#s01), [RTP](26-evidence-and-references.md#r01), [phương pháp](15-benchmark-methodology.md).

