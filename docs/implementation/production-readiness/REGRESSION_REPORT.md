# Regression Report

So sánh trực tiếp kết quả sau khi hoàn tất triển khai Production Readiness Blueprint (T01–T08, T10–T13) với baseline `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`.

## Quantitative Comparison

| Metric / Dimension | Baseline (`c7cb068` / Audit E04-E05) | Post-Implementation | Delta / Assessment |
|---|---|---|---|
| **Git HEAD & commits** | `c7cb068` (0 local commits) | `c7cb068` (uncommitted working tree, no auto commit/tag/push) | Preserved cleanly |
| **External crates in `Cargo.lock`** | 608 registry crates (429 GNU resolved) | 608 registry crates (429 GNU resolved) | **0 new external crates added** (only 4 internal workspace dep edges) |
| **Workspace portable `--lib` tests** | 14 passed, 0 failed, 1 ignored *(coupled to HEVC MFT!)* | **26 passed, 0 failed, 1 ignored** *(0 WMF/HEVC dependency)* | **+12 deterministic tests, 0 failures, F01 resolved** |
| **CLI binary unit tests (`idock-cli`)** | 0 tests | **4 passed, 0 failed** | **+4 recovery/identity/preflight tests** |
| **Native media harness tests (`tests/native_media.rs`)** | 0 tests | **2 portable PASS + 2 strict native PASS** (H.264 & HEVC real pixel decode) | **Real fixture decode verified (V06)** |
| **Compiler warnings (`--workspace --all-targets`)** | — | **0 warnings** | Clean build |
| **Release GNU PE size (`idock.exe`)** | `21,802,496 bytes` | `21,939,200 bytes` | `+136,704 bytes (+0.63%)` — negligible |
| **Release PE direct DLL imports** | 28+ (included `mfplat.dll`) | **27 (ZERO `mfplat.dll`, ZERO MinGW/MSVC runtime DLLs)** | **F03 direct import eliminated** |
| **CLI `--version` startup (p50 / p95)** | `126.43 ms / 158.67 ms` (E05) | **`77.36 ms / 92.18 ms`** (`measure-idock.ps1`, 15 samples) | **~39% faster startup** (no eager `mfplat.dll` load!) |
| **Release `idock.exe doctor --json`** | v1 schema, E802 fake file-check | `idock.diagnostic_report.v2`, `redacted=true`, 10 checks, 11 caps, 6 mode decisions, real System32 WMF + `request_device()` GPU check | Backwards-compatible fields preserved + v2 capability projection |
| **Existing UX / CLI / TUI / NV12 shader** | Control Hub VI + Lucide, floating iPhone Pro, BT.709 NV12 crop, CLI flags | Preserved 100% (`gui`, `tui`, `devices`, `doctor`, `inspect`, `ddi-mount`, `wifi-pair`, `probe-stream`, `connect`, `demo`, `airplay` + new `wifi-forget`) | Zero breaking regressions observed |

## Residual Risks & Untested Surfaces
- Không phát hiện hồi quy cục bộ. Tuy nhiên, các bề mặt phụ thuộc thiết bị/môi trường ngoài (`Clean Windows 11 N VM`, `Physical iPhone USB/Wi-Fi/HotSwap`, `LAN AirPlay/WDA`, `Inno Setup signed install/upgrade/uninstall`, `60fps hardware perf lab`) chưa thể kiểm chứng trên máy phát triển và được theo dõi trung thực trong `BLOCKERS.md` và `VALIDATION_RESULTS.md`.
