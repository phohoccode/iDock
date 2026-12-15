import type { Locale } from '@/i18n/types';

import { repository } from './release-data';

const modeIds = ['coredevice', 'airplay', 'wda', 'demo'] as const;

const cells = {
  ios: ['ios17', 'airplayIos', 'ios15', 'notNeeded'],
  usb: ['yes', 'no', 'yes', 'no'],
  wifi: ['pairedUsb', 'yes', 'configured', 'no'],
  screen: ['yes', 'yes', 'yes', 'sampleScreen'],
  mouse: ['yes', 'no', 'yes', 'simulated'],
  keyboard: ['vietnameseTyping', 'no', 'unicodeTyping', 'simulated'],
  pinch: ['yes', 'no', 'yes', 'simulated'],
  clipboard: ['yes', 'no', 'yes', 'no'],
  files: ['yes', 'no', 'no', 'no'],
  audio: ['yes', 'yes', 'no', 'no'],
  autoMute: ['yes', 'no', 'no', 'no'],
  developer: ['required', 'notNeeded', 'wdaDeveloper', 'notNeeded'],
  setup: ['appleAndHevc', 'videoDecoder', 'signedRunner', 'notNeeded'],
  phone: ['required', 'required', 'required', 'notNeeded'],
} as const;

type Mode = (typeof modeIds)[number];
type Row = keyof typeof cells;
type Cell = (typeof cells)[Row][number];
type Status = 'yes' | 'no' | 'limited';
type Feature = { title: string; detail: string };
type Detail = Feature & { links?: { label: string; href: string }[] };

const cellStatus: Partial<Record<Cell, Status>> = {
  yes: 'yes',
  no: 'no',
  pairedUsb: 'limited',
  configured: 'limited',
  sampleScreen: 'limited',
  simulated: 'limited',
  vietnameseTyping: 'yes',
  wdaDeveloper: 'limited',
  videoDecoder: 'limited',
};

interface Copy {
  title: string;
  subtitle: string;
  close: string;
  compare: string;
  feature: string;
  recommended: string;
  scrollHint: string;
  detailsTitle: string;
  downloadLink: string;
  releaseLabel: string;
  status: Record<Status, string>;
  modes: Record<Mode, Feature>;
  rows: Record<Row, string>;
  values: Record<Exclude<Cell, 'yes' | 'no'>, string>;
  requirements: (Feature & { badge: string })[];
  guides: Record<'airplay' | 'coredevice', { badge: string; steps: Feature[] }>;
  highlights: Record<'display' | 'input' | 'audio' | 'handoff' | 'usb' | 'wifi', string>;
  details: Detail[];
}

