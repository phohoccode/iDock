import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 482016100,
  "tag": "v0.6.0",
  "version": "0.6.0",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.6.0",
  "date": "2026-12-14T17:17:11Z",
  "name": "iDock v0.6.0 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.6.0-windows-x64-portable.zip",
      "size": 11658188,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/iDock-v0.6.0-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "04814483d58ed7058e1180b243382af7630f85cd54410876eaf0d1424b6a995e"
    },
    "installer": {
      "name": "iDock-v0.6.0-windows-x64-setup.exe",
      "size": 9813310,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/iDock-v0.6.0-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "6b6eade4967b13e7e101ce2d2b3175dbda94fe80ef97b5385b908401e1b455ec"
    },
    "exe": {
      "name": "idock-v0.6.0-windows-x64.exe",
      "size": 24957440,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/idock-v0.6.0-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "bb21f39aa40fbee42d4fd51437412d8636b419cb950d34ecb30aff91200abdd1"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/artifact-manifest.json",
      "sha256": "e3a4f57be6e73cd5a04ffe194515fb3c53a5652818b3fd2408ce7171ca2d08b7",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/compliance-report.json",
      "sha256": "86f68f2f97e4f2485dfc74b3bd13c27caf7e27e2e4d123baec3903b47e540fa3",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154700,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/sbom.cdx.json",
      "sha256": "da0915d0abf2444fe9fef1f3496b144b3c0cb0ea877006fd3c1c88b078d69163",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.6.0/SHA256SUMS.txt",
      "sha256": "87d71d1b27938c6ad5f7a956688cc2f11f84a4dc44fee3054f1c11e9aae6a1b1",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {
      "features": [
        "Adaptive Intelligence Streaming Engine: Continuously monitors network health (jitter, packet loss, congestion) and live workload context (gaming, video playback, typing) to dynamically tune video/audio buffers, pick the optimal GPU hardware decoder, and recover proactively from video stalls.",
        "Native File & Media Bridge (USB & Wi-Fi): Export full-resolution, uncompressed original photos & videos from iPhone /DCIM to Windows (with incremental \"Backup new photos\" that skips already-exported files) over both USB and Wi-Fi, with a compact Auto · USB · Wi-Fi transport switcher.",
        "Native File & Media Bridge (USB & Wi-Fi): Apple Photos-style 4-column Media Grid (default) with 1-click Grid / List toggle, inline fast JPEG/PNG preview, and external Windows Photos / Media Player open.",
        "Native File & Media Bridge (USB & Wi-Fi): Full-window AirDrop-style drag-and-drop onto either Control Hub or the floating iPhone window, routing files directly into a clean auto-created iDock folder viewable right inside Apple's Files app on iPhone (with a subtle \"Change location\" picker when needed)."
      ],
      "performance": [
        "Wi-Fi File Bridge Turbo & Large Library Scaling (10,000–50,000+ photos): Fast Wi-Fi library scan (~2–3s for 1,900+ items), 60-second warm session pooling for near-instant previews/browsing, and 1 MiB / 256 KiB transfer chunks.",
        "Control Hub Liquid Glass Polish: Unified 540 × 700 frame with adaptive 60 FPS repaint pacing, plain jargon-free Vietnamese/English UI copy, and crisp Light Mode popups & disabled button contrast."
      ]
    },
    "vi": {
      "features": [
        "Adaptive Intelligence Streaming Engine: Tự động theo dõi độ ổn định mạng (jitter, mất gói, nghẽn mạng) và ngữ cảnh sử dụng thực tế (chơi game, xem phim, nhập văn bản) để tự cân chỉnh bộ đệm hình/tiếng, chọn bộ giải mã GPU phù hợp và chủ động phục hồi khi phát hiện video bị đứng.",
        "Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi): Xuất ảnh và video gốc 100% không nén từ iPhone về Windows (Sao lưu ảnh mới tự bỏ qua tệp đã có), hoạt động qua cả cáp USB lẫn Wi-Fi kèm thanh chuyển nhanh Tự động · USB · Wi-Fi.",
        "Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi): Lưới ảnh 4 cột kiểu Apple Photos (mặc định) kèm nút chuyển nhanh 1 bấm Lưới · Danh sách, hỗ trợ xem trước ảnh trực tiếp và mở bằng ứng dụng Windows.",
        "Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi): Kéo thả tệp hai chiều kiểu AirDrop vào toàn cửa sổ Control Hub hoặc cửa sổ iPhone nổi, gửi thẳng vào Thư mục iDock tự tạo sẵn (mở xem trực tiếp ngay trong ứng dụng Tệp trên iPhone, ẩn menu ứng dụng vào nút nhỏ Đổi nơi chứa)."
      ],
      "performance": [
        "Wi-Fi File Bridge Turbo & tối ưu thư viện siêu lớn (10.000 – 50.000+ ảnh): Quét nhanh thư viện qua Wi-Fi (~2–3 giây cho gần 2.000 ảnh), giữ phiên nóng 60 giây giúp xem trước & duyệt thư mục tức thì, tăng kích thước gói truyền lên 1 MiB (USB) / 256 KiB (Wi-Fi).",
        "Wi-Fi File Bridge Turbo & tối ưu thư viện siêu lớn (10.000 – 50.000+ ảnh): Bộ nhớ đệm ảnh thu nhỏ kết hợp GPU LRU (tối đa 180 ảnh) + ổ cứng giới hạn 50 MB (tự dọn ảnh cũ nhất), tự hủy lô ảnh đã cuộn qua, chờ dừng cuộn 100 ms, bộ đếm chọn O(1) và quét nhanh song song USB cho thư viện trên 2.000 mục.",
        "Làm mới Control Hub Liquid Glass: Thống nhất cửa sổ 540 × 700 mượt 60 FPS, câu chữ tiếng Việt ngắn gọn dễ hiểu cho người dùng phổ thông và sửa hoàn thiện chế độ Sáng (Light Mode)."
      ]
    }
  }
};
