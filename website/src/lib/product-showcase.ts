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
    eyebrow: 'Giao diện trực quan',
    headline: 'Gọn, sạch, dễ thao tác.',
    description: 'Mọi điều khiển iPhone được gom vào một cửa sổ Windows gọn nhẹ.',
    listLabel: 'Khám phá các tính năng iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Ảnh chụp thực tế ứng dụng iDock',
    light: 'Giao diện sáng',
    dark: 'Giao diện tối',
    features: {
      dashboard: {
        title: 'Điều khiển nhanh một chạm',
        description: 'Xem pin, chuyển USB/Wi-Fi, mở AirPlay, Home, khóa máy và chụp ảnh.',
        alt: 'Tab Thiết bị của iDock hiển thị mức pin, trạng thái kết nối Wi-Fi và các nút thao tác nhanh.',
        caption: 'Tab Thiết bị',
      },
      diagnostics: {
        title: 'Kiểm tra & tự sửa lỗi kết nối',
        description: 'Tự phát hiện nếu thiếu ứng dụng Apple Devices hoặc bị tường lửa chặn, kèm nút sửa nhanh.',
        alt: 'Tab Chẩn đoán của iDock hiển thị các bước kiểm tra và gợi ý xử lý cảnh báo tường lửa.',
        caption: 'Tab Chẩn đoán',
      },
      settings: {
        title: 'Chọn loa, giao diện Sáng/Tối và chuột',
        description: 'Chọn loa máy tính, bật nền Sáng hoặc Tối, đổi cỡ cửa sổ và nút chuột phải.',
        alt: 'Tab Cài đặt của iDock với lựa chọn loa đầu ra, giao diện sáng tối, kích thước cửa sổ và chế độ hiển thị.',
        caption: 'Tab Cài đặt',
      },
      floating: {
        title: 'Đặt cửa sổ iPhone ngay bên cạnh khi làm việc',
        description: 'Luôn hiện trên các cửa sổ khác, xoay ngang 90° và bấm nút nguồn, âm lượng ngay trên viền.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính cùng các nút bên viền khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Visual Workspace',
    headline: 'Clean, focused, effortless.',
    description: 'Every iPhone control organized in one uncluttered Windows window.',
    listLabel: 'Explore iDock features',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'The preview could not load.',
    captureNote: 'Actual iDock desktop capture',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'Quick one-click controls',
        description: 'Check battery, swap USB/Wi-Fi, toggle AirPlay, Home, Lock, or Capture.',
        alt: 'iDock Devices tab showing battery percentage, Wi-Fi status, and quick action tiles.',
        caption: 'Devices tab',
      },
      diagnostics: {
        title: 'Built-in check & quick fixes',
        description: 'Spots missing Apple Devices or firewall blocks with a one-click fix button.',
        alt: 'iDock Diagnostics tab showing connection checks and a suggested firewall fix.',
        caption: 'Diagnostics tab',
      },
      settings: {
        title: 'Pick speakers, Light/Dark & mouse',
        description: 'Choose Windows speakers, Light or Dark look, window size, and right-click.',
        alt: 'iDock Settings tab showing audio output device, theme toggle, window height, and display profile options.',
        caption: 'Settings tab',
      },
      floating: {
        title: 'Keep your iPhone right beside your work',
        description: 'Stay on top of other windows, rotate 90°, and click side power/volume buttons.',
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
