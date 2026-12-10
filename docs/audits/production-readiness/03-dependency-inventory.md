# 03 · Dependency inventory

`cargo metadata --offline --locked --filter-platform x86_64-pc-windows-gnu` ghi 437 nodes resolve (workspace + dependencies, không phải số thư viện trong EXE). Lock gồm 616 entries, 608 từ crates.io, 8 workspace. Một số dependency nhiều version, gồm `windows` 0.54/0.58 và zune-jpeg 0.4/0.5. Target MSVC chưa có kết quả build. `objdump` kiểm tra PE local có sẵn, không suy ra mọi output tương lai. [E03/E05](23-evidence-and-references.md).

**Ký hiệu** — D dev, B build, R runtime, O tùy tính năng, H phần cứng, I iPhone/device, S hệ thống quản lý, P bundled. “Quyền phân phối” là quyết định thiết kế hoặc cần xác minh, không suy ra từ giá tải.

| ID | Dependency | Crate sử dụng | Mục đích | Build-time | Runtime | Bắt buộc | Redistributable | Detection | Fallback | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|
| D01 | Rust/Cargo/rustup, rustfmt, Clippy | workspace | Build/QA | D/B | – | Build | Toolchain riêng | version, target, lock | Pin runner | E03 · F18 |
| D02 | GNU GCC/MinGW linker, windres, resource preprocessor | cli, ring | Native C, PE ICO/version | B | CRT theo PE | GNU | License review nếu ship runtime | version/target/COFF/PE | MSVC chỉ sau PoC | E03/E05 · F19 |
| D03 | MSVC Build Tools, Windows SDK, rc.exe | tiềm năng | Link, resource, sign | D/B | – | MSVC lane | Không ship compiler | developer tools probe | GNU, lane so sánh | F19 |
| D04 | PowerShell, git, Inno Setup 6/ISCC, Chocolatey | release | Stage, version, setup | B | PS/git/ISCC không cần end user | Packaging | Ship output, review Inno license/pinned installer | command & version | Portable riêng, release require setup | F20/F24 |
| D05 | windows-rs/import libs + Win32, UCRT/API sets | video, cli, window, deps | Loader/COM/GUI/binary | B | R/S | Core PE | System-managed. VC redist theo dependency và terms | PE import/delay import/dependency closure | Supported OS/UCRT, no arbitrary DLL | E05 |
| D06 | Media Foundation platform/COM | video/diagnostics | MFT init | binding | R/S | Eager ở build quan sát, mục tiêu O | Windows servicing/MFP | secure load, MFStartup, balanced teardown | WDA/demo sau loader PoC | F03/F05 |
| D07 | H.264 MFT | video | AirPlay AVC NV12 | – | R/O | AirPlay AVC | OS provider | enum/activate/fixture | setup hoặc mode khác | F02 |
| D08 | HEVC MFT, Store/OEM extension | video | CoreDevice + AirPlay HEVC | – | R/O | Feature HEVC | Không bundle nếu chưa có quyền | enum/activate/fixture. Appx chỉ hint | alternate session | F01–F04 |
| D09 | GPU, driver, DX12/Vulkan, DWM, D3DCompiler | window, diagnostics, wgpu-hal | Render surface, transparency, shader | bindings | R/H/S | GUI/mirror | Driver qua OEM/Windows | same surface adapter/device/present | backend khác, limited CLI. Software render pending | E05 · F09 |
| D10 | D3D11/DXGI, DXVA | Windows crate features | Ứng viên hardware decode | binding | O/H | Chưa có hardware contract | OS/GPU | schema video profiles+decoded frames | WMF sync | F04 |
| D11 | Apple Devices/AMDS/iTunes, driver USB | ios, diagnostics | usbmuxd loopback, Trust | – | R/O/I/S | USB và ghép Wi-Fi lần đầu | Không repack Apple component | driver/service/transport/handshake riêng | AirPlay hoặc Wi-Fi đã ghép | F12 |
| D12 | iPhone, cáp data, Trust/Lockdown, AMFI | ios | Inspect và điều khiển | – | R/I/H | USB control | User/device | list, pair status, AMFI | user setup; AirPlay xem | inspect.rs |
| D13 | idevice 0.1.68 + plist, uuid | ios | Lockdown/RSD/RemotePairing/XCUITest/DDI | B/P | R/I | theo mode | MIT code + transitives | protocol/service negotiation | WDA/AirPlay từng khả năng | E03 |
| D14 | Asset DDI và TSS | ios | Personalized/Cryptex1 mount | – | R/O/I | Theo device/build | Nguồn/bản quyền còn mở | hash/manifest + mounted/valid ticket | đã mount, cache hợp lệ theo proof | F14 |
| D15 | WDA signed runner / MJPEG | input, video, ios | Điều khiển tương thích | – | R/O/I | WDA only | IPA signing riêng, chưa bundle | installed vs /status/session/frame | CoreDevice hoặc AirPlay chỉ xem | F10/F12 |
| D16 | mdns-sd, socket UDP, NIC, firewall/Private LAN | ios, video, diagnostics | mDNS, AirPlay/RemotePairing | B/P | R/O/S | Wi-Fi/AirPlay | Rust code; no Bonjour service requirement demonstrated | service resolve + reachability | USB, hướng dẫn AP isolation | F13 |
| D17 | shairplay 0.13.0, Symphonia AAC/ALAC và crypto | video | AirPlay server video/FairPlay | B/P | R/O | AirPlay | LGPL-3.0-or-later, release hold legal | service init, first frame, bind | core/WDA | F25 · E03/R09 |
| D18 | reqwest/rustls, ring, trust roots, TCP/HTTP | ios, input, video, diagnostics | TSS/DDI network, WDA endpoints | B/P | R | Theo mode | Notice theo lock, ring C build, không OpenSSL DLL qua graph quan sát | trust/HTTPS request/proxy timeout, WDA local health | cache hợp lệ/USB | E03 · F14/F17 |
| D19 | Crypto Rust + TLS-PSK | ios, video | Pairing, AirPlay authentication | B/P | R | Theo giao thức | SBOM/license triage | Cargo features, peer verify, no logging keys | đưa lỗi Trust/pairing | F15/F28 |
| D20 | cpal/WASAPI và output endpoint | video/AudioOutput | PCM sink chưa nối | B/P | O/S/H | Không cần cho mode hiện tại | OS API | feature implementation + output probe nếu nối | silent mode hiện tại | F11 |
| D21 | zune-jpeg, image/png, bytemuck | video, window (+arboard deps) | MJPEG decode, screenshot, GPU upload | B/P | R/O | theo mode | Notice, codec license review nếu đổi | fixtures + smoke PNG | mode khác | E03 |
| D22 | egui default fonts, Lucide (working tree), Windows Fonts | window | Typography/icon, tiếng Việt | B/P | R/S | GUI. font Windows có fallback | Font notices riêng, không copy font Windows | glyph smoke, Fonts Known Folder | bundled font hợp lệ | F27 · E03 |
| D23 | arboard, Windows clipboard API | input, window | WDA clipboard | B/P | R/O/S | Clipboard only | MIT/Apache graph | permission/desktop session | text input riêng | F11 |
| D24 | `tasklist.exe`, `sc.exe`, `netsh` | diagnostics | Query/fix system | – | R/O/S | Doctor phần tương ứng | OS | typed Windows APIs/authorized action | describe manual recovery | F12/F13 |
| D25 | HKCU Environment, privileges, filesystem Known Folder | installer, core/ios/window | PATH, data/migration | – | R/S | client data | OS | token, read/write and profile scope | limited mode, safe error | F23/F27 |
| D26 | MS SDK SignTool hoặc trusted signing provider | release đề xuất | Authenticode/timestamp | B/O | – | Production release gate | Không ship tool | signature verify + publisher | development build có nhãn | F24 |
| D27 | Upstream source registry/index, cache, certificates | build/release | Restore immutable dependencies | B | – | Build | source as required by license | lock checksum + SBOM + audit | verified cache/offline | F22/F25/F28 |
| D28 | Config env/asset path | core, ios, cli, hub | LOCALAPPDATA, HOME, RUST_LOG, CARGO vars, SystemRoot, IDOCK_EXPORT_ICO_PATH, PATH, COMPUTERNAME/HOSTNAME | B và R | R/O | theo trường hợp | N/A | explicit read without logging values, path tests | Known Folder, safe defaults | F19/F27 |
| D29 | Win32 native bridge landscape | cli, window, diagnostics | console, windows, sockets, input, DPI, network | B/P | R/S | App | OS | import allowlist + smoke | CLI limited nếu GUI fail | E05/F32 |
| D30 | WebView2, Bonjour installer, WinTun, Python, FFmpeg, external WDA launch tools | không dùng lúc chạy theo route hiện có | Các dependency thường bị giả định | – | – | Không có evidence cần | Không đóng gói khi chưa có feature | manifest/import/Command call site | N/A | baseline |
| D31 | Actions checkout/toolchain/cache/release + hosted Windows and choco | CI | Build và publish | B | – | CI | Ref/pinning và tool license riêng | run metadata + upstream digest | lab lane riêng | F21/F22 |

