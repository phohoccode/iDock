# Phase 0 — Baseline Verification Results

- **Date**: 2026-12-10
- **Git HEAD**: `49b3aa728a35f14e353a9d9e928748d570e60a6c`
- **Branch**: `main` (working tree clean before edits)
- **Workspace Version**: `0.2.0`
- **Rust Toolchain**: `1.100.1-x86_64-pc-windows-gnu` (pinned via `rust-toolchain.toml`)
- **MinGW GCC / Binutils**: `x86_64-w64-mingw32` GCC `16.2.0`, GNU `windres` / `objdump` `2.47.20260726`
- **Host GPU**: Intel(R) UHD Graphics (Vulkan) / NVIDIA GeForce RTX 3050 Laptop GPU

## Baseline Automated Checks

| Check | Command | Status | Evidence |
|---|---|---|---|
| Build Env & Lockfile | `.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu` | PASS | Toolchain `1.100.1`, `Cargo.lock` `--locked` verified |
| Formatting | `cargo fmt --all -- --check` | PASS | Exit 0 |
| Portable Lib Tests | `cargo test --locked --workspace --lib` | PASS | All workspace lib unit tests green (0 failed) |
| CLI Binary Tests | `cargo test --locked -p idock-cli --bins` | PASS | 4/4 passed |
| Portable Native Media Harness | `cargo test --locked -p idock-video --test native_media` | PASS | 2 passed, 2 ignored (native lane isolated) |
| Strict Native WMF H.264 | `.\scripts\test-native-media.ps1 -Policy strict -Codecs h264,hevc -ReportDir target\native-media-reports` | PASS | `h264`: 2 frames (`64x64`, `121ms`, `outcome=pass`) |
| Strict Native WMF HEVC | same command | PASS | `hevc`: 1 frame (`64x64`, `62ms`, `outcome=pass`) |
| Hosted GitHub Actions CI | Commit `49b3aa7` | NOT VERIFIED LOCALLY | Pushed after `7zr.exe` & `ReportDir` fixes; hosted run status verified externally on GitHub |

## Baseline Notes & Drift from Audit Snapshot (`c7cb068`)
Since `c7cb068`, the repository already landed:
- `cf942bc`: Production Readiness Blueprint (`T01`–`T13`), dynamic `mfplat.dll` loading, `CapabilityRegistry`, `session_plan`, `session_recovery`, PE/compliance scripts.
- `08717dc` / `5d04990` / `49b3aa7`: CI Toolchain Recovery (`1.100.1`, `7zr.exe`, absolute `ReportDir`).
- `922b007`: Fast USB → Wi-Fi hot-swap (`EnableWifiConnections` + `EnableWifiDebugging`, `last_known_ip:last_known_port` direct-TCP fast-path, per-stage timeouts, VFR-safe video watchdog, honest Hub recovery UI, bounded GUI log file).
