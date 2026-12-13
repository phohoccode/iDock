# iDock — CoreDevice High-Bitrate & Low-Latency Modes (Modes 2, 7, 9 vs. Mode 5) Benchmark & Integration Report

- **Branch:** `exp/coredevice-hq-modes` (based on `exp/native-90fps-telemetry` `66449a8`)
- **Date:** 2026-12-12
- **Target Hardware:** iPhone 14 Pro (`iPhone15,2`), iOS `27.3` (Build `24C65`), `AVConference 2265.5.2`, USB + Wi-Fi CoreDevice RSD
- **Windows Host:** Intel(R) UHD Graphics (WMF D3D11 DXVA Hardware + `wgpu` Vulkan `LowPower`), WASAPI `Speakers (Realtek(R) Audio)` 48 kHz stereo F32, 1920×1080 @ 144 Hz

---

## 1. Executive Summary

Following the Native 90 FPS audit (`docs/audits/native-90fps-streaming/`), which proved iOS 27.3 locks CoreDevice DisplayService to 60 FPS across all accepted `AVCMediaStreamNegotiatorMode` values (`2, 5, 7, 9`), we empirically benchmarked all 4 modes end-to-end over USB with real **WMF D3D11 DXVA hardware decoding**, **NV12 luma histogram inspection**, **Production WASAPI Audio + RTCP-SR A/V sync**, and **120 Hz Native HID**.

### Key Findings

