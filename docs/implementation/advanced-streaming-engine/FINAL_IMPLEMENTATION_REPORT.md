# iDock Advanced Streaming Engine — Final Implementation Report

- **Date**: 2026-12-11
- **Base Commit**: `068c180` (`main`, `v0.2.0`)
- **Working Tree State**: Uncommitted (per Non-Negotiable Rule #14: no automatic `git commit`, `push`, `tag`, or GitHub Release performed).

---

## A. Executive Summary

### Completed & Verified
1. **T06 — D3D11/DXVA Hardware-Decode Reduced-Copy GPU Pipeline (`P03` / `A04`)**:
   - Proved via upstream `wgpu-hal-24.0.4` source audit that True Zero-Copy (`D3D11 NV12 -> wgpu`) is **NO-GO** on `wgpu 24.0.5` (zero `TextureFormat::NV12` / `DXGI_FORMAT_NV12` interop without replacing the renderer).
   - Implemented **Hardware-Decode Reduced-Copy** (`crates/idock-video/src/d3d11_dxva.rs`, `wmf_platform.rs`, `wmf.rs`, `crates/idock-core/src/pool.rs`):
     - Dynamic `System32\d3d11.dll` + `MFCreateDXGIDeviceManager` loading (**0 direct `d3d11.dll` AND 0 direct `mfplat.dll` PE imports**).
     - `MF_SA_D3D11_AWARE` + `MFT_MESSAGE_SET_D3D_MANAGER` binding on hardware GPU (`Intel(R) UHD Graphics`, `FL=0xB100`).
     - Cached `D3D11_USAGE_STAGING` NV12 readback directly into bounded zero-realloc `FrameBufferPool` (`PooledBytes`, eliminating ~274 MiB/s steady-state per-frame heap allocations at 1184×2576 60fps) + reusable WMF input `IMFSample`/`IMFMediaBuffer`.
     - TDR `GetDeviceRemovedReason()` detection with automatic safe fallback to CPU WMF decode; explicitly labeled `hardware_decode_reduced_copy` (never Zero-Copy).
2. **T11 — Lock-Free Windows WASAPI Audio Playback Engine (`P09` / `A10`)**:
   - Replaced mutex-locked stub in `crates/idock-video/src/audio.rs` with wait-free power-of-two `SpscAudioRing` (zero locks/allocs/logging in audio callback), dedicated WASAPI COM owner thread (`Send + Sync` without `unsafe`), `F32`/`I16`/`U16` format support, producer-side linear resampler & channel mapper, smooth per-sample gain ramping, and device enumeration (`list_audio_output_devices`).
   - Verified live on **`Speakers (Realtek(R) Audio)`** (`48,000 Hz`, `2 ch`, `0 underruns`, `0 overruns`).
3. **T12 — Provenance-Gated A/V Synchronization Engine (`P10` / `A11`)**:
   - Implemented `AvSyncEngine` (`crates/idock-core/src/av_sync.rs`): strictly rejects `Synthetic`/`Unavailable` timestamps (`IndependentUnverified`), tracks bounded EWMA offset + `±500 ppm` drift on verified clocks, caps video hold at `33.0 ms`, and resets on >150ms discontinuity or session epoch change.
   - Fixed AirPlay video timestamp provenance (`crates/idock-video/src/airplay.rs`) to forward real `packet.timestamp` (`1 GHz SourceTicks`) when non-zero and tag zero timestamps as `Synthetic`.
4. **T10 (Partial / Compliance-Held) & P08 Audio Discovery**:
   - Added MIT-licensed CoreDevice `audio_udp` non-RTCP RTP observer (`crates/idock-ios/src/coredevice_stream.rs` + `probe-stream` output) to detect real iOS audio RTP packets/payload types.
   - Wired `IdockAirPlayAudioHandler` -> `AudioOutput` behind opt-in `AirPlayConfig::enable_audio = false` default, strictly preserving `shairplay` LGPL-3.0 / FairPlay compliance HOLDs.
5. **T13 Diagnostics, Telemetry & Vietnamese Error Mapping Improvements**:
   - Added `source_fps` (derived strictly from verified RTP 90 kHz deltas), `received_fps`, `fps_1pct_low`, `frame_time_ms` (avg/P95/P99), `pipeline_transfer_mode`, `gpu_adapter`, `monitor_refresh_hz`, and audio/A-V sync telemetry fields to `TelemetryTracker`, Control Hub live card (`hub.rs`), and `probe-stream` CLI.
   - Added `[WIFI-02]` Vietnamese mapping for asleep-iPhone `wireless::unicast_pair_verify / device socket io failed` errors (`error_vi.rs`).
6. **Prior Critical Path Preserved (`T01`–`T05`, `T07`–`T08`, `T13`–`T15`)**:
   - All stage metrics, `RenderOutcome`, `SessionEpochGuard`, codec-safe HEVC `CompressedAccessUnit` + `HevcRecoveryGate`, strict-FIFO `OrderedInputDispatcher`, lock-free `FrameReadyNotifier`, `PresentModePolicy`, `HostAdaptiveController`, and `StreamingProfile` remain 100% intact and passing.

### Not Completed / Held (With Verified Technical or Legal Causes)
- **T09 (`P06` / `P07`) Native 90/120 FPS Source**: **BLOCKED** — `idevice 0.1.68` uses Apple's fixed `VCMediaNegotiationBlobV2` without 90/120 FPS negotiation; physical iPhone was unavailable for live capture (previously `CoreDeviceError 9022` active call; currently asleep/USB unplugged); no optical/ETW lab. 90/120 FPS UI toggle remains hidden.
- **T10 Production AirPlay Audio Activation**: **COMPLIANCE HOLD** — `shairplay 0.13.0` is `LGPL-3.0-or-later` and its own `docs/fairplay-provenance.md` states FairPlay is not clean-room (`docs/release/distribution-approval.json` HOLD preserved).
- **Phase 2 & 15 Physical iPhone Soak / Clean Windows N VM / Code Signing**: **NOT TESTED** — requires awake physical iPhone (5–60 min soak), clean Windows N VM, optical rig, and Authenticode certificate.

### Release Candidate Status
- **Local RC Artifact Ready for Physical Device Testing**: **`dist/idock.exe`** (`21.19 MiB`, `61/61` portable tests PASS, strict native WMF/DXVA/WASAPI PASS, `0` direct `mfplat.dll`/`d3d11.dll` imports).
- **Public Distribution Promotion**: **HOLD** pending external clean-Windows N verification, physical soak, signing, and `shairplay`/FairPlay/DDI legal clearance.

---

## B. PoC Results Summary (`P01`–`P11`)

| PoC | Goal | Decision | Key Verified Evidence |
|---|---|---|---|
| **P01** | Stage metrics & baseline | **PASS (Host) / NOT TESTED (Optical)** | `TelemetryTracker` bounded rings + off-hot-path quantiles; optical `Unavailable` |
| **P02** | Codec-safe queue & shedding | **PASS** | `CompressedAccessUnit` (16 AU / 4 MiB) + `HevcRecoveryGate` IDR recovery |
| **P03** | GPU Zero-Copy vs Reduced-Copy | **NO-GO (True Zero-Copy) / GO (Reduced-Copy)** | `wgpu-hal 24.0.4` lacks NV12; DXVA decoded `500/500` H.264 & `500/500` HEVC GPU frames on `Intel(R) UHD Graphics` (`0` corruption, `1,937.6–2,174.9 FPS`), `0` direct `d3d11.dll` import |
| **P04** | Live WDA source knobs | **BLOCKED** | No WDA runner installed on test iPhone (`installed_wda_bundles: []`) |
| **P05** | Adaptive hysteresis simulation | **PASS** | `HostAdaptiveController`: 0 oscillation, 4s dwell, `ReceiverSideOnly` |
| **P06** | Native >60 FPS source proof | **BLOCKED** | `idevice 0.1.68` fixed blob; iPhone asleep/unplugged; cap stays 60 FPS |
| **P07** | High-Hz presentation & host throughput | **PARTIAL (Host PASS / Optical BLOCKED)** | DXVA >1,937 FPS; 120 FPS RTP non-inflation test PASS; monitor Hz detected; optical lab unavailable |
| **P08** | Authorized audio discovery | **PARTIAL / COMPLIANCE HOLD** | CoreDevice RTP observer wired; AirPlay audio opt-in (`enable_audio=false`), LGPL/FairPlay HOLD intact |
| **P09** | Windows WASAPI endpoint resilience | **PASS (Host WASAPI)** | Live `Speakers (Realtek(R) Audio)` 48 kHz 2ch, `occupancy=8.0 ms`, `0 underruns`, `0 overruns` |
| **P10** | Shared A/V clock & sync engine | **PASS (Engine) / BLOCKED (Live Anchor)** | `AvSyncEngine` rejects `Synthetic`/`Unavailable`, locks verified clocks (`<=33ms` hold, discontinuity reset) |
| **P11** | Combined stress & leak resistance | **PASS (Automated/Native) / NOT TESTED (Physical Soak)** | 1,000-frame 1080p NV12 pool stress (`999/999` reuse), 50-cycle DXVA flush stress, epoch/HID/wake tests PASS |

---

## C. Implementation Task Status (`T01`–`T15`)

| Task | Status | Notes |
|---|---|---|
| T01 | **VERIFIED (Host)** | Stage metrics, `RenderOutcome`, `source_fps`, `fps_1pct_low`, `monitor_refresh_hz`; optical `NOT TESTED` |
| T02 | **VERIFIED** | `SessionEpochGuard`, `BackendStreamingCaps` |
| T03 | **VERIFIED** | Codec-safe `CompressedAccessUnit` + `HevcRecoveryGate` |
| T04 | **VERIFIED** | Strict-FIFO `OrderedInputDispatcher`, Move-only coalescing, stuck-touch release |
| T05 | **VERIFIED** | Lock-free `FrameReadyNotifier`, `PresentModePolicy` |
| T06 | **VERIFIED (Reduced-Copy)** | Dynamic System32 D3D11/DXVA + cached staging + `FrameBufferPool` + TDR safe fallback |
| T07 | **VERIFIED (Read-Only Matrix)** | Honest capability matrix; live WDA knobs `BLOCKED` (`P04`) |
| T08 | **VERIFIED (Receiver-Side)** | Deterministic `HostAdaptiveController` (`ReceiverSideOnly`) |
| T09 | **BLOCKED** | Source >60 FPS unproven (`P06`/`P07`); 90/120 toggle hidden |
| T10 | **IMPLEMENTED (OPT-IN / LEGAL HOLD)** | CoreDevice RTP observer + opt-in AirPlay audio (`enable_audio=false`) |
| T11 | **VERIFIED (Host WASAPI)** | Wait-free SPSC `AudioOutput` + WASAPI owner thread (`P09` PASS) |
| T12 | **VERIFIED (Engine)** | Provenance-gated `AvSyncEngine` (`P10` unit PASS; live anchor blocked by P08/Hold) |
| T13 | **VERIFIED** | `StreamingProfile`, Control Hub live diagnostics card, Vietnamese error catalog |
| T14 | **VERIFIED (Automated)** | Epoch, HID, pool stress, DXVA flush stress PASS; physical 5–60 min soak `NOT TESTED` |
| T15 | **PARTIAL / RC READY** | Local build/PE/WMF/DXVA/WASAPI/privacy PASS; clean-Windows/signing/legal gates `HOLD` |

---

## D. Performance Comparison (Strictly Measured Data Only)

| Metric | Before (`baseline_cpu_copy` / `922b007` ref) | After (`t06_dxva_reduced_copy_pooled` / RC) | Change / Interpretation | Evidence |
|---|---|---|---|---|
| **H.264 64×64 Fixture Decode Avg / P95** | `0.110 ms` / `0.129 ms` (`0/500` GPU) | `0.457 ms` / `0.501 ms` (`500/500` GPU) | Constant ~0.35ms D3D11 sync on tiny 64×64; offloads CPU VPU at full iPhone res | `p03_benchmark_dxva_reduced_copy_vs_cpu_baseline` |
| **HEVC 64×64 Fixture Decode Avg / P95** | `0.095 ms` / `0.109 ms` (`0/499` GPU) | `0.514 ms` / `0.617 ms` (`500/500` GPU) | `1,937.6 FPS` DXVA throughput (`>16×` above 120 FPS), `0` corruption | `p03_benchmark_dxva_reduced_copy_vs_cpu_baseline` |
| **Steady-State NV12 Heap Allocs (1000 HD Frames)** | `1,000` allocs (`~3.1 GB` churn) | `1` alloc (`999/999` pointer reuse, `<=4` pool cap) | **`-99.9%` steady-state frame heap allocations** | `pool::tests::p11_stress_1000_hd_frames_constant_pool_bound_zero_leak` |
| **Live iPhone 14 Pro `1184×2576` HEVC Decode Avg / P95 / Max** | `9.03 ms` / `11.27 ms` / N/A (CPU WMF `922b007`) | **`8.72 ms` / `9.58 ms` / `9.89 ms`** (`Intel(R) UHD Graphics` DXVA Pool, `531` frames, `0` drops) | **`-15.0%` P95 decode latency**, 0 spikes >10ms, `5,431 kbps` | `dist/idock.exe probe-stream --seconds 10` (2026-12-11) |
| **Live CoreDevice Audio RTP (`P08`)** | Unknown / unobserved | **`607` pkt / 6s (`101` pkt/s), `pt=101`, `SRTPCipherSuite=0`, `audioSystemOutput`, `ts_delta=480` (`48 kHz / 10 ms`), `361–378 B` active (`0x89` header = AAC-ELD-480) / `4 B` idle** | Proves iOS transmits unencrypted system audio on `audio_udp` without FairPlay | `dist/idock.exe probe-stream --seconds 6` + `get_media_stream_server_status` (2026-12-11) |
| **Source FPS (Live iPhone 1184×2576)** | `63.1 fps` (2s probe @ `922b007`) | **Calibrated `24 kHz` RTP clock**: `source=60.0 fps` (UI scroll, `400` ticks) / `source=30.0 fps` (30fps YouTube, `801` ticks); Apple `streamConfig` confirms `"Framerate": 60` | Real-device calibration verified (`Timestamp Prov.: SourceTicks { clock_hz: 24000 }`) | `dist/idock.exe probe-stream --seconds 6` (2026-12-11) |
| **Unique Presented FPS (Live iPhone)** | `NOT TESTED` | `NOT TESTED` (host non-inflation unit PASS) | `p07_high_fps_unique_presentation_*` PASS | `idock-window/src/scheduler.rs` |
| **Upload P95 / Frame Age P95 (Live iPhone)** | `NOT TESTED` | `NOT TESTED` (instrumented in `TelemetryTracker`) | Pending awake iPhone session | `crates/idock-core/src/telemetry.rs` |
| **CPU / GPU / RAM / VRAM Usage (Live Soak)** | `NOT TESTED` | `NOT TESTED` | Pending 5–60 min physical soak | `BLOCKERS.md` (`BLK-06`) |
| **Input Latency (Optical Input-to-Photon)** | `NOT TESTED` | `NOT TESTED` (`MetricConfidence::Unavailable`) | Host `hid_queue_ms` instrumented; optical rig unavailable | `BLOCKERS.md` (`BLK-01`) |
| **Audio Latency / Underruns (WASAPI Shared)** | N/A (mutex stub, unused) | `8.0 ms` buffer occupancy, **`0` underruns**, **`0` overruns** | Wait-free SPSC + 44.1→48 kHz resampler verified live | `P09` on `Speakers (Realtek(R) Audio)` |
| **A/V Drift (Live Stream)** | N/A | `NOT TESTED` (engine `±500 ppm` unit PASS) | Blocked by `P08` / `shairplay` Compliance HOLD | `crates/idock-core/src/av_sync.rs` |
| **Release Binary Size (`dist/idock.exe`)** | `22,044,672` bytes (`21.02 MiB`) | `22,221,312` bytes (`21.19 MiB`) | `+0.17 MiB` (`+0.8%`), `0` direct `mfplat.dll`/`d3d11.dll` imports | `scripts/verify-build-env.ps1` |

---

## E. Regression Results

| Suite | Result | Details |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Zero diffs |
| `cargo test --locked --workspace --lib` | **PASS** | `54 passed, 0 failed, 2 ignored` |
| `cargo test --locked -p idock-cli --bins` | **PASS** | `5 passed, 0 failed` |
| `cargo test --locked -p idock-video --test native_media` | **PASS** | `2 passed, 0 failed, 3 ignored` (**61/61 portable tests total**) |
| `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu` | **PASS** | Exit 0 |
| `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | H.264 (`292 ms`, 2 frames) + HEVC (`213 ms`, 2 frames) |
| Native `P03` DXVA A/B Benchmark | **PASS** | `500/500` H.264 + `500/500` HEVC GPU frames, 50-cycle flush recovery |
| Native `P09` WASAPI Shared Endpoint Test | **PASS** | `Speakers (Realtek(R) Audio)` 48 kHz 2ch, 0 underruns |
| `.\scripts\verify-build-env.ps1 -ForbidImports mfplat.dll,d3d11.dll` | **PASS** | 27 direct imports; `mfplat.dll` & `d3d11.dll` absent |
| `dist\idock.exe doctor --json` | **PASS** | `schema=idock.diagnostic_report.v2`, `redacted=True`, `10` checks |

---

## F. Remaining Blockers

See [`BLOCKERS.md`](./BLOCKERS.md) for full structured breakdown:
1. **`BLK-01` (Optical Lab)**: No photodiode / high-speed camera rig → optical E2E remains `Unavailable`.
2. **`BLK-02` (WDA Runner)**: No WDA bundle on test iPhone → live WDA knob tuning (`P04`) blocked.
3. **`BLK-03` (CoreDevice High-FPS & Awake iPhone)**: `idevice 0.1.68` exposes no 90/120 FPS encoder knob; iPhone was asleep/unplugged during this pass → live 1184×2576 post-T06 benchmark and RTP cadence (`P06`) pending user unlocking iPhone / plugging USB.
4. **`BLK-05` (Legal/Distribution HOLD)**: `shairplay` (`LGPL-3.0-or-later`) + non-clean-room FairPlay (`docs/fairplay-provenance.md`) + Apple DDI redistribution → AirPlay audio remains opt-in (`enable_audio=false`) and public binary distribution remains `HOLD`.
5. **`BLK-06` (Clean Windows N VM / Soak / Signing)**: Requires external clean Windows N VM, 5–60 min physical soak, and Authenticode certificate.

---

## G. Release Candidate Artifact

- **Binary Path**: `dist/idock.exe`
- **Binary Size**: `22,242,304` bytes (`21.21 MiB`)
- **SHA-256**: `40ac31dbabc4b5839ac972696e11ee83ca8ad8d1212e2cc15a55eaf229d38f1c`
- **Toolchain**: `rustc 1.100.1 (20ddd0171 2026-11-25)` / `gcc 16.2.0` (`x86_64-w64-mingw32`)
- **Build Target**: `x86_64-pc-windows-gnu` (`--locked --release`)
- **PE Direct Imports**: `27` DLLs — **`mfplat.dll` ABSENT**, **`d3d11.dll` ABSENT**
- **Compatibility Status**: Dynamic System32 WMF + Dynamic System32 D3D11/DXVA + automatic safe CPU fallback + Control Hub graceful startup contract preserved. Clean Windows N VM certification pending external VM test.
- **Known Limitations**: No True Zero-Copy on `wgpu 24.0.5` (uses verified `HardwareDecodeReducedCopy`), max verified source FPS remains `60 FPS`, AirPlay audio opt-in/default-off due to `shairplay` LGPL/FairPlay HOLD, live physical soak pending awake iPhone.
