# 09 · Installer và phân phối Windows

| Thành phần | Hiện trạng | Ràng buộc để ship |
|---|---|---|
| [Inno](../../../packaging/windows/idock.iss) | x64compatible, privileges lowest + override dialog, default autopf, stable AppId, English wizard, Start Menu/uninstall, desktop/PATH tasks, launch postinstall. | Cố định per-user mode, giữ AppId/lối cập nhật đúng scope, dùng metadata consistent, không cài runtime Apple/codec. Define downgrade/data migrations. |
| [Build/package](../../../scripts/release.ps1) | Gộp test, build, stage, notes, optional ISCC và git. Kill theo tên wildcard, stage cố định, có thể skip setup local. | Pure stage từ explicit artifact, fresh/unique output, kiểm symlink/reparse, no kill. Tách local packaging optional và release fail closed. |
| [Notes](../../../scripts/generate-release-notes.ps1) | Lấy previous tag theo version, đọc git log, release prose mặc định rộng. | Dùng previous published ancestor cùng release lane, strict version normalize, validate note encoding và compatibility/limitations. |
| Portable | ZIP có EXE và 3 text files. Standalone exe có icon/version nếu windres thành công, vẫn dùng LocalAppData. | Portable là không cài đặt, data location thông báo. App không viết CWD. ZIP entries case/paths hợp lệ, chống directory traversal khi validate. |
| Upgrade/uninstall | [Files] ignoreversion, HKCU Path không ownership, uninstall không xóa app data từ code. Không có Authenticode policy. | Giữ user data mặc định, choice explicit để purge thông tin pairing. Track PATH entry do phiên cài sở hữu, dedup canonical, giữ entry bên thứ ba và nguyên scope, xử lý concurrent edits. |

`PrivilegesRequired=lowest` map `{autopf}` vào user `{userpf}` theo Inno. Admin override hiện tương tác HKCU và có thể khác profile người dùng. Nút app launch phải chạy profile gốc và tránh launch elevated. `ChangesEnvironment=yes` broadcast env, shell cũ có thể cần mở lại. Với file đang mở dùng installer-supported mechanism kiểm chuẩn và mời đóng cửa sổ, không kill Windows processes từ packaging script. [Inno admin mode](https://jrsoftware.org/ishelp/index.php?topic=admininstallmode) · [SignTool](https://jrsoftware.org/inno-setup/documentation/topic_setup_signtool.htm).

## Artifact manifest đề xuất

| Đầu ra | Nội dung |
|---|---|
| `idock-v<X.Y.Z>-windows-x64.exe` | Signed PE, ProductVersion/FileVersion/icon đúng, imports được duyệt. Nếu chọn helper/DLL bắt buộc, chỉ quảng bá standalone khi self-contained theo policy; nếu không đổi contract và filename rõ |
| `iDock-v<X.Y.Z>-windows-x64-portable.zip` | Cùng signed `idock.exe`, helper/DLL nếu ADR cho phép, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `THIRD-PARTY-NOTICES.txt`, `COMPATIBILITY.md` và license/source/relink manifest theo T03 |
| `iDock-v<X.Y.Z>-windows-x64-setup.exe` | Signed Inno installer, signed uninstaller/temp copy theo policy, payload tương đương ZIP, shortcut/PATH opt-in, setup logs |
| Release metadata | `SHA256SUMS.txt` của final signed artifacts, `RELEASE_NOTES.md`, `sbom.cdx.json` (hoặc SPDX), `artifact-manifest.json` với source SHA/target/tool versions/artifact hashes, provenance/attestation nếu platform hỗ trợ |
| Internal reports | clean-OS test matrix, signatures/publisher/timestamp, imports, fixture/physical validation, legal decision, environment details. Không chứa secrets/device identity. Không ship `dist/stage`, unsigned binaries, PDB, build tools, registry cache, config/pairing hoặc Apple/Microsoft assets không có quyền |

Checksum tính sau signing, verify ZIP chứa đúng cùng EXE digest và setup installed EXE ý nghĩa tương tự. SHA xác minh bytes, signature xác minh publisher. SmartScreen reputation phải quan sát bằng sample tải thật; signature không tự tạo reputation. Không thay đổi Defender/SmartScreen. Nếu có signing offline test, timestamp/check revocation có nhu cầu mạng khác app startup. 

## Fresh install và nâng cấp trên Windows sạch

Dùng snapshot VM trusted, standard user và account thứ hai, locale khác, path Unicode/space, network disabled sau copy. Bắt đầu với scan import và verify Authenticode cả downloaded outer artifact. Install interactive/silent `/LOG`, Start Menu launch + CLI version + doctrine no-device, chọn PATH on/off, verify registry owner entries/services. Nâng cấp từ N-1, khi process đang mở, cùng/chuyển mode nếu policy cho phép, thử custom dir và installer restart. Uninstall, verify payload/shortcut/User PATH đúng, dữ liệu giữ default, user thứ hai unaffected. Offline launch portable và missing optional runtime. Xác minh iPhone/driver/codec trên máy vật lý riêng. [Validation](21-validation-test-plan.md) · [T13](20-implementation-task-specs.md#t13).
