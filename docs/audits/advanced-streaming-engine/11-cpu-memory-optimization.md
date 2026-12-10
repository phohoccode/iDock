# 11 — CPU, GPU and memory accounting

| Chi phí hiện tại | Đo | Thứ tự nghiên cứu |
|---|---|---|
| RTP reassembly, Vec AU, Annex B conversion và multipart buffer | Allocation/bytes/peak, valid-unit size, stage CopyBytes | Quota bytes và fallback invalid media; reuse owned buffers nếu hot path thực sự đáng kể. |
| Synchronous WMF on spawn_blocking/worker và MJPEG decode trong task | Thread state/CPU/dispatch latency, COM time, zune decode burst | Đánh giá joined-cancel/quotas trên WMF worker hiện có. Chỉ tách MJPEG decode khỏi Tokio I/O nếu contention được đo. |
| MFT output contiguous/crop/NV12 Vec, RGBA CPU fallback | Per-format copies, row stride, resident working set | Tối ưu reuse buffer, GPU path sau P03. |
| GPU Y/UV write_texture, staging, surface churn | Upload calls per unique frame, GPU ETW, DWM/frame time | Giữ texture persistent, recreate khi format/dims change, tránh sync wait per frame. |
| Arc<VideoFrame> latest + held old texture | Peak in-flight, decoder→renderer age, hot switch leftovers | Ownership generation immutable; old resources reclaim sau submit/fence. |
| Mutex telemetry, p95 sorted Vec | Lock/alloc overhead, event sampling loss | Cheap counters, bounded ring or histogram worker, percentile theo snapshot cadence. |
| PCM queue | Frame count, callback overrun, configured/actual endpoint buffer | SPSC preallocated + worker resample; no OS or logger trên callback. |

Không cần lock-free toàn pipeline. Ưu tiên single owner, bounded channels, short critical sections, purge generation. Đặt quota theo bytes và media duration cùng count (differing sample sizes). Kiểm tra mutation/alias khi pool trả lại frame vẫn đang render. Backpressure không block callback native hoặc UI. Producer overrun có reason counters và discontinuity đúng stage. DDIs/stream restart phải join worker, close socket và dọn pool. [Profiling](15-benchmark-methodology.md), [resource gates](21-performance-targets-release-gates.md).

