# 15 — Benchmark methodology

Baseline advanced features **NOT TESTED**. Phương pháp dưới đây là cấu hình lab đề xuất, các số là duration/sampling, không phải kết quả hoặc KPI. Pin binary/profile, exact iOS/iPhone/runner, device pairing, OS/driver/MFT, codec/adapter/monitor/VSync, cable/AP/channel load, power/thermal/battery state. Release build theo rõ version, ghi warmed vs cold. Capture counters + trace IDs vô danh. Natural temp drift ghi theo run order. Randomize A/B order và cùng controlled stimulus.

| Nhóm | Cases | Sampling/acceptance kiểm chứng |
|---|---|---|
| Startup/activation | Fresh process, first frame và codec cold/warm cho từng route | 20 cold + 20 warm launches/to-pair, timeout và run failed được tính riêng; same success semantics. |
| Input/capture latency | Static→tap response, rapid scroll, switching app, high-motion game, rotation và clip | 5 lần × 120s/case với 30s warm-up; optical ≥200 input trigger/case ở nhiều vùng. Dùng camera rate đủ phân giải cho mục tiêu, calibrate time base và sensor sweep. |
| USB/Wi-Fi | USB stable, Wi-Fi stable/controlled congested/weak, 30 hot-switches, 20 interruption cycles | 5×120s/mode; stress event timeline theo epoch, no stale frame/HID; evaluate recovery count/time. |
| GPU/decode/high-FPS | iGPU / dGPU, low/mid/high CPU, 60/120/144+ Hz, H.264/HEVC/JPEG và high-resolution | 5×180s/combination ưu tiên per matrix, cả high-motion/time-coded source. Measure CPU time, GPU copy/decode, unique frames/DWM/optical and no duplication claim. |
| Audio | Tone+flash/video, music, game, >30 output switches, dropout/reconnect | 5×300s, continuous tone/jitter instrumentation và capture silence windows. Báo A/V offset và uncertainty; privacy clip synthetic. |
| Extended | 1h per qualified profile + 4h representative highest qualified combined | Summaries theo time buckets, slope working set/handles/queue; no crash, stale input, indefinite retry, or steady leak. |

Tính quantiles từ observation raw trong từng epoch, cho optical P99 ghi sample count/confidence và không dùng vài samples để kết luận. Báo median paired A/B run và 95% interval bootstrap theo run (không coi frame correlated là độc lập), failure counts và tails. Frame intervals histogram; pixel quality với same content/crop/codec config. Input-to-photon camera quay LED và màn hình Windows chung, display latency ghi room/light + camera phase. Flash+tone thu chung capture clock, calibration path USB audio/loopback. Acceptance số được phê duyệt sau T01/P01 và trước chạy challenger. [Latency budget](03-end-to-end-latency-analysis.md), [gates](21-performance-targets-release-gates.md).

