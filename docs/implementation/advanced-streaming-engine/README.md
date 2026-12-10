# iDock — Advanced Streaming Engine Implementation Tracking

This directory tracks engineering execution, PoC results, performance benchmarks, validation evidence, capability truth, and blockers for the **iDock Advanced Streaming Engine Blueprint** (`docs/audits/advanced-streaming-engine/`).

- **Audit Baseline**: `c7cb068` (v0.2.0)
- **Implementation Baseline**: `49b3aa728a35f14e353a9d9e928748d570e60a6c` (`main`, post-Production Readiness, USB↔Wi-Fi Fast-Path Hot-Swap, and CI Toolchain Recovery)
- **Toolchain Contract**: Rust `1.100.1-x86_64-pc-windows-gnu`, MinGW GCC `16.2.0`, `--locked`

## Document Index

- [IMPLEMENTATION_PROGRESS.md](IMPLEMENTATION_PROGRESS.md) — Live status table across `T01`–`T15`, next executable task, and handoff resume commands
- [BASELINE_RESULTS.md](BASELINE_RESULTS.md) — Phase 0 baseline build, test, strict native WMF, and initial device telemetry measurements
- [IMPLEMENTATION_DECISIONS.md](IMPLEMENTATION_DECISIONS.md) — Source-code drift notes and engineering decisions anchored to `A01`–`A14`
- [PERFORMANCE_RESULTS.md](PERFORMANCE_RESULTS.md) — Paired Before/After latency, queue age, decode, upload, and unique FPS measurements
- [POC_RESULTS.md](POC_RESULTS.md) — Status and evidence for PoCs `P01`–`P11`
- [VALIDATION_RESULTS.md](VALIDATION_RESULTS.md) — Automated and hardware validation results (`V01`–`V20` + Production Readiness gates)
- [REGRESSION_REPORT.md](REGRESSION_REPORT.md) — Regression protection verification across USB, Wi-Fi, AirPlay, WDA, HID, GUI, and PE/MF contracts
- [CAPABILITY_MATRIX.md](CAPABILITY_MATRIX.md) — Backend-by-backend verified capability truth (`CoreDevice USB`, `CoreDevice Wi-Fi`, `AirPlay`, `WDA/MJPEG`)
- [BLOCKERS.md](BLOCKERS.md) — Active hardware, optical-lab, protocol, and legal/distribution blockers
- [REMAINING_WORK.md](REMAINING_WORK.md) — Deferred/flag-off branches (`T06`, `T09`, `T10`–`T12`) and owner follow-up actions
- [FINAL_IMPLEMENTATION_REPORT.md](FINAL_IMPLEMENTATION_REPORT.md) — Executive summary, performance comparison, feature verdicts, and release gate alignment
