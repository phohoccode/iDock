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
    title: 'Chọn chế độ kết nối phù hợp',
    subtitle: 'Mỗi chế độ phục vụ một nhu cầu khác nhau. So sánh nhanh để chọn cách kết nối đúng với iPhone và máy tính của bạn.',
    close: 'Đóng bảng so sánh',
    compare: 'So sánh các chế độ',
    feature: 'Tính năng và điều kiện',
    recommended: 'Khuyên dùng cho iOS 17+',
    scrollHint: 'Vuốt ngang để xem đủ bốn chế độ.',
    detailsTitle: 'Yêu cầu hệ thống, xử lý sự cố và câu hỏi thường gặp',
    downloadLink: 'Xem cần chuẩn bị gì trước khi tải',
    releaseLabel: 'Phiên bản công khai',
    status: { yes: 'Có hỗ trợ', no: 'Chưa hỗ trợ', limited: 'Có điều kiện' },
    modes: {
      coredevice: { title: 'Điều khiển đầy đủ', detail: 'Xem hình siêu nét, nghe loa PC, gõ tiếng Việt và điều khiển chuột phím.' },
      airplay: { title: 'AirPlay — Chỉ xem', detail: 'Chiếu hình và âm thanh qua Wi-Fi, không cần cài đặt trên iPhone.' },
      wda: { title: 'Dành cho iOS 15–16', detail: 'Kết nối qua ứng dụng hỗ trợ đã cài sẵn trên máy iOS cũ.' },
      demo: { title: 'Xem thử không cần máy', detail: 'Mở màn hình mẫu để trải nghiệm thử giao diện trên Windows.' },
    },
    rows: {
      ios: 'Phiên bản iOS', usb: 'Kết nối qua cáp USB', wifi: 'Kết nối qua Wi-Fi', screen: 'Xem màn hình iPhone',
      mouse: 'Điều khiển bằng chuột', keyboard: 'Gõ chữ từ bàn phím', pinch: 'Thu phóng hai ngón',
      clipboard: 'Sao chép và dán hai chiều', files: 'Truyền ảnh gốc & tệp hai chiều', audio: 'Nghe âm thanh trên PC', autoMute: 'Tự giảm loa iPhone',
      developer: 'Chế độ nhà phát triển', setup: 'Cần chuẩn bị', phone: 'Cần iPhone thật',
    },
    values: {
      ios17: 'iOS 17 trở lên', airplayIos: 'iOS 17 trở lên', ios15: 'iOS 15 trở lên', notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi qua USB một lần', configured: 'Cần cài sẵn trên iPhone', sampleScreen: 'Màn hình mẫu', simulated: 'Giả lập',
      vietnameseTyping: 'Gõ tiếng Việt tự nhiên & phím tắt', unicodeTyping: 'Tiếng Việt có dấu', required: 'Bật trong Cài đặt iPhone', wdaDeveloper: 'Từ iOS 16 trở lên',
      appleAndHevc: 'Ứng dụng Apple Devices (miễn phí)', videoDecoder: 'Có sẵn trên Windows', signedRunner: 'Ứng dụng hỗ trợ trên iPhone',
    },
    requirements: [
      { badge: 'Máy tính', title: 'Windows 10 & 11', detail: 'Chạy tốt trên hầu hết laptop và máy bàn Windows 64-bit hiện nay.' },
      { badge: 'Điều khiển USB & Wi-Fi', title: 'Apple Devices & iOS 17+', detail: 'Cài Apple Devices (miễn phí trên Microsoft Store) và bật công tắc điều khiển trên iPhone.' },
      { badge: 'Không cần cài iPhone', title: 'AirPlay qua Wi-Fi', detail: 'Chỉ cần iPhone và máy tính dùng chung một mạng Wi-Fi.' },
      { badge: 'Có sẵn âm thanh', title: 'Mở lên là có tiếng ngay', detail: 'Âm thanh tích hợp sẵn bên trong, không cần cài thêm phần mềm phụ.' },
    ],
    guides: {
      airplay: { badge: 'Chỉ xem · Wi-Fi', steps: [
        { title: 'Bật AirPlay trong iDock', detail: 'Mở iDock và chọn Chỉ xem (AirPlay).' },
        { title: 'Mở Phản chiếu trên iPhone', detail: 'Vuốt Trung tâm điều khiển → Phản chiếu màn hình.' },
        { title: 'Chọn iDock Desktop', detail: 'Chạm iDock Desktop khi chung Wi-Fi để chiếu ngay.' },
      ] },
      coredevice: { badge: 'Điều khiển đầy đủ · USB / Wi-Fi', steps: [
        { title: 'Cắm cáp & chọn Tin cậy', detail: 'Cài Apple Devices trên PC, cắm cáp USB rồi bấm Tin cậy trên iPhone.' },
        { title: 'Bật Chế độ nhà phát triển', detail: 'Vào Cài đặt → Quyền riêng tư & Bảo mật trên iPhone (công tắc cho phép máy tính điều khiển).' },
        { title: 'Kết nối hoặc dùng Wi-Fi', detail: 'Bấm Kết nối để điều khiển ngay, hoặc Ghép đôi một lần để dùng Wi-Fi không dây.' },
      ] },
    },
    highlights: {
      display: 'Hình ảnh siêu nét, màu đen sâu đúng như màn hình iPhone, tự thích nghi theo mạng khi chơi game hay xem phim và xoay ngang 90°.',
      input: 'Bấm, vuốt, thu phóng, gõ tiếng Việt tự nhiên (VNI/Telex) và sao chép dán Ctrl+C/V giữa hai máy.',
      audio: 'Nghe trực tiếp qua loa hoặc tai nghe máy tính. Loa trên iPhone tự nhỏ lại để khỏi vang tiếng hai nơi, và tự có tiếng lại khi bạn đổi tai nghe.',
      handoff: 'Chuyển mượt giữa USB & Wi-Fi — đồng thời xem lưới ảnh 4 cột, xuất ảnh gốc và kéo thả tệp hai chiều vào Thư mục iDock.',
      usb: 'Kết nối qua cáp USB với hình ảnh sắc nét nhất, âm thanh đầy đủ, điều khiển tức thì và truyền tệp tốc độ cao.',
      wifi: 'Điều khiển và truyền ảnh/tệp không dây ổn định qua Wi-Fi sau khi ghép đôi USB một lần.',
    },
    details: [
      { title: 'Máy tính Windows cần gì?', detail: 'iDock chạy trên Windows 10 và Windows 11 (64-bit) ở hầu hết laptop và máy bàn phổ thông. Nếu mở lên mà màn hình bị đen hoặc Windows báo thiếu phần mở rộng xem video, bạn chỉ cần cài thêm tiện ích miễn phí từ Microsoft Store (HEVC Video Extensions hoặc Media Feature Pack cho bản Windows N) rồi khởi động lại máy.', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'Chuẩn bị trên Windows và iPhone', detail: 'Cài ứng dụng Apple Devices (miễn phí chính chủ của Apple trên Microsoft Store) để Windows nhận iPhone qua cáp USB. Để điều khiển bằng chuột phím (iOS 17 trở lên), bạn bấm Tin cậy máy tính khi cắm cáp và bật Chế độ nhà phát triển trên iPhone — đây chỉ là công tắc có sẵn trong Cài đặt iPhone giúp cho phép máy tính điều khiển điện thoại (không cần tài khoản lập trình). Riêng chế độ Chỉ xem AirPlay và Truyền tệp qua cáp USB không bắt buộc bật Chế độ nhà phát triển. Muốn dùng Wi-Fi không dây, chỉ cần bấm Ghép đôi một lần khi đang cắm cáp trên cùng mạng Wi-Fi.', links: [{ label: 'Hướng dẫn bật Chế độ nhà phát triển · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'Điểm nổi bật trên phiên bản mới nhất', detail: 'iDock tự động thích nghi theo độ ổn định mạng và nhu cầu sử dụng (chơi game, xem phim, nhập chữ) để luôn mượt mà và tự phục hồi nếu mạng yếu. Tab Tệp tin mới cho phép xem lưới ảnh 4 cột, xem trước nhanh, xuất ảnh/video gốc 100% không nén và kéo thả tệp hai chiều vào Thư mục iDock qua cả cáp USB lẫn Wi-Fi. Âm thanh được tích hợp sẵn bên trong ứng dụng nên mở lên là nghe được ngay, và bạn có thể bấm Ctrl+Shift+F bất kỳ lúc nào để xem tốc độ hiển thị trực tiếp.' },
      { title: 'Hỗ trợ iOS 15–16 và Dùng thử không cần iPhone', detail: 'Với iPhone chạy iOS 15–16, bạn có thể dùng chế độ tương thích khi máy đã cài sẵn ứng dụng hỗ trợ (hỗ trợ gõ tiếng Việt và sao chép dán, chưa có âm thanh). Nếu muốn xem thử giao diện trước khi cắm iPhone, mở PowerShell và gõ lệnh idock demo.' },
      { title: 'Xử lý nhanh khi gặp sự cố', detail: '1) Máy không nhận iPhone qua USB: thử đổi dây cáp tốt có truyền dữ liệu, mở khóa màn hình iPhone, bấm Tin cậy và kiểm tra đã cài Apple Devices chưa. 2) Có hình nhưng không có tiếng: kiểm tra nút bật âm thanh trong Cài đặt iDock và chọn đúng loa đang nghe trên Windows. 3) Không nối được Wi-Fi: cắm lại cáp USB, mở khóa iPhone và bấm Ghép lại (hai máy cùng mạng Wi-Fi). Bạn luôn có thể mở mục kiểm tra lỗi (Tab Chẩn đoán) ngay trong iDock để tự quét và sửa lỗi chỉ với một bấm.' },
      { title: 'Câu hỏi thường gặp: Chi phí, quyền riêng tư và cảnh báo xanh Windows', detail: 'iDock hoàn toàn miễn phí, mã nguồn mở, không quảng cáo và không cần tạo tài khoản. Toàn bộ hình ảnh, âm thanh và phím bấm chỉ truyền trực tiếp giữa iPhone và máy tính của bạn, không gửi lên mạng. Vì là phần mềm miễn phí độc lập, lần đầu mở Windows có thể hiện bảng xanh bảo vệ máy ("Windows protected your PC") — bạn chỉ cần bấm Thông tin khác (More info) → Vẫn chạy (Run anyway), và luôn tải từ trang GitHub chính thức của iDock.' },
    ],
  },
  en: {
    title: 'Choose the right connection mode',
    subtitle: 'Each mode fits a different setup. Compare what works out of the box for your iPhone and Windows PC.',
    close: 'Close comparison',
    compare: 'Compare modes',
    feature: 'Features and requirements',
    recommended: 'Recommended for iOS 17+',
    scrollHint: 'Scroll sideways to compare all four modes.',
    detailsTitle: 'System requirements, troubleshooting & FAQ',
    downloadLink: 'See what you need before downloading',
    releaseLabel: 'Public release',
    status: { yes: 'Supported', no: 'Not supported', limited: 'Conditional' },
    modes: {
      coredevice: { title: 'Full Control', detail: 'Extra-sharp screen, PC speakers, natural typing & mouse control.' },
      airplay: { title: 'AirPlay — View Only', detail: 'Wireless screen & audio over Wi-Fi, zero phone setup.' },
      wda: { title: 'For iOS 15–16', detail: 'Connects via a companion app installed on older iPhones.' },
      demo: { title: 'Try Without iPhone', detail: 'Preview the app window with a sample screen on Windows.' },
    },
    rows: {
      ios: 'iOS version', usb: 'USB cable', wifi: 'Wi-Fi wireless', screen: 'View iPhone screen',
      mouse: 'Mouse control', keyboard: 'Keyboard typing', pinch: 'Two-finger zoom',
      clipboard: 'Copy & paste text', files: 'Two-way photos & files', audio: 'Play audio on PC', autoMute: 'Auto-lower iPhone speaker',
      developer: 'Developer Mode', setup: 'What you need', phone: 'Physical iPhone needed',
    },
    values: {
      ios17: 'iOS 17 or later', airplayIos: 'iOS 17 or later', ios15: 'iOS 15 or later', notNeeded: 'Not needed',
      pairedUsb: 'Pair once via USB', configured: 'Needs phone setup', sampleScreen: 'Sample screen', simulated: 'Simulated',
      vietnameseTyping: 'Natural typing & shortcuts', unicodeTyping: 'Accented & Unicode text', required: 'Switch on in iPhone', wdaDeveloper: 'From iOS 16',
      appleAndHevc: 'Free Apple Devices app', videoDecoder: 'Built into Windows', signedRunner: 'Companion app on iPhone',
    },
    requirements: [
      { badge: 'PC', title: 'Windows 10 & 11', detail: 'Runs smoothly on almost any modern 64-bit Windows laptop or PC.' },
      { badge: 'USB & Wi-Fi Control', title: 'Apple Devices & iOS 17+', detail: 'Install the free Apple Devices app from Microsoft Store and enable control access on iPhone.' },
      { badge: 'Zero Phone Setup', title: 'AirPlay over Wi-Fi', detail: 'Just connect your iPhone and PC to the same Wi-Fi network.' },
      { badge: 'Audio Built In', title: 'Sound works right away', detail: 'PC audio is built into the app — no extra tools to install.' },
    ],
    guides: {
      airplay: { badge: 'View-Only · Wi-Fi', steps: [
        { title: 'Start AirPlay in iDock', detail: 'Open iDock and select View-Only (AirPlay).' },
        { title: 'Open Screen Mirroring', detail: 'Open iPhone Control Center → Screen Mirroring.' },
        { title: 'Pick iDock Desktop', detail: 'Tap iDock Desktop on the same Wi-Fi to mirror right away.' },
      ] },
      coredevice: { badge: 'Full Control · USB / Wi-Fi', steps: [
        { title: 'Plug in USB & tap Trust', detail: 'Install Apple Devices on PC, plug in your cable, and tap Trust on iPhone.' },
        { title: 'Enable Developer Mode', detail: 'Settings → Privacy & Security on iPhone (simple toggle allowing PC control).' },
        { title: 'Connect or Pair Wi-Fi', detail: 'Click Connect to control now, or Pair once for wireless Wi-Fi.' },
      ] },
    },
    highlights: {
      display: 'Extra-sharp text, true deep blacks like your iPhone screen, real-time network adaptation for games or video, and 90° rotation.',
      input: 'Click, swipe, pinch-zoom, type Vietnamese/Unicode naturally, and copy-paste Ctrl+C/V both ways.',
      audio: 'Listen right on PC speakers or headphones. Your iPhone speaker lowers automatically to stop echo, and sound resumes on its own if you switch headphones.',
      handoff: 'Switch smoothly between USB & Wi-Fi — plus browse a 4-column photo grid, export original media, and drag-and-drop files into your iDock folder.',
      usb: 'Extra-sharp wired video, built-in PC audio, instant mouse & keyboard control, and fast file transfers.',
      wifi: 'Steady wireless control and photo/file transfers over Wi-Fi after one-time USB pairing.',
    },
    details: [
      { title: 'What Windows PC do you need?', detail: 'iDock works on Windows 10 and Windows 11 (64-bit) on almost any modern laptop or desktop. If your screen looks black or Windows mentions a missing video add-on, simply install the free HEVC Video Extensions or Media Feature Pack (for Windows N editions) from the Microsoft Store and restart.', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'Setting up Windows and iPhone', detail: 'Install Apple Devices (Apple’s free official app on Microsoft Store) so Windows recognizes your iPhone over USB. For mouse and keyboard control on iOS 17 or later, tap Trust on your iPhone and turn on Developer Mode — it’s just a built-in iPhone switch that lets your PC control the screen (no developer account needed). AirPlay View-Only and USB file transfer work without turning on Developer Mode. To go wireless, click Pair once while connected via USB on the same Wi-Fi.', links: [{ label: 'Enabling Developer Mode · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'Highlights in the latest release', detail: 'iDock adapts automatically to network conditions and what you are doing (gaming, watching video, or typing) to stay smooth and recover from weak Wi-Fi automatically. The built-in Files tab adds a 4-column photo grid, instant previews, uncompressed original photo & video export, and drag-and-drop file sharing into a dedicated iDock folder over both USB and Wi-Fi. PC sound is built directly into the app out of the box, and Ctrl+Shift+F shows live speed anytime.' },
      { title: 'Older iOS 15–16 mode and offline demo', detail: 'For iOS 15–16, Compatibility Mode connects via a companion app on your iPhone with typing and two-way copy-paste (without PC audio). Want to preview iDock without plugging in a phone? Open PowerShell and run idock demo.' },
      { title: 'Quick troubleshooting', detail: '1) iPhone not detected over USB: try a data-capable cable, unlock your phone, tap Trust, and confirm Apple Devices is installed. 2) Video works but no sound: check the audio switch in iDock Settings and select the active Windows speaker. 3) Wi-Fi won’t connect: plug in USB, unlock your phone, and click Re-pair on the same Wi-Fi network. You can always open the built-in health check (Diagnostics tab) inside iDock to scan and fix common issues in one click.' },
      { title: 'FAQ: Pricing, privacy, and Windows notice', detail: 'iDock is 100% free and open source with no ads, accounts, or subscriptions. Your screen, audio, and clicks stay strictly between your iPhone and PC — nothing is uploaded to the cloud. If Windows shows a blue "Windows protected your PC" pop-up on first launch, click More info → Run anyway, and always download from iDock’s official GitHub Releases page.' },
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