const copy: Record<Locale, Copy> = {
  vi: {
    title: 'Chọn cách kết nối phù hợp với bạn',
    subtitle: 'So sánh nhanh 4 chế độ để chọn cách bắt đầu đơn giản nhất cho iPhone và máy tính của bạn.',
    close: 'Đóng bảng so sánh',
    compare: 'So sánh các chế độ',
    feature: 'Tính năng & điều kiện',
    recommended: 'Khuyên dùng cho iOS 17+',
    scrollHint: 'Vuốt ngang để xem đủ bốn chế độ.',
    detailsTitle: 'Yêu cầu hệ thống, xử lý sự cố & câu hỏi thường gặp',
    downloadLink: 'Xem cần chuẩn bị gì trước khi tải',
    releaseLabel: 'Phiên bản mới nhất',
    status: { yes: 'Có sẵn', no: 'Không hỗ trợ', limited: 'Có điều kiện' },
    modes: {
      coredevice: {
        title: 'Điều khiển đầy đủ',
        detail: 'Xem sắc nét, điều khiển chuột phím, nghe loa PC và truyền ảnh, tệp hai chiều.',
      },
      airplay: {
        title: 'AirPlay — Chỉ xem',
        detail: 'Chiếu màn hình và âm thanh qua Wi-Fi ngay lập tức, không cần cài gì trên iPhone.',
      },
      wda: {
        title: 'Hỗ trợ iOS 15–16',
        detail: 'Dành cho iPhone đời cũ hơn thông qua ứng dụng hỗ trợ đi kèm.',
      },
      demo: {
        title: 'Dùng thử không cần iPhone',
        detail: 'Mở màn hình mẫu ngay trên Windows để xem trước giao diện iDock.',
      },
    },
    rows: {
      ios: 'Phiên bản iOS',
      usb: 'Kết nối qua cáp USB',
      wifi: 'Kết nối không dây Wi-Fi',
      screen: 'Xem màn hình iPhone',
      mouse: 'Điều khiển bằng chuột',
      keyboard: 'Gõ chữ bằng bàn phím PC',
      pinch: 'Thu phóng hai ngón',
      clipboard: 'Sao chép & dán hai chiều',
      files: 'Chuyển ảnh gốc & tệp hai chiều',
      audio: 'Nghe âm thanh qua loa PC',
      autoMute: 'Tự giảm loa iPhone tránh vọng',
      developer: 'Chế độ nhà phát triển',
      setup: 'Cần chuẩn bị',
      phone: 'Cần iPhone thật',
    },
    values: {
      ios17: 'iOS 17 trở lên',
      airplayIos: 'iOS 17 trở lên',
      ios15: 'iOS 15 trở lên',
      notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi USB một lần',
      configured: 'Cần cài sẵn trên iPhone',
      sampleScreen: 'Màn hình mẫu',
      simulated: 'Mô phỏng',
      vietnameseTyping: 'Gõ tiếng Việt tự nhiên & phím tắt',
      unicodeTyping: 'Gõ tiếng Việt có dấu',
      required: 'Bật công tắc trong Cài đặt iPhone',
      wdaDeveloper: 'Từ iOS 16 trở lên',
      appleAndHevc: 'Ứng dụng Apple Devices (miễn phí)',
      videoDecoder: 'Có sẵn trên Windows',
      signedRunner: 'Ứng dụng hỗ trợ trên iPhone',
    },
    requirements: [
      {
        badge: 'Máy tính · Đã kiểm thử',
        title: 'Windows 10 & 11 (64-bit)',
        detail: 'Cần card đồ họa hỗ trợ DirectX 12 hoặc Vulkan (hầu hết laptop/PC đời mới). Bản Windows N cần Media Feature Pack; một số máy cần HEVC Video Extensions.',
      },
      {
        badge: 'iPhone · Khuyên dùng',
        title: 'iOS 17 trở lên',
        detail: 'Hỗ trợ đầy đủ chiếu màn hình, điều khiển chuột phím, âm thanh PC và chuyển ảnh/tệp. iOS 15–16 dùng Chế độ tương thích (chưa hỗ trợ âm thanh PC).',
      },
      {
        badge: 'Kết nối & Quyền',
        title: 'Apple Devices & Chế độ nhà phát triển',
        detail: 'Cài Apple Devices miễn phí từ Microsoft Store cho cáp USB. Chỉ cần bật Chế độ nhà phát triển khi điều khiển chuột phím — AirPlay và truyền tệp USB không cần bật.',
      },
      {
        badge: 'Âm thanh có sẵn',
        title: 'Nhúng sẵn trong bản phát hành',
        detail: 'Các bản tải về chính thức trên GitHub đã tích hợp sẵn bộ giải mã âm thanh iPhone, mở lên là nghe được qua loa Windows mà không cần cài thêm tiện ích ngoài.',
      },
    ],
    guides: {
      airplay: {
        badge: 'Chỉ xem · Không cần cáp',
        steps: [
          { title: 'Mở AirPlay trong iDock', detail: 'Khởi động iDock trên Windows rồi chọn chế độ Chỉ xem (AirPlay).' },
          { title: 'Bật Phản chiếu màn hình', detail: 'Vuốt mở Trung tâm điều khiển trên iPhone và chạm Phản chiếu màn hình.' },
          { title: 'Chọn iDock Desktop', detail: 'Chạm iDock Desktop khi chung Wi-Fi để chiếu ngay hình ảnh kèm âm thanh.' },
        ],
      },
      coredevice: {
        badge: 'Điều khiển đầy đủ · USB & Wi-Fi',
        steps: [
          { title: 'Cắm cáp & bấm Tin cậy', detail: 'Cài Apple Devices từ Microsoft Store, cắm cáp USB rồi bấm Tin cậy trên iPhone.' },
          { title: 'Bật Chế độ nhà phát triển', detail: 'Vào Cài đặt → Quyền riêng tư & Bảo mật trên iPhone để bật công tắc cho phép máy tính điều khiển.' },
          { title: 'Kết nối hoặc chuyển sang Wi-Fi', detail: 'Bấm Kết nối để điều khiển ngay, hoặc ghép đôi một lần để dùng không dây về sau.' },
        ],
      },
    },
    highlights: {
      display: 'Chữ sắc nét, màu đen sâu đúng chuẩn màn hình iPhone. Tự giữ độ mượt khi bạn xem phim, chơi game hay xoay ngang 90°.',
      input: 'Bấm, vuốt, thu phóng bằng chuột; gõ tiếng Việt tự nhiên (VNI/Telex) và sao chép dán Ctrl+C/V qua lại giữa hai máy.',
      audio: 'Nghe trực tiếp qua loa hoặc tai nghe Windows. Loa iPhone tự nhỏ lại để khỏi vọng tiếng và tự có tiếng lại khi bạn đổi tai nghe.',
      handoff: 'Chuyển nhanh giữa USB và Wi-Fi; xem lưới ảnh 4 cột, lưu ảnh gốc 100% không giảm chất lượng và kéo thả tệp vào Thư mục iDock.',
      usb: 'Kết nối qua cáp cho hình ảnh sắc nét nhất, điều khiển tức thì, âm thanh đồng bộ và sao lưu ảnh tốc độ cao.',
      wifi: 'Dùng không dây gọn gàng qua Wi-Fi cho cả điều khiển màn hình lẫn truyền ảnh, tệp sau một lần ghép đôi qua cáp.',
    },
    details: [
      {
        title: 'Máy tính Windows cần chuẩn bị gì?',
        detail: 'iDock hoạt động mượt mà trên hầu hết laptop và máy bàn Windows 10 & 11 (64-bit). Nếu lần đầu mở lên mà khung chiếu bị đen hoặc Windows báo thiếu tiện ích phát video, bạn chỉ cần cài miễn phí HEVC Video Extensions (hoặc Media Feature Pack đối với bản Windows N) trên Microsoft Store rồi mở lại máy.',
        links: [
          {
            label: 'Tải Media Feature Pack · Microsoft',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023',
          },
        ],
      },
      {
        title: 'Thiết lập nhanh trên Windows và iPhone',
        detail: 'Hãy cài ứng dụng Apple Devices (miễn phí, chính chủ Apple trên Microsoft Store) để Windows nhận iPhone ổn định. Khi muốn điều khiển bằng chuột phím trên iOS 17 trở lên, bạn bấm Tin cậy trên iPhone và bật công tắc Chế độ nhà phát triển trong phần Cài đặt — đây là công tắc có sẵn của Apple cho phép máy tính tương tác với màn hình, hoàn toàn không cần tài khoản lập trình. Nếu bạn chỉ cần chiếu qua AirPlay hoặc chép tệp qua cáp USB thì không bắt buộc bật mục này. Để dùng Wi-Fi không dây, chỉ cần ghép đôi một lần khi đang cắm cáp trên cùng mạng Wi-Fi.',
        links: [
          {
            label: 'Hướng dẫn bật Chế độ nhà phát triển · Apple',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/',
          },
        ],
      },
      {
        title: 'Điểm khác biệt nổi bật của iDock',
        detail: 'Khác với các công cụ chỉ chiếu màn hình hoặc bắt cài thêm bộ giải mã rời, iDock tích hợp sẵn âm thanh bên trong, tự thích nghi theo chất lượng mạng để hạn chế đứng hình, và đi kèm sẵn Tab Tệp tin giúp xem lưới ảnh 4 cột, xuất ảnh/video gốc 100% không nén cùng Thư mục iDock kéo thả hai chiều qua cả USB lẫn Wi-Fi. Trong lúc dùng, bạn có thể nhấn Ctrl+Shift+F bất kỳ lúc nào để xem tốc độ hiển thị thực tế.',
      },
      {
        title: 'Hỗ trợ iOS 15–16 và chế độ xem thử',
        detail: 'Với iPhone đang dùng iOS 15–16, chế độ tương thích hỗ trợ xem màn hình, điều khiển, gõ tiếng Việt và sao chép dán qua ứng dụng đi kèm trên iPhone (chưa hỗ trợ âm thanh PC). Nếu muốn trải nghiệm thử giao diện trước khi cắm iPhone, bạn chỉ cần mở PowerShell và gõ idock demo.',
      },
      {
        title: 'Xử lý nhanh 3 tình huống thường gặp',
        detail: '1) Máy chưa nhận iPhone qua USB: đổi sang cáp có truyền dữ liệu, mở khóa iPhone, bấm Tin cậy và đảm bảo đã cài Apple Devices. 2) Có hình nhưng chưa có tiếng: kiểm tra công tắc âm thanh trong Tab Cài đặt và chọn đúng loa đang dùng trên Windows. 3) Chưa kết nối được Wi-Fi: cắm lại cáp USB, mở khóa iPhone và bấm Ghép lại khi hai máy dùng chung mạng Wi-Fi. Bạn cũng có thể mở Tab Kiểm tra trong iDock để tự quét và sửa nhanh lỗi tường lửa chỉ bằng một cú bấm.',
      },
      {
        title: 'Chi phí, quyền riêng tư và cảnh báo xanh Windows',
        detail: 'iDock miễn phí trọn đời, mã nguồn mở, không quảng cáo và không yêu cầu tạo tài khoản. Mọi hình ảnh, âm thanh, thao tác và tệp tin chỉ truyền trực tiếp giữa iPhone và máy tính của bạn, không bao giờ gửi lên máy chủ bên ngoài. Vì là phần mềm miễn phí độc lập, lần đầu mở Windows có thể hiện bảng xanh "Windows protected your PC" — bạn chỉ cần bấm Thông tin khác (More info) → Vẫn chạy (Run anyway), và luôn tải trực tiếp từ trang GitHub chính thức của iDock.',
      },
    ],
  },
  en: {
    title: 'Choose the right way to connect',
    subtitle: 'Compare all four modes at a glance and pick the easiest setup for your iPhone and Windows PC.',
    close: 'Close comparison',
    compare: 'Compare modes',
    feature: 'Features & setup',
    recommended: 'Recommended for iOS 17+',
    scrollHint: 'Scroll sideways to compare all four modes.',
    detailsTitle: 'System requirements, troubleshooting & FAQ',
    downloadLink: 'See what you need before downloading',
    releaseLabel: 'Latest release',
    status: { yes: 'Included', no: 'Not available', limited: 'With setup' },
    modes: {
      coredevice: {
        title: 'Full Control',
        detail: 'Sharp screen, mouse & keyboard control, PC audio, and two-way photos & files.',
      },
      airplay: {
        title: 'AirPlay — View Only',
        detail: 'Instant wireless screen & sound over Wi-Fi with zero setup on your iPhone.',
      },
      wda: {
        title: 'For iOS 15–16',
        detail: 'Supports older iPhones through a companion app installed on your phone.',
      },
      demo: {
        title: 'Try Without iPhone',
        detail: 'Preview the iDock desktop window right on Windows with a sample screen.',
      },
    },
    rows: {
      ios: 'iOS version',
      usb: 'USB cable connection',
      wifi: 'Wireless Wi-Fi',
      screen: 'View iPhone screen',
      mouse: 'Mouse control',
      keyboard: 'PC keyboard typing',
      pinch: 'Two-finger zoom',
      clipboard: 'Two-way copy & paste',
      files: 'Original photos & files',
      audio: 'Play audio on PC speakers',
      autoMute: 'Auto-lower iPhone speaker',
      developer: 'Developer Mode',
      setup: 'What you need',
      phone: 'Physical iPhone needed',
    },
    values: {
      ios17: 'iOS 17 or later',
      airplayIos: 'iOS 17 or later',
      ios15: 'iOS 15 or later',
      notNeeded: 'Not needed',
      pairedUsb: 'Pair once over USB',
      configured: 'Requires phone setup',
      sampleScreen: 'Sample screen',
      simulated: 'Simulated',
      vietnameseTyping: 'Natural typing & shortcuts',
      unicodeTyping: 'International & accented text',
      required: 'Simple switch in iPhone Settings',
      wdaDeveloper: 'From iOS 16 onward',
      appleAndHevc: 'Free Apple Devices app',
      videoDecoder: 'Built into Windows',
      signedRunner: 'Companion app on iPhone',
    },
    requirements: [
      {
        badge: 'PC · Tested',
        title: 'Windows 10 & 11 (64-bit x64)',
        detail: 'Requires DirectX 12 or Vulkan graphics (standard on modern PCs). Windows N needs Media Feature Pack; some systems need HEVC Video Extensions.',
      },
      {
        badge: 'iPhone · Recommended',
        title: 'iOS 17 or later',
        detail: 'Supports full control, PC audio, and photo/file transfer. iOS 15–16 uses Compatibility Mode via a companion app (without PC audio).',
      },
      {
        badge: 'Driver & Permissions',
        title: 'Apple Devices & Developer Mode',
        detail: 'Install Apple’s free Apple Devices app from Microsoft Store for USB. Developer Mode is required only for mouse/keyboard control — AirPlay and USB file transfer work without it.',
      },
      {
        badge: 'Audio Built In',
        title: 'Bundled in official releases',
        detail: 'Official GitHub packages include the built-in iPhone audio decoder so PC speaker playback works immediately without extra downloads.',
      },
    ],
    guides: {
      airplay: {
        badge: 'View-Only · No Cable',
        steps: [
          { title: 'Start AirPlay in iDock', detail: 'Open iDock on Windows and choose View-Only (AirPlay).' },
          { title: 'Open Screen Mirroring', detail: 'Swipe open Control Center on your iPhone and tap Screen Mirroring.' },
          { title: 'Tap iDock Desktop', detail: 'Pick iDock Desktop on the same Wi-Fi to mirror video and sound instantly.' },
        ],
      },
      coredevice: {
        badge: 'Full Control · USB & Wi-Fi',
        steps: [
          { title: 'Plug in USB & tap Trust', detail: 'Install Apple Devices from Microsoft Store, connect your cable, and tap Trust on iPhone.' },
          { title: 'Turn on Developer Mode', detail: 'Go to Settings → Privacy & Security on iPhone and toggle the built-in switch allowing PC control.' },
          { title: 'Connect or switch to Wi-Fi', detail: 'Click Connect to start right away, or pair once to go completely wireless.' },
        ],
      },
    },
    highlights: {
      display: 'Crisp text and deep true blacks just like your iPhone screen. Adapts smoothly for movies, games, and 90° rotation.',
      input: 'Click, swipe, and zoom with your mouse; type naturally in Vietnamese or English and copy-paste Ctrl+C/V both ways.',
      audio: 'Listen directly on your PC speakers or headphones. Your iPhone speaker lowers automatically to stop echo and resumes if you swap headsets.',
      handoff: 'Switch freely between USB and Wi-Fi — browse a 4-column photo grid, save 100% original photos uncompressed, and drop files into your iDock folder.',
      usb: 'Wired connection with the sharpest picture, instant control, synced PC sound, and fast photo backups.',
      wifi: 'Clutter-free wireless control and photo/file transfers over Wi-Fi after one quick USB pairing.',
    },
    details: [
      {
        title: 'What Windows PC do you need?',
        detail: 'iDock runs smoothly on almost any modern Windows 10 or Windows 11 (64-bit) laptop or desktop. If the mirror screen appears black on first launch or Windows mentions a missing video add-on, install the free HEVC Video Extensions (or Media Feature Pack on Windows N editions) from the Microsoft Store and restart.',
        links: [
          {
            label: 'Media Feature Pack · Microsoft',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023',
          },
        ],
      },
      {
        title: 'Quick setup on Windows and iPhone',
        detail: 'Install Apple Devices (Apple’s free official app on Microsoft Store) so Windows recognizes your iPhone reliably. For mouse and keyboard control on iOS 17 or later, tap Trust on your iPhone and enable Developer Mode in Settings — it is simply Apple’s built-in toggle allowing PC interaction, with no developer account required. AirPlay View-Only and USB file transfer work without turning it on. To go wireless, pair once while plugged in over USB on the same Wi-Fi network.',
        links: [
          {
            label: 'Enabling Developer Mode · Apple',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/',
          },
        ],
      },
      {
        title: 'What makes iDock different',
        detail: 'Unlike view-only tools or apps that make you install extra audio add-ons, iDock includes PC sound out of the box, adapts automatically to keep Wi-Fi smooth, and ships with a built-in Files tab featuring a 4-column photo grid, 100% original uncompressed exports, and a dedicated iDock folder for two-way drag-and-drop over USB or Wi-Fi. Press Ctrl+Shift+F anytime while mirroring to check live speed.',
      },
      {
        title: 'iOS 15–16 support and offline preview',
        detail: 'For iPhones running iOS 15–16, Compatibility Mode provides screen viewing, mouse control, accented typing, and two-way copy-paste through a companion app on your phone (without PC audio). Want to preview the interface before plugging in an iPhone? Open PowerShell and run idock demo.',
      },
      {
        title: 'Quick fixes for 3 common hiccups',
        detail: '1) iPhone not showing over USB: try a data-capable cable, unlock your phone, tap Trust, and make sure Apple Devices is installed. 2) Video works but no sound: check the audio switch in Settings and pick your active Windows speaker. 3) Wi-Fi won’t connect: plug in USB, unlock your phone, and click Re-pair on the same Wi-Fi network. You can also open the Diagnostics tab inside iDock to scan and fix firewall issues in one click.',
      },
      {
        title: 'Pricing, privacy & the Windows blue notice',
        detail: 'iDock is free forever and open source — no ads, no accounts, and no subscriptions. Your screen, sound, clicks, and files travel strictly between your iPhone and your PC, never through external servers. Because iDock is an independent free app, Windows may show a blue "Windows protected your PC" prompt on first launch — simply click More info → Run anyway, and always download from iDock’s official GitHub Releases page.',
      },
    ],
  },
};

export function getCompatibility(locale: Locale) {
  const { modes, guides, rows, values, ...ui } = copy[locale];

  return {
    ...ui,
    releaseUrl: repository.releasesUrl,
    modeCopy: modes,
    modes: modeIds.map((id) => ({ id, ...modes[id] })),
    guides: (['airplay', 'coredevice'] as const).map((id) => ({ id, ...modes[id], ...guides[id] })),
    rows: (Object.keys(cells) as Row[]).map((id) => ({
      id,
      label: rows[id],
      cells: cells[id].map((value) => ({
        status: cellStatus[value],
        text: value === 'yes' || value === 'no' ? undefined : values[value],
      })),
    })),
  };
}

export type Compatibility = ReturnType<typeof getCompatibility>;
