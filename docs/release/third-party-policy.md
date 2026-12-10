# iDock · Third-Party Licensing, Distribution Rights & Supply-Chain Policy (T03)

> **Scope:** Task T03 · Related Findings: F14, F22, F24, F25, F28 · Related ADRs: ADR-04, ADR-06 · Gate: G05, G06.
> **Important:** Tài liệu này cung cấp bằng chứng kỹ thuật và cơ chế chặn phát hành (fail-closed) cho chủ dự án (Owner) và cố vấn pháp lý. Tài liệu này **không** thay thế tư vấn pháp lý và **không** tự ý cấp phép phát hành khi chưa có phê duyệt chính thức.

---

## 1. Fail-Closed Distribution Policy

Mọi ứng viên phát hành công khai (`release.yml` / `scripts/release.ps1`) bắt buộc chạy:

```powershell
.\scripts\generate-sbom-and-compliance.ps1 -OutDir <stage-compliance-dir> -EnforceReleaseGate
```

Gate sẽ **FAIL CLOSED** nếu:
1. `LICENSE-MIT` hoặc toàn văn `LICENSE-APACHE` bị thiếu/không hợp lệ.
2. `shairplay` (`LGPL-3.0-or-later`) nằm trong đồ thị phụ thuộc nhưng `docs/release/distribution-approval.json` chưa có phê duyệt hợp lệ (`status == "APPROVED"`, kèm `approved_by`, `approval_date`, `evidence_ref`) cho cả **LGPLv3 §4** và **FairPlay provenance**.
3. Nguồn tải **Developer Disk Image (DDI)** chưa có phê duyệt nguồn chính thức/hợp pháp trong `docs/release/distribution-approval.json`.

---

## 2. Critical Finding F25 — `shairplay 0.13.0` (LGPL-3.0-or-later & FairPlay)

- **Resolved crate:** `shairplay 0.13.0` (`crates/idock-video/Cargo.toml`)
- **License expression:** `LGPL-3.0-or-later`
- **Resolved features:** `ap2`, `default`, `fairplay`, `resample`, `video`
- **Linkage hiện tại:** Rust static linkage vào `idock.exe` (single EXE).
- **Trạng thái hiện tại:** `HOLD_PENDING_OWNER_LEGAL_REVIEW`

### Các nghĩa vụ & quyết định cần Owner phê duyệt trước khi phát hành công khai

1. **GNU LGPL v3.0 §4 (Combined Works):**
   - Cung cấp thông báo nổi bật rằng ứng dụng sử dụng `shairplay` theo LGPL-3.0-or-later kèm toàn văn GPL-3.0 và LGPL-3.0.
   - Đảm bảo cơ chế relinkable cho người dùng cuối theo §4(d) (ví dụ: cung cấp Corresponding Source / relinkable object archive hoặc tách thành shared library động có thể thay thế được) thay vì chỉ đặt URL tới nhánh `main` bên thứ ba.
2. **FairPlay v3 Provenance:**
   - Upstream `shairplay` có tài liệu provenance riêng về thành phần FairPlay (`docs/fairplay-provenance.md`). Cần xác minh rõ quyền phân phối hợp pháp trước khi phát hành nhị phân công khai chứa tính năng `fairplay`.
3. **Phương án thay thế nếu không phê duyệt phân phối:**
   - Owner có thể chọn xây dựng release profile tách riêng không link `shairplay` (tắt chế độ AirPlay trong bản phân phối công khai và cập nhật tài liệu phạm vi tính năng tương ứng). **Không** tự ý xóa dependency hoặc sửa cấu hình AirPlay trước khi có quyết định của Owner.

---

## 3. Finding F14 — Developer Disk Image (DDI) Provenance

- **Vị trí:** `crates/idock-ios/src/ddi.rs`
- **Hiện trạng ban đầu:** Tải từ URL raw `main` của kho bên thứ ba (`doronz88/DeveloperDiskImage`) không có digest/manifest cố định.
- **Biện pháp kỹ thuật (T10):** Khóa manifest có SHA-256 + giới hạn dung lượng + atomic cache theo `iOS build` + hỗ trợ thư mục DDI offline do người dùng tự cung cấp (`IDOCK_DDI_LOCAL_DIR`).
- **Trạng thái pháp lý nguồn tải:** `HOLD_PENDING_OWNER_SOURCE_APPROVAL` cho đến khi Owner chốt nguồn DDI hợp lệ.

---

## 4. Other Notable Third-Party Licenses in `x86_64-pc-windows-gnu` (429 Crates)

| Component | Version | License | Obligation / Verification |
|---|---|---|---|
| `symphonia*` (12 crates) | `0.6.1` | `MPL-2.0` | File-level copyleft; giữ nguyên mã nguồn upstream không chỉnh sửa, ghi nhận trong `THIRD-PARTY-NOTICES.txt`. |
| `epaint_default_fonts` | `0.31.1` | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | Giữ nguyên thông báo font OFL-1.1 / Ubuntu Font License trong `THIRD-PARTY-NOTICES.txt`. |
| `lucide-icons` | `1.89.0` | `MIT AND ISC` | Giữ nguyên bản quyền MIT & ISC trong `THIRD-PARTY-NOTICES.txt`. |
| `ring` | `0.17.14` | `Apache-2.0 AND ISC` | Ghi nhận trong `THIRD-PARTY-NOTICES.txt`; C/ASM build bằng MinGW GCC. |
| `webpki-roots` | `1.0.12` | `CDLA-Permissive-2.0` | Ghi nhận trong `THIRD-PARTY-NOTICES.txt`. |
| `icu_*` / `unicode-ident` (19 crates) | various | `Unicode-3.0` | Ghi nhận trong `THIRD-PARTY-NOTICES.txt`. |
| OS / Vendor Components | N/A | Proprietary (Microsoft / Apple) | **Không** đóng gói `mfplat.dll`, HEVC Extension, Apple Devices/AMDS, hay WDA IPA. |

---

## 5. Supply-Chain Advisory Triage (F28 / E06 — 6 Packages, 7 Advisory Groups)

Chi tiết machine-readable nằm tại `docs/release/distribution-approval.json` (`advisory_triage`):

| Package | Advisories | Reachability on Windows GNU 1.100.1 | Disposition |
|---|---|---|---|
| `chrono 0.4.45` | `RUSTSEC-2026-0543` (unmaintained) | Reachable (timestamps) | Monitor; no security vulnerability |
| `curve25519-dalek 4.1.3` | `RUSTSEC-2026-0620` (AVX-512) | **Not enabled** on pinned stable 1.100.1 GNU (requires nightly + SIMD cfg) | Mitigated by pinned stable build |
| `lru 0.12.5` | `RUSTSEC-2026-0002`, `RUSTSEC-2026-0253` | Transitive in `ratatui` (`idock-tui`) only | Triaged; upgrade with `ratatui` update |
| `paste 1.0.15` | `RUSTSEC-2024-0436` (unmaintained) | Build-time proc-macro only (not in shipped PE) | Zero runtime exposure |
| `rsa 0.9.10` | `RUSTSEC-2023-0071` / `CVE-2023-49092` (Marvin timing) | Reachable in `idevice` CA & `shairplay` AP1 handler | **High-priority review** tied to F25 / AirPlay opt-in policy |
| `ttf-parser 0.25.1` | `RUSTSEC-2026-0192` (unmaintained) | Trusted local/bundled fonts only (`egui`/`ab_glyph`) | Monitor upstream `ab_glyph` |
