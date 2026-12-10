# 16 · Security, licensing và supply chain

| Risk ID | Component | Vulnerability/Risk | Severity | Evidence | Impact | Recommended Mitigation |
|---|---|---|---|---|---|---|
| S01 | WMF FFI, GPU upload | COM apartment and release order, raw sample, geometry và stride math | High | [F26](22-risk-register.md#f26) | decoder crash/resource leak | RAII and checked math, never co-mingle worker handles, fuzz parser/frame metadata với fixtures an toàn |
| S02 | Native DLL / executables | WMF eager, tương lai lazy loaded DLL/basename search, tool PATH/cwd | High | E05, build.rs windres, F19 | missing OS DLL blocks startup; provenance risk nếu load sai | System32-only OS module load, private verified dir for optional module/helper, Windows imports audit, absolute tools and safe search flags |
| S03 | DDI source và downloads | mutable raw URL, cache in-place, no hash/length cap, Cryptex TSS request khởi đầu qua HTTP bên upstream | High | [F14](22-risk-register.md#f14) · [E07](23-evidence-and-references.md#e07) | asset integrity/availability và dữ liệu request trong transit | source/license approval, digest/size/atomic cache, đánh giá TLS tương thích upstream, giữ ticket verification |
| S04 | Secrets & diagnostics | pairing local files, raw input logs/report metadata | High | [F15](22-risk-register.md#f15), [F16](22-risk-register.md#f16) | private information disclosure | user protection + consent/revoke, never export keys, allowlist snapshot, bounded logs |
| S05 | AirPlay/WDA/LAN | local service exposure, plaintext WDA over LAN, firewall allow scope | High | [F13](22-risk-register.md#f13), [F17](22-risk-register.md#f17) | control/data exposure on untrusted LAN | explicit receiver lifecycle, trusted interfaces/provider authentication research, default USB loopback WDA, exact private subnet rule |
| S06 | Multi-device binding | reconnect can choose first different USB | High | [F07](22-risk-register.md#f07) | input/image for unintended device | enforce identity and session generation |
| S07 | Installer & build staging | Optional admin, HKCU scope, fixed stage path and account env, process wildcard kill | High | [F20](22-risk-register.md#f20), [F23](22-risk-register.md#f23) | wrong account install or corrupted output; elevated side effects | per-user, verified unique output, resolved path check, no wildcard kill, rollback scope |
| S08 | CI third parties and secrets | mutable refs, contents write during build, tag before validation | High | [F21](22-risk-register.md#f21), [F22](22-risk-register.md#f22) | artifact/source/ref integrity | pin reviewed SHA, separate read/build and protected signing/publish, OIDC, no PR on trusted lab, sanitize logs |
| S09 | Artifact chain | no signed release policy, only checksums/stage notes | High | [F24](22-risk-register.md#f24) | publisher and provenance unknown | Authenticode + timestamp + verify, checksum/attestation and artifact matching |
| S10 | AirPlay distribution | LGPL combined work and FairPlay source provenance | Critical | [F25](22-risk-register.md#f25) | no clearance to treat candidate as redistributable package | legal gate, reproducible corresponding source/relink plan or approved alternative |
| S11 | Vulnerabilities/advisories | exact versions below matched by advisory feeds | High | [F28](22-risk-register.md#f28), [E06](23-evidence-and-references.md#e06) | applicability open, some potential crypto/lifetime impact | nightly triage outside publish, gate patched version/verified no impacted path/time-boxed waiver |
| S12 | Insecure temp policy | current stage fixed, new verified download/redirect/atomic needed | Medium | F14/F20 | stale or wrong file consumed, partial write | private dir, exclusive creation, signed manifest, safe clean boundaries, close before replace |

## Advisory snapshot

OSV exact version match on 608 registry entries, 6 package versions matched, 7 deduplicated advisory groups (GHSA aliases consolidated). Check installed candidate at released SHA before relying on triage. Matches include maintenance notices and do not assert exploitability.

| Package | Advisory groups | Windows GNU reverse path and next check |
|---|---|---|
| chrono 0.4.45 | [RUSTSEC-2026-0543](https://osv.dev/vulnerability/RUSTSEC-2026-0543), unmaintained | direct diagnostics/window, idevice. Monitor upstream and feature scope |
| curve25519-dalek 4.1.3 | [RUSTSEC-2026-0620](https://osv.dev/vulnerability/RUSTSEC-2026-0620), AVX-512 arithmetic | ed25519-dalek/x25519-dalek → idevice/shairplay. Selector AVX-512 trong source 4.1.3 đòi SIMD + nightly. Stable local giảm khả năng áp dụng, candidate cfg và path vẫn cần xác nhận |
| lru 0.12.5 | [RUSTSEC-2026-0002](https://osv.dev/vulnerability/RUSTSEC-2026-0002) / GHSA-rhfx-m35p-ff5j, [RUSTSEC-2026-0253](https://osv.dev/vulnerability/RUSTSEC-2026-0253) | ratatui → TUI; verify `iter_mut` and `pop` use/compatibility; review test/supported call paths |
| paste 1.0.15 | [RUSTSEC-2024-0436](https://osv.dev/vulnerability/RUSTSEC-2024-0436), unmaintained | ratatui proc macro, build only observed |
| rsa 0.9.10 | [RUSTSEC-2023-0071](https://osv.dev/vulnerability/RUSTSEC-2023-0071) / CVE-2023-49092, timing | idevice `src/ca.rs` dùng RSA private key cho certificate. shairplay `handlers_ap1.rs` có gọi private decrypt qua wrapper. Xác minh mode reachability và mức ảnh hưởng trên candidate, ưu tiên review đường AirPlay nhận mạng |
| ttf-parser 0.25.1 | [RUSTSEC-2026-0192](https://osv.dev/vulnerability/RUSTSEC-2026-0192), unmaintained | owned_ttf_parser → ab_glyph. Asset/font trust and follow upstream |

## Rights to distribute

| Component | Technical availability | License/redistribution obligations | Patent/other risk + disposition |
|---|---|---|---|
| Workspace code | MIT / Apache-2.0 choice | Ship applicable license text and notices, preserve authorship. `LICENSE-APACHE` hiện là đoạn thông báo và link, gate phải kiểm có toàn văn điều khoản thích hợp trong artifact. | Workspace license không cấp quyền riêng cho codec patent hoặc Apple assets |
| Rust crates/assets | See lock graph. Most expressions permissive, some MPL/CDLA/font | SBOM incl. build and linked graph, audit chosen dual-license paths, file-level MPL and assets, bundled Lucide font MIT AND ISC manifest verify exact font notices; egui font OFL/Ubuntu terms | Rights check against derived assets, no vendor font packaging |
| shairplay 0.13.0 | AirPlay pulled as normal Rust dep with default AP2/FairPlay/video | LGPL-3.0-or-later. Determine combined-work notices/licenses, corresponding library source and modifications, relink/minimal corresponding source or suitable shared mechanism under §4, install information where applicable. A source URL to current main is insufficient. Validate actual link and compliance. | Upstream README states FairPlay provenance concerns. Review copyright and technology/patent issues separately. Distribution blocked until owner obtains review and approval |
| FFmpeg/libavcodec | Optional candidate, not present in current graph | FFmpeg baseline LGPL 2.1+; enabled features can impose GPL or nonredistributable Nonfree. Exact source/build options, patch/versions, notices, replaceable linkage/required material and verify binary rights | HEVC/H.264 patents depend on distribution jurisdiction/use. Pending legal + PoC |
| libde265/OpenH264 | Libraries from upstream | libde265 LGPL, OpenH264 source and Cisco binaries have differing obligations. Verify exact binary licensing and terms | OpenH264 no HEVC. Patent clearance independent |
| Microsoft HEVC Extension, Media Feature Pack, Windows DLLs/GPU driver | Vendor injection into capability | Use official setup channel/OS servicing. No evidence authorizes repackaging codec, OS DLL or driver. VC redist may have specific terms under toolchain - verify only if needed | User installs according to SKU/store/license/policy |
| Apple Devices/AMDS, DDI, WDA | Store/runtime / external assets / upstream test runner | Official Apple channel, no repackage drivers. Audit DDI provenance/right to retrieve/use/distribute. Signed WDA install not bundled, source license and Apple signing/provisioning separate | Private protocol and FairPlay rights not proven by open source component availability |

[GNU LGPL §4](https://www.gnu.org/licenses/lgpl-3.0.html#section4) · [FFmpeg](https://ffmpeg.org/legal.html) · [Microsoft DLL search](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order) · [E07](23-evidence-and-references.md#e07). Release legal disposition is a gate, not an assertion of a legal violation.
