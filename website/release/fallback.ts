import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 479227443,
  "tag": "v0.4.1",
  "version": "0.4.1",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.4.1",
  "date": "2026-12-12T06:39:08Z",
  "name": "iDock v0.4.1 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.4.1-windows-x64-portable.zip",
      "size": 11148716,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/iDock-v0.4.1-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "c9ff8a6583edf58b16e4f908b41c977f5099a3d81b3c1a83cb6f2c3fdae04c01"
    },
    "installer": {
      "name": "iDock-v0.4.1-windows-x64-setup.exe",
      "size": 9491036,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/iDock-v0.4.1-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "312bc9cff6d84d90f99454714333edac5fe6ff0c93a45368340f52fa94fd0b51"
    },
    "exe": {
      "name": "idock-v0.4.1-windows-x64.exe",
      "size": 23828480,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/idock-v0.4.1-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "ef2771049c0ba9ff3c262735f5632c6a372cf40676722dd7d0fd39a51be209c9"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/artifact-manifest.json",
      "sha256": "a214cfb9f501af4e2eeffad67cbc04fd042ac1af22f3424ae9723e1da51bdb79",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/compliance-report.json",
      "sha256": "898e3087bba114b775928bb8657b6c9f56510f22921bf98e746829f529590358",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154700,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/sbom.cdx.json",
      "sha256": "71bacb1cda23a45b49bb623bf8163b2298389cb318ccba581f14b5deceb2e615",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.4.1/SHA256SUMS.txt",
      "sha256": "e9d2dc0c3c3f9f153763136638ef62a21ce462a3b24f6c983537c8a7ba10c662",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {
      "performance": [
        "True 60 FPS USB mirroring without pacing stalls: Removed timer-quantized frame holding in the floating iPhone render loop so incoming 60 FPS CoreDevice frames render immediately with zero artificial frame drops across every streaming profile.",
        "Zero-repack NV12 video path: Hardware-decoded NV12 frames whose row stride is already 256-byte aligned now upload straight to the GPU without intermediate row-by-row CPU copying, reducing per-frame memory bandwidth on Retina displays.",
        "Tear-free DWM SmoothMailbox presentation: Switched the High Quality profile to SmoothMailbox with bounded queue latency so Windows desktop composition stays silky smooth at 60 FPS without FIFO swapchain backpressure.",
        "Audio-video pipeline smoothness: Raised Windows MMCSS thread priority dynamically for playback threads, reused scratch buffers in the audio resampler and jitter buffer, and decoupled GUI telemetry refreshes from high-frequency video presentation."
      ],
      "improvements": [
        "Adaptive drift correction and glitch-free audio: Replaced hard sample jumps with smooth Cubic Catmull-Rom fractional resampling in the WASAPI audio output and added soft crossfade recovery on underruns for clean, pop-free sound.",
        "Automatic WASAPI device recovery: Audio playback now detects Windows speaker unplugs, default-device switches, and driver resets, automatically rebuilding the audio stream for both Full Control and AirPlay modes without restarting the session."
      ],
      "fixes": [
        "Fixed sluggish frame rate on wired USB connections: Resolved an issue where Windows 15.6 ms timer quantization combined with frame pacing delayed video frames and dropped USB mirroring from 60 FPS down to roughly 25 to 30 FPS under the High Quality profile.",
        "Stabilized CoreDevice and AirPlay audio streams: Improved RTP jitter absorption, stale-packet draining, and output health monitoring so prolonged mirroring sessions stay synchronized without crackling or silent stalls."
      ]
    },
    "vi": {
      "performance": [
        "Chiếu màn hình qua cáp USB mượt chuẩn 60 FPS: Loại bỏ cơ chế giữ khung hình bị ảnh hưởng bởi độ phân giải hẹn giờ của Windows trong vòng lặp hiển thị, giúp khung hình 60 FPS từ CoreDevice lên màn hình tức thì ở mọi cấu hình chất lượng mà không bị rớt khung hình nhân tạo.",
        "Đường truyền NV12 giảm sao chép CPU: Các khung hình NV12 giải mã phần cứng có độ rộng hàng chia hết cho 256 byte nay nạp thẳng lên GPU mà không cần sao chép lại từng dòng trên CPU, giảm rõ rệt băng thông bộ nhớ ở độ phân giải Retina.",
        "Hiển thị SmoothMailbox mượt không xé hình: Chuyển cấu hình Chất lượng cao sang chế độ SmoothMailbox phối hợp cùng Windows DWM để giữ tốc độ 60 FPS ổn định, tránh hiện tượng nghẽn hàng đợi khung hình của FIFO.",
        "Tối ưu đường ống hình và tiếng: Nâng ưu tiên luồng phát âm thanh động qua Windows MMCSS, tái sử dụng bộ nhớ đệm trong bộ lấy mẫu lại và bộ đệm chống rung, đồng thời tách nhịp cập nhật giao diện khỏi nhịp dựng hình tốc độ cao."
      ],
      "improvements": [
        "Bù trôi đồng bộ mượt và chống tiếng lách tách: Nâng cấp đầu ra âm thanh WASAPI bằng bộ lấy mẫu lại nội suy mượt kết hợp chuyển tiếp mềm khi thiếu gói, giúp âm thanh liên tục và không bị bụp tiếng.",
        "Tự phục hồi loa Windows khi rút cắm thiết bị: Đường phát âm thanh tự nhận biết khi đổi loa mặc định, rút tai nghe hoặc driver âm thanh khởi động lại để tự nối lại luồng tiếng ở cả chế độ Điều khiển đầy đủ lẫn AirPlay mà không cần kết nối lại iPhone."
      ],
      "fixes": [
        "Khắc phục lỗi tụt FPS và giật lag khi cắm cáp USB: Xử lý triệt để nguyên nhân khiến độ trễ hẹn giờ 15.6 ms của Windows cộng hưởng với cơ chế giữ khung làm tụt tốc độ chiếu qua cáp từ 60 FPS xuống khoảng 25 đến 30 FPS ở chế độ Chất lượng cao.",
        "Ổn định âm thanh CoreDevice và AirPlay khi dùng lâu: Cải thiện khả năng hấp thụ rung mạng RTP, xả gói cũ và theo dõi sức khỏe đầu ra giúp phiên chiếu kéo dài vẫn giữ đồng bộ hình tiếng ổn định, hạn chế rè hoặc mất tiếng."
      ]
    }
  }
};