1. **Mode 9 (`40 Mbps`, `420v`, `JitterBufferMode=0`, native `1179×2556` → `1178×2556`) is the clear overall USB winner:**
   - **6.9× higher live bitrate** than Mode 5 (`30,668 kbps` vs `4,453 kbps`).
   - **Lowest decode latency at every percentile** (`avg 6.61 ms`, `P50 6.09 ms`, `P95 7.79 ms`, `P99 8.54 ms`, `max 8.58 ms` — faster than baseline Mode 5's `7.48 / 6.84 / 8.00 / 9.57 / 9.90 ms`).
   - **True 1:1 native aspect ratio** (`1178×2556`) without the 20-row vertical macroblock padding present in Mode 5/Mode 7 (`1184×2576`).
   - **Zero drops** (`compressed=0, decoded=0, discontinuities=0`), **1.9% process CPU**, **Hardware D3D11 DXVA**, **RTCP-SR A/V sync locked**, and all 5 HID surfaces authenticated.

2. **Mode 2 (`40 Mbps`, `420v`, `JitterBufferMode=1`, native `1179×2556` → `1180×2556`) is the steady-cushion USB runner-up:**
   - `19,344 kbps` live bitrate, `avg 5.34 ms`, `P95 8.53 ms`, `max 9.39 ms`, `0` drops, `2.2%` CPU, Hardware D3D11 DXVA, `JBM=1` jitter cushion — ideal for `StreamingProfile::HighQuality` ("Ổn định").

3. **Mode 7 (`60 Mbps`, `420f` under standard FLS, `JitterBufferMode=1`, padded `1184×2576`) exhibits tail latency spikes:**
   - Under standard `SCREEN_HEVC_FLS`, iOS negotiated `pixfmt=420f` (`nominal_range=1`, Full Range `0..255`), decoded in Hardware D3D11 DXVA at `17,316 kbps`, `0` drops, `2.1%` CPU.
   - However, decode latency spiked to `P99 12.71 ms` and **`max 17.78 ms`** (exceeding the 16.67 ms 60 FPS frame budget), and still carried vertical macroblock padding (`1184×2576`). Mode 7 is therefore kept **opt-in via CLI `--negotiator-mode 7`**, not auto-selected.

4. **Color Range (`420f` Full vs. `420v` Limited) Proven Empirically & Fixed End-to-End:**
   - Mode 5 & Mode 7 emit `MFNominalRange_0_255` (`1`, `420f`): empirical NV12 `Y` luma `p1=0, p99=255`.
   - Mode 2 & Mode 9 emit `MFNominalRange_16_235` (`2`, `420v`): empirical NV12 `Y` luma `p1=16, p99=231..232`.
   - Without limited-range expansion, `420v` would lift OLED blacks (`Y=16` instead of `0`) and dim whites (`Y=235` instead of `255`). We propagated authoritative `ColorRange` directly from WMF `MF_MT_VIDEO_NOMINAL_RANGE` through `DecodedNv12Frame -> VideoFrame.meta.color_range -> GpuRenderer (u.extra.z) -> chassis.wgsl` and `screenshot.rs` (`nv12_to_rgba8`).

5. **2-Plane Contiguous GPU-Stride Readback (`d3d11_dxva.rs`):**
   - Conformance-cropped Mode 2 (`1180×2556`) & Mode 9 (`1178×2556`) frames inside `1184×2560` D3D11 textures previously fell back to 3,834 per-row `memcpy` iterations (`stride=1178`/`1180`).
   - Upgraded `readback_nv12_texture_into` to perform **2 contiguous plane copies (Y + UV)** preserving the GPU's `RowPitch` (`stride=1216`) directly into `wgpu::Queue::write_texture`, eliminating row-by-row repacking.

---

## 2. Live USB A/B/C/D Benchmark Results (8 s / Mode, Active Motion, Production Audio)

Command: `cargo run --quiet -- probe-stream --seconds 8 --prod-audio --audio-muted --negotiator-mode <5|2|7|9>`

| Metric | Mode 5 (Baseline) | Mode 2 | Mode 7 | Mode 9 |
|---|---:|---:|---:|---:|
| `VideoStreamMode` / `JitterBufferMode` | `4` / `1` | `2` / `1` | `4` / `1` | **`5` / `0`** |
| Negotiated `CustomWidth×Height` | `1184×2560` | **`1179×2556`** | `1179×2556` | **`1179×2556`** |
| Negotiated `PixelFormat` | `420f` | `420v` | `420f` | `420v` |
| WMF `MF_MT_VIDEO_NOMINAL_RANGE` | `1` (Full `0..255`) | `2` (Limited `16..235`) | `1` (Full `0..255`) | `2` (Limited `16..235`) |
| Decoded NV12 Visible Geometry | `1184×2576` | `1180×2556` | `1184×2576` | **`1178×2556`** |
| NV12 `Y` Luma (`p1..p99`, `<16%`, `>235%`) | `0..255` (`11.4%`, `13.8%`) | `16..232` (`0.53%`, `0.37%`) | `0..251` (`19.7%`, `3.15%`) | `16..231` (`0.60%`, `0.29%`) |
| Negotiated Bitrate Ceiling / Floor | `0.3 .. 6.0 Mbps` | `20.0 .. 40.0 Mbps` | `20.0 .. 60.0 Mbps` | `20.0 .. 40.0 Mbps` |
| **Measured Live Bitrate** | `4,453 kbps` | `19,344 kbps` | `17,316 kbps` | **`30,668 kbps`** |
| Decoded Frames (8 s) / Source FPS | `456` / `60.0` | `457` / `60.0` | `438` / `60.0` | `446` / `60.0` |
| **Decode Avg / P50** | `7.48 / 6.84 ms` | **`5.34 / 6.85 ms`** | `8.60 / 6.63 ms` | **`6.61 / 6.09 ms`** |
| **Decode P95 / P99 / Max** | `8.00 / 9.57 / 9.90 ms` | `8.53 / 9.27 / 9.39 ms` | `9.84 / 12.71 / 17.78 ms` | **`7.79 / 8.54 / 8.58 ms`** |
| Drops (Compressed / Decoded / Disc.) | `0 / 0 / 0` | `0 / 0 / 0` | `0 / 0 / 0` | **`0 / 0 / 0`** |
| Hardware D3D11 DXVA (`Intel UHD`) | YES | YES | YES | YES |
| Process CPU Usage | `1.6%` | `2.2%` | `2.1%` | **`1.9%`** |
| Audio PT 101 Packets / Seq Gaps | `769` / `0` | `779` / `0` | `779` / `0` | `777` / `0` |
| RTCP-SR A/V Sync State / Drift | `locked` (`-13.7 ppm`) | `locked` (`12.8 ppm`) | `locked` (`241.5 ppm`) | `locked` (`24.0 ppm`) |
| 120 Hz HID (`uhid` / `indigo` / `pasteboard`) | 5 surfaces, ALL OK | 5 surfaces, ALL OK | 5 surfaces, ALL OK | 5 surfaces, ALL OK |

### Post-Optimization Live Verification (`--negotiator-mode auto`)

- **USB Auto (`StreamingProfile::HighQuality` saved in local config -> Mode 2):**
  - `NV12 1180x2556, stride=1216, range=Limited` (confirms **2-plane contiguous GPU stride** active + `ColorRange::Limited` propagated), `CPU=1.4%`, `drops=0/0/0`, `A/V sync=locked`, `uhid=OK, indigo=true, pasteboard=true`.
- **Wi-Fi Auto (Always Mode 5):**
  - `NV12 1184x2576, stride=1216, range=Full` (`420f`, `0.3..6.0 Mbps`), `4,994 kbps`, `CPU=2.0%`, `drops=0/0/0`, `WASAPI underruns=0, overruns=0`, `A/V sync=locked`, `uhid=OK, indigo=true, pasteboard=true`.

---

## 3. Production Selection Policy & Safety Guards

| Transport | `StreamingProfile` | `Auto` Negotiator Mode | Fail-Safe Fallback |
|---|---|---|---|
| **USB** | `LowLatency`, `Balanced`, `Auto` | **Mode 9** (`20..40 Mbps`, `420v`, `JBM=0`, `1178×2556`) | Auto-fallback to **Mode 5** on negotiation error |
| **USB** | `HighQuality` ("Ổn định") | **Mode 2** (`20..40 Mbps`, `420v`, `JBM=1`, `1180×2556`) | Auto-fallback to **Mode 5** on negotiation error |
| **Wi-Fi** | All profiles | **Mode 5** (`0.3..6.0 Mbps`, `420f`, `JBM=1`, `1184×2576`) | Native baseline (avoids 20 Mbps Wi-Fi floor stalls) |
| **CLI Override** | Any | `--negotiator-mode <auto\|2\|5\|7\|9>` on `probe-stream` and `connect` | Auto-fallback to **Mode 5** if iOS rejects non-5 mode |

- `idevice 0.1.68` remains unvendored from crates.io; custom V1 `VCMediaNegotiationBlob` + stored-zlib offers live in `crates/idock-ios/src/coredevice_stream/offer.rs` (zero extra crate dependencies). Mode 5 delegates verbatim to `idevice::build_screen_video_offer`.

---

## 4. Regression & Contract Validation

| Gate | Command | Result |
|---|---|---|
| Workspace Unit Tests | `cargo test --workspace --quiet` | **PASS** — `99 passed; 0 failed` (+5 new tests for Mode offers, FourCC, `Auto` resolution, and BT.709 `420v` limited-range conversion) |
| Native WMF Strict (H.264 & HEVC) | `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** — `2/2` codecs (`fixture_verify`, `reason=OK`, 2 NV12 frames each) |
| Native WASAPI Output | `cargo test -p idock-video --lib -- --ignored --nocapture` | **PASS** — `Speakers (Realtek(R) Audio)`, 48 kHz stereo, `underruns=0, overruns=0` |
| PE Import Contract | `.\scripts\verify-build-env.ps1 -PeOnly -BinaryPath .\target\debug\idock.exe -ForbidImports "mfplat.dll"` | **PASS** — 32 direct DLL imports, **0 eager `mfplat.dll`** |
