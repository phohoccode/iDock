import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 478492068,
  "tag": "v0.4.0",
  "version": "0.4.0",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.4.0",
  "date": "2026-12-11T16:27:10Z",
  "name": "iDock v0.4.0 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.4.0-windows-x64-portable.zip",
      "size": 11115363,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/iDock-v0.4.0-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "1712451ade9fe56c2df073fc5aedee706422ddf5904eb51c2b01631a97e9fa24"
    },
    "installer": {
      "name": "iDock-v0.4.0-windows-x64-setup.exe",
      "size": 9469271,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/iDock-v0.4.0-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "bb0139dc2613cd921db4eaa795018aae1d9a6bb7e99913116c57ad4c19e3c054"
    },
    "exe": {
      "name": "idock-v0.4.0-windows-x64.exe",
      "size": 23769088,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/idock-v0.4.0-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "1567e8c0016767ed7c32ee4283bb52c6f96fe9a81348bb5d1dff188b3e8e2af1"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/artifact-manifest.json",
      "sha256": "576a5bb09eafd3f3321ea15d2041183149cf12d614bbf18f3d071592b943e7ff",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/compliance-report.json",
      "sha256": "f97f376a65a267e0ec4a782feb1ce829e0236edc53618eb05a93904c101632a4",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154700,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/sbom.cdx.json",
      "sha256": "fbccfcb318def159a3179ced9309388e38dd8f66df81206db0791d5035de1198",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.0/SHA256SUMS.txt",
      "sha256": "43bf701ecc5a8d1257172352cd89e6c402a3942cf7b0a3cc550f4bb2b4398bc3",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {
      "features": [
        "AirPlay audio playback on Windows: View-Only AirPlay mode now decodes AAC-ELD and ALAC audio streams straight to your Windows speakers or headphones, sharing the same live volume, mute, and speaker picker controls in the Control Hub.",
        "Auto-silence iPhone speaker on connect: Full Control mode automatically lowers the physical iPhone speaker volume when PC audio starts so you hear crisp sound only from your computer without echo, and restores iPhone volume if you turn PC audio off (configurable in Settings).",
        "Vietnamese typing in Full Control mode: Type full Vietnamese text directly from your Windows keyboard using Reverse-VNI (default) or Reverse-Telex HID input, with smooth Windows IME, UniKey, and EVKey burst handling plus standard editing shortcuts (Select All, Copy, Paste, Cut, Undo, Redo, Arrow keys, Delete, and Tab).",
        "Two-way clipboard sync in Full Control mode: Copy and paste text seamlessly between Windows and your iPhone over CoreDevice Pasteboard with standard Ctrl+C, Ctrl+V, and Ctrl+X shortcuts."
      ],
      "improvements": [
        "Cleaner modular architecture: Refactored 14 large internal modules across the Rust workspace into focused submodules with zero behavioral changes, improving long-term maintainability and testability.",
        "Smarter Wi-Fi pairing guidance: When an iPhone revokes or forgets a saved wireless pairing, the Control Hub now surfaces a clear Vietnamese status card with a one-click Re-pair action instead of stalling on silent retries."
      ],
      "fixes": [
        "Clean recovery after revoking Wi-Fi pairing on iPhone: Fixed an issue where disconnecting or forgetting iDock on iOS prevented Wi-Fi reconnection and broke USB Wi-Fi re-pairing. iDock now verifies saved keys over USB, generates a fresh pairing identity on re-pair, and immediately stops futile background Wi-Fi retries when revoked.",
        "Pre-fader iPhone speaker silencing: Avoided sending hardware Mute signals that silenced both the iPhone and PC audio stream, ensuring Windows audio continues playing at full volume while the phone speaker stays quiet."
      ]
    },
    "vi": {
      "features": [
        "Phát âm thanh AirPlay trên máy tính Windows: Chế độ Chỉ xem (AirPlay) nay giải mã trực tiếp âm thanh AAC-ELD và ALAC ra loa hoặc tai nghe Windows, dùng chung thanh âm lượng, nút tắt tiếng và bộ chọn loa đầu ra trong Control Hub.",
        "Tự động giảm âm loa iPhone khi kết nối: Ở chế độ Điều khiển đầy đủ, iDock tự hạ âm lượng loa vật lý trên iPhone khi phát âm thanh ra PC để tránh tiếng vọng và phát song song hai thiết bị, đồng thời tự khôi phục âm lượng iPhone khi tắt âm thanh PC (có công tắc bật/tắt trong Cài đặt).",
        "Gõ tiếng Việt trực tiếp ở chế độ Điều khiển đầy đủ: Hỗ trợ gõ đủ 134 ký tự tiếng Việt có dấu qua HID với chế độ VNI (mặc định) hoặc Telex, tương thích mượt với UniKey, EVKey và Windows IME kèm đầy đủ phím tắt soạn thảo (Chọn tất cả, Sao chép, Dán, Cắt, Hoàn tác, Làm lại, phím mũi tên, Delete và Tab).",
        "Đồng bộ Clipboard 2 chiều ở chế độ Điều khiển đầy đủ: Sao chép và dán văn bản trực tiếp giữa Windows và iPhone qua dịch vụ Pasteboard của CoreDevice bằng phím tắt Ctrl+C, Ctrl+V và Ctrl+X quen thuộc."
      ],
      "improvements": [
        "Tái cấu trúc mã nguồn gọn gàng, dễ bảo trì: Chia tách 14 module nghiệp vụ lớn trong workspace Rust thành các module chuyên trách rõ ràng, giữ nguyên 100% hành vi và vượt qua toàn bộ 80 bài kiểm thử đơn vị.",
        "Hướng dẫn ghép lại Wi-Fi trực quan hơn: Khi iPhone hủy ghép đôi không dây, Control Hub hiển thị rõ trạng thái tiếng Việt kèm nút Ghép lại 1 chạm thay vì lặp lại kết nối trong vô vọng."
      ],
      "fixes": [
        "Khắc phục lỗi không kết nối lại được Wi-Fi sau khi hủy phiên trên iPhone: Sửa triệt để lỗi khi người dùng xóa ghép đôi trên Apple khiến cả kết nối Wi-Fi lẫn quét ghép lại qua cáp USB bị tắc. iDock nay tự xác thực khóa qua USB, tạo khóa mới sạch khi ghép lại và dừng ngay vòng lặp thử Wi-Fi khi khóa đã bị hủy.",
        "Giữ nguyên âm lượng trên PC khi tắt loa iPhone: Thay vì gửi tín hiệu Mute làm tắt cả hai phía, iDock giảm âm lượng loa iPhone theo cơ chế pre-fader để máy tính vẫn phát âm thanh rõ ràng trong khi điện thoại im lặng."
      ]
    }
  }
};
