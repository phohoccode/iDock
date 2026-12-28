# Security Policy

## Supported Versions

Security fixes are targeted at the latest released version on `main`:

| Version | Supported |
| --- | --- |
| `0.7.x` (latest: `0.7.1`) | Yes |
| `< 0.7.0` | No — please upgrade to the latest release |

---

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues, discussions, or pull requests.**

To report a vulnerability privately:

1. Use **GitHub Private Vulnerability Reporting** on this repository (`Security → Advisories → Report a vulnerability` at `https://github.com/phohoccode/iDock/security`), if enabled by the maintainer.
2. If private advisories are not currently enabled, contact the maintainer directly via [github.com/phohoccode](https://github.com/phohoccode) to arrange a private channel before sharing exploit details. *(No dedicated security email address or response-time SLA has been confirmed by the repository owner.)*

When reporting, include as much helpful detail as possible:

- Affected iDock version and commit SHA (if built from source).
- Windows version and connection mode (USB, Wi-Fi CoreDevice, AirPlay, or WDA).
- Steps to reproduce or a minimal proof of concept.
- Potential impact (e.g., local privilege escalation, arbitrary code execution, LAN exposure, credential leakage).

Please **redact** real device UDIDs, private LAN IPs, pairing records, and any personal credentials from reports.

---

## Device Pairing & Trust Model

- **Local-only operation:** iDock communicates directly between your Windows PC and your paired mobile device over USB (`usbmuxd`) or your local Wi-Fi network. It does not route video, audio, input, or files through any cloud relay.
- **Pairing records:** Wireless RemotePairing keys and local configuration are stored per user under `%LOCALAPPDATA%\iDock`. Remove stored Wi-Fi pairing keys anytime with:
  ```powershell
  idock wifi-forget <DEVICE_UDID>
  ```
- **Trust boundaries:** On iOS 17+, **Full Control** relies on Apple's explicit on-device **Trust This Computer** confirmation and **Developer Mode**. On iOS, pairing records grant powerful local device access — treat `%LOCALAPPDATA%\iDock` and your Windows user account as sensitive.
- **Developer Disk Image (DDI):** `crates/idock-ios/src/ddi.rs` pins expected SHA-256 digests and supports offline user-supplied DDI directories via `IDOCK_DDI_LOCAL_DIR`. See [docs/release/third-party-policy.md](docs/release/third-party-policy.md) for current provenance review status.

---

## Network Exposure Considerations

- **USB CoreDevice / `usbmuxd`:** Traffic stays on loopback (`127.0.0.1:27015`) and the USB cable.
- **Wi-Fi CoreDevice:** Uses encrypted TLS-PSK tunnels after explicit one-time USB-assisted pairing. Use only on trusted local networks.
- **AirPlay Receiver (Opt-In View-Only):** Advertises `_airplay._tcp` / `_raop._tcp` over mDNS (`UDP 5353`) and listens on RTSP port `7000` (configurable via `--rtsp-port`) on your local network while running. Disable AirPlay when you are on public or untrusted Wi-Fi.
- **Windows Firewall:** Only permit local/private network access if you use Wi-Fi mirroring or AirPlay. Avoid exposing iDock ports to the public internet.

---

## Privacy & Telemetry Behavior

- **No remote analytics or phone-home telemetry:** iDock collects FPS, decode/present latency, HID send quantiles, HTTP/2 stall counters, and retransmission counts strictly in memory for the local `Ctrl+Shift+F` HUD and `idock probe-stream` output.
- **Diagnostic redaction by default:** `idock doctor --json` hashes/redacts device UDIDs, device names, and private LAN IP addresses by default unless `--no-redact` is explicitly passed.
- **Local logs & screenshots:** Optional screenshots are saved locally to your user `Pictures\iDock` folder, and local logs remain on your machine.

---

## Supply-Chain & Known Dependency Advisories

Every release workflow (`release.yml`) generates a CycloneDX SBOM (`sbom.cdx.json`), `compliance-report.json`, `SHA256SUMS.txt`, and `THIRD-PARTY-NOTICES.txt`.

Current RustSec advisory triage (including `rsa 0.9.10` / `RUSTSEC-2023-0071`, `chrono`, `curve25519-dalek`, `lru`, `paste`, and `ttf-parser`) is tracked transparently in [docs/release/distribution-approval.json](docs/release/distribution-approval.json) and summarized in [docs/release/third-party-policy.md](docs/release/third-party-policy.md).
