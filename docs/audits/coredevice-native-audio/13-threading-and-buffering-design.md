# Luồng xử lý, bộ đệm và recovery

## Luồng và quyền sở hữu

1. Tokio transport loop hiện tại giữ hai socket và RTCP. Audio branch validate minimum header, bind peer/direction/generation/allowed PT, timestamp arrival monotonic, chuyển slot preallocated qua try-send. Cấm chờ enqueue/locks nặng/codec ở nhánh này. Nếu smoltcp tunnel driver chia CPU với video, A09 đo per-task service time, RX burst và RTCP deadline. Chỉ tách audio socket task nếu API tunnel cho phép độc quyền và benchmark chứng minh.
2. Một decode worker cho active session giữ sequence tracker, jitter, codec và resampler. Đọc bounded channels, timer monotonic theo playout deadline, reused buffers. Không giữ session/telemetry lock trong decode. FFI boundary xác nhận channels, sample count, finite samples, frame size, lengths và overflow trước cấp phát. Startup worker/endpoint trên background. Publish stats batch, cache keys per stream.
3. Owner thread CPAL mở, stop và đóng stream. Audio callback giữ một consumer PCM, làm gain và format/silence, ghi counters/timestamps atomically hoặc mailbox bounded. Callback không lock, allocate, log, UI event, block hoặc chờ producer. SPSC producer là unique handle chuyển quyền. App control chỉ thao tác command/atomics, test với concurrent flush/error. [Audio baseline](04-existing-audio-infrastructure-audit.md).

## Backpressure và độ trễ

| Queue | Khởi điểm thiết kế | Overflow / deadline |
| --- | --- | --- |
| Handoff RTP | 32 packet slots, 128 KiB pool budget, cap datagram theo negotiated format/path, upper bound 4 KiB ban đầu | Drop ingress packet nếu đầy, count local drop riêng, never backpressure transport. Kiểm lại trần nếu LPCM/IPv6 MTU thực yêu cầu packetization khác. |
| Reorder/jitter | Initial USB target 20 ms, min 10, max 40. Hard deadline theo timestamp + playout target + decay, max 32 outstanding slots, 128 KiB cả fragment/AU | Tăng nhanh theo late-burst/jitter quantile, giảm chậm tránh dao động. Bounded by playout target. Mất packet quá deadline dùng PLC/silence. Drop late, duplicate, malformed và stale. |
| PCM ring | Frame-aligned max 40 ms target cap, startup target 15–20 ms. Power-of-two physical capacity floor theo endpoint quantum. 48 kHz stereo f32 ×40 ms = 15.360 B sử dụng | Không ghi đè unread frame. Khi overflow lặp/latency vượt hạn, yêu cầu consumer drain/reset generation, re-prime với ramp. Khớp chunk lớn nhất endpoint. Nếu device period ép cap vỡ, báo degraded/high latency và ghi capability. |
| Control/clock | Bounded/lossy counters snapshot. Non-lossy stop token, một latest clock snapshot và timeline discontinuity generation | Coalesce stats. Stop/error state gửi qua watch/atomic state, tránh queue tăng vô hạn. |

Tách budget pipeline để tránh jitter kép. Jitter quyết định thời điểm giải mã và lookahead, PCM ring đảm bảo endpoint kỳ tiếp theo, không nhân đôi cùng cushion theo packet. `arrival_jitter` dùng RFC interarrival EWMA + p95 trực tiếp. Memory/arrival budget là tuning hypothesis. [RFC 3550 §6.4.1](https://www.rfc-editor.org/rfc/rfc3550).

## State transition và failure

- Extend RTP seq 16 bit quanh expected seq bằng modular arithmetic, coi reorder windows hữu hạn và duplicate bitmap. Extend timestamp 32 bit trên stream ID, xử lý gaps/silence theo timestamp, phân biệt missing packet, discontinuity và DTX nếu codec xác nhận. Không mở window cho packets nhảy rất xa. Cần lặp valid packets hoặc metadata restart trước khi accept SSRC mới.
- PLC Opus decode missing / optional next-packet FEC khi deadline cho phép. AAC dùng decoder conceal API chỉ khi mẫu thực đã xác nhận, nếu không ramped silence đúng số mẫu. LPCM silence/short fade. Output audio underrun không chặn, count event + missing frames. Re-prime sau streak và mute click-free. Decoder fail lặp → bounded backoff + reset hoặc Degraded trong session. Branch RTP liveness vẫn hoạt động.
- Session stop mark epoch cancelled, chặn commit cũ, bỏ pending packets, fade khi khả thi trong deadline, stop endpoint và close decoder trên owner. Close/join outside UI, watchdog log nếu worker timeout, không detach worker hay COM handle tùy tiện. Hotswap/reconnect tạo session generation mới. Route change tạo endpoint generation mới, re-prime PCM và invalidate A/V anchors. Distinguish device interruption, user disable, endpoint lost và transport lost. [Lifecycle task](21-implementation-roadmap.md#t10--audio-session-lifecycle).
