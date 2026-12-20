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
    headline: 'Các màn hình trong iDock',
    description: 'Chọn ảnh để xem rõ hơn từng thao tác.',
    listLabel: 'Khám phá các màn hình thực tế của iDock',
    viewImage: 'Xem ảnh lớn',
    openOriginal: 'Mở ảnh gốc',
    closeImage: 'Đóng ảnh',
    imageUnavailable: 'Chưa tải được ảnh xem trước.',
    captureNote: 'Giao diện iDock trên Windows với dữ liệu mẫu',
    light: 'Giao diện Sáng',
    dark: 'Giao diện Tối',
    features: {
      dashboard: {
        title: 'Điều khiển iPhone',
        description: 'Xem pin, điều chỉnh âm lượng hoặc chụp màn hình bằng một nút bấm.',
        alt: 'Mục Thiết bị hiển thị mức pin, kết nối Wi-Fi và các nút điều khiển.',
        caption: 'Thiết bị',
      },
      filesMedia: {
        title: 'Lưu ảnh và video',
        description: 'Chọn từng ảnh hoặc lưu tất cả ảnh mới về máy tính với chất lượng gốc.',
        alt: 'Thư viện ảnh trên iPhone với nút sao lưu ảnh mới.',
        caption: 'Tệp tin · Ảnh và video',
      },
      filesFolder: {
        title: 'Chuyển tài liệu',
        description: 'Mở ứng dụng Tệp trên iPhone để tìm tài liệu đã gửi vào thư mục iDock.',
        alt: 'Thư mục iDock chứa các tệp có thể chuyển giữa iPhone và máy tính.',
        caption: 'Tệp tin · Thư mục iDock',
      },
      diagnostics: {
        title: 'Tìm lỗi kết nối',
        description: 'Xem nguyên nhân iPhone chưa kết nối và cách sửa được gợi ý.',
        alt: 'Mục Kiểm tra hiển thị kết quả và nút Sửa ngay.',
        caption: 'Kiểm tra',
      },
      settings: {
        title: 'Chọn ngôn ngữ và giao diện',
        description: 'Dùng tiếng Việt, tiếng Anh hoặc để iDock chọn theo Windows. Đổi loa và chỉnh kích thước cửa sổ tại đây.',
        alt: 'Cài đặt iDock với các tùy chọn âm thanh, ngôn ngữ và giao diện.',
        caption: 'Cài đặt',
      },
      floating: {
        title: 'Ghim cửa sổ iPhone',
        description: 'Giữ cửa sổ iPhone trên các cửa sổ khác và xoay ngang khi xem video.',
        alt: 'Cửa sổ iPhone nổi của iDock hiển thị màn hình chính sắc nét cùng các nút bấm bên cạnh khung.',
        caption: 'Cửa sổ iPhone nổi',
      },
    },
  },
  en: {
    eyebrow: 'Real App Views',
    headline: 'Explore the app',
    description: 'Select a screenshot for a closer look.',
    listLabel: 'Explore real iDock desktop screens',
    viewImage: 'Enlarge image',
    openOriginal: 'Open original',
    closeImage: 'Close image',
    imageUnavailable: 'Could not load the preview image.',
    captureNote: 'iDock on Windows with sample data',
    light: 'Light theme',
    dark: 'Dark theme',
    features: {
      dashboard: {
        title: 'Control your iPhone',
        description: 'Check the battery, change the volume or take a screenshot.',
        alt: 'The Devices screen shows the battery, Wi-Fi connection and controls.',
        caption: 'Devices',
      },
      filesMedia: {
        title: 'Save photos and videos',
        description: 'Select individual photos or save all new photos at their original quality.',
        alt: 'The iPhone photo library with the option to save new photos.',
        caption: 'Files · Photos and videos',
      },
      filesFolder: {
        title: 'Move documents',
        description: 'Open Files on your iPhone to find documents you sent to the iDock folder.',
        alt: 'The iDock folder showing files shared between iPhone and Windows.',
        caption: 'Files · iDock folder',
      },
      diagnostics: {
        title: 'Find connection problems',
        description: 'See why your iPhone cannot connect and what to try next.',
        alt: 'Connection check results and the button to fix a problem.',
        caption: 'Connection checks',
      },
      settings: {
        title: 'Choose your language and theme',
        description: 'Use English, Vietnamese or your Windows language. Pick a speaker and adjust the window size here, too.',
        alt: 'iDock settings showing audio, language and theme options.',
        caption: 'Settings',
      },
      floating: {
        title: 'Keep your iPhone in view',
        description: 'Keep your iPhone above other windows and rotate it to watch videos.',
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
      image: (locale === 'en' && id !== 'floating' ? 'en/' : '') + showcaseAssets[id].image,
    })),
  };
}

export type ProductShowcaseData = ReturnType<typeof getProductShowcase>;
