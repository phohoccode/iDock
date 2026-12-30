import type { Locale } from '@/i18n/types';

import { repository } from './release-data';

const modeIds = ['coredevice', 'android', 'airplay', 'wda', 'demo'] as const;

const cells = {
  ios: ['ios17', 'android10', 'airplayIos', 'ios15', 'notNeeded'],
  usb: ['yes', 'yes', 'no', 'yes', 'no'],
  wifi: ['pairedUsb', 'androidWifi', 'yes', 'configured', 'no'],
  screen: ['yes', 'yes', 'yes', 'yes', 'sampleScreen'],
  screenOff: ['no', 'yes', 'no', 'no', 'no'],
  mouse: ['yes', 'yes', 'no', 'yes', 'simulated'],
  keyboard: ['vietnameseTyping', 'vietnameseTyping', 'no', 'unicodeTyping', 'simulated'],
  pinch: ['yes', 'yes', 'no', 'yes', 'simulated'],
  clipboard: ['yes', 'yes', 'no', 'yes', 'no'],
  files: ['yes', 'yes', 'no', 'no', 'no'],
  audio: ['yes', 'android11Audio', 'yes', 'no', 'no'],
  autoMute: ['yes', 'no', 'no', 'no', 'no'],
  developer: ['required', 'usbDebugging', 'notNeeded', 'wdaDeveloper', 'notNeeded'],
  setup: ['appleAndHevc', 'noPhoneApp', 'videoDecoder', 'signedRunner', 'notNeeded'],
  phone: ['phoneNeeded', 'phoneNeeded', 'phoneNeeded', 'phoneNeeded', 'notNeeded'],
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
  androidWifi: 'limited',
  android11Audio: 'limited',
  usbDebugging: 'limited',
  noPhoneApp: 'yes',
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
  recommendedAndroid: string;
  scrollHint: string;
  detailsTitle: string;
  downloadLink: string;
  releaseLabel: string;
  status: Record<Status, string>;
  modes: Record<Mode, Feature>;
  rows: Record<Row, string>;
  values: Record<Exclude<Cell, 'yes' | 'no'>, string>;
  requirements: (Feature & { badge: string })[];
  guides: Record<'coredevice' | 'android' | 'airplay', { badge: string; steps: Feature[] }>;
  highlights: Record<'display' | 'input' | 'audio' | 'handoff' | 'usb' | 'wifi', string>;
  details: Detail[];
}

