# 08 — A/V synchronization

Gate chính là clock provenance và cùng peer. shairplay video có timestamp wire còn iDock tổng hợp PTS theo 60. Callback PCM chỉ có samples, không có PTS per block ở API pin. Ước theo thời điểm callback và số sample chỉ hỗ trợ continuity/endpoint drift. Cần nguồn anchor hợp lệ hoặc upstream API thay đổi đã review để cam kết lip-sync. CoreDevice audio clock và source pairing UNKNOWN. WDA N/A. [S01](25-risk-register.md#s01), [S16](25-risk-register.md#s16).

~~~mermaid
flowchart LR
  V["Video source ticks / frequency"] --> N["Mapping per generation"]
  A["Audio sample index / PTS / sender anchor"] --> N
  H["Endpoint position + host QPC"] --> N
  N --> Q["Offset, drift, residual / confidence"]
  Q --> P["Bounded presentation policy"]
  Q --> X["Invalid → unsynced / bypass / re-prime"]
~~~

| Strategy | Fit | Trade-off |
|---|---|---|
| Audio-master | Movie/High Quality, valid shared timebase/endpoint clock | Audio position ổn định, cho phép giữ video có giới hạn, drop decoded late frames. Tăng video delay và chịu endpoint disruption. |
| Video-master | Game/interaction với delay cap và mapping đủ tốt | Video deadline ưu tiên, resample/skip audio hợp lệ nhẹ để giảm lệch, tránh kéo video khi audio dock mất. |
| External clock | Verified sender anchor hoặc clock shared thực | Giữ AV source schedule, phụ thuộc quality fit và endpoint mapping. |
| Independent | Low Latency; playback provisional từng capability | Video ngay, tránh claim latency/sync nội dung. Mặc định không quảng cáo synced; có trạng thái audio independent. |

Host clock dùng QPC/Instant. Source PTS/DTS giữ tách reorder. Với valid anchors dùng affine fit, clock uncertainty, drift estimator có clamp; sample adjust bằng resampler, rate limit và ramp. Audio ring position tách sample đã queued, submitted, rendered. Định nghĩa signed offset audio minus video ở mốc cùng stimulus. Số âm audio lead. Không lấy subtraction của hai raw timestamp khác miền.

Generation bump khi transport change, app resume, route/decoder reset, format/quality change hoặc timestamp jump; discard stale, flush queue, release OS endpoint nếu cần, giữ video khi chỉ audio lỗi, re-prime với ramp, TTL rồi downgrade lip-sync label. P10 optical flash + tone loopback cùng clock, kiểm tra đồng hồ đo bằng calibration và độ lệch ở giữa/cuối soak. [P10](16-proof-of-concept-plan.md#p10), [ADR A11](20-architecture-decisions.md#a11).

