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
        description: 'Xem pin, chuyển USB/Wi-Fi, chỉnh âm lượng loa máy tính, Home, khóa máy và chụp ảnh.',
        alt: 'Tab Thiết bị của iDock hiển thị mức pin, trạng thái kết nối Wi-Fi, điều khiển âm thanh và các nút thao tác nhanh.',
        caption: 'Tab Thiết bị',
      },
      filesMedia: {
        title: 'Lưới ảnh 4 cột & xuất ảnh gốc qua USB / Wi-Fi',
        description: 'Xem ảnh thu nhỏ, xem trước nhanh, chọn nhiều ảnh hoặc sao lưu ảnh mới gốc 100% không nén.',
        alt: 'Tab Tệp tin của iDock hiển thị lưới ảnh 4 cột qua Wi-Fi với bộ chọn Tự động, USB, Wi-Fi và nút Sao lưu ảnh mới.',
        caption: 'Tab Tệp tin · Lưới ảnh',
      },
      filesFolder: {
        title: 'Thư mục iDock — Kéo thả tệp hai chiều',
        description: 'Kéo thả tệp từ Windows vào thẳng thư mục iDock trên iPhone để mở xem ngay trong ứng dụng Tệp.',
        alt: 'Tab Tệp tin của iDock hiển thị Thư mục iDock với các tệp đã gửi hai chiều giữa Windows và iPhone.',
        caption: 'Tab Tệp tin · Thư mục iDock',
      },
      diagnostics: {
        title: 'Kiểm tra & tự sửa lỗi kết nối',
        description: 'Tự phát hiện nếu thiếu ứng dụng Apple Devices hoặc bị tường lửa chặn, kèm nút sửa nhanh.',
        alt: 'Tab Kiểm tra của iDock hiển thị các bước kiểm tra bằng tiếng Việt dễ hiểu và nút Sửa ngay cho tường lửa.',
        caption: 'Tab Kiểm tra',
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
        description: 'Check battery, swap USB/Wi-Fi, adjust PC audio volume, Home, Lock, or Capture.',
        alt: 'iDock Devices tab showing battery percentage, Wi-Fi status, PC audio controls, and quick action tiles.',
        caption: 'Devices tab',
      },
      filesMedia: {
        title: '4-column Photo Grid over USB & Wi-Fi',
        description: 'Browse thumbnails, preview photos, multi-select, or back up new original photos and videos uncompressed.',
        alt: 'iDock Files tab showing the 4-column photo grid over Wi-Fi with Auto, USB, Wi-Fi switcher and Backup new photos button.',
        caption: 'Files tab · Photo Grid',
      },
      filesFolder: {
        title: 'Dedicated iDock folder — Drag & drop files',
        description: 'Drag files from Windows straight into your iDock folder and open them right inside the iPhone Files app.',
        alt: 'iDock Files tab showing the dedicated iDock folder with two-way files synced between Windows and iPhone.',
        caption: 'Files tab · iDock folder',
      },
      diagnostics: {
        title: 'Built-in check & quick fixes',
        description: 'Spots missing Apple Devices or firewall blocks with a one-click fix button.',
        alt: 'iDock Diagnostics tab showing plain-language connection checks and a one-click firewall fix button.',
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
