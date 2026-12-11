# Advanced Streaming Engine — Remaining & Handoff Work (2026-12-11)

This document enables the next engineer or AI session to resume immediately without re-researching completed audits or PoCs.

## Already Completed (Do NOT Re-Do)
- `T01`–`T05`, `T07`–`T08`, `T13`–`T15` (host/automated/build gates).
- `P03` & `T06`: Upstream `wgpu 24.0.5` NV12 audit proven **NO-GO** for True Zero-Copy; **Hardware-Decode Reduced-Copy** (`d3d11_dxva.rs` + `FrameBufferPool` + reusable WMF input sample) implemented, verified (`500/500` GPU frames H.264+HEVC on `Intel(R) UHD Graphics`), and confirmed `0` direct `d3d11.dll`/`mfplat.dll` PE imports.
- `P09` & `T11`: Wait-free SPSC `AudioOutput` with dedicated WASAPI COM owner thread implemented and verified live on `Speakers (Realtek(R) Audio)`.
- `P10` & `T12` (Engine): Provenance-gated `AvSyncEngine` implemented and verified.
- `P08` & `T10` (Observer + Opt-in): CoreDevice `audio_udp` RTP observer wired into `coredevice_stream.rs` & `probe-stream`; AirPlay `IdockAirPlayAudioHandler` wired behind `enable_audio = false` default.

## Concrete Next Executable Steps (When Physical iPhone / External Labs Are Available)

1. **Awake Physical iPhone Live Benchmark (`P06` + `P08` + Post-T06 1184×2576 Measurement)**:
   - Unlock iPhone (outside any active phone/VoIP call) and connect USB or same Wi-Fi.
   - Run:
     ```powershell
     .\dist\idock.exe probe-stream --seconds 10
     .\dist\idock.exe probe-stream --wifi --seconds 10
     ```
   - Scroll rapidly on a 120Hz app (Safari / Settings) during the 10s probe and record:
     - `source_fps` (from 90 kHz RTP ticks) — confirms definitively whether CoreDevice sends 60 FPS or >60 FPS.
     - `Decode Latency (p50/p95/p99)` and `transfer=hardware_decode_reduced_copy` at full `1184×2576` resolution.
     - `Audio RTP (P08): packets=... | payload_type=...` — confirms whether iOS DisplayService sends actual audio RTP payloads over `audio_udp` (if `packets > 0`, inspect payload codec to unlock 100% MIT CoreDevice audio without `shairplay`!).
2. **Physical Soak & Hot-Swap Validation (`Phase 15` / `V16`)**:
   - Run 5 / 15 / 30 / 60 min continuous mirror session monitoring RAM/VRAM stability, USB ↔ Wi-Fi hot-swaps, orientation flips, window resize, and Windows audio device unplug/replug.
3. **Compliance / Legal Clearance (`BLK-05` / `F25`)**:
   - Decide whether public binary releases should (a) drop `shairplay` / move AirPlay to a cleanly licensed module, or (b) satisfy LGPL-3.0 + replace non-clean-room FairPlay before updating `docs/release/distribution-approval.json`.
4. **Clean Windows N VM & Code Signing (`BLK-06` / `V20`)**:
   - Execute `dist/idock.exe doctor --json` and Control Hub launch in a clean Windows 10/11 N VM (lacking Media Feature Pack) to certify graceful startup degradation in production.
   - Sign release binary via Authenticode when ready to promote beyond RC.
