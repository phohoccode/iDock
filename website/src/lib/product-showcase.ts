import type { Locale } from '@/i18n/types';

export const showcasePreviewWidth = 360;

export const showcaseAssets = {
  dashboard: { image: 'control-hub-devices', icon: 'grid', width: 1080, height: 1320, previewWidth: 720, theme: 'dark' },
  filesMedia: { image: 'control-hub-files-media', icon: 'photos', width: 1080, height: 1400, previewWidth: 720, theme: 'light' },
  filesFolder: { image: 'control-hub-files-apps', icon: 'folder', width: 1080, height: 1400, previewWidth: 720, theme: 'light' },
  diagnostics: { image: 'control-hub-diagnostics', icon: 'shield', width: 1080, height: 1360, previewWidth: 720, theme: 'light' },
  settings: { image: 'control-hub-settings', icon: 'sliders', width: 1080, height: 1480, previewWidth: 720, theme: 'dark' },
  floating: { image: 'iphone-pro-floating', icon: 'monitor', width: 559, height: 1120, previewWidth: 559, theme: 'system' },
} as const;

type FeatureId = keyof typeof showcaseAssets;

interface FeatureCopy {
  title: string;
  description: string;
  alt: string;
  caption: string;
}

interface ShowcaseCopy {
  eyebrow: string;
  headline: string;
  description: string;
  listLabel: string;
  viewImage: string;
  openOriginal: string;
  closeImage: string;
  imageUnavailable: string;
  captureNote: string;
  light: string;
  dark: string;
  features: Record<FeatureId, FeatureCopy>;
}

