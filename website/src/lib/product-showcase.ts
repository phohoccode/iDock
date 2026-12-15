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
    headline: 'Gọn mắt, dễ dùng ngay lần mở đầu.',
    description: 'Mọi nút thao tác chính nằm ngay trước mắt.',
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
        description: 'Xem pin, đổi USB/Wi-Fi, chỉnh loa PC và bấm nhanh Home, Khóa, Chụp ảnh.',
        alt: 'Tab Thiết bị của iDock hiển thị mức pin, kết nối Wi-Fi, điều chỉnh âm thanh máy tính và các nút thao tác nhanh.',
        caption: 'Tab Thiết bị',
      },
      filesMedia: {
        title: 'Lưới ảnh 4 cột & xuất ảnh gốc',
        description: 'Xem trước nhanh và lưu ảnh, video gốc 100% không nén về Windows.',
        alt: 'Tab Tệp tin của iDock hiển thị lưới ảnh 4 cột qua Wi-Fi với bộ chọn Tự động, USB, Wi-Fi và nút Sao lưu ảnh mới.',
        caption: 'Tab Tệp tin · Lưới ảnh',
      },
      filesFolder: {
        title: 'Thư mục iDock kéo thả hai chiều',
        description: 'Thả tệp từ Windows để mở ngay trong ứng dụng Tệp trên iPhone.',
        alt: 'Tab Tệp tin của iDock hiển thị Thư mục iDock với các tệp truyền hai chiều giữa Windows và iPhone.',
        caption: 'Tab Tệp tin · Thư mục iDock',
      },
      diagnostics: {
        title: 'Tự kiểm tra & sửa lỗi 1 chạm',
        description: 'Phát hiện thiếu Apple Devices hoặc chặn tường lửa kèm nút sửa tại chỗ.',
        alt: 'Tab Kiểm tra của iDock hiển thị các bước kiểm tra kết nối rõ ràng và nút Sửa ngay cho tường lửa Windows.',
        caption: 'Tab Kiểm tra',
      },
      settings: {
        title: 'Chọn loa, Sáng/Tối & cỡ cửa sổ',
        description: 'Chọn loa phát Windows, đổi giao diện Sáng/Tối và chỉnh kích thước khung.',
        alt: 'Tab Cài đặt của iDock với lựa chọn loa đầu ra, giao diện Sáng/Tối, kích thước cửa sổ và tùy chọn chuột.',
        caption: 'Tab Cài đặt',
      },
      floating: {
        title: 'Cửa sổ iPhone nổi bên cạnh công việc',
        description: 'Ghim trên cùng, xoay ngang 90° và bấm nút cứng ngay trên viền khung.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính sắc nét cùng các nút bấm bên cạnh khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Real App Views',
    headline: 'Clean from the first click.',
    description: 'Every daily control sits right where you expect it.',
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
        description: 'Battery, USB/Wi-Fi switch, PC audio volume, Home, Lock, and screenshots.',
        alt: 'iDock Devices tab showing battery level, Wi-Fi status, PC audio controls, and quick action buttons.',
        caption: 'Devices tab',
      },
      filesMedia: {
        title: '4-column Photo Grid',
        description: 'Preview and export 100% original uncompressed photos & videos to Windows.',
        alt: 'iDock Files tab showing the 4-column photo grid over Wi-Fi with Auto, USB, Wi-Fi switcher and Backup new photos button.',
        caption: 'Files tab · Photo Grid',
      },
      filesFolder: {
        title: 'Two-way iDock folder',
        description: 'Drop files from Windows to open straight inside the iPhone Files app.',
        alt: 'iDock Files tab showing the dedicated iDock folder with two-way files shared between Windows and iPhone.',
        caption: 'Files tab · iDock folder',
      },
      diagnostics: {
        title: 'One-click self-diagnostics',
        description: 'Spots missing Apple Devices or firewall blocks with an instant fix button.',
        alt: 'iDock Diagnostics tab showing plain-language connection checks and a one-click Windows Firewall fix button.',
        caption: 'Diagnostics tab',
      },
      settings: {
        title: 'Speakers, theme & sizing',
        description: 'Pick your Windows output speaker, Light/Dark theme, and window size.',
        alt: 'iDock Settings tab showing audio output selector, Light and Dark themes, window height, and mouse options.',
        caption: 'Settings tab',
      },
      floating: {
        title: 'Floating iPhone window',
        description: 'Pin on top, rotate 90°, and click hardware side buttons on the frame.',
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
