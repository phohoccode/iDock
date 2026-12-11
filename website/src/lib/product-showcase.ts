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
    description: 'Điều khiển, giải trí và làm việc với iPhone ngay trên máy tính. Mọi thứ được tích hợp trong một ứng dụng nhỏ gọn, trực quan và dễ sử dụng.',
    listLabel: 'Khám phá các tính năng iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Giao diện iDock với dữ liệu minh họa',
    light: 'Giao diện sáng',
    dark: 'Giao diện tối',
    features: {
      dashboard: {
        title: 'Mọi thao tác trong tầm tay',
        description: 'Xem pin và trạng thái kết nối. Mở màn hình chính, khóa iPhone hoặc chụp ảnh bằng các nút thao tác nhanh.',
        alt: 'Trang Thiết bị của iDock với mức pin, trạng thái Wi-Fi và các nút điều khiển nhanh.',
        caption: 'Trang Thiết bị',
      },
      diagnostics: {
        title: 'Kết nối dễ dàng hơn',
        description: 'Kiểm tra kết nối và xem cách xử lý các vấn đề được phát hiện ngay trong ứng dụng.',
        alt: 'Trang Chẩn đoán iDock với kết quả kiểm tra và gợi ý xử lý cảnh báo tường lửa.',
        caption: 'Trang Chẩn đoán',
      },
      settings: {
        title: 'Tùy chỉnh theo cách của bạn',
        description: 'Chọn loa phát trên máy tính, đổi giao diện Sáng hoặc Tối, chỉnh kích thước cửa sổ và cách điều khiển.',
        alt: 'Trang Cài đặt iDock với lựa chọn thiết bị phát âm thanh, giao diện, kích thước cửa sổ và chế độ hiển thị.',
        caption: 'Trang Cài đặt',
      },
      floating: {
        title: 'iPhone ngay trên màn hình máy tính',
        description: 'Đặt cửa sổ iPhone cạnh các ứng dụng Windows và thao tác bằng chuột, bàn phím khi dùng chế độ điều khiển.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính và các nút bên cạnh khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Explore the iDock experience',
    headline: 'Your iPhone. Right on Windows.',
    description: 'Control your iPhone, enjoy your content, and get things done from your PC. Everything is in one small, easy-to-use app.',
    listLabel: 'Explore iDock features',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'The preview could not load.',
    captureNote: 'iDock interface with example data',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'Everyday controls within reach',
        description: 'Check your battery and connection. Go to the Home Screen, lock your iPhone, or take a screenshot from the quick controls.',
        alt: 'iDock Devices tab with a battery reading, Wi-Fi status, and the quick controls.',
        caption: 'Devices tab',
      },
      diagnostics: {
        title: 'Get connected more easily',
        description: 'Check your connection and see how to resolve detected issues right inside the app.',
        alt: 'iDock Diagnostics tab with check results and a suggested firewall fix.',
        caption: 'Diagnostics tab',
      },
      settings: {
        title: 'Set it up your way',
        description: 'Choose your PC speakers, switch between Light and Dark, and adjust window size and controls.',
        alt: 'iDock Settings tab with audio output, theme, window size, and display options.',
        caption: 'Settings tab',
      },
      floating: {
        title: 'Keep your iPhone on your desktop',
        description: 'Place your iPhone window beside your Windows apps and use your mouse and keyboard in control mode.',
        alt: 'The iDock floating iPhone window showing the iPhone Home Screen and side buttons.',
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
