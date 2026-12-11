import type { Locale } from '@/i18n/types';

import { repository } from './release-data';

const modeIds = ['coredevice', 'airplay', 'wda', 'demo'] as const;

const cells = {
  ios: ['ios17', 'airplayIos', 'ios15', 'notNeeded'],
  usb: ['yes', 'no', 'yes', 'no'],
  wifi: ['pairedUsb', 'yes', 'configured', 'no'],
  screen: ['yes', 'yes', 'yes', 'sampleScreen'],
  mouse: ['yes', 'no', 'yes', 'simulated'],
  keyboard: ['basicTyping', 'no', 'unicodeTyping', 'simulated'],
  pinch: ['yes', 'no', 'yes', 'simulated'],
  clipboard: ['no', 'no', 'yes', 'no'],
  audio: ['yes', 'no', 'no', 'no'],
  autoMute: ['no', 'no', 'no', 'no'],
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
  basicTyping: 'limited',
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
    title: 'Chọn chế độ phù hợp với bạn',
    subtitle: 'So sánh các chế độ kết nối để tìm trải nghiệm phù hợp với iPhone và máy tính của bạn.',
    close: 'Đóng bảng so sánh',
    compare: 'So sánh các chế độ',
    feature: 'Tính năng và yêu cầu',
    recommended: 'Khuyên dùng nếu máy đáp ứng',
    scrollHint: 'Vuốt ngang để xem đủ bốn chế độ.',
    detailsTitle: 'Yêu cầu hệ thống và thông tin kỹ thuật',
    downloadLink: 'Xem yêu cầu của từng chế độ',
    releaseLabel: 'Bản tải công khai',
    status: { yes: 'Có hỗ trợ', no: 'Không hỗ trợ', limited: 'Có điều kiện hoặc giới hạn' },
    modes: {
      coredevice: { title: 'Điều khiển đầy đủ', detail: 'Dùng iPhone ngay trên máy tính.' },
      airplay: { title: 'AirPlay — Chỉ xem', detail: 'Chiếu màn hình qua Wi-Fi.' },
      wda: { title: 'Chế độ tương thích', detail: 'Dùng khi máy chưa đáp ứng yêu cầu điều khiển đầy đủ.' },
      demo: { title: 'Trải nghiệm thử', detail: 'Khám phá iDock mà không cần iPhone.' },
    },
    rows: {
      ios: 'Phiên bản iOS', usb: 'Kết nối USB', wifi: 'Kết nối Wi-Fi', screen: 'Xem màn hình',
      mouse: 'Điều khiển bằng chuột', keyboard: 'Nhập bằng bàn phím', pinch: 'Thu phóng hai ngón',
      clipboard: 'Sao chép và dán văn bản', audio: 'Phát âm thanh trên PC', autoMute: 'Tự động tắt loa iPhone',
      developer: 'Chế độ nhà phát triển', setup: 'Cài đặt bổ sung', phone: 'Cần iPhone thật',
    },
    values: {
      ios17: 'iOS 17+', airplayIos: 'iOS 17+ theo hướng dẫn', ios15: 'iOS 15+', notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi qua USB trước', configured: 'Cần cấu hình', sampleScreen: 'Màn hình mẫu', simulated: 'Mô phỏng',
      basicTyping: 'Ký tự cơ bản', unicodeTyping: 'Gõ tiếng Việt có dấu', required: 'Cần', wdaDeveloper: 'Từ iOS 16',
      appleAndHevc: 'Driver Apple và bộ giải mã video', videoDecoder: 'Bộ giải mã nếu thiếu', signedRunner: 'Ứng dụng điều khiển đã ký',
    },
    requirements: [
      { badge: 'Máy tính', title: 'Windows 10 hoặc 11 x64', detail: 'Dùng GPU và driver hỗ trợ DirectX 12 hoặc Vulkan.' },
      { badge: 'Khi dùng USB', title: 'Apple Devices', detail: 'Cài để Windows nhận iPhone và ghép đôi Wi-Fi lần đầu ở chế độ điều khiển đầy đủ.' },
      { badge: 'Điều khiển đầy đủ', title: 'iOS 17 trở lên', detail: 'Bật Chế độ nhà phát triển trên iPhone.' },
      { badge: 'Khi thiếu bộ giải mã', title: 'Bộ giải mã video của Windows', detail: 'Điều khiển đầy đủ cần HEVC. AirPlay cần H.264 hoặc HEVC tùy luồng.' },
    ],
    guides: {
      airplay: { badge: 'Cùng mạng Wi-Fi', steps: [
        { title: 'Mở AirPlay trong iDock', detail: 'Chọn Chỉ xem (AirPlay) trong ứng dụng Windows.' },
        { title: 'Mở Phản chiếu màn hình', detail: 'Trên iPhone, mở Trung tâm điều khiển rồi chọn Phản chiếu màn hình.' },
        { title: 'Chọn iDock Desktop', detail: 'Kết nối iPhone và PC vào cùng mạng Wi-Fi.' },
      ] },
      coredevice: { badge: 'USB hoặc Wi-Fi', steps: [
        { title: 'Cắm cáp và chọn Tin cậy', detail: 'Sau khi Windows nhận iPhone, bật Chế độ nhà phát triển trong Cài đặt. iDock có thể giúp hiện tùy chọn này.' },
        { title: 'Bấm Kết nối', detail: 'Mở cửa sổ iPhone tương tác để dùng chuột và bàn phím.' },
        { title: 'Ghép đôi nếu muốn dùng Wi-Fi', detail: 'Ghép đôi khi còn cắm USB, sau đó dùng iPhone và PC trên cùng mạng Wi-Fi.' },
      ] },
    },
    highlights: {
      display: 'Xem màn hình iPhone trong cửa sổ nổi và xoay 90° khi cần. Để chỉ xem, dùng AirPlay qua Wi-Fi mà không cần bật Chế độ nhà phát triển.',
      input: 'Dùng chuột để chạm, vuốt, thu phóng và điều khiển các nút trên iPhone. Chế độ tương thích hỗ trợ nhập tiếng Việt có dấu và sao chép văn bản giữa hai thiết bị.',
      audio: 'Ở chế độ điều khiển đầy đủ, nghe âm thanh iPhone qua loa hoặc tai nghe Windows. Bạn có thể chỉnh âm lượng, tắt tiếng hoặc chọn thiết bị phát trên PC.',
      handoff: 'Ghép đôi một lần qua USB để dùng Wi-Fi. iDock có thể tự chuyển kết nối giữa cáp và Wi-Fi khi cả hai đường kết nối đã sẵn sàng.',
      usb: 'Xem và điều khiển iPhone qua cáp USB.', wifi: 'Điều khiển qua Wi-Fi sau khi ghép đôi bằng USB.',
    },
    details: [
      { title: 'Windows, GPU và giải mã hình ảnh', detail: 'iDock dùng GPU hỗ trợ DirectX 12 hoặc Vulkan để hiển thị. Điều khiển đầy đủ dùng Windows Media Foundation để giải mã HEVC. Nếu Windows thiếu bộ giải mã, cài HEVC Video Extensions. AirPlay dùng H.264 hoặc HEVC tùy luồng. Với Windows N thiếu Media Foundation, cài Media Feature Pack rồi khởi động lại. Đường giải mã D3D11/DXVA giảm số lần sao chép khi GPU và driver hỗ trợ. Khung hình vẫn đi qua bộ đệm trung gian.', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'Cáp USB và iPhone', detail: 'Apple Devices cung cấp driver và dịch vụ kết nối USB. Điều khiển đầy đủ dùng CoreDevice và điều khiển gốc (Native HID) trên iOS 17 trở lên. Bật Chế độ nhà phát triển, chọn Tin cậy và ghép đôi qua USB một lần nếu muốn dùng Wi-Fi. AirPlay chỉ cần hai thiết bị cùng mạng. iOS 17 trở lên là phạm vi được mô tả trong hướng dẫn bản phát hành.', links: [{ label: 'Chế độ nhà phát triển · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'Âm thanh và thiết bị phát', detail: 'Chế độ điều khiển đầy đủ phát âm thanh iPhone qua thiết bị đầu ra của Windows. Yêu cầu bộ giải mã có thể khác nhau giữa các cách kết nối; xem ghi chú của bản phát hành mới nhất để biết thay đổi cụ thể.' },
      { title: 'Chế độ tương thích và trải nghiệm thử', detail: 'Chế độ tương thích dùng WebDriverAgent (WDA) đã ký trên iPhone và luồng MJPEG để hiển thị. Qua USB cần driver Apple. Qua Wi-Fi cần WDA đã chạy và địa chỉ kết nối phù hợp. Chế độ này giải mã JPEG tích hợp, hỗ trợ nhập Unicode và đồng bộ văn bản hai chiều. Trải nghiệm thử qua idock demo dùng màn hình và đầu vào mô phỏng trên PC.' },
      { title: 'Bản tải iDock', detail: 'Trang tải xuống hiển thị các gói và ghi chú đi kèm bản phát hành công khai mới nhất. Một số thành phần Windows có thể cần cài riêng tùy chế độ sử dụng.' },
    ],
  },
  en: {
    title: 'Choose the mode that suits you',
    subtitle: 'Compare connection modes to find the right experience for your iPhone and PC.',
    close: 'Close comparison',
    compare: 'Compare modes',
    feature: 'Features and requirements',
    recommended: 'Recommended if your devices qualify',
    scrollHint: 'Scroll sideways to compare all four modes.',
    detailsTitle: 'System requirements and technical details',
    downloadLink: 'See requirements by mode',
    releaseLabel: 'Public download',
    status: { yes: 'Supported', no: 'Unavailable', limited: 'Conditional or limited' },
    modes: {
      coredevice: { title: 'Full control', detail: 'Use your iPhone from your PC.' },
      airplay: { title: 'AirPlay — View only', detail: 'Mirror your screen over Wi-Fi.' },
      wda: { title: 'Compatibility mode', detail: 'For devices that fall short of full-control requirements.' },
      demo: { title: 'Try it out', detail: 'Explore iDock without an iPhone.' },
    },
    rows: {
      ios: 'iOS version', usb: 'USB connection', wifi: 'Wi-Fi connection', screen: 'View the screen',
      mouse: 'Mouse control', keyboard: 'Keyboard input', pinch: 'Two-finger zoom',
      clipboard: 'Copy and paste text', audio: 'Play audio on PC', autoMute: 'Automatically mute iPhone speaker',
      developer: 'Developer Mode', setup: 'Additional setup', phone: 'Physical iPhone needed',
    },
    values: {
      ios17: 'iOS 17+', airplayIos: 'iOS 17+ documented', ios15: 'iOS 15+', notNeeded: 'Not needed',
      pairedUsb: 'Pair over USB first', configured: 'Requires setup', sampleScreen: 'Sample screen', simulated: 'Simulated',
      basicTyping: 'Basic characters', unicodeTyping: 'Accented and non-Latin text', required: 'Required', wdaDeveloper: 'From iOS 16',
      appleAndHevc: 'Apple driver and video decoder', videoDecoder: 'Video decoder if missing', signedRunner: 'Signed control app',
    },
    requirements: [
      { badge: 'PC', title: 'Windows 10 or 11 x64', detail: 'Use a GPU and driver that support DirectX 12 or Vulkan.' },
      { badge: 'For USB', title: 'Apple Devices', detail: 'Install it for Windows to recognize the iPhone and pair it for full control over Wi-Fi.' },
      { badge: 'For full control', title: 'iOS 17 or later', detail: 'Enable Developer Mode on the iPhone.' },
      { badge: 'If a decoder is missing', title: 'Windows video decoders', detail: 'Full control needs HEVC. AirPlay uses H.264 or HEVC, depending on the stream.' },
    ],
    guides: {
      airplay: { badge: 'Same Wi-Fi network', steps: [
        { title: 'Open AirPlay in iDock', detail: 'Select View-Only (AirPlay) in the Windows app.' },
        { title: 'Open Screen Mirroring', detail: 'On the iPhone, open Control Center and tap Screen Mirroring.' },
        { title: 'Choose iDock Desktop', detail: 'Connect the iPhone and PC to the same Wi-Fi network.' },
      ] },
      coredevice: { badge: 'USB or Wi-Fi', steps: [
        { title: 'Plug in USB and tap Trust', detail: 'Once Windows recognizes the iPhone, enable Developer Mode in Settings. iDock can help reveal the option.' },
        { title: 'Click Connect', detail: 'Open the interactive iPhone window and use your mouse and keyboard.' },
        { title: 'Pair once for optional Wi-Fi', detail: 'Pair while USB is connected, then use the iPhone and PC on the same Wi-Fi network.' },
      ] },
    },
    highlights: {
      display: 'Mirror your iPhone in a floating window and rotate it 90° when needed. Use AirPlay over Wi-Fi for screen viewing without enabling Developer Mode.',
      input: 'Click, swipe, zoom, and use the iPhone buttons from your PC. Compatibility mode supports Unicode typing and two-way text copy and paste.',
      audio: 'In full-control mode, listen through Windows speakers or headphones. Adjust volume, mute, or pick a PC output device.',
      handoff: 'Pair once over USB for Wi-Fi control. iDock can switch between the cable and Wi-Fi when both connections are ready.',
      usb: 'View and control your iPhone over USB.', wifi: 'Control your iPhone over Wi-Fi after USB pairing.',
    },
    details: [
      { title: 'Windows, GPU, and video decoding', detail: 'iDock needs a GPU that supports DirectX 12 or Vulkan. Full control uses Windows Media Foundation to decode HEVC. Install HEVC Video Extensions if Windows lacks a decoder. AirPlay uses H.264 or HEVC, depending on the stream. On Windows N without Media Foundation, install the Media Feature Pack and restart. D3D11/DXVA reduces copies on supported GPUs and drivers. Frames still pass through a staging buffer.', links: [{ label: 'Media Feature Pack · Microsoft', href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023' }] },
      { title: 'USB and iPhone setup', detail: 'Apple Devices provides the USB driver and connection service. Full control uses CoreDevice and native HID on iOS 17 or later. Enable Developer Mode and trust the PC. Pair over USB once to use full control over Wi-Fi. AirPlay uses the local network and the release guide describes iOS 17 or later.', links: [{ label: 'Developer Mode · Apple', href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/' }] },
      { title: 'Audio and playback devices', detail: 'Full control plays iPhone audio through a Windows output device. Decoder requirements can vary between connection modes; see the latest release notes for version-specific changes.' },
      { title: 'Compatibility mode and demo', detail: 'Compatibility mode uses a signed WebDriverAgent (WDA) runner on the iPhone and an MJPEG screen stream. USB uses the Apple driver. Wi-Fi requires a running WDA instance and a configured connection address. This mode uses a built-in JPEG decoder and supports Unicode typing and two-way text clipboard sync. The idock demo command uses a sample screen and simulated input on your PC.' },
      { title: 'iDock downloads', detail: 'The download section lists packages included in the latest public release. Some Windows components may need to be installed separately, depending on the mode you use.' },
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
