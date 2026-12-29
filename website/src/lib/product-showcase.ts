import type { Locale } from '@/i18n/types';

export const showcasePreviewWidth = 360;

export const showcaseAssets = {
  dashboard: { image: 'control-hub-devices', icon: 'grid', width: 1080, height: 1380, previewWidth: 720, theme: 'dark' },
  filesMedia: { image: 'control-hub-files-media', icon: 'photos', width: 1080, height: 1400, previewWidth: 720, theme: 'light' },
  filesFolder: { image: 'control-hub-files-apps', icon: 'folder', width: 1080, height: 1400, previewWidth: 720, theme: 'light' },
  diagnostics: { image: 'control-hub-diagnostics', icon: 'shield', width: 1080, height: 1380, previewWidth: 720, theme: 'light' },
  settings: { image: 'control-hub-settings', icon: 'sliders', width: 1080, height: 1440, previewWidth: 720, theme: 'dark' },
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
    headline: 'Các màn hình trong iDock',
    description: 'Chọn ảnh để xem rõ hơn giao diện Desktop mới cho iPhone và Android.',
    listLabel: 'Khám phá các màn hình thực tế của iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Giao diện iDock Desktop mới trên Windows với dữ liệu mẫu',
    light: 'Giao diện Sáng',
    dark: 'Giao diện Tối',
    features: {
      dashboard: {
        title: 'Điều khiển iPhone & Android',
        description: 'Chuyển nhanh giữa iPhone và Android, xem nút Hiện cửa sổ, lưới nút nổi và tắt màn hình Android.',
        alt: 'Mục Thiết bị hiển thị thẻ iPhone và Android, thanh trạng thái căn giữa và lưới điều khiển nhanh.',
        caption: 'Thiết bị · iPhone & Android',
      },
      filesMedia: {
        title: 'Lưu ảnh và video gốc',
        description: 'Duyệt lưới ảnh tự giãn khi phóng to cửa sổ và lưu tất cả ảnh mới về máy tính.',
        alt: 'Thư viện ảnh và video trên điện thoại với nút lưu ảnh mới về máy tính.',
        caption: 'Tệp tin · Ảnh và video',
      },
      filesFolder: {
        title: 'Chuyển tài liệu hai chiều',
        description: 'Kéo thả tài liệu giữa Windows và thư mục iDock trên cả iPhone lẫn Android.',
        alt: 'Thư mục iDock hiển thị thư mục con và tệp chia sẻ giữa điện thoại và máy tính.',
        caption: 'Tệp tin · Thư mục iDock',
      },
      diagnostics: {
        title: 'Kiểm tra kết nối thông minh',
        description: 'Lọc theo Android, iPhone hoặc Máy tính để tìm nhanh nguyên nhân và bấm Tự động sửa.',
        alt: 'Mục Kiểm tra hiển thị bộ lọc nền tảng, trạng thái đạt và nút Tự động sửa.',
        caption: 'Kiểm tra · iPhone & Android',
      },
      settings: {
        title: 'Âm thanh, ngôn ngữ và tối ưu Android',
        description: 'Làm mới thiết bị phát, chọn tiếng Việt hoặc tiếng Anh, đổi giao diện Sáng/Tối và tùy chỉnh Android.',
        alt: 'Cài đặt iDock với phần âm thanh, ngôn ngữ, giao diện và tối ưu Android.',
        caption: 'Cài đặt',
      },
      floating: {
        title: 'Ghim cửa sổ điện thoại nổi',
        description: 'Giữ màn hình điện thoại trên các cửa sổ khác và xoay ngang khi xem video.',
        alt: 'Cửa sổ điện thoại nổi của iDock hiển thị màn hình sắc nét cùng các nút điều khiển tiện lợi.',
        caption: 'Cửa sổ điện thoại nổi',
      },
    },
  },
  en: {
    eyebrow: 'Real App Views',
    headline: 'Explore the app',
    description: 'Select a screenshot to inspect the new Desktop interface for iPhone and Android.',
    listLabel: 'Explore real iDock desktop screens',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'Could not load the preview image.',
    captureNote: 'New iDock Desktop interface on Windows with sample data',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'Control iPhone & Android',
        description: 'Switch between iPhone and Android, click Show Window, use floating controls and toggle Android screen-off.',
        alt: 'The Devices screen showing iPhone and Android cards, centered status pill and floating quick controls.',
        caption: 'Devices · iPhone & Android',
      },
      filesMedia: {
        title: 'Save original photos and videos',
        description: 'Browse a photo grid that expands when maximized and save all new shots at original quality.',
        alt: 'The phone photo library with a grid view and button to save new photos.',
        caption: 'Files · Photos and videos',
      },
      filesFolder: {
        title: 'Move documents both ways',
        description: 'Drag documents between Windows and the iDock folder on both iPhone and Android.',
        alt: 'The iDock folder showing subfolders and files shared between your phone and Windows.',
        caption: 'Files · iDock folder',
      },
      diagnostics: {
        title: 'Smart connection checks',
        description: 'Filter checks by Android, iPhone or This PC to pinpoint issues and click Auto-Fix.',
        alt: 'Diagnostics view with platform filters, check results and an Auto-Fix action.',
        caption: 'Diagnostics · iPhone & Android',
      },
      settings: {
        title: 'Audio, language and Android tuning',
        description: 'Refresh output devices, switch between English and Vietnamese, toggle Dark/Light themes and tune Android.',
        alt: 'iDock settings showing audio device refresh, language, theme and Android tuning.',
        caption: 'Settings',
      },
      floating: {
        title: 'Keep your phone in view',
        description: 'Pin your phone screen above other windows and rotate it anytime to watch videos.',
        alt: 'The iDock floating phone window showing a crisp screen with convenient side controls.',
        caption: 'Floating phone window',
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
      image: (locale === 'en' && id !== 'floating' ? 'en/' : '') + showcaseAssets[id].image,
    })),
  };
}

export type ProductShowcaseData = ReturnType<typeof getProductShowcase>;