const copy: Record<Locale, Copy> = {
  vi: {
    title: 'Thiết bị của tôi có dùng được không?',
    subtitle: 'So sánh 5 chế độ của iDock cho iPhone, Android và xem cách xử lý khi gặp sự cố.',
    close: 'Đóng bảng so sánh',
    compare: 'So sánh các chế độ',
    feature: 'Tính năng và yêu cầu',
    recommended: 'Khuyên dùng cho iPhone',
    recommendedAndroid: 'Khuyên dùng cho Android',
    scrollHint: 'Vuốt ngang để xem đủ năm chế độ.',
    detailsTitle: 'Xem cách xử lý sự cố',
    downloadLink: 'Xem cần chuẩn bị gì trước khi tải',
    releaseLabel: 'Phiên bản mới nhất',
    status: { yes: 'Có sẵn', no: 'Không hỗ trợ', limited: 'Có điều kiện' },
    modes: {
      coredevice: {
        title: 'iPhone (Đầy đủ)',
        detail: 'Điều khiển chuột phím, nghe qua loa máy tính và chuyển ảnh, tệp qua USB hoặc Wi-Fi.',
      },
      android: {
        title: 'Android (Đầy đủ)',
        detail: 'Chiếu màn hình siêu mượt, tắt màn hình thật, âm thanh máy tính và chuyển ảnh, tệp.',
      },
      airplay: {
        title: 'AirPlay (iPhone)',
        detail: 'Xem màn hình và nghe âm thanh qua Wi-Fi. Bạn vẫn thao tác trên iPhone.',
      },
      wda: {
        title: 'iPhone iOS 15–16',
        detail: 'Cần ứng dụng hỗ trợ trên iPhone. Không phát âm thanh qua máy tính.',
      },
      demo: {
        title: 'Dùng thử mẫu',
        detail: 'Mở màn hình mẫu ngay trên Windows để xem trước giao diện iDock.',
      },
    },
    rows: {
      ios: 'Hệ điều hành',
      usb: 'Kết nối qua cáp USB',
      wifi: 'Kết nối không dây Wi-Fi',
      screen: 'Xem màn hình điện thoại',
      screenOff: 'Tắt màn hình thật khi chiếu',
      mouse: 'Điều khiển bằng chuột',
      keyboard: 'Gõ bằng bàn phím máy tính',
      pinch: 'Thu phóng hai ngón',
      clipboard: 'Sao chép và dán hai chiều',
      files: 'Lưu ảnh gốc và chuyển tệp hai chiều',
      audio: 'Nghe qua máy tính',
      autoMute: 'Tự giảm loa điện thoại tránh vọng',
      developer: 'Cài đặt trên điện thoại',
      setup: 'Cần chuẩn bị',
      phone: 'Cần điện thoại thật',
    },
    values: {
      ios17: 'iOS 17 trở lên',
      android10: 'Android 10 trở lên',
      airplayIos: 'iOS 17 trở lên',
      ios15: 'iOS 15 và 16',
      phoneNeeded: 'Cần điện thoại',
      notNeeded: 'Không cần',
      pairedUsb: 'Ghép đôi USB một lần',
      androidWifi: 'Bật 1 chạm qua USB hoặc Gỡ lỗi không dây',
      android11Audio: 'Từ Android 11 trở lên',
      usbDebugging: 'Bật Gỡ lỗi USB',
      noPhoneApp: 'Không cần cài ứng dụng trên điện thoại',
      configured: 'Cần cài sẵn trên iPhone',
      sampleScreen: 'Màn hình mẫu',
      simulated: 'Mô phỏng',
      vietnameseTyping: 'Gõ tiếng Việt tự nhiên & phím tắt',
      unicodeTyping: 'Gõ tiếng Việt có dấu',
      required: 'Bật Chế độ nhà phát triển',
      wdaDeveloper: 'Từ iOS 16 trở lên',
      appleAndHevc: 'Apple Devices để kết nối qua cáp',
      videoDecoder: 'Có thể cần thêm tiện ích phát video',
      signedRunner: 'Ứng dụng hỗ trợ trên iPhone',
    },
    requirements: [
      {
        badge: 'Máy tính',
        title: 'Windows 10 hoặc 11, 64 bit (x64)',
        detail: 'Máy hỗ trợ DirectX 12 hoặc Vulkan. Windows N cần Media Feature Pack để phát hình và tiếng.',
      },
      {
        badge: 'iPhone',
        title: 'iOS 17 trở lên',
        detail: 'Cài Apple Devices để nối cáp và bật Chế độ nhà phát triển để điều khiển. AirPlay không cần bước này.',
      },
      {
        badge: 'Android',
        title: 'Android 10 trở lên',
        detail: 'Bật Gỡ lỗi USB, không cần root hay cài ứng dụng. Âm thanh máy tính hỗ trợ từ Android 11 trở lên.',
      },
      {
        badge: 'Hình và tiếng',
        title: 'Loa, tai nghe và giải mã video',
        detail: 'Chọn loa trong Cài đặt. Một số máy cần HEVC Video Extensions để phát video từ iPhone.',
      },
    ],
    guides: {
      coredevice: {
        badge: 'iPhone (USB / Wi-Fi)',
        steps: [
          { title: 'Chuẩn bị máy tính', detail: 'Cài iDock trên Windows và tải Apple Devices từ Microsoft Store để máy tính nhận iPhone.' },
          { title: 'Kết nối iPhone', detail: 'Cắm cáp, mở khóa iPhone và chọn Tin cậy nếu đây là máy tính của bạn.' },
          { title: 'Điều khiển và dùng Wi-Fi', detail: 'Bật Chế độ nhà phát triển theo hướng dẫn để điều khiển. Bấm Ghép Wi-Fi trước khi rút cáp.' },
        ],
      },
      android: {
        badge: 'Android (USB / Wi-Fi)',
        steps: [
          { title: 'Bật Gỡ lỗi USB', detail: 'Mở Cài đặt trên Android, bật Tùy chọn nhà phát triển rồi bật Gỡ lỗi USB.' },
          { title: 'Cắm cáp và cấp quyền', detail: 'Cắm cáp USB vào máy tính, mở khóa điện thoại và chạm Cho phép trên màn hình Android.' },
          { title: 'Chiếu màn hình và bật Wi-Fi', detail: 'Bấm Chiếu màn hình trong iDock. Bạn có thể bấm Bật Wi-Fi ngay trên thẻ thiết bị để dùng không dây.' },
        ],
      },
      airplay: {
        badge: 'AirPlay (Chỉ xem)',
        steps: [
          { title: 'Mở AirPlay trong iDock', detail: 'Cho iPhone và máy tính dùng chung Wi-Fi. Mở iDock rồi bấm Mở AirPlay, không cần cáp.' },
          { title: 'Mở Phản chiếu màn hình', detail: 'Trên iPhone, mở Trung tâm điều khiển rồi chạm Phản chiếu màn hình.' },
          { title: 'Chọn iDock Desktop', detail: 'Chạm iDock Desktop để xem và nghe trên máy tính. Bạn vẫn thao tác trực tiếp trên iPhone.' },
        ],
      },
    },
    highlights: {
      display: 'Xem màn hình iPhone và Android theo chiều ngang hoặc dọc.',
      input: 'Dùng chuột để chạm, vuốt và thu phóng. Gõ tiếng Việt bằng Telex hoặc VNI.',
      audio: 'Nghe qua loa hoặc tai nghe Windows, làm mới danh sách loa ngay trong Cài đặt.',
      handoff: 'Chuyển mượt giữa cáp USB, Wi-Fi và nhiều điện thoại trong một cửa sổ.',
      usb: 'Dùng cáp để điều khiển điện thoại, lưu ảnh gốc hoặc chuyển tài liệu.',
      wifi: 'Thiết lập một lần qua cáp rồi sử dụng hoàn toàn không dây trên cùng Wi-Fi.',
    },
    details: [
      {
        title: 'Máy tính không nhận iPhone',
        detail: 'Dùng cáp truyền dữ liệu và mở khóa iPhone. Cài Apple Devices để Windows nhận iPhone, rồi chọn Tin cậy trên iPhone nếu bạn tin tưởng máy tính này.',
        links: [
          {
            label: 'Tải Apple Devices từ Microsoft Store',
            href: 'https://apps.microsoft.com/detail/9np83lwlpz9k',
          },
        ],
      },
      {
        title: 'Android báo Chưa cấp quyền hoặc chưa hiện trong iDock',
        detail: 'Kiểm tra đã bật Gỡ lỗi USB, chọn chế độ Truyền tệp, mở khóa điện thoại rồi bấm Cho phép. Máy Samsung trên Windows thường cần cài thêm Samsung USB Driver (xem hướng dẫn theo hãng ngay trong iDock).',
      },
      {
        title: 'Không thấy điện thoại qua Wi-Fi',
        detail: 'Kết nối điện thoại và máy tính vào cùng mạng Wi-Fi. Thiết lập Wi-Fi qua cáp một lần rồi mở mục Kiểm tra trong iDock.',
      },
      {
        title: 'Màn hình đen trên Windows N',
        detail: 'Bản Windows N thiếu một số tính năng phát hình và tiếng. Thêm Media Feature Pack trong phần Tính năng tùy chọn của Windows rồi khởi động lại máy.',
        links: [
          {
            label: 'Xem cách cài Media Feature Pack',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023',
          },
        ],
      },
      {
        title: 'Windows báo thiếu tiện ích phát video',
        detail: 'Mở mục Kiểm tra trong iDock. Nếu thiếu HEVC Video Extensions, hãy tìm tiện ích này trên Microsoft Store để Windows đọc được video từ iPhone.',
        links: [
          {
            label: 'Xem HEVC Video Extensions',
            href: 'https://apps.microsoft.com/detail/9nmzlz57r3t7',
          },
        ],
      },
      {
        title: 'Không nghe thấy tiếng',
        detail: 'Bật phát âm thanh sang loa máy tính, kiểm tra âm lượng và chọn đúng loa trong Cài đặt. Android cần phiên bản Android 11 trở lên; iOS 15–16 không hỗ trợ âm thanh PC.',
      },
      {
        title: 'Không điều khiển được bằng chuột',
        detail: 'AirPlay chỉ cho phép xem và nghe. Trên iOS 17 trở lên, chọn điều khiển qua cáp hoặc Wi-Fi và bật Chế độ nhà phát triển trong Cài đặt trên iPhone.',
        links: [
          {
            label: 'Xem hướng dẫn của Apple',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/',
          },
        ],
      },
      {
        title: 'Windows cảnh báo khi mở iDock',
        detail: 'Windows SmartScreen cảnh báo về ứng dụng lạ. Kiểm tra nguồn tải và tệp đã tải. Nếu chưa chắc chắn, đừng mở tệp hoặc tắt tính năng bảo vệ.',
        links: [
          {
            label: 'Xem bản tải chính thức',
            href: 'https://github.com/phohoccode/iDock/releases/latest',
          },
        ],
      },
    ],
  },
  en: {
    title: 'Will iDock work with my devices?',
    subtitle: 'Compare all five iDock modes for iPhone and Android, and find help with common issues.',
    close: 'Close comparison',
    compare: 'Compare options',
    feature: 'Features and requirements',
    recommended: 'Recommended for iPhone',
    recommendedAndroid: 'Recommended for Android',
    scrollHint: 'Scroll sideways to compare all five modes.',
    detailsTitle: 'Troubleshooting',
    downloadLink: 'See what you need before downloading',
    releaseLabel: 'Latest release',
    status: { yes: 'Included', no: 'Not available', limited: 'With setup' },
    modes: {
      coredevice: {
        title: 'iPhone (Full)',
        detail: 'Mouse and keyboard control, PC audio and original photo/file transfer over USB or Wi-Fi.',
      },
      android: {
        title: 'Android (Full)',
        detail: 'Ultra-smooth mirroring, screen-off mode, PC audio and photo/file transfer over USB or Wi-Fi.',
      },
      airplay: {
        title: 'AirPlay (iPhone)',
        detail: 'Watch and listen over Wi-Fi. Keep using your iPhone directly to control it.',
      },
      wda: {
        title: 'iPhone iOS 15–16',
        detail: 'Requires a companion app on your iPhone. Sound stays on your phone.',
      },
      demo: {
        title: 'Sample Preview',
        detail: 'Preview the iDock desktop window right on Windows with a sample screen.',
      },
    },
    rows: {
      ios: 'Phone OS',
      usb: 'USB cable connection',
      wifi: 'Wireless Wi-Fi',
      screen: 'View phone screen',
      screenOff: 'Turn off phone screen while mirroring',
      mouse: 'Mouse control',
      keyboard: 'PC keyboard typing',
      pinch: 'Two-finger zoom',
      clipboard: 'Copy and paste both ways',
      files: 'Save original photos and transfer files both ways',
      audio: 'Play sound on your computer',
      autoMute: 'Auto-lower phone speaker',
      developer: 'Phone setting',
      setup: 'What you need',
      phone: 'Physical phone needed',
    },
    values: {
      ios17: 'iOS 17 or later',
      android10: 'Android 10 or later',
      airplayIos: 'iOS 17 or later',
      ios15: 'iOS 15 and 16',
      phoneNeeded: 'Required',
      notNeeded: 'Not needed',
      pairedUsb: 'Pair once over USB',
      androidWifi: '1-click via USB or Wireless Debugging',
      android11Audio: 'Android 11 or later',
      usbDebugging: 'Enable USB Debugging',
      noPhoneApp: 'No app needed on phone',
      configured: 'Requires phone setup',
      sampleScreen: 'Sample screen',
      simulated: 'Simulated',
      vietnameseTyping: 'Natural typing & shortcuts',
      unicodeTyping: 'International & accented text',
      required: 'Turn on Developer Mode',
      wdaDeveloper: 'From iOS 16 onward',
      appleAndHevc: 'Apple Devices for USB',
      videoDecoder: 'May require a video extension',
      signedRunner: 'Companion app on iPhone',
    },
    requirements: [
      {
        badge: 'PC',
        title: '64-bit Windows 10 or 11 (x64)',
        detail: 'Needs DirectX 12 or Vulkan graphics. Windows N needs Media Feature Pack for video and sound.',
      },
      {
        badge: 'iPhone',
        title: 'iOS 17 or later',
        detail: 'Install Apple Devices for USB and enable Developer Mode for control. AirPlay works without them.',
      },
      {
        badge: 'Android',
        title: 'Android 10 or later',
        detail: 'Turn on USB Debugging with no root or phone app required. PC audio works on Android 11 or later.',
      },
      {
        badge: 'Picture and sound',
        title: 'Speakers and video decoding',
        detail: 'Pick speakers in Settings. Some computers need HEVC Video Extensions to play video from iPhone.',
      },
    ],
    guides: {
      coredevice: {
        badge: 'iPhone (USB / Wi-Fi)',
        steps: [
          { title: 'Prepare your PC', detail: 'Install iDock on Windows and get Apple Devices from Microsoft Store so Windows recognises your iPhone.' },
          { title: 'Connect your iPhone', detail: 'Plug in the cable, unlock your iPhone and tap Trust if this is your computer.' },
          { title: 'Control and enable Wi-Fi', detail: 'Follow the prompt to enable Developer Mode for control. Click Pair Wi-Fi before unplugging.' },
        ],
      },
      android: {
        badge: 'Android (USB / Wi-Fi)',
        steps: [
          { title: 'Turn on USB Debugging', detail: 'Open Android Settings, enable Developer options and turn on USB Debugging.' },
          { title: 'Plug in and allow access', detail: 'Connect your Android phone over USB, unlock it and tap Allow on the USB Debugging prompt.' },
          { title: 'Mirror and enable Wi-Fi', detail: 'Click Mirror Screen in iDock. Click Enable Wi-Fi on the device card to switch to wireless.' },
        ],
      },
      airplay: {
        badge: 'AirPlay (View Only)',
        steps: [
          { title: 'Start AirPlay in iDock', detail: 'Join the same Wi-Fi network on iPhone and PC. Open iDock and click Start AirPlay.' },
          { title: 'Open Screen Mirroring', detail: 'Open Control Center on your iPhone and tap Screen Mirroring.' },
          { title: 'Pick iDock Desktop', detail: 'Tap iDock Desktop to watch and listen on your PC. Keep controlling directly on iPhone.' },
        ],
      },
    },
    highlights: {
      display: 'View your iPhone or Android screen in portrait or landscape.',
      input: 'Click, swipe and zoom with your mouse. Type Vietnamese with Telex or VNI.',
      audio: 'Listen on PC speakers or headphones and refresh audio devices right in Settings.',
      handoff: 'Switch cleanly between USB, Wi-Fi and multiple phones from one Control Hub.',
      usb: 'Use a cable to control your phone, save original photos or move documents.',
      wifi: 'Enable once over USB to mirror and transfer files wirelessly on the same Wi-Fi.',
    },
    details: [
      {
        title: 'Computer cannot find your iPhone',
        detail: 'Unlock your iPhone and use a data cable. Install Apple Devices so Windows can recognise your phone. On your iPhone, tap Trust only for a computer you trust.',
        links: [
          {
            label: 'Get Apple Devices from Microsoft Store',
            href: 'https://apps.microsoft.com/detail/9np83lwlpz9k',
          },
        ],
      },
      {
        title: 'Android shows Unauthorized or does not appear',
        detail: 'Turn on USB Debugging, switch USB mode to File Transfer, unlock your phone and tap Allow. Samsung phones on Windows often also need the official Samsung USB Driver (see the built-in brand guide in iDock).',
      },
      {
        title: 'Phone missing over Wi-Fi',
        detail: 'Connect both devices to the same Wi-Fi network. Enable Wi-Fi once over USB, then open Diagnostics in iDock.',
      },
      {
        title: 'Black screen on Windows N',
        detail: 'Windows N lacks some audio and video features. Add Media Feature Pack under Optional features in Windows and restart the computer.',
        links: [
          {
            label: 'Install Media Feature Pack',
            href: 'https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023',
          },
        ],
      },
      {
        title: 'Windows reports a missing video extension',
        detail: 'Open Diagnostics in iDock. If HEVC Video Extensions is missing, get it from Microsoft Store so Windows can play that video format.',
        links: [
          {
            label: 'View HEVC Video Extensions',
            href: 'https://apps.microsoft.com/detail/9nmzlz57r3t7',
          },
        ],
      },
      {
        title: 'No sound',
        detail: 'Enable PC audio, check volume and choose your speakers in Settings. Android audio requires Android 11 or later; iOS 15–16 does not support PC audio.',
      },
      {
        title: 'Mouse controls are unavailable',
        detail: 'AirPlay only supports watching and listening. On iOS 17 or later, choose USB or Wi-Fi control and turn on Developer Mode in iPhone Settings.',
        links: [
          {
            label: 'See the Apple guide',
            href: 'https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/',
          },
        ],
      },
      {
        title: 'Windows shows a warning',
        detail: 'Windows SmartScreen warns about unfamiliar apps. Check the source and verify your download. If you are unsure, leave protection on and keep the file closed.',
        links: [
          {
            label: 'Check the official download',
            href: 'https://github.com/phohoccode/iDock/releases/latest',
          },
        ],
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
    guides: (['coredevice', 'android', 'airplay'] as const).map((id) => ({
      id,
      ...modes[id],
      ...guides[id],
    })),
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
