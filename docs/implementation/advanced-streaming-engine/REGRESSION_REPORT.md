# Advanced Streaming Engine — Regression Report

## Protected Contracts Verification (2026-12-11, Working Tree on `068c180`)

| Contract | Verification Method | Result | Notes |
|---|---|---|---|
| **1. Zero eager `mfplat.dll` & `d3d11.dll` PE imports (`F03`)** | `scripts/verify-build-env.ps1 -BinaryPath dist\idock.exe -ForbidImports mfplat.dll,d3d11.dll` | **PASS** | 27 direct imports verified; both `mfplat.dll` and `d3d11.dll` are absent (loaded dynamically via `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)`). |
| **2. Hardware-independent default test suite (`F01`)** | `cargo test --locked --workspace --lib`, `-p idock-cli --bins`, `-p idock-video --test native_media` | **PASS** | **61/61** portable tests passed (`0` failed); all hardware WMF/DXVA/WASAPI tests properly isolated behind `#[ignore]`. |
| **3. Strict native WMF lane (`F02`)** | `scripts/test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | Both `h264` (2 frames 64×64) and `hevc` (2 frames 64×64) decoded cleanly via real WMF MFT with D3D11 DXVA enabled and automatic safe CPU fallback intact. |
| **4. USB ↔ Wi-Fi Fast-Path Hot-Swap (`922b007` / `068c180`)** | Code audit + unit tests (`hotswap`, `session_recovery`, `input_dispatch`, `error_vi`) | **PASS** | `EnableWifiConnections`, `IP:Port` cache, exact UDID identity guard, VFR-safe watchdog, monotonic epoch barriers, stuck-touch release, and Vietnamese `[WIFI-02]` mapping preserved and improved. |
| **5. Privacy redaction & compliance HOLDs (`F25`)** | `idock-diagnostics` tests + `dist/idock.exe doctor --json` + `docs/release/distribution-approval.json` | **PASS** | `redacted=True` default intact; `AirPlayConfig::enable_audio` defaults to `false`; `shairplay` LGPL-3.0, FairPlay provenance, and DDI redistribution HOLDs remain fail-closed. |
| **6. Default UI, Config & Latency Parity** | `StreamingProfile::Balanced` default (`prefers_mailbox_present = true`, `desired_maximum_frame_latency = 1`) | **PASS** | Legacy `config.json` migrates cleanly; no unproven 90/120 FPS toggle added; no GPU/UI rewrite; binary grew only `+0.17 MiB` (`21.19 MiB`). |
| **7. Zero New Lockfile Dependencies (`--locked`)** | All `cargo test --locked`, `cargo clippy --locked`, `cargo build --locked --release` | **PASS** | Zero external crates added (`Win32_Graphics_Dxgi_Common` enabled on existing `windows 0.58.0`); `Cargo.lock` untouched. |
