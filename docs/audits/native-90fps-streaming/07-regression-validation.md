# 07 — Regression Validation Report

- **Ngày kiểm chứng:** 2026-12-12
- **Toolchain:** Rust `1.94+`, Windows `x86_64-pc-windows-gnu`
- **Mục tiêu:** Đảm bảo mọi thay đổi ở Phase 02–05 (probe lab, fallback telemetry, NTP 32.32 AirPlay clock, Advanced FPS Telemetry, HUD `Ctrl+Shift+F`, Diagnostics UI) không gây bất kỳ regression nào cho chế độ 60 FPS, giải mã WMF, âm thanh WASAPI hay hợp đồng PE import.

---

## 1. Ma trận kiểm chứng tự động (Toàn bộ PASS)

| Cổng kiểm chứng | Lệnh thực thi | Kết quả | Chi tiết bằng chứng |
|---|---|---|---|
| **Workspace Unit & Integration Tests** | `cargo test --workspace --quiet` | **PASS** | **94 passed, 0 failed** trên toàn bộ 8 crates (`idock-core`, `idock-ios`, `idock-diagnostics`, `idock-input`, `idock-video`, `idock-window`, `idock-tui`, `idock-cli`). Bao gồm các test mới cho Phase 05 Telemetry (`phase05_tracks_requested_negotiated_fallback_overruns_drift_and_p50`) và AirPlay NTP 32.32 (`airplay_ntp32_32_converts_real_ios27_capture_deltas_to_60fps`). |
| **Native WMF H.264 Strict Lane** | `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | `outcome=pass`, `stage=fixture_verify`, `reason=OK`, `candidates=1`, `frames=2 (64×64)`, `elapsed=342 ms`. |
| **Native WMF HEVC Strict Lane** | `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | `outcome=pass`, `stage=fixture_verify`, `reason=OK`, `candidates=1`, `frames=2 (64×64)`, `elapsed=252 ms`. |
| **Native WASAPI Shared Audio** | `cargo test -p idock-video --lib -- --ignored --nocapture` | **PASS** | `native_wasapi_shared_endpoint_opens_plays_silence_and_closes_cleanly`: `Speakers (Realtek(R) Audio)`, `48000 Hz`, `2ch`, `occupancy=8.0 ms`, `underruns=0`, `overruns=0`. |
| **PE Metadata & Import Contract** | `.\scripts\verify-build-env.ps1 -PeOnly -BinaryPath .\target\debug\idock.exe -ForbidImports "mfplat.dll"` | **PASS** | `Direct PE DLL Imports (32)`, **zero eager `mfplat.dll`**, không phát sinh DLL ngoài (bộ đo CPU% dùng `GetProcessTimes` trong `kernel32.dll` vốn có sẵn). |
| **60 FPS Live Streaming Parity** | `.\scripts\benchmark-fps-soak.ps1 -DurationsSeconds 10 -Transports wifi -RequestedFps 60,90` | **PASS** | Wi-Fi 60 FPS: `source=60.0`, `decoded=59.9`, `drops=0`, `underrun/overrun=0/0`, `A/V sync=locked`, `CPU=1.9%`. Wi-Fi 90 FPS: tự động fallback `90 -> 60 FPS` sạch sẽ, không crash, giữ nguyên A/V sync. |

---

## 2. Xác minh các bất biến (Invariants)

1. **Không tăng hàng đợi tùy tiện:** `MAX_COMPRESSED_QUEUE_UNITS = 16`, `MAX_COMPRESSED_QUEUE_BYTES = 4 MiB`, `FrameBufferPool = 5` giữ nguyên.
2. **Không giả lập 90 FPS:** Không có frame interpolation; `unique_presented_fps` vẫn định danh chặt bằng `MediaId` (test `p07_high_fps_unique_presentation_never_inflates_with_repeated_redraws` và `surface_reconfigure_and_repeat_redraw_never_inflate_unique_presents` đều PASS).
3. **Không phát sinh phụ thuộc ngoài:** `Cargo.lock` không thay đổi, `idevice 0.1.68` giữ nguyên từ crates.io (không fork/vendor).
4. **Hiệu năng CPU nhẹ:** Quá trình đo `cpu_usage_pct` chạy off-hot-path trong `TelemetryTracker::snapshot()` với cửa sổ tối thiểu 250 ms (`1.2–1.9%` CPU tổng quá trình streaming + audio).