const copy: Record<Locale, ShowcaseCopy> = {
  vi: {
    eyebrow: 'Giao diện thực tế',
    headline: 'Gọn mắt, dễ hiểu ngay lần đầu mở.',
    description: 'Mọi thao tác hay dùng nhất đều nằm sẵn trước mắt — không bảng cài đặt rối rắm.',
    listLabel: 'Khám phá các màn hình thực tế của iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Ảnh chụp thực tế từ ứng dụng iDock',
    light: 'Giao diện Sáng',
    dark: 'Giao diện Tối',
    features: {
      dashboard: {
        title: 'Bảng điều khiển một chạm',
        description: 'Xem pin iPhone, chuyển nhanh USB/Wi-Fi, chỉnh âm lượng loa máy tính, về Home, khóa máy và chụp màn hình.',
        alt: 'Tab Thiết bị của iDock hiển thị mức pin, kết nối Wi-Fi, điều chỉnh âm thanh máy tính và các nút thao tác nhanh.',
        caption: 'Tab Thiết bị',
      },
      filesMedia: {
        title: 'Lưới ảnh 4 cột & lưu ảnh gốc 100%',
        description: 'Duyệt ảnh, xem trước nhanh và sao lưu ảnh mới gốc không nén về Windows — không cần gửi qua Zalo hay iCloud.',
        alt: 'Tab Tệp tin của iDock hiển thị lưới ảnh 4 cột qua Wi-Fi với bộ chọn Tự động, USB, Wi-Fi và nút Sao lưu ảnh mới.',
        caption: 'Tab Tệp tin · Lưới ảnh',
      },
      filesFolder: {
        title: 'Thư mục iDock — Kéo thả tệp hai chiều',
        description: 'Kéo tệp từ máy tính thả thẳng vào iDock để mở xem ngay trong ứng dụng Tệp trên iPhone, hoặc tải ngược về PC.',
        alt: 'Tab Tệp tin của iDock hiển thị Thư mục iDock với các tệp truyền hai chiều giữa Windows và iPhone.',
        caption: 'Tab Tệp tin · Thư mục iDock',
      },
      diagnostics: {
        title: 'Tự kiểm tra & sửa lỗi kết nối trong 1 bấm',
        description: 'Báo rõ bằng tiếng Việt nếu thiếu Apple Devices hay bị tường lửa chặn, kèm nút sửa nhanh ngay tại chỗ.',
        alt: 'Tab Kiểm tra của iDock hiển thị các bước kiểm tra kết nối rõ ràng và nút Sửa ngay cho tường lửa Windows.',
        caption: 'Tab Kiểm tra',
      },
      settings: {
        title: 'Tùy chỉnh loa, giao diện Sáng/Tối & chuột',
        description: 'Chọn đúng loa hoặc tai nghe muốn phát, đổi nền Sáng/Tối theo sở thích và chỉnh cỡ cửa sổ vừa tầm mắt.',
        alt: 'Tab Cài đặt của iDock với lựa chọn loa đầu ra, giao diện Sáng/Tối, kích thước cửa sổ và tùy chọn chuột.',
        caption: 'Tab Cài đặt',
      },
      floating: {
        title: 'Cửa sổ iPhone nổi ngay cạnh công việc',
        description: 'Ghim luôn trên các cửa sổ khác, xoay ngang 90° khi xem video và bấm nút nguồn, âm lượng ngay trên viền khung.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính sắc nét cùng các nút bấm bên cạnh khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Real App Views',
    headline: 'Clean and intuitive from the first click.',
    description: 'Everything you use every day sits right where you expect it — zero cluttered menus.',
    listLabel: 'Explore real iDock desktop screens',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'Could not load the preview image.',
    captureNote: 'Actual iDock Windows app capture (Vietnamese UI shown)',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'One-click control hub',
        description: 'Check battery, swap USB/Wi-Fi, adjust PC audio volume, press Home, lock your screen, or take screenshots.',
        alt: 'iDock Devices tab showing battery level, Wi-Fi status, PC audio controls, and quick action buttons.',
        caption: 'Devices tab',
      },
      filesMedia: {
        title: '4-column Photo Grid & 100% original export',
        description: 'Browse thumbnails, preview photos, and save new uncompressed photos & videos to Windows — no cloud or chat apps needed.',
        alt: 'iDock Files tab showing the 4-column photo grid over Wi-Fi with Auto, USB, Wi-Fi switcher and Backup new photos button.',
        caption: 'Files tab · Photo Grid',
      },
      filesFolder: {
        title: 'Dedicated iDock folder — Drag & drop files',
        description: 'Drop files from Windows straight into your iDock folder and open them right inside the iPhone Files app, or pull files back.',
        alt: 'iDock Files tab showing the dedicated iDock folder with two-way files shared between Windows and iPhone.',
        caption: 'Files tab · iDock folder',
      },
      diagnostics: {
        title: 'Self-check & one-click connection fixes',
        description: 'Spots missing Apple Devices or Windows Firewall blocks in plain language, with a one-click fix right inside the app.',
        alt: 'iDock Diagnostics tab showing plain-language connection checks and a one-click Windows Firewall fix button.',
        caption: 'Diagnostics tab',
      },
      settings: {
        title: 'Pick speakers, Light/Dark & window size',
        description: 'Choose your preferred PC speaker or headset, switch between Light and Dark themes, and set your ideal window size.',
        alt: 'iDock Settings tab showing audio output selector, Light and Dark themes, window height, and mouse options.',
        caption: 'Settings tab',
      },
      floating: {
        title: 'Floating iPhone right beside your work',
        description: 'Pin it above other windows, rotate 90° for videos, and click side power or volume buttons right on the frame.',
        alt: 'The iDock floating iPhone window showing the crisp iPhone Home Screen and clickable side buttons.',
        caption: 'Floating iPhone window',
      },
    },
  },
};

export function getProductShowcase(locale: Locale) {
  const { features, ...interfaceCopy } = copy[locale];

  return {
    ...interfaceCopy,
    features: (Object.keys(showcaseAssets) as FeatureId[]).map((id) => ({
      id,
      ...showcaseAssets[id],
      ...features[id],
    })),
  };
}

export type ProductShowcaseData = ReturnType<typeof getProductShowcase>;
