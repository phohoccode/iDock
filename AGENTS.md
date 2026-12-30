# AGENTS.md — iDock Project Context

## 1. Project Overview
- **iDock** (`v0.8.0`, `MIT OR Apache-2.0`) is a Windows-first, open-source Rust workspace for mirroring, controlling, and transferring photos/files with non-jailbroken iPhones on Windows 10 & 11 (x64) over **USB**, **Wi-Fi**, or **AirPlay** — including Adaptive Streaming, bilingual Vietnamese/English UI, mouse/touch input, Vietnamese (`VNI`/`Telex`) typing, two-way clipboard sync, low-latency PC audio, and Native File & Media Bridge (4-column Photo Grid & dedicated `iDock` folder).
- **Rust Toolchain & Target (`rust-toolchain.toml`, `Cargo.toml`):**
  - Pinned channel: `1.100.1-x86_64-pc-windows-gnu` (MSRV `1.94`, edition `2021`, `cargo` target `x86_64-pc-windows-gnu`).
  - Release profile: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`.
- **Shell Environment:** Windows PowerShell 5.1 on Windows. Do not use `&&`, `||`, or POSIX-only CLI flags; use `;` and PowerShell cmdlets (`Select-String`, `Get-ChildItem`, etc.).

---

## 2. Repository Structure
- `crates/` — 9-crate Cargo workspace (`Cargo.toml`):
  - `idock-core` — shared types, config, errors, traits, session & telemetry primitives.
  - `idock-ios` — `usbmuxd`, pairing/RemotePairing, Developer Mode / DDI, CoreDevice & Wi-Fi transport.
  - `idock-android` — pure-Rust ADB client, pinned `scrcpy-server v3.3.4` transport, Wi-Fi/Wireless Debugging & Auto-Reconnect, Android 11+ audio.
  - `idock-diagnostics` — multi-layer environment/device checks (`idock doctor`) & auto-fix helpers.
  - `idock-input` — input backends (`HID` / `WDA`), coordinate mapping, Vietnamese `VNI`/`Telex` input & clipboard sync.
  - `idock-video` — video capture, Windows Media Foundation / hardware decode, audio pipeline (`libavcodec` static & external fallback, `cpal`/WASAPI output, A/V sync).
  - `idock-window` — native `winit` + `wgpu` renderer, floating iPhone window, `Ctrl+Shift+F` HUD overlay, shortcuts.
  - `idock-tui` — `ratatui` terminal dashboard.
  - `idock-cli` — main binary (`idock.exe`); feature flag `experimental-libavcodec-static` forwards to `idock-video/experimental-libavcodec-static`.
  - `idock-desktop` — Tauri v2 native desktop shell (`idock-desktop.exe`) hosting `apps/desktop/` (React + Vite + TypeScript UI).
- `apps/desktop/` — Tauri v2 desktop frontend (React 19 + TypeScript + Vite; `npm run build` produces `apps/desktop/dist`).
- `third_party/shairplay` — local patched AirPlay dependency (`[patch.crates-io]`).
- `third_party/jktcp` — local patched userspace TCP/UDP CoreDevice tunnel stack (`[patch.crates-io]`) with starvation-free HID priority, zero-wait 16 KiB outbox batching, RFC 6298 adaptive RTO, and low-allocation inbound RTP framing.
- `scripts/` — Windows build, CI parity, media probe, SBOM/compliance, packaging, and benchmark PowerShell scripts.
- `packaging/` — Windows Inno Setup installer & packaging assets.
- `website/` — Astro 5 + React 19 + Tailwind CSS v4 bilingual (`en` / `vi`) landing page & PWA.
- `docs/` — architecture (`ARCHITECTURE.md`), research (`RESEARCH.md`), release notes, and hardware/audit reports (`docs/audits/`).

---

## 3. Production Build, Audio & Benchmarking Rules
- **Production Release Parity (`release.yml`):**
  - Static Minimal LGPL FFmpeg `n7.1.1` (`libavcodec.a` + `libavutil.a`, AAC/AAC-ELD decoder only) is built via `.\scripts\build-ci-libavcodec.ps1` (exports `IDOCK_LIBAVCODEC_STATIC_DIR`).
  - Release binaries enable `--features experimental-libavcodec-static` with `--target x86_64-pc-windows-gnu --release`.
- **Benchmarking Discipline:**
  - **Never** benchmark `cargo run` or debug builds as representative performance numbers.
  - Use `.\scripts\benchmark-production-parity.ps1 -BinaryPath <release-exe> -Label <name> -ExpectBackend static ...` (pass `-BranchGuard ""` if testing outside `exp/coredevice-hq-modes`, or set `-BranchGuard main` as appropriate).
- **Rust Verification Commands:**
  ```powershell
  .\scripts\verify-build-env.ps1 -ExpectedTarget x86_64-pc-windows-gnu
  cargo fmt --all -- --check
  cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu
  .\scripts\test-native-media.ps1 -Policy advisory -Codecs h264,hevc -Target x86_64-pc-windows-gnu
  ```

---

## 3.5. Rust Development & Build Performance Workflow (AI Coding Agent & Local DX)
- **Dev Profile & Linker Defaults (`Cargo.toml`, `crates/idock-cli/build.rs`, `.cargo/config.toml`):**
  - `[profile.dev]` uses `debug = "line-tables-only"`, `codegen-units = 256`, `incremental = true`, with `[profile.dev.package."*"] debug = false` and `[profile.dev.build-override] debug = false` (`debug-assertions` & `overflow-checks` remain enabled; `[profile.release]` is untouched). Use `--profile dev-full-debug` when full local-variable DWARF is needed in GDB.
  - Non-release Windows GNU builds automatically use `ld.lld.exe` bundled inside Rust's sysroot (`crates/idock-cli/build.rs`, zero external install; set `IDOCK_USE_GNU_LD=1` to force classic GNU `ld`). Release builds always keep MinGW GNU `ld`.
  - On 6C/12T laptops, setting `CARGO_BUILD_JOBS=8` (or `[build] jobs = 8` in user-level `~/.cargo/config.toml`) avoids Hyper-Threading contention; keep machine-specific settings out of repo `.cargo/config.toml`.
- **5-Level Escalation Workflow (Mandatory for AI Coding Agents):**
  1. **Level 1 — Fast Check (after small edits):** `cargo fc -p <affected-crate>` (`cargo check --locked -p <crate> --target x86_64-pc-windows-gnu`). Never run `--release` after small edits.
  2. **Level 2 — Targeted Testing (after logic changes):** `cargo test --locked -p <affected-crate> --lib --target x86_64-pc-windows-gnu` (expand to dependents when public API, shared state, or safety invariants change).
  3. **Level 3 — Dev Run (UI / functional check):** `cargo dev-run` (`cargo run --locked --bin idock --target x86_64-pc-windows-gnu --`). Use `--release` only when measuring runtime performance or production parity.
  4. **Level 4 — Full Verification (before important commits / PRs):**
     ```powershell
     cargo fmt --all -- --check
     cargo verify-lint
     cargo verify-test
     cargo deny check advisories
     ```
  5. **Level 5 — Release Verification (milestones, benchmarks, releases only):** `cargo build-rel` (or add `--features experimental-libavcodec-static` for production parity) + `.\scripts\verify-build-env.ps1 -PeOnly -BinaryPath ... -ForbidImports mfplat.dll`.
- **Prevent Unnecessary Recompilation:**
  - Always pass `--target x86_64-pc-windows-gnu` (or use the `.cargo/config.toml` aliases above) — never mix target-less `cargo` commands with `--target`, which compiles a duplicate copy in `target/debug/`.
  - Never run `cargo clean` casually, churn `RUSTFLAGS`, switch profiles unnecessarily, update `Cargo.lock` globally, or build the full workspace when only one crate changed.
  - Use `.\scripts\bench-build.ps1` with an isolated `-TargetDir` when benchmarking build performance.

---

## 3.6. Architecture & Maintainability Guardrails
- **Design Principles:**
  - Enforce **Single Responsibility** and **high cohesion**: each module should own one clear domain concern rather than accumulating unrelated responsibilities.
  - Keep **module boundaries explicit**: separate **UI / presentation**, **state management**, **business logic**, **transport / protocol**, and **unit tests** (use `#[cfg(test)] #[path = "..._tests.rs"] mod tests;` when large test suites bloat production modules).
  - Avoid **circular dependencies** and **unnecessary re-export chains** (`pub use` only at deliberate crate/module API facades to preserve compatibility).
  - **No mechanical splitting:** never slice cohesive code purely to hit a line count, and **never** make out-of-scope architectural rewrites or add new dependencies without explicit approval.
