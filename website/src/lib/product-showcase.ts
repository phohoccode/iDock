import type { Locale } from '@/i18n/types';

export const showcasePreviewWidth = 360;

export const showcaseAssets = {
  dashboard: { image: 'control-hub-devices', icon: 'grid', width: 912, height: 1710, previewWidth: 720, theme: 'dark' },
  diagnostics: { image: 'control-hub-diagnostics', icon: 'shield', width: 912, height: 1280, previewWidth: 720, theme: 'light' },
  settings: { image: 'control-hub-settings', icon: 'sliders', width: 912, height: 2270, previewWidth: 720, theme: 'dark' },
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
    eyebrow: 'Khám phá trải nghiệm iDock',
    headline: 'iPhone của bạn. Ngay trên Windows.',
    description: 'Xem màn hình, nghe âm thanh và điều khiển iPhone ngay trên máy tính. Mọi thao tác được gom gọn trong một ứng dụng dễ hiểu, trực quan và sạch sẽ.',
    listLabel: 'Khám phá các tính năng iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Ảnh chụp thực tế giao diện iDock (dữ liệu minh họa)',
    light: 'Giao diện sáng',
    dark: 'Giao diện tối',
    features: {
      dashboard: {
        title: 'Mọi thao tác chính trong tầm tay',
        description: 'Xem nhanh pin, trạng thái USB hoặc Wi-Fi, bật chế độ AirPlay chỉ xem, về màn hình chính, khóa máy hoặc chụp ảnh màn hình.',
        alt: 'Tab Thiết bị của iDock hiển thị mức pin, trạng thái kết nối Wi-Fi và các nút thao tác nhanh.',
        caption: 'Tab Thiết bị',
      },
      diagnostics: {
        title: 'Tự kiểm tra và hướng dẫn sửa lỗi',
        description: 'Tự kiểm tra máy tính và phát hiện nguyên nhân gây lỗi kết nối — kèm nút gợi ý xử lý ngay trong ứng dụng.',
        alt: 'Tab Chẩn đoán của iDock hiển thị các bước kiểm tra và gợi ý xử lý cảnh báo tường lửa.',
        caption: 'Tab Chẩn đoán',
      },
      settings: {
        title: 'Tùy chỉnh loa, giao diện và điều khiển',
        description: 'Chọn loa phát trên Windows, chuyển giao diện Sáng hoặc Tối, điều chỉnh kích thước khung iPhone, tốc độ khung hình và hành động chuột phải.',
        alt: 'Tab Cài đặt của iDock với lựa chọn loa đầu ra, giao diện sáng tối, kích thước cửa sổ và chế độ hiển thị.',
        caption: 'Tab Cài đặt',
      },
      floating: {
        title: 'Đặt iPhone ngay cạnh cửa sổ làm việc',
        description: 'Ghim cửa sổ iPhone nổi trên màn hình Windows, xoay ngang 90° khi xem video và thao tác bằng chuột, bàn phím.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính cùng các nút cứng bên viền khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Explore the iDock experience',
    headline: 'Your iPhone. Right on Windows.',
    description: 'View your screen, listen through PC speakers, and control your iPhone from your desk — all inside one clean, easy-to-follow Windows app.',
    listLabel: 'Explore iDock features',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'The preview could not load.',
    captureNote: 'Real iDock app screenshot (sample device data)',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'Everyday controls in one place',
        description: 'Check battery and USB or Wi-Fi status, launch view-only AirPlay, go Home, lock your screen, or save a screenshot in one click.',
        alt: 'iDock Devices tab showing battery percentage, Wi-Fi status, and quick action tiles.',
        caption: 'Devices tab',
      },
      diagnostics: {
        title: 'Built-in checks and guided fixes',
        description: 'Automatically scans your PC setup, flags missing drivers or firewall blocks, and guides you straight to the fix.',
        alt: 'iDock Diagnostics tab showing connection checks and a suggested firewall fix.',
        caption: 'Diagnostics tab',
      },
      settings: {
        title: 'Customize speakers, theme, and controls',
        description: 'Pick your Windows output speaker, switch Light or Dark mode, resize the iPhone window, and tune display or right-click actions.',
        alt: 'iDock Settings tab showing audio output device, theme toggle, window height, and display profile options.',
        caption: 'Settings tab',
      },
      floating: {
        title: 'Keep your iPhone beside your PC apps',
        description: 'Pin the floating iPhone window on top, rotate 90° for landscape apps, and click or type right from your desk.',
        alt: 'The iDock floating iPhone window showing the iPhone Home Screen and clickable side buttons.',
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
