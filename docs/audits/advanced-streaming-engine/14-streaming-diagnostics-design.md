# 14 — Streaming diagnostics

Mở rộng [TelemetryTracker](../../../crates/idock-core/src/telemetry.rs) và diagnostics registry. T01 tách API cũ khỏi semantics mới bằng schema version và reason; hot-path cập nhật counters/monotonic bounded sample; snapshot/histogram ở worker. Overlay chỉ khi người dùng bật, export chủ động, UI tần suất đọc riêng với frames. Thiếu evidence hiển thị “—” và reason, không ép số 0.

| Metric family | Định nghĩa | Quality label |
|---|---|---|
| FPS/Frame | source timestamp cadence, received complete units, decoded outputs, unique decoded identities, drawn/submitted/presented optical, repeat/drop by stage/reason, frame pacing/fps denominator | Measured per same domain; source unavailable khi thiếu clock; submitted proxy estimated với compositor. |
| Media | effective size/orientation/codec/color/acceleration, media payload bytes per second, queue depth/bytes/age, decoder latency and no-output, upload/render p50/p95/p99 | MFT presence ≠ hardware. GPU time chỉ khi device feature/ETW support. |
| Network | backend link, wire/app goodput, arrival jitter/variance, RTT probe/loss confidence, connection epoch | Parse bounds/source ID, no raw TCP packet loss inferred. |
| Audio | effective sample rate/layout, PCM/source codec, buffer duration, endpoint clock quality, underruns/overruns, A/V signed offset | Estimated dùng callback/anchor uncertainty, unavailable khi thiếu same-session sample clock. |
| System/latency | CPU/GPU/memory bucket, nominal monitor Hz, capture→display và input→photon p50/p95/p99/max, sample count/run/scenario | Optical/calibrated E2E only. Host interval measured theo QPC và thuộc stage riêng. |

Export version, build, OS/adapter/driver class, backend, epoch anonymous, interval, units, observation count/drop, quantiles, effective capabilities, reason/recovery codes và source type. Anti-leak allowlist. Không file payload màn hình/audio, typed characters, clipboard, per-coordinate trail, IP/UDID/keys/pairing/tokens hay paths nhạy cảm. Redact errors từ upstream tại boundary, không ghi raw plist. Sample timestamps làm relative offsets. Giữ export local và rõ nơi lưu. Cột capability Unknown/Unavailable/Unsupported tái sử dụng prior schema. [A13](20-architecture-decisions.md#a13).

