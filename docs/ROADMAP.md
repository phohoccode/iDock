# Roadmap

This roadmap reflects the current state of **iDock** based on verified repository branches and releases. No unconfirmed release dates or binding delivery commitments are listed.

---

## Legend

- **Released** — Shipped in a tagged release on `main` (latest: `v0.7.1`).
- **In Development** — Actively implemented on an unmerged feature branch (`feat/android-multi-device`).
- **Planned** — Scoped for future investigation or development.

---

## Core iOS Experience
- [x] **Released:** Frameless floating iPhone window (`winit` + `wgpu`), clickable side buttons, 90° rotation, Always on Top, screenshots.
- [x] **Released:** Zero-WDA CoreDevice mirroring & native 120 Hz HID control (`iOS 17+`, USB & Wi-Fi).
- [x] **Released:** USB ↔ Wi-Fi Auto Hot-Swap with mid-gesture touch release safety.
- [x] **Released:** Vietnamese `VNI`/`Telex` HID input (134 accented characters) and two-way clipboard sync.
- [x] **Released:** Bilingual UI (English & Vietnamese) with Windows display-language detection.
- [x] **Released:** Legacy WebDriverAgent compatibility backend (`iOS 15+`).
- [ ] **Planned:** Refreshed `v0.7.1+` bilingual screenshots and animated README demo GIF.

## Performance & Stability
- [x] **Released:** D3D11/DXVA hardware decoding with safe software fallback and `BT.709` `420v`/`420f` color range.
- [x] **Released:** Adaptive Streaming Engine & Streaming Profiles (*Auto / Low Latency / Balanced / High Quality*).
- [x] **Released:** `v0.7.1` Wi-Fi control latency overhaul (send-start pacing, OS auto-tuned socket buffers, proactive HTTP/2 HID, 5-slot semantic RTP control queue, patched `jktcp` fair priority + adaptive RTO + low-alloc RTP framing).
- [x] **Released:** Live Performance HUD (`Ctrl+Shift+F`) with HID `P50/P95/P99`, stalls, reopens, and tunnel retransmissions.
- [ ] **Planned:** Repeat physical-device lab benchmarks on 5 GHz Wi-Fi vs USB Mode 9 to record baseline hardware input-to-photon metrics.

## Android Support
- [ ] **In Development (`feat/android-multi-device`):** Pure-Rust ADB smart-socket client (`idock-android`).
- [ ] **In Development (`feat/android-multi-device`):** Ephemeral SHA-256-pinned `scrcpy-server v3.2` USB mirroring & control via `WmfAnnexBVideoSource`.
- [ ] **In Development (`feat/android-multi-device`):** Wireless ADB and automatic reconnect flows.
- [ ] **Planned:** Android PC audio forwarding and clipboard/file transfer parity.

## Multi-Device Management
- [ ] **In Development (`feat/android-multi-device`):** N-device session manager (`idock-core::multi_device`), independent window lifecycles, resource budgets, and clipboard loop guard.
- [ ] **Planned:** Multi-device UX polish and simultaneous iOS + Android testing.

## Audio & Multimedia
- [x] **Released:** CoreDevice `AAC-ELD` & AirPlay `AAC-ELD`/`ALAC` PC audio via Windows WASAPI with automatic output-device switching.
- [x] **Released:** Optional pre-fader iPhone speaker attenuation on connect.
- [ ] **Planned:** Complete owner/legal compliance review for `shairplay` (`LGPL-3.0-or-later` / FairPlay provenance) and optional static `FFmpeg` (`LGPL-2.1-or-later`) redistribution routes.

## File Management
- [x] **Released:** Native File & Media Bridge (USB & Wi-Fi): uncompressed `/DCIM` export, 4-column thumbnail grid, list toggle, dual GPU/disk thumbnail caching, and drag-and-drop into the `iDock` folder.
- [ ] **Planned:** Expanded batch operations and Android file bridge integration.

## Developer Experience
- [x] **Released:** 8-layer `idock doctor` with `--fix` and redacted `--json` reports.
- [x] **Released:** Interactive `ratatui` TUI dashboard and headless `probe-stream` benchmark CLI.
- [x] **Released:** CycloneDX SBOM, PE import verification, and reproducible `--locked` GNU CI pipeline.
- [ ] **Planned:** Automated winget / Scoop distribution manifests after public distribution holds are resolved.

## Future Platform Support
- [ ] **Planned:** Explore macOS / Linux host portability (abstracted behind `idock-core` traits; currently Windows x64 only).