- **File-Size Policy (Advisory CI Check: `.\scripts\check-file-sizes.ps1`):**
  - **> 800 lines:** Review threshold — inspect during PR/review and consider splitting along natural domain boundaries if cohesion is degrading.
  - **> 1,000 lines:** Requires an explicit documented justification if kept intact (e.g., Red List hot-path, generated code, benchmark/probe harness, or cohesive static data table).
  - CI runs `.\scripts\check-file-sizes.ps1` in **warning-only (advisory)** mode; exemptions are tracked explicitly in that script for Red List hot-paths, generated code, and benchmarks.
- **Hot-Path Protection (Red List — Do Not Refactor Without Targeted Profiling & Benchmarks):**
  - Video decode / DXVA: `crates/idock-video/src/wmf/decoder_win.rs`, `crates/idock-video/src/wmf/d3d11_dxva.rs`
  - Audio output / ring buffer / resampler: `crates/idock-video/src/audio/wasapi.rs`, `crates/idock-video/src/audio/ring_buffer.rs`, `crates/idock-video/src/audio/resampler.rs`
  - CoreDevice RTP & HID hot-paths: `crates/idock-ios/src/coredevice_stream/rtp_loop.rs`, `crates/idock-ios/src/coredevice_stream/touch_worker.rs`, `crates/idock-ios/src/coredevice_stream/hid_input.rs`
  - GPU presentation: `crates/idock-window/src/gpu.rs`
  - Any modification touching these files requires explicit performance justification and before/after `--release` verification.

