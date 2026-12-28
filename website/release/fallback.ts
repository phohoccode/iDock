import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 490027745,
  "tag": "v0.7.0",
  "version": "0.7.0",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.7.0",
  "date": "2026-12-20T13:40:31Z",
  "name": "iDock v0.7.0 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.7.0-windows-x64-portable.zip",
      "size": 11868988,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/iDock-v0.7.0-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "1dee5a2a8a6861a2d7a712cbd45f3a6e7d81aee0e8330ae86e4accea8638ec6e"
    },
    "installer": {
      "name": "iDock-v0.7.0-windows-x64-setup.exe",
      "size": 9944571,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/iDock-v0.7.0-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "2c301f4c08a0b20929278e92487db6ba95ed76144ce94d2a64b8cb47334eadf4"
    },
    "exe": {
      "name": "idock-v0.7.0-windows-x64.exe",
      "size": 25510912,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/idock-v0.7.0-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "f4266efb9d4751951b514a9bdedcf45d59bb7a9fe7557828ddad7a6ad18d3fbe"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/artifact-manifest.json",
      "sha256": "bd53808efd0274466d13679c86f4dbff9bdb6ebfcdd1be57c17e22479d6767a4",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/compliance-report.json",
      "sha256": "e2258ffce162944d338e71394e32355eaab2dd231a494add635b4bf350f277e8",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154700,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/sbom.cdx.json",
      "sha256": "380344f80ef3d5baf7be325f49f83a3061c7d404982b4fc92e4c9d7bd04449b0",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.0/SHA256SUMS.txt",
      "sha256": "a910bc1f9a59f889e85e0020b33e41755d2d6cd9aba3ab2a06ff7b8647c19465",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {
      "features": [
        "Bilingual App Interface (English & Vietnamese): Automatically detects your Windows display language on first launch and lets you switch anytime between English and Tiếng Việt in Control Hub → Settings.",
        "Bilingual App Interface (English & Vietnamese): Translates Control Hub tabs (Devices, Files, Doctor, Settings), connection status, adaptive streaming alerts, and guided error messages cleanly in both languages."
      ],
      "performance": [
        "Smoother FPS & Wi-Fi Video Pipeline: Non-blocking Control Hub present mode, HUD layout caching, and lock-free telemetry hot paths for lower CPU/GPU overhead.",
        "Smoother FPS & Wi-Fi Video Pipeline: Faster SWAR HEVC bitstream scanning, single-readback Windows Media Foundation frame draining, 2 MiB CoreDevice Wi-Fi tunnel socket buffers, decoupled non-blocking RTCP outbound tasks, and faster 250 ms keyframe recovery (FIR) with congestion feedback.",
        "Cleaner, More Resilient PC Audio: Real-time WASAPI audio priority (MMCSS) with automatic default audio device hot-switching when you plug/unplug headphones or speakers.",
        "Cleaner, More Resilient PC Audio: Zero-click cubic resampler with 2-pole anti-aliasing filter, frame-aligned lock-free SPSC ring buffer, C shim padding/flush fixes, Wi-Fi burst cushions (60 / 85 / 140 ms), strict full reprime on Wi-Fi/AirPlay, and 2 ms post-PLC crossfade.",
        "Faster USB & Wi-Fi File Transfer",
        "More Responsive Wi-Fi Control: Lock-free input dispatch epoch reads, 55 Hz Wi-Fi touch-move pacing, and in-place HID/Indigo control channel self-healing without interrupting live video or audio."
      ],
      "fixes": [
        "Dynamic Island & Screen-Edge Touch Disambiguation: Fixed false system edge-swipe triggers so tapping and holding on the Dynamic Island or near screen edges works reliably while keeping edge swipes smooth.",
        "WMF Reusable Output Buffer Safety: Extracted reusable Windows Media Foundation output samples before draining the next frame to prevent blank/cleared frames on pooled CPU decode paths."
      ]
    },
    "vi": {
      "features": [
        "Giao diện ứng dụng song ngữ (Tiếng Việt & Tiếng Anh): Tự động nhận diện ngôn ngữ hệ thống Windows khi mở lần đầu và cho phép chuyển đổi nhanh giữa Tiếng Việt và English trong Control Hub → Cài đặt.",
        "Giao diện ứng dụng song ngữ (Tiếng Việt & Tiếng Anh): Đồng bộ toàn bộ các tab trong Control Hub (Thiết bị, Tệp tin, Kiểm tra, Cài đặt), trạng thái kết nối, cảnh báo adaptive streaming và thông báo lỗi hướng dẫn bằng cả hai ngôn ngữ."
      ],
      "performance": [
        "Tối ưu FPS & đường truyền hình ảnh qua Wi-Fi: Bật chế độ trình chiếu không chặn (non-blocking) cho Control Hub, lưu đệm HUD và đọc telemetry không khóa giúp giảm tải CPU/GPU.",
        "Tối ưu FPS & đường truyền hình ảnh qua Wi-Fi: Tăng tốc quét luồng HEVC (SWAR), rút gọn đọc khung hình Windows Media Foundation còn 1 lần readback, tăng bộ đệm socket đường hầm Wi-Fi lên 2 MiB, tách luồng gửi RTCP không chặn và tăng tốc khôi phục khung khóa (250 ms FIR) kèm phản hồi nghẽn mạng.",
        "Âm thanh PC trong, ổn định & tự chuyển thiết bị phát: Bật ưu tiên thời gian thực cho âm thanh Windows (WASAPI MMCSS) và tự động chuyển theo thiết bị âm thanh mặc định khi bạn cắm hoặc rút tai nghe/loa.",
        "Âm thanh PC trong, ổn định & tự chuyển thiết bị phát: Bộ chuyển mẫu không tiếng lách tách kèm bộ lọc thông thấp 2-pole, ring buffer SPSC căn chỉnh theo khung, sửa padding/flush trong bộ giải mã AAC-ELD, đệm chống giật cụm gói trên Wi-Fi (60 / 85 / 140 ms), reprime đầy đủ cho Wi-Fi/AirPlay và làm mượt 2 ms sau bù mất gói.",
        "Truyền ảnh & tệp nhanh hơn trên cả USB lẫn Wi-Fi",
        "Điều khiển qua Wi-Fi nhạy và bền bỉ hơn: Đọc trạng thái điều khiển không khóa, điều tiết nhịp kéo cảm ứng qua Wi-Fi ở 55 Hz và tự phục hồi kênh điều khiển tại chỗ mà không làm ngắt hình hay tiếng."
      ],
      "fixes": [
        "Sửa chạm & giữ Dynamic Island và viền màn hình: Phân biệt rõ thao tác chạm/giữ vào Dynamic Island hoặc sát mép màn hình với thao tác vuốt hệ thống từ cạnh, tránh bị kích hoạt nhầm.",
        "An toàn bộ đệm đầu ra WMF: Trích xuất khung hình từ bộ đệm tái sử dụng của Windows Media Foundation trước lần drain kế tiếp, tránh lỗi khung hình bị xóa trắng trên đường giải mã CPU dùng pool."
      ]
    }
  }
};
