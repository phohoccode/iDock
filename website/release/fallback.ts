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
        "Native File & Media Bridge (USB & Wi-Fi):"
      ]
    },
    "vi": {
      "features": [
        "Adaptive Intelligence Streaming Engine: Tự động theo dõi độ ổn định mạng (jitter, mất gói, nghẽn mạng) và ngữ cảnh sử dụng thực tế (chơi game, xem phim, nhập văn bản) để tự cân chỉnh bộ đệm hình/tiếng, chọn bộ giải mã GPU phù hợp và chủ động phục hồi khi phát hiện video bị đứng.",
        "Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi):"
      ]
    }
  }
};
