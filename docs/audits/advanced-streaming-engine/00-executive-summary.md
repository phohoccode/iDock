# 00 — Executive summary

iDock có ba đường video hiện tại: CoreDevice HEVC + HID, WDA JPEG + W3C, và AirPlay AVC/HEVC receive. Pipeline hiển thị đã có latest watch, NV12 texture reuse và shader conversion. Audio AirPlay nhận callback upstream rồi bỏ PCM. CoreDevice có audio offer với đường RTCP, nhánh playback chưa tồn tại.

| Hướng | Verdict | Quyết định kỹ thuật |
|---|---|---|
| Ultra-Low Latency | CONDITIONAL GO | Instrument đúng stage, bounded queues, codec-safe recovery, ordered input, frame-ready scheduling. |
| Adaptive Video Quality | CONDITIONAL GO | Host-only có semantics riêng. WDA là ứng viên điều khiển nguồn; CoreDevice/AirPlay giữ read-only khi chưa có chứng cứ live knobs. |
| Native 90/120 FPS | INCONCLUSIVE | ProMotion là panel refresh. Thu proof nguồn và unique optical/ETW desktop trước bật profile. |
| Real-Time Audio | CONDITIONAL GO | AirPlay PCM ưu tiên, Windows shared endpoint, same-peer and format gating. CoreDevice audio metadata/capability cần khám phá, A/V sync cần shared clock anchors. |

26 findings gồm 1 CRITICAL (HOLD kế thừa), 18 HIGH, 7 MEDIUM. Timestamp source, queue reference integrity, accurate present counters và input barriers là tiền đề cho tối ưu. Production gates vẫn áp dụng. Có 14 ADR, 15 tasks và 11 PoC chưa chạy. [Finding register](25-risk-register.md), [ADR decisions](20-architecture-decisions.md), [observed tests](26-evidence-and-references.md#e03).

T01 là bước đầu tiên sau khi tách phase implementation. Giữ snapshot build test rồi đo instruction/timing theo monotonic clock và unique frame ID. Lợi ích dự kiến phải so với baseline thực. [T01](23-implementation-task-specs.md#t01).

