# Advanced Streaming Engine — Implementation Decisions (Updated 2026-12-11)

## Non-Negotiable Inherited Production Readiness Gates
1. **Zero Eager `mfplat.dll` AND `d3d11.dll` PE Imports (`F03`)**:
   - Both `mfplat.dll` (`WmfPlatform::try_load`) and `d3d11.dll` (`d3d11_dxva::try_load_d3d11`) are dynamically loaded from `System32` via `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)`.
   - Verified on `dist/idock.exe` with `scripts/verify-build-env.ps1 -ForbidImports mfplat.dll,d3d11.dll`.
2. **Hardware-Independent Default Test Suite (`F01`)**:
   - All native WMF, D3D11/DXVA, and WASAPI hardware tests are isolated via `#[ignore]`; default `cargo test --locked --workspace --lib` runs 100% portably (`61/61` PASS).
3. **Compliance & Distribution HOLDs (`F25`)**:
   - `docs/release/distribution-approval.json` remains fail-closed (`HOLD`) for `shairplay` (LGPL-3.0), FairPlay provenance (confirmed non-clean-room in `shairplay-0.13.0/docs/fairplay-provenance.md`), and Apple DDI redistribution.
   - `AirPlayConfig::enable_audio` defaults to `false` until compliance is cleared.
4. **Honest Technical Labeling**:
   - Never label `HardwareDecodeReducedCopy` as "Zero-Copy".
   - Never inflate FPS with duplicated frames or expose 90/120 FPS buttons without proven source cadence (`P06`).
   - Never feed `Synthetic` or `Unavailable` timestamps into `AvSyncEngine`.

## ADR Alignment Log (`A01`–`A14`)

| ADR | Blueprint Status | Final Implementation Decision (2026-12-11) |
|---|---|---|
| A01 | ACCEPTED | Implemented (`T01`/`T12`): monotonic host clock spans, `MediaId { epoch, sequence }`, `TimestampProvenance`, `MetricConfidence::Unavailable` for optical E2E, and provenance-gated `AvSyncEngine`. |
| A02 | PROPOSED | Implemented (`T03`/`T04`): codec-safe HEVC `CompressedAccessUnit` (16 AUs / 4 MiB) + `HevcRecoveryGate` (WMF flush + IRAP wait); strict-FIFO `OrderedInputDispatcher` with Move-only coalescing and teardown touch release. |
| A03 | ACCEPTED | Preserved: dynamic System32 WMF NV12 pipeline with zero bundled FFmpeg/HEVC codecs and automatic safe CPU fallback. |
| A04 | PENDING POC → **DECIDED (`Reduced-Copy`)** | **P03 completed**: True Zero-Copy (`D3D11 NV12 -> wgpu`) is **NO-GO** on `wgpu 24.0.5` (lacks `TextureFormat::NV12` interop in `wgpu-hal 24.0.4`). Implemented **T06 `HardwareDecodeReducedCopy`**: dynamic System32 `d3d11.dll` + `MFCreateDXGIDeviceManager` + GPU NV12 decode + cached staging readback + `FrameBufferPool` + reusable WMF input sample, with TDR device-loss detection and automatic CPU fallback. |
| A05 | PROPOSED | Implemented (`T07`/`T08`): layered host-side `HostAdaptiveController` with rolling stats, 3-tick/5-tick hysteresis, 4s dwell, and explicit `ReceiverSideOnly` scope. |
| A06 | PENDING POC | Enforced (`T07`): CoreDevice (`idevice 0.1.68` fixed `VCMediaNegotiationBlobV2`) and AirPlay stay read-only for source quality; WDA marked `DocumentedUnverified` until P04. |
| A07 | ACCEPTED | Implemented (`T01`/`T05`/`T09`/`T13`): strict separation of `source_fps`, `received_fps`, `fps`, `unique_presented_fps`, `fps_1pct_low`, `duplicate_presents`, `surface_reconfigures`, and `monitor_refresh_hz`. Unproven 90/120 FPS toggle remains hidden. |
| A08/A09 | PENDING POC / COMPLIANCE HOLD | Implemented cleanly behind gates (`T10`): CoreDevice `audio_udp` RTP observer (MIT `idevice`) wired for P08 live capture; AirPlay audio handler wired behind `enable_audio = false` default preserving LGPL/FairPlay HOLD. |
| A10 | PROPOSED | Implemented & verified (`T11`/`P09`): wait-free `SpscAudioRing`, dedicated WASAPI COM owner thread (`Send + Sync` without `unsafe`), smooth per-sample gain ramp, live producer-side rate/channel converter, verified on `Speakers (Realtek(R) Audio)`. |
| A11 | PROPOSED | Implemented & verified (`T12`/`P10`): `AvSyncEngine` refuses lock on `Synthetic`/`Unavailable` clocks, tracks bounded EWMA offset + `±500 ppm` drift, caps video hold at `33 ms`, and resets on >150ms discontinuity or epoch change. |
| A12 | PROPOSED | Implemented (`T13`): `StreamingProfile` (`Auto`, `LowLatency`, `Balanced`, `HighQuality`) with backward-compatible `config.json` migration and capability-aware Control Hub UI. |
| A13 | ACCEPTED | Implemented (`T01`/`T13`): bounded 128-sample telemetry rings, off-hot-path quantile calculation, expanded Control Hub live diagnostics card, and privacy-redacted JSON export. |
| A14 | PROPOSED | Implemented (`T02`/`T04`/`T14`): single active `SessionEpoch` across video, HID, and A/V sync; stale-generation rejection; bounded recovery + safe release on disconnect/HotSwap. |
