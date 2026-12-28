# AGENTS.md — iDock Project Context

## 1. Project Overview
- **iDock** (`v0.7.1`, `MIT OR Apache-2.0`) is a Windows-first, open-source Rust workspace for mirroring, controlling, and transferring photos/files with non-jailbroken iPhones on Windows 10 & 11 (x64) over **USB**, **Wi-Fi**, or **AirPlay** — including Adaptive Streaming, bilingual Vietnamese/English UI, mouse/touch input, Vietnamese (`VNI`/`Telex`) typing, two-way clipboard sync, low-latency PC audio, and Native File & Media Bridge (4-column Photo Grid & dedicated `iDock` folder).
- **Rust Toolchain & Target (`rust-toolchain.toml`, `Cargo.toml`):**
  - Pinned channel: `1.100.1-x86_64-pc-windows-gnu` (MSRV `1.94`, edition `2021`, `cargo` target `x86_64-pc-windows-gnu`).
  - Release profile: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"`.
- **Shell Environment:** Windows PowerShell 5.1 on Windows. Do not use `&&`, `||`, or POSIX-only CLI flags; use `;` and PowerShell cmdlets (`Select-String`, `Get-ChildItem`, etc.).

---

## 2. Repository Structure
- `crates/` — 8-crate Cargo workspace (`Cargo.toml`):
  - `idock-core` — shared types, config, errors, traits, session & telemetry primitives.
  - `idock-ios` — `usbmuxd`, pairing/RemotePairing, Developer Mode / DDI, CoreDevice & Wi-Fi transport.
  - `idock-diagnostics` — multi-layer environment/device checks (`idock doctor`) & auto-fix helpers.
  - `idock-input` — input backends (`HID` / `WDA`), coordinate mapping, Vietnamese `VNI`/`Telex` input & clipboard sync.
  - `idock-video` — video capture, Windows Media Foundation / hardware decode, audio pipeline (`libavcodec` static & external fallback, `cpal`/WASAPI output, A/V sync).
  - `idock-window` — native `winit` + `wgpu` renderer, floating iPhone window, `Ctrl+Shift+F` HUD overlay, shortcuts.
  - `idock-tui` — `ratatui` terminal dashboard.
  - `idock-cli` — main binary (`idock.exe`); feature flag `experimental-libavcodec-static` forwards to `idock-video/experimental-libavcodec-static`.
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
