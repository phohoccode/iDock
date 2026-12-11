# Risk register

Xác suất P và severity S là ước lượng trước PoC, theo Thấp/Vừa/Cao. `Critical` chặn release. Mỗi rollback áp dụng ở giai đoạn tương lai, qua flag hoặc revert riêng phần đã được duyệt.

| ID | Rủi ro / thành phần ảnh hưởng | P / S | Detection | Mitigation | Rollback |
| --- | --- | --- | --- | --- | --- |
| R01 | Mode/PT giống nhau nhưng codec/ASC khác, decode noise / ios, video | Vừa/Cao | A01/A06 active + negative controls | Descriptor gắn fingerprint/version, validate before output | Disable codec, observe-only |
| R02 | Offer đổi làm mất audio/video hoặc giữ stale call / ios | Vừa/Cao | A02–A05 pre/post control, logs 9022 | Lab-only offers, bound timeout, clean stop/reattach | Restore default offer, abort trial |
| R03 | Audio receiver/alloc/telemetry lock làm nghẽn tunnel/RTX/HID | Vừa/Cao | ETW queue/pacing, A09, RTCP deadlines | `try_send`, bounded pool, counters batch, isolated CPU | Disable audio decode, giữ drain/RTCP |
| R04 | Audio stall làm video session hết timeout hoặc mask dead video | Vừa/Cao | 30 min mute, block decoder, watch SR/RR/video | Keep control independent, separate watchdog semantics | Observer legacy path |
| R05 | DXVA fallback ngoài lý do, pool pressure, dropped frames / video, window | Vừa/Cao | GPU mode, allocator, stage p95, 60 fps workload | Không đổi decode path mặc định, hold có cap, test TDR | Disable sync schedule hoặc audio flag |
| R06 | Audio stale PCM/reorder/SSRC qua hot-swap, device cũ / ios, cli, video | Vừa/Cao | Disconnect/reattach, same-device epoch test | Source/endpoint generation, flush+prime, explicit stop | Video-only fallback, revert integration |
| R07 | Sai source clocks, sync lip drift / core, window | Cao/Cao | A08 SR fit và flash/tone | Require same-origin anchors, confidence+TTL, capped hold | Independent mode với label chính xác |
| R08 | Partial-frame, false-empty hoặc unsound SPSC / video | Vừa/Critical | Ring invariants, wrap invalid samples, stress concurrency | Unique producer + consumer, frame-aligned cursors | Deactivate native output. Sửa riêng trước re-enable |
| R09 | Endpoint mất/format khác, UI/hotplug deadlock / video, window | Vừa/Cao | A07 route change, Bluetooth/USB removal, long soak | Stable ID, owner reopen, no UI joins, rate limited retry | Degraded/mute, endpoint manual |
| R10 | Untrusted malformed packet gây crash/memory/FFI read overrun | Vừa/Critical | Invalid fixtures, fuzz/reference bounds, sanitizer in lab | Validate before allocation/FFI, limit format/length/time | Disable branch/codec, keep video |
| R11 | DLL/ABI/CRT phá single EXE hoặc Windows N launch | Vừa/Critical | A10 imports/runtime modules/clean hosts | Pinned GNU toolchain, static where legal, dynamic OS probe | Build off hoặc fallback backend hợp lệ |
| R12 | Patent/copyright/HOLD không xử lý / release | Cao/Critical | Exact BOM/license review + compliance gate | Lab scope legal, corresponding source, release sign-off | Quarantine candidate, giữ public HOLD |
| R13 | GUI/CLI/TUI capability nhầm, volume/switch gây audio disclosure | Vừa/Cao | AC11 independent frontends/old config | Default-off, explicit endpoint identity/selection, redacted status | Hide feature controls/render unavailable |
| R14 | Wi-Fi/handoff regression trên diff có sẵn / ios, cli | Vừa/Cao | So same baseline, USB/Wi-Fi paths, reconnect repeated | T01 checkpoint riêng, USB-first và owner approval Wi-Fi | Feature off cho Wi-Fi, revert binding patch |
| R15 | Audio starves HID UP/DOWN, stuck touch / input, window | Thấp/Cao | HID metrics, edge sequence and stop tests | Worker/locks riêng, keep dispatch priorities | Disable audio path, assert releases |
| R16 | Payload/status/log lộ nội dung hoặc pairing INFO | Vừa/Cao | Redaction test, log review, fixture BOM | Metadata-only default, scoped lab capture ACL/TTL | Disable capture, invalidate affected artifacts per policy |
| R17 | Việc chỉnh resampling/state làm pitch/click hoặc PCM runaway | Vừa/Vừa | 44.1/48 ratio, continuity, clipping, occupancy drift | Phase carry, bounded slew, channel mapping và ramp | Independent verified rate/no drift hoặc mute |
| R18 | Thermal/feedback long-run làm p95 tốt giả / mọi worker | Vừa/Cao | Randomized matched A/B, 30 min + WPR, p99/peak | Stable profile/cross-run control, cap thermal and queues | Tuning rollback, require rerun |
