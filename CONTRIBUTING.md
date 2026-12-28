# Contributing to iDock

Thank you for your interest in contributing to **iDock**! This guide covers the development environment, coding conventions, testing workflow, and pull request process.

Please also review our [Code of Conduct](CODE_OF_CONDUCT.md) and [Security Policy](SECURITY.md).

---

## Development Environment

iDock is currently developed Windows-first and targets the GNU toolchain (`x86_64-pc-windows-gnu`).

| Requirement | Version / Source |
| --- | --- |
| OS | Windows 10 or Windows 11 (x64) |
| Rust toolchain | Pinned `1.100.1-x86_64-pc-windows-gnu` ([rust-toolchain.toml](rust-toolchain.toml)), MSRV `1.94`, edition `2021` |
| Rust components | `rustfmt`, `clippy`, target `x86_64-pc-windows-gnu` |
| C toolchain / binutils | MinGW `gcc`, `ar`, `ranlib`, `windres`, `objdump` (see `scripts/install-ci-windows-tools.ps1`) |
| Shell (Windows) | Windows PowerShell 5.1 or PowerShell 7 (`;`, not `&&` on PS 5.1) |
| Optional (packaging) | Inno Setup 6 (`ISCC.exe`) |
| Optional (embedded audio) | MSYS2 `bash`/`make` for `scripts/build-ci-libavcodec.ps1` |

Verify your environment and lockfile contract:

```powershell
.\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu
```

---

## Repository Structure

On `main` (`v0.7.1`), the Cargo workspace contains 8 crates:

```text
crates/
├── idock-core/         # Shared types, config, errors, traits, Adaptive Engine, telemetry
├── idock-ios/          # usbmuxd, pairing, RemotePairing, AMFI, DDI, CoreDevice USB/Wi-Fi, File Bridge
├── idock-diagnostics/  # 8-layer auto-diagnostics engine (`idock doctor`), --fix, redacted JSON
├── idock-input/        # Input backends (WDA), coordinate mapping, VNI/Telex typing, clipboard
├── idock-video/        # WMF/DXVA decoder, CoreDevice/AirPlay audio (cpal/WASAPI), MJPEG, mock
├── idock-window/       # Control Hub (egui + wgpu), floating iPhone window (winit + wgpu), HUD
├── idock-tui/          # Interactive terminal dashboard (ratatui)
└── idock-cli/          # Main binary (`idock.exe`), CLI/GUI entrypoint, USB <-> Wi-Fi hot-swap

third_party/
├── jktcp/              # Vendored patched userspace TCP/UDP stack (MIT)
└── shairplay/          # Vendored patched AirPlay 2 receiver crate (LGPL-3.0-or-later)

scripts/                # Build verification, CI tool install, media probe, SBOM, benchmark scripts
packaging/windows/      # Inno Setup 6 installer script (`idock.iss`)
website/                # Bilingual landing page (Astro 5 + React 19 + Tailwind CSS v4)
docs/                   # User guides, architecture, performance, audits, release notes
```

*(Experimental Android support `crates/idock-android/` and N-device multi-window work live on the separate `feat/android-multi-device` branch.)*

---

## Build Commands

```powershell
# Default debug build
cargo build --locked --bin idock --target x86_64-pc-windows-gnu

# Default release build (uses external ffmpeg.exe on PATH for PC audio)
cargo build --locked --release --bin idock --target x86_64-pc-windows-gnu

# Production-parity release build with minimal static LGPL FFmpeg n7.1.1 libavcodec
.\scripts\build-ci-libavcodec.ps1
cargo build --locked --release --target x86_64-pc-windows-gnu --features experimental-libavcodec-static --bin idock
```

---

## Coding Conventions

- Keep changes narrowly scoped to the issue or feature. Avoid unrelated refactors in the same PR.
- Keep `Cargo.lock` reproducible — always pass `--locked` during verification builds and tests.
- Never silently swallow errors on media/transport paths; propagate typed errors or log with `tracing` without logging sensitive device identifiers or credentials.
- Avoid introducing new external dependencies unless strictly justified, and check license compatibility with `MIT OR Apache-2.0` (plus the compliance rules in [docs/release/third-party-policy.md](docs/release/third-party-policy.md)).
- Keep user-facing UI strings bilingual (English and Vietnamese) when editing `idock-window`.
- If you touch `website/`, keep English and Vietnamese copy synchronized and verify `npm test` and `npm run build` inside `website/`.

---

## Formatting, Linting & Testing

Run the same checks enforced by [`.github/workflows/ci.yml`](.github/workflows/ci.yml) before opening a PR:

```powershell
# Formatting
cargo fmt --all -- --check

# Static analysis
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu

# Portable unit & CLI tests
cargo test --locked --workspace --lib --target x86_64-pc-windows-gnu
cargo test --locked --bin idock --target x86_64-pc-windows-gnu

# Media harness tests
cargo test --locked -p idock-video --test native_media --target x86_64-pc-windows-gnu

# Advisory Windows Media Foundation H.264/HEVC probe
.\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
```

If you modify performance-sensitive paths, always benchmark `--release` builds — never debug or `cargo run` output. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and [docs/perf/production-benchmark-sop.md](docs/perf/production-benchmark-sop.md).

---

## Commit Conventions

Use [Conventional Commits](https://www.conventionalcommits.org/) matching the repository history:

- `feat(<scope>): ...` — new functionality
- `fix(<scope>): ...` — bug fixes
- `perf(<scope>): ...` — measured performance improvements
- `docs(<scope>): ...` — documentation changes
- `test(<scope>): ...` — tests and benchmarks
- `refactor(<scope>): ...` — internal code restructuring without behavior change
- `chore(<scope>): ...` — build, release, or tooling maintenance

---

## Pull Request Workflow

1. Fork the repository and create a branch from `main` (e.g., `fix/wifi-reconnect` or `docs/user-guide`).
2. Keep PRs focused, with a clear description of **what** changed, **why**, and **how it was verified**.
3. Attach test output or benchmark notes (clearly labeling whether results are synthetic or measured on a physical device).
4. Do **not** bump `Cargo.toml` version or push release tags inside feature PRs — releases are managed via manual `workflow_dispatch` on `.github/workflows/release.yml`.
5. Never commit pairing records, local machine paths, logs containing unredacted UDIDs/IPs, or personal credentials.

---

## Reporting Bugs & Requesting Features

- Use the [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) template for defects and include redacted `idock doctor --json` output when relevant.
- Use the [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) template for proposals.
- Do **not** open public issues for security vulnerabilities — see [SECURITY.md](SECURITY.md).
