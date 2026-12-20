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
  phone: ['phoneNeeded', 'phoneNeeded', 'phoneNeeded', 'notNeeded'],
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
    title: 'Thiết bị của tôi có dùng được không?',
    subtitle: 'So sánh các cách dùng iDock và xem cách xử lý khi gặp sự cố.',
    close: 'Đóng bảng so sánh',
    compare: 'So sánh các chế độ',
    feature: 'Tính năng và yêu cầu',
    recommended: 'Khuyên dùng cho iOS 17+',
    scrollHint: 'Vuốt ngang để xem đủ bốn chế độ.',
    detailsTitle: 'Xem cách xử lý sự cố',
    downloadLink: 'Xem cần chuẩn bị gì trước khi tải',
    releaseLabel: 'Phiên bản mới nhất',
    status: { yes: 'Có sẵn', no: 'Không hỗ trợ', limited: 'Có điều kiện' },
    modes: {
      coredevice: {
        title: 'Điều khiển đầy đủ',
        detail: 'Dùng chuột và bàn phím, nghe qua loa máy tính và chuyển ảnh, tệp.',
      },
      airplay: {
        title: 'AirPlay',
        detail: 'Xem màn hình và nghe âm thanh qua Wi-Fi. Bạn vẫn thao tác trên iPhone.',
      },
      wda: {
        title: 'Hỗ trợ iOS 15–16',
        detail: 'Cần ứng dụng hỗ trợ trên iPhone. Không phát âm thanh qua máy tính.',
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
      keyboard: 'Gõ bằng bàn phím máy tính',
      pinch: 'Thu phóng hai ngón',
      clipboard: 'Sao chép và dán hai chiều',
      files: 'Lưu ảnh gốc và chuyển tệp hai chiều',
      audio: 'Nghe qua máy tính',
      autoMute: 'Tự giảm loa iPhone tránh vọng',
      developer: 'Chế độ nhà phát triển',
      setup: 'Cần chuẩn bị',
      phone: 'Cần iPhone thật',
    },
    values: {
      ios17: 'iOS 17 trở lên',
      airplayIos: 'iOS 17 trở lên',
      ios15: 'iOS 15 và 16',
      phoneNeeded: 'Cần iPhone',
      notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi USB một lần',
      configured: 'Cần cài sẵn trên iPhone',
      sampleScreen: 'Màn hình mẫu',
      simulated: 'Mô phỏng',
      vietnameseTyping: 'Gõ tiếng Việt tự nhiên & phím tắt',
      unicodeTyping: 'Gõ tiếng Việt có dấu',
      required: 'Cần bật để điều khiển',
      wdaDeveloper: 'Từ iOS 16 trở lên',
      appleAndHevc: 'Apple Devices để kết nối qua cáp',
      videoDecoder: 'Có thể cần thêm tiện ích phát video',
      signedRunner: 'Ứng dụng hỗ trợ trên iPhone',
    },
    requirements: [
      {
        badge: 'Máy tính',
        title: 'Windows 10 hoặc 11, 64 bit (x64)',
        detail: 'Máy cần hỗ trợ đồ họa DirectX 12 hoặc Vulkan. Windows N cần Media Feature Pack để phát hình và tiếng.',
      },
      {
        badge: 'iPhone',
        title: 'iOS 17 trở lên',
        detail: 'Điều khiển cần Chế độ nhà phát triển. iOS 15–16 cần ứng dụng hỗ trợ và không phát tiếng trên máy tính.',
      },
      {
        badge: 'Kết nối',
        title: 'Cáp USB hoặc Wi-Fi',
        detail: 'Apple Devices giúp máy tính nhận iPhone qua cáp. Chép tệp qua cáp và dùng AirPlay không cần bật Chế độ nhà phát triển.',
      },
      {
        badge: 'Hình và tiếng',
        title: 'Loa hoặc tai nghe',
        detail: 'Chọn loa trong Cài đặt. Một số máy cần thêm HEVC Video Extensions để phát video từ iPhone.',
      },
    ],
    guides: {
      airplay: {
        badge: 'AirPlay để xem và nghe',
        steps: [
          { title: 'Mở AirPlay trong iDock', detail: 'Cho hai thiết bị dùng chung Wi-Fi. Mở iDock và chọn AirPlay, không cần cắm cáp.' },
          { title: 'Mở Phản chiếu màn hình', detail: 'Trên iPhone, mở Trung tâm điều khiển rồi chạm Phản chiếu màn hình.' },
          { title: 'Chọn iDock Desktop', detail: 'Chạm iDock Desktop để xem và nghe trên máy tính. Bạn vẫn điều khiển trực tiếp trên iPhone.' },
        ],
      },
      coredevice: {
        badge: 'Điều khiển qua USB hoặc Wi-Fi',
        steps: [
          { title: 'Chuẩn bị máy tính', detail: 'Cài iDock trên Windows và tải Apple Devices từ Microsoft Store để máy tính nhận iPhone.' },
          { title: 'Kết nối iPhone', detail: 'Cắm cáp, mở khóa iPhone và chọn Tin cậy nếu đây là máy tính của bạn.' },
          { title: 'Chọn iPhone trong iDock', detail: 'Để điều khiển, bật Chế độ nhà phát triển theo hướng dẫn. Muốn dùng Wi-Fi, hãy ghép đôi trước khi rút cáp.' },
        ],
      },
    },
    highlights: {
      display: 'Xem màn hình iPhone theo chiều ngang hoặc dọc.',
      input: 'Dùng chuột để chạm, vuốt và thu phóng. Gõ tiếng Việt bằng Telex hoặc VNI.',
      audio: 'Nghe qua loa hoặc tai nghe. Khi chọn Mặc định hệ thống, iDock đổi theo đầu ra âm thanh của Windows.',
      handoff: 'Chuyển giữa cáp và Wi-Fi sau khi ghép đôi.',
      usb: 'Dùng cáp để điều khiển iPhone, lưu ảnh hoặc chuyển tài liệu.',
      wifi: 'Ghép đôi bằng cáp trước khi kết nối không dây.',
    },
    details: [
      {
        title: 'Máy tính không nhận iPhone',
        detail: 'Dùng cáp truyền dữ liệu và mở khóa iPhone. Cài Apple Devices để Windows nhận iPhone, rồi chọn Tin cậy trên iPhone nếu bạn tin tưởng máy tính này.',
        links: [
          {
            label: 'Tải Apple Devices từ Microsoft Store',
            href: 'https://apps.microsoft.com/detail/9np83lwlpz9k'
          }
        ]
      },
      {
        title: 'Không thấy iPhone qua Wi-Fi',
        detail: 'Kết nối hai thiết bị vào cùng mạng Wi-Fi. Cắm cáp để ghép đôi lần đầu rồi mở mục Kiểm tra trong iDock.'
      },
      {
        title: 'Màn hình đen trên Windows N',
        detail: 'Bản Windows N thiếu một số tính năng phát hình và tiếng. Thêm Media Feature Pack trong phần Tính năng tùy chọn của Windows rồi khởi động lại máy.',
        links: [
          {
            label: 'Xem cách cài Media Feature Pack',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023'
          }
        ]
      },
      {
        title: 'Windows báo thiếu tiện ích phát video',
        detail: 'Mở mục Kiểm tra trong iDock. Nếu thiếu HEVC Video Extensions, hãy tìm tiện ích này trên Microsoft Store để Windows đọc được video từ iPhone.',
        links: [
          {
            label: 'Xem HEVC Video Extensions',
            href: 'https://apps.microsoft.com/detail/9nmzlz57r3t7'
          }
        ]
      },
      {
        title: 'Không nghe thấy tiếng',
        detail: 'Bật âm thanh trong iDock, kiểm tra âm lượng và chọn đúng loa trong Cài đặt. Chế độ tương thích cho iOS 15 và 16 không phát âm thanh qua máy tính.'
      },
      {
        title: 'Không điều khiển được bằng chuột',
        detail: 'AirPlay chỉ cho phép xem và nghe. Trên iOS 17 trở lên, chọn điều khiển qua cáp hoặc Wi-Fi và bật Chế độ nhà phát triển trong Cài đặt trên iPhone.',
        links: [
          {
            label: 'Xem hướng dẫn của Apple',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/'
          }
        ]
      },
      {
        title: 'Windows cảnh báo khi mở iDock',
        detail: 'Windows SmartScreen cảnh báo về ứng dụng lạ. Kiểm tra nguồn tải và tệp đã tải. Nếu chưa chắc chắn, đừng mở tệp hoặc tắt tính năng bảo vệ.',
        links: [
          {
            label: 'Xem bản tải chính thức',
            href: 'https://github.com/phohoccode/iDock/releases/latest'
          }
        ]
      }
    ],
  },
  en: {
    title: 'Will iDock work with my devices?',
    subtitle: 'Compare ways to use iDock and find help with common problems.',
    close: 'Close comparison',
    compare: 'Compare options',
    feature: 'Features and requirements',
    recommended: 'Recommended for iOS 17+',
    scrollHint: 'Scroll sideways to compare all four modes.',
    detailsTitle: 'Troubleshooting',
    downloadLink: 'See what you need before downloading',
    releaseLabel: 'Latest release',
    status: { yes: 'Included', no: 'Not available', limited: 'With setup' },
    modes: {
      coredevice: {
        title: 'Full Control',
        detail: 'Use your mouse and keyboard, hear audio on your computer and transfer photos and files.',
      },
      airplay: {
        title: 'AirPlay',
        detail: 'Watch and listen over Wi-Fi. Use your iPhone to control what is playing.',
      },
      wda: {
        title: 'For iOS 15–16',
        detail: 'Requires a companion app on your iPhone. Sound stays on your phone.',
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
      clipboard: 'Copy and paste both ways',
      files: 'Save original photos and transfer files both ways',
      audio: 'Play sound on your computer',
      autoMute: 'Auto-lower iPhone speaker',
      developer: 'Developer Mode',
      setup: 'What you need',
      phone: 'Physical iPhone needed',
    },
    values: {
      ios17: 'iOS 17 or later',
      airplayIos: 'iOS 17 or later',
      ios15: 'iOS 15 and 16',
      phoneNeeded: 'Required',
      notNeeded: 'Not needed',
      pairedUsb: 'Pair once over USB',
      configured: 'Requires phone setup',
      sampleScreen: 'Sample screen',
      simulated: 'Simulated',
      vietnameseTyping: 'Natural typing & shortcuts',
      unicodeTyping: 'International & accented text',
      required: 'Required for control',
      wdaDeveloper: 'From iOS 16 onward',
      appleAndHevc: 'Apple Devices for USB',
      videoDecoder: 'May require a video extension',
      signedRunner: 'Companion app on iPhone',
    },
    requirements: [
      {
        badge: 'PC',
        title: '64-bit Windows 10 or 11 (x64)',
        detail: 'Your computer needs DirectX 12 or Vulkan graphics. Windows N needs Media Feature Pack for video and sound.',
      },
      {
        badge: 'iPhone',
        title: 'iOS 17 or later',
        detail: 'Turn on Developer Mode for control. On iOS 15 and 16, you need a companion app and sound stays on the phone.',
      },
      {
        badge: 'Connection',
        title: 'USB cable or Wi-Fi',
        detail: 'Apple Devices lets Windows recognise your iPhone over USB. USB file transfers and AirPlay work without Developer Mode.',
      },
      {
        badge: 'Picture and sound',
        title: 'Speakers or headphones',
        detail: 'Choose speakers in Settings. Some computers need HEVC Video Extensions to play video from your iPhone.',
      },
    ],
    guides: {
      airplay: {
        badge: 'AirPlay for viewing',
        steps: [
          { title: 'Open AirPlay in iDock', detail: 'Connect both devices to the same Wi-Fi network. Open iDock and choose AirPlay. No cable needed.' },
          { title: 'Open Screen Mirroring', detail: 'Open Control Center on your iPhone and tap Screen Mirroring.' },
          { title: 'Pick iDock Desktop', detail: 'Tap iDock Desktop to watch and listen on your computer. Keep using your iPhone to control it.' },
        ],
      },
      coredevice: {
        badge: 'USB or Wi-Fi control',
        steps: [
          { title: 'Prepare your computer', detail: 'Install iDock on Windows and get Apple Devices from Microsoft Store so your computer can recognise your iPhone.' },
          { title: 'Connect your iPhone', detail: 'Connect the cable, unlock your iPhone and tap Trust if this is your computer.' },
          { title: 'Select your iPhone in iDock', detail: 'For control, follow the prompts to enable Developer Mode. For Wi-Fi, pair before unplugging the cable.' },
        ],
      },
    },
    highlights: {
      display: 'View your iPhone in portrait or landscape.',
      input: 'Click, swipe and zoom with your mouse. Type Vietnamese with Telex or VNI.',
      audio: 'Listen on speakers or headphones. Select System Default to follow the output device chosen in Windows.',
      handoff: 'Switch between a cable and Wi-Fi after pairing.',
      usb: 'Use a cable to control your iPhone, save photos or move documents.',
      wifi: 'Pair with a cable before connecting wirelessly.',
    },
    details: [
      {
        title: 'Computer cannot find your iPhone',
        detail: 'Unlock your iPhone and use a data cable. Install Apple Devices so Windows can recognise your phone. On your iPhone, tap Trust only for a computer you trust.',
        links: [
          {
            label: 'Get Apple Devices from Microsoft Store',
            href: 'https://apps.microsoft.com/detail/9np83lwlpz9k'
          }
        ]
      },
      {
        title: 'iPhone missing over Wi-Fi',
        detail: 'Connect both devices to the same Wi-Fi network. Pair them by cable the first time, then open Checks in iDock.'
      },
      {
        title: 'Black screen on Windows N',
        detail: 'Windows N lacks some audio and video features. Add Media Feature Pack under Optional features in Windows and restart the computer.',
        links: [
          {
            label: 'Install Media Feature Pack',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023'
          }
        ]
      },
      {
        title: 'Windows reports a missing video extension',
        detail: 'Open Checks in iDock. If HEVC Video Extensions is missing, get it from Microsoft Store so Windows can play that video format.',
        links: [
          {
            label: 'View HEVC Video Extensions',
            href: 'https://apps.microsoft.com/detail/9nmzlz57r3t7'
          }
        ]
      },
      {
        title: 'No sound',
        detail: 'Enable audio, check the volume and choose your speakers in Settings. The compatibility mode for iOS 15 and 16 does not play audio on your computer.'
      },
      {
        title: 'Mouse controls are unavailable',
        detail: 'AirPlay only supports watching and listening. On iOS 17 or later, choose USB or Wi-Fi control and turn on Developer Mode in iPhone Settings.',
        links: [
          {
            label: 'See the Apple guide',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/'
          }
        ]
      },
      {
        title: 'Windows shows a warning',
        detail: 'Windows SmartScreen warns about unfamiliar apps. Check the source and verify your download. If you are unsure, leave protection on and keep the file closed.',
        links: [
          {
            label: 'Check the official download',
            href: 'https://github.com/phohoccode/iDock/releases/latest'
          }
        ]
      }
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