---

## 4. Website (`website/`) Guidelines & Commands
- **Build & Test (`d:\Project\iDock\website`):**
  ```powershell
  npm run build   # runs prebuild (sync-assets, generate-pwa-icons, sync-release) -> astro check && astro build
  npm test        # node --test tests/*.test.mjs
  ```
- **Bilingual Copy & Plain-Language Rule:**
  - Keep Vietnamese (`website/src/i18n/vi.ts`, `compatibility.ts`, `product-showcase.ts`, `components/hero/`) and English (`website/src/i18n/en.ts`, etc.) synchronized.
  - Keep user-facing website text simple and **jargon-free** for everyday users (avoid `WASAPI`, `SmoothMailbox`, `CoreDevice`, `Zero-WDA`, `DXVA`, `NV12`, `P95`, `HID`, `Hot-Swap`, `Pasteboard`, `UDP/5353`, etc.).
  - In `PowerShellShowcase` command mock outputs (`vi.ts` / `en.ts`), preserve leading `[PASS]`, `[OK]`, `[WARN]`, `[FAIL]`, `[INFO]` tags because `PowerShellShowcase.tsx` uses them for terminal coloring.
- **Release Fallback Data:** `website/release/fallback.ts` is auto-synced from the live GitHub Release during `npm run build` (`scripts/sync-release.mjs`).
- **Release & Website Content Synchronization:**
  - Whenever preparing a new release, automatically audit and synchronize all `website/` content (`src/i18n/vi.ts`, `src/i18n/en.ts`, `src/lib/compatibility.ts`, `src/lib/product-showcase.ts`, screenshots via `sync-assets.mjs`) with the actual implemented features, changelog, compatibility, documentation, and download information.
  - Maintain strict Vietnamese/English parity, preserve the existing UI/UX, **avoid hardcoded release version/metadata** in `website/src/` (keep copy evergreen and let `sync-release.mjs` / GitHub Releases provide live version, notes, and checksums), and verify `npm run build` + `npm test` before release approval.
- **Website Governance & Design Preservation (`docs/website/`):**
  - Follow **Design Evolution (not Full Redesign)** as documented in `docs/website/design-principles.md`, `docs/website/design-system.md`, `docs/website/content-guidelines.md`, `docs/website/product-feature-registry.md`, `docs/website/section-architecture.md`, and `docs/website/release-sync-policy.md`.
  - Follow **Content Simplicity & Visual Storytelling** (`docs/website/content-simplification-guidelines.md`, `docs/website/content-mapping.md`, `docs/website/visual-storytelling-guidelines.md`): **never add a new paragraph if the message can be communicated more clearly through existing copy, a real product visual/interaction, or a single concise sentence.** Keep landing page copy scannable (0 paragraphs > 25 words on main scan flow) and use 3-level Progressive Disclosure (Scan → Explore → Deep Dive) without hiding mandatory requirements or limits.
  - Keep `#hero-product-stage` parallax host outside React islands (`Hero.astro`), ensure all benchmark/feature claims cite verified evidence (no unconditioned absolutes), and verify zero console errors, zero horizontal overflow (320–1920px), and `npm test` + `npm run build` before proposing website updates.

---

## 5. Git, Release & Cleanup Conventions
- **Manual Workflows Only:**
  - `.github/workflows/release.yml` is strictly `workflow_dispatch`-only. **Never** push `vX.Y.Z` tags manually — `release.yml` validates no tag collision exists and creates/pushes the tag only during its gated `publish-release` step.
  - `.github/workflows/pages.yml` is strictly `workflow_dispatch`-only — after pushing `website/` changes to `main`, remind the user to trigger **Deploy iDock Website to GitHub Pages** manually in GitHub Actions.
- **Safety Boundaries:**
  - Never commit, push, merge to `main`, or publish releases without explicit user instruction.
  - Do not run destructive `cargo clean` unless explicitly requested; to clean redundant build artifacts while keeping `target\x86_64-pc-windows-gnu\release\idock.exe`, remove `target\x86_64-pc-windows-gnu\release\build`, `incremental`, `examples`, `tmp`, `*.d`, benchmark temp dirs, and `website\dist`, `website\.astro`, `website\.wrangler`, `website\node_modules\.vite`.
