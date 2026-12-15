# iDock Website — Content Strategy, Bilingual Glossary & Claims Policy

## 1. Benefit-First Writing Principle
Always write in customer-first order:
1. **What the customer can do** (concrete verb)
2. **Practical everyday benefit**
3. **Required mode, setup, or honest limitation**
4. **Technical details** (placed in collapsible `<details>`, tooltips, or GitHub docs — never blocking the main headline)

## 2. Plain-Language Jargon Translation Table

| Avoid in User-Facing Copy | Approved Customer-Facing Phrasing (VI) | Approved Customer-Facing Phrasing (EN) |
| :--- | :--- | :--- |
| `HEVC Hardware Decoding` / `DXVA` / `NV12` | Hình ảnh sắc nét, chữ rõ, tận dụng đồ họa sẵn có trên Windows | Crisp text & clear video using your PC's built-in graphics |
| `RTP Streaming` / `CoreDevice` | Hiển thị & điều khiển trực tiếp giữa iPhone và Windows | Direct local mirroring & control between iPhone and Windows |
| `HID Input` / `Zero-WDA` | Điều khiển bằng chuột & bàn phím không cần cài thêm app trên iPhone | Mouse & keyboard control without installing companion apps |
| `WASAPI Audio Engine` / `libavcodec-static` | Nghe âm thanh iPhone trực tiếp qua loa/tai nghe Windows (tích hợp sẵn) | Hear iPhone audio directly on Windows speakers/headphones (built in) |
| `AFC / House Arrest / File Bridge` | Xem lưới ảnh 4 cột, xuất ảnh gốc & kéo thả tệp vào Thư mục iDock | 4-column photo grid, original photo export & drag-and-drop iDock folder |
| `Hot-Swap` | Tự chuyển mượt giữa cáp USB và Wi-Fi không tắt cửa sổ | Seamlessly switch between USB and Wi-Fi without closing the window |
| `Pasteboard` | Sao chép và dán văn bản hai chiều (`Ctrl+C/V/X`) | Two-way text copy & paste (`Ctrl+C/V/X`) |

*(Note: Preserve `[PASS]`, `[OK]`, `[WARN]`, `[FAIL]`, `[INFO]` prefixes inside `PowerShellShowcase` command outputs for terminal syntax coloring.)*

## 3. Bilingual Parity & Glossary
- **Strict VI / EN Synchronization:** Both `/` (English) and `/vi/` (Vietnamese) must expose identical features, mode scopes, compatibility conditions, benchmark caveats, and download data.
- **Evergreen Copy Rule:** Never hardcode release version numbers (`v0.6.0`), file sizes, or SHA-256 hashes in `website/src/i18n/` or `website/src/lib/`. Always pull from live GitHub Release sync / `release/fallback.ts`.
- **Consistent Terminology:**
  - `Điều khiển đầy đủ` ↔ `Full Control`
  - `AirPlay — Chỉ xem` ↔ `AirPlay — View Only`
  - `Chế độ tương thích (iOS 15–16)` ↔ `Compatibility Mode (iOS 15–16)`
  - `Thư mục iDock` ↔ `iDock folder`
  - `Chế độ nhà phát triển` ↔ `Developer Mode`
  - `Bảng điều khiển (Control Hub)` ↔ `Control Hub`

## 4. Evidence & Claims Policy
- **No Unconditioned Absolutes:** Never claim `"trên mọi máy tính"`, `"0 lần giật"` (without naming the 5-minute test condition), `"không bao giờ trễ"`, `"độ trễ bằng 0"`, or `"bảo mật tuyệt đối"`.
- **Benchmark Attribution Rule:** Every numeric metric on the page must trace to `docs/audits/coredevice-high-bitrate-modes/03-production-parity-benchmark-report.md` (Section 18, 2026-12-13) or `README.md`, stating test hardware (`iPhone 14 Pro`, `Windows 11 Intel Core i5-11400H`), duration (`5-minute soak` / `30s GUI capture`), and explicitly distinguishing what is **NOT tested** (e.g., optical input-to-display latency, multi-hour soak).
- **Mode & Scope Honesty:**
  - Always distinguish **Screen Mirroring (viewing)** from **Remote Control (mouse/keyboard)**.
  - Always distinguish **Photo/Video Export (`/DCIM`)** from **Two-Way File Transfer (dedicated `iDock` folder / supported app containers)** — never imply full iOS root filesystem access.
  - Clearly disclose Developer Mode (required only for Full Control on iOS 17+; NOT needed for AirPlay View-Only or USB Photo/File transfer).
  - Clearly disclose DRM/protected-content limitations for screen mirroring where iOS restricts capture.
  - Clearly label the Hero Interactive Stage and PowerShell preview as **interactive simulations**.