## Rust graph theo chức năng

Từ workspace manifests và metadata. Nhóm framework: `tokio`, `async-trait`, `futures-util`, `bytes`, `tracing`, `tracing-subscriber`, `anyhow`, `thiserror`, `serde`, `serde_json`, `chrono`; CLI/TUI: `clap`, `crossterm`, `ratatui`; UI: `winit`, `wgpu`, `egui`, `egui-wgpu`, `egui-winit`, `pollster`, `lucide-icons`; input/encoding: `arboard`, `base64`; media/protocol: `idevice`, `plist`, `uuid`, `reqwest`, `mdns-sd`, `sha2`, `aes`, `ctr`, `shairplay`, `cpal`, `zune-jpeg`, `image`, `bytemuck`, `windows`. Xác định unused qua call path và feature graph trước khi đề xuất bỏ.

Nhóm transitive ảnh hưởng runtime: rustls/ring và root trust, wgpu-hal/Naga/ash và Windows bindings, symphonia, egui font assets, WDA/idevice crypto, LRU trong ratatui. `ring` là package có metadata `links` trong GNU graph, không có `openssl-sys` trong lock. Metadata lock còn platform dependencies ngoài Windows. Không coi build scripts/proc macros là DLL/runtime. Với mỗi release, lưu BOM từng target, license expression và dependency path, PE imports và test runtime LoadLibrary/COM, vì static imports không liệt kê mọi driver/codec load động. [Evidence](23-evidence-and-references.md) · [Licensing](16-security-licensing-audit.md).
