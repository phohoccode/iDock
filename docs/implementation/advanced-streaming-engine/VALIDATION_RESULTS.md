# Advanced Streaming Engine — Validation Results

## Final Post-Implementation Verification Suite (Working Tree on `068c180`, 2026-12-11)

| Command / Gate | Result | Exact Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Exit 0; zero formatting diffs |
| `cargo test --locked --workspace --lib` | **PASS** | **54 passed, 0 failed, 2 ignored** (`idock-core`: 21, `idock-diagnostics`: 5, `idock-input`: 1, `idock-ios`: 4, `idock-tui`: 0, `idock-video`: 15 + 1 ignored P09 WASAPI native, `idock-window`: 8 + 1 ignored screenshot gen) |
| `cargo test --locked -p idock-cli --bins` | **PASS** | **5 passed, 0 failed** (`session_recovery`, `session_plan`, `hotswap` generation test) |
| `cargo test --locked -p idock-video --test native_media` | **PASS** | **2 passed, 0 failed, 3 ignored** (hardware-independent default suite preserved; **61/61 portable tests total**) |
| `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu` | **PASS** | Exit 0; zero new warnings in added/modified modules |
| `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | `h264`: 2 frames `64×64` (`292 ms`); `hevc`: 2 frames `64×64` (`213 ms`) |
| `cargo test --locked -p idock-video --test native_media p03_benchmark_dxva_reduced_copy_vs_cpu_baseline -- --ignored --nocapture` | **PASS** | **500/500 H.264 & 500/500 HEVC GPU frames** on `Intel(R) UHD Graphics` (`hardware_decode_reduced_copy`), 0 pixel corruption, 50-cycle flush recovery clean, `1,937.6–2,174.9 FPS` |
| `cargo test --locked -p idock-video --lib native_wasapi_shared_endpoint_opens_plays_silence_and_closes_cleanly -- --ignored --nocapture` | **PASS** | `Speakers (Realtek(R) Audio)`, `48000 Hz`, `2 ch`, `occupancy_ms=8.0`, **`0 underruns`, `0 overruns`** |
| `cargo build --locked --release --bin idock` | **PASS** | `dist/idock.exe` (`22,221,312` bytes / `21.19 MiB`, SHA-256 `5b3af14ed0cc3fb99dfe2085aefec153cc483c3febe38744507dd7a441f721f3`) |
| `.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu -BinaryPath dist\idock.exe -ForbidImports mfplat.dll,d3d11.dll` | **PASS** | 27 direct PE DLL imports; **0 `mfplat.dll`**, **0 `d3d11.dll`** |
| `dist\idock.exe doctor --json` | **PASS** | Exit 0, `schema=idock.diagnostic_report.v2`, `redacted=True`, `checks=10`, confirmed D3D11 DXVA on `Intel(R) UHD Graphics` + H.264/HEVC MFT OK |
| Physical iPhone live probe (`probe-stream --wifi`) | **NOT TESTED (Device Asleep / USB Unplugged)** | Unicast Wi-Fi Lockdown reached `192.168.2.88:62078`; returned `device socket io failed` (screen asleep/locked; 0 USB devices plugged in) |

## Blueprint Validation Matrix (`V01`–`V20`)

| Case | Area | Status | Evidence |
|---|---|---|---|
| V01 | Telemetry schema & optical confidence honesty | **PASS** | `idock_core::telemetry::tests::*`, `idock_diagnostics::model::tests::safe_telemetry_export_*` |
| V02 | Session epoch / stale frame rejection | **PASS** | `idock_core::session_epoch::tests::epoch_guard_rejects_stale_and_duplicate_media_after_generation_bump` |
| V03 | Surface reconfigure & duplicate redraw counting (`S03`) | **PASS** | `idock_core::telemetry::tests::surface_reconfigure_and_repeat_redraw_never_inflate_unique_presents`, `idock_window::scheduler::tests::p07_high_fps_unique_presentation_never_inflates_with_repeated_redraws` |
| V04 | Codec-safe HEVC discontinuity & IDR recovery (`S02`) | **PASS** | `idock_core::video::tests::inspects_hevc_annex_b_param_sets_and_irap_keyframes`, `idock_video::coredevice::tests::recovery_gate_*` |
| V05 | Ordered HID edge order, Move coalescing & stuck-touch release (`S05`/`S18`) | **PASS** | `idock_window::input_dispatch::tests::*`, `hotswap::tests::swappable_input_backend_bumps_monotonic_generation_on_swap` |
| V06 | Present mode policy & fallback | **PASS** | `idock_window::scheduler::tests::present_mode_policy_selects_safely_with_fifo_fallback` |
| V07 | D3D11/DXVA hardware decode reduced-copy & pooled buffers (`T06`/`P03`) | **PASS (Reduced-Copy)** / **NO-GO (True Zero-Copy on `wgpu 24.0.5`)** | `p03_benchmark_dxva_reduced_copy_vs_cpu_baseline` (500/500 GPU frames H.264+HEVC, 0 corruption, 50-cycle flush recovery), `pool::tests::p11_stress_1000_hd_frames_constant_pool_bound_zero_leak`, `ForbidImports mfplat.dll,d3d11.dll` PASS |
| V08 | Read-only backend quality capabilities | **PASS** | `idock_core::session_epoch::tests::backend_caps_are_honest_*`, `idock_core::adaptive::tests::effective_profile_clamps_unproven_fps_*` |
| V09 | Host-only adaptive hysteresis & dwell stability | **PASS** | `idock_core::adaptive::tests::hysteresis_prevents_oscillation_*`, `escalates_under_sustained_pressure_*` |
| V10–V11 | Native >60 FPS source & high-Hz display proof | **PARTIAL (Host PASS / Source & Optical BLOCKED)** | Host DXVA `>1937 FPS` + `p07_high_fps_unique_presentation_*` PASS; CoreDevice >60 source & optical proof remain `BLOCKED` |
| V12 | Audio discovery & compliance hold (`T10`/`P08`) | **PARTIAL / COMPLIANCE HOLD** | CoreDevice RTP observer + opt-in AirPlay handler (`enable_audio=false`); `shairplay` LGPL/FairPlay HOLD preserved |
| V13 | Windows WASAPI lock-free playback (`T11`/`P09`) | **PASS (Host WASAPI)** | `audio::tests::lock_free_spsc_ring_*`, `converts_sample_rate_and_channels_*`, native `native_wasapi_shared_endpoint_*` (Realtek 48 kHz, 0 underruns) |
| V14 | Provenance-gated A/V sync engine (`T12`/`P10`) | **PASS (Engine) / BLOCKED (Live A/V Anchor)** | `av_sync::tests::refuses_sync_lock_*`, `locks_verified_clocks_*` |
| V15 | Recovery, exact device guard & HotSwap barriers | **PASS (Automated)** | `session_recovery::tests::*`, `hotswap::tests::*`, `input_dispatch::tests::*` |
| V16 | Long-duration physical soak (5–60 min) & device switch | **NOT TESTED** | Requires extended physical iPhone + audio endpoint soak |
| V17 | Privacy redaction on diagnostics & telemetry export | **PASS** | `idock_diagnostics::model::tests::privacy_gauntlet_*`, `safe_telemetry_export_*`, live `doctor --json` (`redacted=True`) |
| V18 | Native WMF H.264/HEVC fixture decode | **PASS** | Strict native lane PASS (`h264` 2 frames, `hevc` 2 frames) |
| V19 | Legacy `config.json` migration & Vietnamese error catalog | **PASS** | `config::tests::migrates_legacy_config_*`, `error_vi::tests::*` (incl. asleep-iPhone `wireless::` mapping) |
| V20 | Clean Windows N / signed release distribution | **BLOCKED** | Requires external clean Windows N VM, code-signing certificate, and `shairplay`/FairPlay/DDI legal clearance |
