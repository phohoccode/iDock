# Advanced Streaming Engine — Implementation Decisions

## Drift & Inheritance Notes
1. **Inherited Production Readiness Gates (Non-Negotiable)**:
   - Zero eager `mfplat.dll` PE import (dynamic `WmfPlatform::try_load` preserved).
   - Default `cargo test --workspace` stays hardware/codec-independent.
   - Distribution HOLDs (`shairplay`, FairPlay, DDI) remain fail-closed.
   - Privacy redaction (`idock_diagnostics::redact_sensitive`) preserved on all diagnostic exports.
2. **Owner-Approved Execution Scope (2026-12-10)**:
   - Execute full critical path: `T01 → T02 → T03/T04/T05 → T07/T08 (host-only) → T13 → T14 → T15`.
   - Keep `PENDING POC` / legal-gated branches (`T06` D3D11/DXVA interop, `T09` Native 90/120 FPS, `T10`–`T12` Real-Time Audio & A/V Sync) strictly behind feature flags / deferred until PoC & legal gates clear.
   - Preserve all existing USB ↔ Wi-Fi Fast-Path hot-swap improvements (`922b007`).

## ADR Alignment Log

| ADR | Blueprint Status | Implementation Decision |
|---|---|---|
| A01 | ACCEPTED | Implemented in `T01`: monotonic host clock spans, `FrameMeta` with `MediaId { epoch, sequence }` and `TimestampProvenance`, explicit `MetricConfidence` (`Measured`, `Estimated`, `Unavailable`, `Unsupported`). |
| A02 | PROPOSED | Implemented in `T03` & `T04`: codec-safe compressed HEVC queue (never arbitrarily drop reference AUs; explicit discontinuity + WMF flush + IDR recovery); ordered HID envelope with safe adjacent-move coalescing and generation barriers. |
| A03 | ACCEPTED | Preserved: WMF synchronous CPU-output NV12 baseline with dynamic loading; no bundled FFmpeg/HEVC codecs added. |
| A04 | PENDING POC | Deferred (`T06`): no D3D11/DXVA zero-copy handle sharing in production until P03 proves same-adapter/fence/color safety. |
| A05 | PROPOSED | Implemented in `T07`/`T08`: layered host-side pressure controller with rolling stats, hysteresis, cooldown, and explicit `ReceiverSideOnly` adaptation scope. |
| A06 | PENDING POC | Enforced in `T07`: CoreDevice & AirPlay remain strictly read-only for source quality; no unverified protocol commands; WDA source knobs documented as `RequiresVerification` until P04. |
| A07 | ACCEPTED | Implemented in `T01`/`T05`/`T13`: strict separation of `frames_decoded`, `unique_frames_presented`, `redraw_count`, `duplicate_presents`, and `surface_reconfigures`. No 90/120 FPS UI claims without P06/P07. |
| A08/A09/A10/A11 | PENDING POC / PROPOSED | Deferred (`T10`–`T12`): `SilentAudioHandler` preserved for AirPlay; no CoreDevice audio playback claim; no synthetic-timestamp A/V sync. |
| A12 | PROPOSED | Implemented in `T13`: `RequestedProfile` vs `EffectiveProfile` (`Auto`, `LowLatency`, `Balanced`, `HighQuality`), capability-aware Settings & Diagnostics in Control Hub without UI rewrite. |
| A13 | ACCEPTED | Implemented in `T01`/`T13`: extended `TelemetryTracker` with bounded ring buffers (`<= 128` samples), off-hot-path quantile computation, and privacy-redacted JSON export. |
| A14 | PROPOSED | Implemented in `T02`/`T04`/`T14`: single active `SessionEpoch` across video & HID, stale-generation rejection, bounded recovery + safe release on disconnect/HotSwap. |
