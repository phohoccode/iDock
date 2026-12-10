# iDock · Performance Baseline & Regression Budget (T12 / F29 / V16)

> **Important:** Các số liệu đo trên máy phát triển dưới đây chỉ dùng làm **micro-baseline cục bộ** để phát hiện hồi quy rõ rệt trong quá trình phát triển. Chúng **KHÔNG** thay thế kết quả trên dedicated performance lab hay physical iPhone (Gate **G09** vẫn yêu cầu đo lab chuyên biệt trước khi phát hành production).

## 1. Telemetry Stage Separation (F29 Fixed)

`TelemetryTracker` trong `crates/idock-core/src/telemetry.rs` đã tách bạch hoàn toàn các tầng đo:
- `frames_ingressed`: số packet/frame đầu vào nhận được từ transport.
- `frames_decoded`: số frame giải mã thành công bởi WMF / `zune-jpeg`.
- `frames_presented`: số frame thực sự đã được `wgpu` present lên màn hình (đo từ `idock-window`).
- `decode_ms` (EMA) & `decode_p95_ms` (cửa sổ trượt 128 mẫu, cấp phát cố định — không tăng bộ nhớ vô hạn).
- `present_ms` (EMA thời gian render/present GPU).
- `first_frame_ms`: thời gian từ lúc khởi tạo phiên đến frame hợp lệ đầu tiên.
- `frames_dropped` & `reconnect_count`: số lượng frame bị bỏ qua và số lần reconnect.
- `acceleration_mode`: `"unknown" | "software" | "verified_hardware"` (không suy đoán phần cứng khi thiếu bằng chứng D3D11/DXVA).

## 2. Measurement Harness

Chạy đo lặp lại (A/A hoặc A/B) với exact binary SHA-256 và source SHA:

```powershell
.\scripts\measure-idock.ps1 -BinaryPath target\release\idock.exe -Warmup 3 -Samples 15 -OutFile target\perf-baseline.json
```

## 3. Proposed Regression Budgets (Pending Owner / Lab Sign-off)

| Metric | Scope | Audit Reference (E05) | Proposed Target Budget | Status |
|---|---|---|---|---|
| CLI `--version` process-only startup (p50 / p95) | Release GNU PE | 126.43 ms / 158.67 ms | ≤ +15% vs pinned baseline on same host | Local measurable via `measure-idock.ps1` |
| Native WMF H.264 64×64 fixture init + decode | Dedicated lab | N/A (new in T01/T05) | ≤ 500 ms cold init+decode | Local dev observed: ~113–150 ms |
| Native WMF HEVC 64×64 fixture init + decode | Dedicated lab | N/A (new in T01/T05) | ≤ 500 ms cold init+decode | Local dev observed: ~68–96 ms |
| CoreDevice 60fps steady-state decode p95 | Physical iPhone lab | Not measured | Pending lab baseline (G09) | BLOCKED (requires physical iPhone) |
| Input-to-photon latency (USB / Wi-Fi) | Physical iPhone lab | Not measured | Pending lab apparatus (G09) | BLOCKED (requires physical lab) |
| USB ↔ Wi-Fi hot-swap recovery duration | Physical iPhone lab | Not measured | ≤ 5.0 s target, bounded 20 s max budget | BLOCKED (requires 2-phone lab) |
