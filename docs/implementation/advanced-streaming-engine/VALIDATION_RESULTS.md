# Advanced Streaming Engine — Validation Results

## Final Post-Implementation Automated Suite (Working Tree on `49b3aa7`)

| Command / Gate | Result | Details |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Zero formatting diffs |
| `cargo test --locked --workspace --lib` | **PASS** | **42 passed, 0 failed, 1 ignored** (`idock-core`: 14, `idock-diagnostics`: 5, `idock-input`: 1, `idock-ios`: 2, `idock-tui`: 0, `idock-video`: 13, `idock-window`: 7 + 1 ignored screenshot gen) |
| `cargo test --locked -p idock-cli --bins` | **PASS** | **5 passed, 0 failed** (`session_recovery`, `session_plan`, `hotswap` generation test) |
| `cargo test --locked -p idock-video --test native_media` | **PASS** | **2 passed, 0 failed, 2 ignored** (portable hardware-independent default lane intact) |
| `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu` | **PASS** | Exit 0; zero new warnings in modified/added modules |
| `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | `h264`: 2 frames `64x64` (`129ms`); `hevc`: 1 frame `64x64` (`90ms`) |
| `cargo build --locked --release --bin idock` | **PASS** | `dist/idock.exe` (`22,004,224` bytes, SHA-256 `AC0C49164DE39489613119819931D87E1CE10D84B3432A50FD1786D29D8E90FB`) |
| `.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu -BinaryPath dist\idock.exe -ForbidImports mfplat.dll` | **PASS** | 27 direct PE DLL imports; **0 `mfplat.dll` direct import** |
| `dist\idock.exe doctor --json` | **PASS** | Exit 0, `schema=idock.diagnostic_report.v2`, `redacted=True`, `checks=10` |
| `dist\idock.exe probe-stream --wifi --seconds 3` | **BLOCKED (Device Busy)** | Fast-path TLS-PSK CDTunnel + DisplayService succeeded in `272ms`; iOS returned `CoreDeviceError 9022` (active phone/VoIP call) |

## Blueprint Validation Matrix (`V01`–`V20`)

| Case | Area | Status | Evidence |
|---|---|---|---|
| V01 | Telemetry schema & optical confidence honesty | **PASS** | `idock_core::telemetry::tests::*`, `idock_diagnostics::model::tests::safe_telemetry_export_*` |
| V02 | Session epoch / stale frame rejection | **PASS** | `idock_core::session_epoch::tests::epoch_guard_rejects_stale_and_duplicate_media_after_generation_bump` |
| V03 | Surface reconfigure & duplicate redraw counting (`S03`) | **PASS** | `idock_core::telemetry::tests::surface_reconfigure_and_repeat_redraw_never_inflate_unique_presents`, `idock_window::scheduler::tests::notifier_coalesces_bursts_and_never_misses_post_ack_wake` |
| V04 | Codec-safe HEVC discontinuity & IDR recovery (`S02`) | **PASS** | `idock_core::video::tests::inspects_hevc_annex_b_param_sets_and_irap_keyframes`, `idock_video::coredevice::tests::recovery_gate_*` |
| V05 | Ordered HID edge order, Move coalescing & stuck-touch release (`S05`/`S18`) | **PASS** | `idock_window::input_dispatch::tests::*`, `hotswap::tests::swappable_input_backend_bumps_monotonic_generation_on_swap` |
| V06 | Present mode policy & fallback | **PASS** | `idock_window::scheduler::tests::present_mode_policy_selects_safely_with_fifo_fallback` |
| V07 | D3D11/DXVA zero-copy interop | **DEFERRED** | Behind P03 / T06 deferral |
| V08 | Read-only backend quality capabilities | **PASS** | `idock_core::session_epoch::tests::backend_caps_are_honest_*`, `idock_core::adaptive::tests::effective_profile_clamps_unproven_fps_*` |
| V09 | Host-only adaptive hysteresis & dwell stability | **PASS** | `idock_core::adaptive::tests::hysteresis_prevents_oscillation_*`, `escalates_under_sustained_pressure_*` |
| V10–V11 | Native >60 FPS source & high-Hz display proof | **BLOCKED** | Pending P06 / P07 physical & optical lab |
| V12–V14 | Real-time audio & A/V sync | **DEFERRED** | Deferred with T10–T12 pending P08–P10 & legal HOLDs |
| V15 | Recovery, exact device guard & HotSwap barriers | **PASS (Automated)** | `session_recovery::tests::*`, `hotswap::tests::*`, `input_dispatch::tests::*` |
| V16 | Long-duration physical soak / sleep-wake | **NOT TESTED** | Requires extended physical iPhone soak outside active call |
| V17 | Privacy redaction on diagnostics & telemetry export | **PASS** | `idock_diagnostics::model::tests::privacy_gauntlet_*`, `safe_telemetry_export_*`, live `doctor --json` |
| V18 | Native WMF H.264/HEVC fixture decode | **PASS** | Strict native lane PASS (`h264` 2 frames, `hevc` 1 frame) |
| V19 | Legacy `config.json` migration | **PASS** | `idock_core::config::tests::migrates_legacy_config_without_streaming_profile_to_balanced_default` |
| V20 | Clean Windows N / signed release distribution | **BLOCKED** | Requires clean Windows VM + code-signing + `shairplay`/FairPlay legal clearance |
