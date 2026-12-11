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
      coredevice: { title: 'Điều khiển đầy đủ', detail: 'Xem màn hình, nghe âm thanh, gõ tiếng Việt, đồng bộ clipboard và điều khiển bằng chuột, bàn phím.' },
      airplay: { title: 'AirPlay — Chỉ xem', detail: 'Chiếu màn hình kèm âm thanh qua Wi-Fi, không cần cài đặt trên iPhone.' },
      wda: { title: 'Chế độ tương thích', detail: 'Dùng cho iOS 15–16 với ứng dụng WebDriverAgent đã ký trên iPhone.' },
      demo: { title: 'Trải nghiệm thử', detail: 'Mở cửa sổ mô phỏng qua PowerShell, không cần iPhone.' },
    },
    rows: {
      ios: 'Phiên bản iOS', usb: 'Kết nối qua cáp USB', wifi: 'Kết nối qua Wi-Fi', screen: 'Xem màn hình iPhone',
      mouse: 'Điều khiển bằng chuột', keyboard: 'Nhập chữ từ bàn phím', pinch: 'Thu phóng hai ngón',
      clipboard: 'Đồng bộ sao chép và dán', audio: 'Nghe âm thanh trên PC', autoMute: 'Tự động tắt loa iPhone',
      developer: 'Chế độ nhà phát triển', setup: 'Thành phần cần chuẩn bị', phone: 'Cần iPhone thật',
    },
    values: {
      ios17: 'iOS 17 trở lên', airplayIos: 'iOS 17+ (theo hướng dẫn)', ios15: 'iOS 15 trở lên', notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi qua USB một lần', configured: 'Cần cấu hình sẵn', sampleScreen: 'Màn hình mô phỏng', simulated: 'Mô phỏng',
      vietnameseTyping: 'Tiếng Việt (VNI/Telex) & phím tắt', unicodeTyping: 'Tiếng Việt có dấu & IME', required: 'Bắt buộc', wdaDeveloper: 'Từ iOS 16 trở lên',
      appleAndHevc: 'Apple Devices và bộ giải mã HEVC', videoDecoder: 'Bộ giải mã video nếu Windows thiếu', signedRunner: 'Ứng dụng WDA đã ký trên iPhone',
    },
    requirements: [
      { badge: 'Bắt buộc · PC', title: 'Windows 10 hoặc 11 (64-bit)', detail: 'Cần GPU hỗ trợ DirectX 12 hoặc Vulkan. Không cần cài Rust, Xcode hay công cụ lập trình.' },
      { badge: 'Khi điều khiển', title: 'Apple Devices & iOS 17+', detail: 'Cài Apple Devices từ Microsoft Store để kết nối USB và ghép đôi Wi-Fi. Bật Chế độ nhà phát triển trên iPhone.' },
      { badge: 'Không cần cài đặt iPhone', title: 'AirPlay Chỉ xem qua Wi-Fi', detail: 'Chỉ cần iPhone và máy tính dùng chung mạng Wi-Fi. Không cần cáp USB hay Chế độ nhà phát triển.' },
      { badge: 'Tích hợp & tùy chọn', title: 'Bộ giải mã trên Windows', detail: 'Bản v0.4.0 đã tích hợp sẵn giải mã âm thanh cho cả Điều khiển đầy đủ lẫn AirPlay. Chỉ cần cài thêm HEVC Video Extensions nếu Windows thiếu (hoặc Media Feature Pack trên Windows N).' },
    ],
    guides: {
      airplay: { badge: 'Chỉ xem · Cùng mạng Wi-Fi', steps: [
        { title: 'Mở chế độ AirPlay trong iDock', detail: 'Mở iDock trên Windows và bấm Chỉ xem (AirPlay). Không cần cắm cáp hay bật cài đặt nhà phát triển.' },
        { title: 'Mở Phản chiếu màn hình trên iPhone', detail: 'Vuốt mở Trung tâm điều khiển trên iPhone, chạm vào Phản chiếu màn hình.' },
        { title: 'Chọn iDock Desktop để bắt đầu', detail: 'Chạm iDock Desktop khi iPhone và PC cùng mạng Wi-Fi. Nếu chưa thấy tên này, mở tab Chẩn đoán để cấp quyền tường lửa.' },
      ] },
      coredevice: { badge: 'Điều khiển đầy đủ · USB hoặc Wi-Fi', steps: [
        { title: 'Cắm cáp USB và chọn Tin cậy', detail: 'Cài Apple Devices trên Windows rồi cắm cáp USB. Mở khóa iPhone và bấm Tin cậy máy tính này khi hộp thoại hiện lên.' },
        { title: 'Bật Chế độ nhà phát triển một lần', detail: 'Vào Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển. Nếu mục này bị ẩn, bấm Hiện mục bị ẩn ngay trong iDock. Lần đầu cần Internet để tải Developer Disk Image.' },
        { title: 'Bấm Kết nối (hoặc Ghép đôi Wi-Fi)', detail: 'Bấm Kết nối để mở màn hình iPhone và điều khiển bằng chuột, bàn phím. Nếu muốn dùng không dây sau này, bấm Ghép đôi khi cáp vẫn đang cắm.' },
      ] },
    },
    highlights: {
      display: 'Hiển thị màn hình iPhone rõ nét trong cửa sổ nổi trên Windows, hỗ trợ xoay ngang 90° chỉ với một lần bấm. Nếu chỉ cần xem màn hình, bạn có thể dùng AirPlay qua Wi-Fi mà không cần thiết lập trên iPhone.',
      input: 'Nhấp chuột để chạm, giữ và kéo để vuốt, cuộn trang, thu phóng hai ngón, bấm nút cạnh viền, gõ tiếng Việt có dấu (VNI/Telex, tương thích UniKey/EVKey/IME) và sao chép/dán hai chiều (Ctrl+C/V/X) ngay ở chế độ Điều khiển đầy đủ.',
      audio: 'Nghe âm thanh iPhone trực tiếp qua loa hoặc tai nghe Windows ở cả Điều khiển đầy đủ lẫn AirPlay, tự động giảm âm loa iPhone để tránh tiếng vọng, chỉnh âm lượng, tắt tiếng và đổi loa đầu ra ngay trong ứng dụng.',
      handoff: 'Sau khi ghép đôi một lần qua cáp USB, bạn có thể kết nối qua Wi-Fi trên cùng mạng nội bộ. Khi cả hai đường kết nối cùng sẵn sàng, iDock hỗ trợ chuyển đổi giữa cáp USB và Wi-Fi.',
      usb: 'Kết nối ổn định qua cáp USB với đầy đủ hình ảnh, âm thanh và điều khiển.',
      wifi: 'Điều khiển không dây qua Wi-Fi sau khi đã ghép đôi một lần bằng cáp USB.',
    },
    details: [
      { title: 'Yêu cầu Windows, đồ họa và bộ giải mã video', detail: 'iDock cần Windows 10 hoặc 11 (64-bit) cùng GPU hỗ trợ DirectX 12 hoặc Vulkan. Chế độ Điều khiển đầy đủ giải mã video HEVC bằng Windows Media Foundation; nếu Windows báo thiếu bộ giải mã, hãy cài HEVC Video Extensions từ Microsoft Store. AirPlay dùng H.264 hoặc HEVC tùy luồng. Trên bản Windows N bị lược bỏ đa phương tiện, hãy cài Media Feature Pack rồi khởi động lại máy. Khi GPU và driver hỗ trợ, D3D11/DXVA giảm sao chép dữ liệu để nhẹ CPU hơn (khung hình vẫn đi qua bộ đệm trung gian và có thể chuyển sang giải mã phần mềm khi cần).', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'Điều kiện kết nối USB, Wi-Fi và iPhone', detail: 'Apple Devices (hoặc iTunes) cung cấp driver USB và dịch vụ kết nối cho Windows. Chế độ Điều khiển đầy đủ dành cho iOS 17 trở lên, yêu cầu bật Chế độ nhà phát triển và chọn Tin cậy máy tính. Lần đầu kết nối sau khi khởi động lại iPhone cần mạng Internet một lúc để iDock tải và gắn Developer Disk Image từ Apple. Để dùng Wi-Fi không dây, bạn chỉ cần ghép đôi một lần khi đang cắm cáp USB trên cùng mạng Wi-Fi.', links: [{ label: 'Hướng dẫn Chế độ nhà phát triển · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'Âm thanh trên PC, tự giảm âm loa iPhone và gõ tiếng Việt (v0.4.0)', detail: 'Bản tải v0.4.0 tích hợp sẵn bộ giải mã âm thanh AAC-ELD và ALAC cho cả chế độ Điều khiển đầy đủ lẫn Chỉ xem (AirPlay), với FFmpeg ngoài làm phương án dự phòng khi tự build không nhúng bộ giải mã. Ở chế độ Điều khiển đầy đủ, iDock tự giảm âm lượng loa vật lý trên iPhone khi phát âm thanh ra PC để tránh tiếng vọng (có thể bật/tắt trong Cài đặt), hỗ trợ gõ đủ 134 ký tự tiếng Việt (VNI/Telex, tương thích UniKey/EVKey/IME) và đồng bộ sao chép/dán hai chiều qua CoreDevice Pasteboard.' },
      { title: 'Chế độ tương thích (WDA) và Trải nghiệm thử', detail: 'Chế độ tương thích dùng ứng dụng WebDriverAgent (WDA) đã ký trên iPhone (iOS 15–16 trở lên), hỗ trợ nhập tiếng Việt có dấu và sao chép/dán văn bản hai chiều giữa PC và iPhone, nhưng không phát âm thanh. Trải nghiệm thử không cần iPhone thật bằng lệnh idock demo trong PowerShell với màn hình và thao tác mô phỏng.' },
      { title: 'Xử lý nhanh các sự cố thường gặp', detail: '1) Không nhận iPhone qua USB: kiểm tra cáp dữ liệu, mở khóa iPhone, chọn Tin cậy và đảm bảo đã cài Apple Devices. 2) Có hình nhưng không có tiếng: kiểm tra nút bật âm thanh và mức âm lượng trong Cài đặt iDock, chọn đúng loa Windows. 3) Không thấy iPhone qua Wi-Fi hoặc đã xóa ghép đôi trên iPhone: cắm cáp USB, mở khóa iPhone và bấm Ghép lại trong iDock (đảm bảo hai máy cùng mạng Wi-Fi). Luôn có thể bấm tab Chẩn đoán trong iDock (hoặc chạy idock doctor) để kiểm tra và sửa lỗi tự động.' },
      { title: 'Câu hỏi thường gặp: Chi phí, quyền riêng tư và cảnh báo SmartScreen', detail: 'iDock miễn phí 100%, mã nguồn mở theo giấy phép MIT / Apache-2.0, không quảng cáo và không tài khoản. Mọi dữ liệu hình ảnh, âm thanh và thao tác chỉ truyền cục bộ trên máy bạn; khi xuất báo cáo chẩn đoán, mã thiết bị và IP nội bộ được ẩn tự động. Do bản phát hành chưa ký chữ ký số thương mại, Windows SmartScreen có thể hiện cảnh báo nhà phát hành chưa xác định — hãy tải trực tiếp từ GitHub Releases chính thức và đối chiếu mã SHA-256 ở mục Tải về để xác minh tệp nguyên vẹn.' },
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
      coredevice: { title: 'Full control', detail: 'View your screen, hear audio, type Vietnamese/Unicode, sync clipboard, and control with mouse and keyboard.' },
      airplay: { title: 'AirPlay — View only', detail: 'Mirror screen and audio wirelessly over Wi-Fi with no iPhone setup.' },
      wda: { title: 'Compatibility mode', detail: 'For iOS 15–16 using a signed WebDriverAgent app on your iPhone.' },
      demo: { title: 'Try it out', detail: 'Launch a simulated iPhone window in PowerShell without a phone.' },
    },
    rows: {
      ios: 'iOS version', usb: 'USB cable', wifi: 'Wi-Fi wireless', screen: 'View iPhone screen',
      mouse: 'Mouse control', keyboard: 'Keyboard typing', pinch: 'Two-finger zoom',
      clipboard: 'Copy & paste text', audio: 'Play audio on PC', autoMute: 'Auto-mute iPhone speaker',
      developer: 'Developer Mode', setup: 'What you need', phone: 'Physical iPhone needed',
    },
    values: {
      ios17: 'iOS 17 or later', airplayIos: 'iOS 17+ (per release guide)', ios15: 'iOS 15 or later', notNeeded: 'Not needed',
      pairedUsb: 'Pair once via USB', configured: 'Needs WDA setup', sampleScreen: 'Simulated screen', simulated: 'Simulated',
      vietnameseTyping: 'Vietnamese (VNI/Telex) & shortcuts', unicodeTyping: 'Accented & Unicode text', required: 'Required', wdaDeveloper: 'From iOS 16',
      appleAndHevc: 'Apple Devices & HEVC decoder', videoDecoder: 'Video decoder if missing', signedRunner: 'Signed WDA app on iPhone',
    },
    requirements: [
      { badge: 'Required · PC', title: 'Windows 10 or 11 (64-bit)', detail: 'Needs a DirectX 12 or Vulkan graphics card. No Rust, Xcode, or developer tools required.' },
      { badge: 'For Full Control', title: 'Apple Devices & iOS 17+', detail: 'Install Apple Devices from Microsoft Store for USB detection and Wi-Fi pairing. Enable Developer Mode on iPhone.' },
      { badge: 'Zero Phone Setup', title: 'AirPlay View-Only on Wi-Fi', detail: 'Just connect your iPhone and PC to the same Wi-Fi network. No USB cable or Developer Mode needed.' },
      { badge: 'Built-In & Optional', title: 'Windows video codecs', detail: 'PC audio decoding for both Full Control and AirPlay is built into v0.4.0. Only add HEVC Video Extensions from Microsoft Store if Windows lacks it (or Media Feature Pack on Windows N).' },
    ],
    guides: {
      airplay: { badge: 'View-only · Same Wi-Fi network', steps: [
        { title: 'Start AirPlay in iDock', detail: 'Open iDock on Windows and click View-Only (AirPlay). No USB cable or Developer Mode needed.' },
        { title: 'Open Screen Mirroring on iPhone', detail: 'Swipe open Control Center on your iPhone and tap Screen Mirroring.' },
        { title: 'Select iDock Desktop', detail: 'Tap iDock Desktop while both devices share Wi-Fi. If it does not appear, open Diagnostics in iDock to allow Windows Firewall access.' },
      ] },
      coredevice: { badge: 'Full control · USB or Wi-Fi', steps: [
        { title: 'Plug in USB and tap Trust', detail: 'Install Apple Devices on Windows, then connect your USB cable. Unlock your iPhone and tap Trust This Computer.' },
        { title: 'Enable Developer Mode once', detail: 'Go to Settings → Privacy & Security → Developer Mode. If hidden, click Reveal hidden option in iDock. Internet is needed once to fetch Apple’s Developer Disk Image.' },
        { title: 'Click Connect (or Pair for Wi-Fi)', detail: 'Click Connect to open the iPhone window and use mouse and keyboard. To go wireless later, click Pair while USB is still plugged in.' },
      ] },
    },
    highlights: {
      display: 'View your iPhone screen clearly in a floating Windows window and rotate 90° anytime. Want to watch without changing any phone settings? Use AirPlay over Wi-Fi.',
      input: 'Click to tap, drag to swipe, scroll pages, zoom with two fingers, press side buttons, type Vietnamese (VNI/Telex with UniKey/EVKey/IME), and copy/paste two-way (Ctrl+C/V/X) directly in Full Control mode.',
      audio: 'Listen to iPhone audio through your Windows speakers or headphones in both Full Control and AirPlay modes, with automatic iPhone speaker silencing to prevent echo plus live volume, mute, and speaker switching.',
      handoff: 'After pairing once over USB, you can connect wirelessly on the same Wi-Fi network. When both links are ready, iDock can switch between USB and Wi-Fi.',
      usb: 'Stable wired connection with screen mirroring, PC audio, and mouse/keyboard control.',
      wifi: 'Wireless control over Wi-Fi after a one-time USB pairing step.',
    },
    details: [
      { title: 'Windows, graphics, and video decoding', detail: 'iDock requires Windows 10 or 11 (64-bit) with a DirectX 12 or Vulkan GPU. Full Control decodes HEVC video through Windows Media Foundation; install HEVC Video Extensions from Microsoft Store if your PC lacks it. AirPlay uses H.264 or HEVC depending on the stream. On Windows N editions missing media components, install the Media Feature Pack and restart. When supported by your GPU and driver, D3D11/DXVA reduces memory copies to keep CPU usage low (frames still pass through a staging buffer, with software decode fallback if needed).', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'USB cable, Wi-Fi pairing, and iPhone setup', detail: 'Apple Devices (or iTunes) provides the Windows USB driver and connection service. Full Control supports iOS 17 or later and requires Developer Mode plus trusting the computer. First-time setup after an iPhone reboot needs brief Internet access so iDock can download and mount Apple’s Developer Disk Image. For wireless control, pair once while USB is connected on the same Wi-Fi network.', links: [{ label: 'Enabling Developer Mode · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'PC audio, auto-silencing, and Vietnamese typing (v0.4.0)', detail: 'The v0.4.0 release includes embedded AAC-ELD and ALAC audio decoding for both Full Control and AirPlay View-Only modes, with external FFmpeg as a fallback for custom source builds. In Full Control mode, iDock automatically lowers the physical iPhone speaker volume when PC audio starts so you hear sound cleanly without echo (toggleable in Settings), supports full Vietnamese typing (VNI/Telex, compatible with UniKey/EVKey/IME), and syncs text clipboard two-way over CoreDevice Pasteboard.' },
      { title: 'Compatibility mode (WDA) and offline demo', detail: 'Compatibility mode connects to a signed WebDriverAgent (WDA) app on iOS 15+ over USB or Wi-Fi. It provides Unicode/accented typing and two-way text clipboard sync, without PC audio. To preview iDock without an iPhone, run idock demo in PowerShell for a simulated 60fps window.' },
      { title: 'Quick troubleshooting', detail: '1) iPhone not detected over USB: check your data cable, unlock the phone, tap Trust, and confirm Apple Devices is installed. 2) Video works but no sound: verify the audio switch and volume in iDock Settings and select the right Windows output device. 3) Wi-Fi won’t connect or pairing was revoked on iPhone: plug in USB, unlock your phone, and click Re-pair in iDock while sharing the same Wi-Fi network. You can always open the Diagnostics tab (or run idock doctor) to scan and fix common issues.' },
      { title: 'FAQ: Pricing, privacy, and Windows SmartScreen', detail: 'iDock is 100% free and open source (MIT / Apache-2.0) with no ads, accounts, or subscriptions. Everything stays local between your iPhone and PC — diagnostic exports automatically redact device IDs and local IP addresses. Because iDock binaries are not commercially code-signed yet, Windows SmartScreen may show an Unknown Publisher notice; download only from official GitHub Releases and verify the SHA-256 hash in the Download section.' },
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
