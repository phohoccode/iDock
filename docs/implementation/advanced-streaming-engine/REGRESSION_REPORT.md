# Advanced Streaming Engine — Regression Report

## Protected Contracts Verification (Post-Implementation)

| Contract | Verification Method | Result | Notes |
|---|---|---|---|
| **1. Zero eager `mfplat.dll` PE import (`F03`)** | `scripts/verify-build-env.ps1 -BinaryPath dist\idock.exe -ForbidImports mfplat.dll` | **PASS** | 27 direct imports verified; `mfplat.dll` absent (loaded dynamically via `WmfPlatform::try_load`). |
| **2. Hardware-independent default test suite (`F01`)** | `cargo test --locked --workspace --lib`, `-p idock-cli --bins`, `-p idock-video --test native_media` | **PASS** | `49` passed, `0` failed, native WMF tests remain properly `#[ignore]`d on default lane. |
| **3. Strict native WMF lane (`F02`)** | `scripts/test-native-media.ps1 -Policy strict -Codecs h264,hevc` | **PASS** | Both `h264` (2 frames 64×64) and `hevc` (1 frame 64×64) decoded cleanly via real WMF MFT. |
| **4. USB ↔ Wi-Fi Fast-Path Hot-Swap (`922b007`)** | Code audit + unit tests + live Wi-Fi Fast-Path CDTunnel test | **PASS** | `EnableWifiConnections`, `IP:Port` cache, exact UDID identity guard, VFR-safe watchdog, and manual retry preserved; enhanced with monotonic epoch barriers and stuck-touch release. |
| **5. Privacy redaction & compliance HOLDs (`F25`)** | `idock-diagnostics` tests + `dist/idock.exe doctor --json` | **PASS** | `redacted=true` default intact; new `export_safe_telemetry_json` strips private IPs/UDIDs/paths; `SilentAudioHandler` and `shairplay`/FairPlay/DDI HOLDs untouched. |
| **6. Default UI & Latency Parity** | `StreamingProfile::Balanced` default (`prefers_mailbox_present = true`, `desired_maximum_frame_latency = 1`) | **PASS** | Legacy `config.json` migrates cleanly to `Balanced` without regressing swapchain latency or changing keyboard/mouse mappings. |
