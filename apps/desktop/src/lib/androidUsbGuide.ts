import type { ResolvedLanguage } from "./types";

export type AndroidOemGuideKey = "samsung" | "xiaomi" | "oppo" | "vivo" | "google" | "other";

export interface AndroidOemGuideEntry {
  key: AndroidOemGuideKey;
  labelVi: string;
  labelEn: string;
  headlineVi: string;
  headlineEn: string;
  stepsVi: string[];
  stepsEn: string[];
  driverLabelVi?: string;
  driverLabelEn?: string;
  driverUrl?: string;
}

export const WINDOWS_OPTIONAL_UPDATES_URI = "ms-settings:windowsupdate-optionalupdates";

export const ANDROID_UNIVERSAL_USB_STEPS: Record<ResolvedLanguage, string[]> = {
  vi: [
    "Dùng cáp USB truyền dữ liệu (tránh cáp chỉ sạc) và thử đổi cổng USB trực tiếp trên máy tính.",
    "Trên điện thoại, vuốt thanh thông báo và đổi chế độ USB từ 'Chỉ sạc' sang 'Truyền tệp (MTP)'.",
    "Mở khóa màn hình điện thoại, bật 'Gỡ lỗi USB' trong Tùy chọn nhà phát triển rồi bấm 'Cho phép' khi hiện hộp thoại.",
  ],
  en: [
    "Use a data-capable USB cable (not charge-only) and plug directly into a PC USB port.",
    "Pull down the phone notification shade and switch USB mode from 'Charging only' to 'File Transfer (MTP)'.",
    "Unlock your phone, enable 'USB Debugging' in Developer Options, and tap 'Allow' on the prompt.",
  ],
};

export const ANDROID_OEM_GUIDES: AndroidOemGuideEntry[] = [
  {
    key: "samsung",
    labelVi: "Samsung",
    labelEn: "Samsung",
    headlineVi: "Samsung trên Windows thường bắt buộc cài thêm Samsung USB Driver",
    headlineEn: "Samsung phones on Windows typically require Samsung USB Driver",
    stepsVi: [
      "Tải và cài 'Samsung Android USB Driver for Windows' chính hãng (Windows thường chỉ nhận chép ảnh MTP nếu thiếu driver này).",
      "Cài đặt → Thông tin điện thoại → Thông tin phần mềm → chạm 7 lần vào 'Số hiệu bản tạo' để mở Tùy chọn nhà phát triển, sau đó bật 'Gỡ lỗi USB'.",
      "Rút cáp USB, cắm lại, chọn chế độ 'Truyền tệp' và bấm 'Luôn cho phép' trên màn hình Samsung.",
    ],
    stepsEn: [
      "Install the official 'Samsung Android USB Driver for Windows' (without it, Windows often sees file storage only and no ADB interface).",
      "Settings → About phone → Software information → tap 'Build number' 7 times, then enable 'USB debugging' in Developer options.",
      "Unplug and replug the cable, pick 'Transferring files', and tap 'Always allow' on the Samsung screen.",
    ],
    driverLabelVi: "Tải Samsung USB Driver chính hãng",
    driverLabelEn: "Download Official Samsung USB Driver",
    driverUrl: "https://developer.samsung.com/android-usb-driver",
  },
  {
    key: "xiaomi",
    labelVi: "Xiaomi / POCO",
    labelEn: "Xiaomi / POCO",
    headlineVi: "MIUI / HyperOS cần bật thêm mục Gỡ lỗi USB (Cài đặt bảo mật)",
    headlineEn: "MIUI / HyperOS requires enabling USB Debugging (Security settings)",
    stepsVi: [
      "Trong Tùy chọn nhà phát triển, bật 'Gỡ lỗi USB' VÀ bật thêm 'Gỡ lỗi USB (Cài đặt bảo mật)' để điều khiển được chuột & bàn phím.",
      "Khi cắm cáp, chọn chế độ USB 'Truyền tệp (MTP)' thay vì 'Không truyền dữ liệu'.",
      "Nếu Windows vẫn chưa thấy máy, mở Windows Optional Updates bên dưới khi đang cắm cáp để cài driver Android ADB.",
    ],
    stepsEn: [
      "In Developer Options, enable both 'USB debugging' AND 'USB debugging (Security settings)' so PC mouse & keyboard control works.",
      "When plugging in, choose 'File Transfer (MTP)' instead of 'No data transfer'.",
      "If Windows still does not see the phone, open Windows Optional Updates below while plugged in to install the Android ADB driver.",
    ],
  },
  {
    key: "oppo",
    labelVi: "OPPO / Realme / OnePlus",
    labelEn: "OPPO / Realme / OnePlus",
    headlineVi: "ColorOS / OxygenOS hay tự đưa USB về 'Chỉ sạc' & cần Tắt giám sát quyền",
    headlineEn: "ColorOS / OxygenOS resets USB to Charging and needs Permission Monitoring off",
    stepsVi: [
      "Mỗi lần cắm cáp, vuốt thông báo chọn lại 'Truyền tệp / Android Auto' (hệ điều hành thường tự reset về Chỉ sạc).",
      "Trong Tùy chọn nhà phát triển, bật 'Gỡ lỗi USB' và bật thêm 'Tắt giám sát quyền' (Disable permission monitoring) để điều khiển & tắt màn hình đầy đủ.",
      "Nếu Windows chưa nhận giao diện ADB, mở Windows Optional Updates bên dưới để cài driver bổ sung.",
    ],
    stepsEn: [
      "Each time you plug in, switch the USB notification back to 'Transfer files / Android Auto' (ColorOS often resets to Charging only).",
      "In Developer Options, enable 'USB debugging' and turn on 'Disable permission monitoring' for full control and screen-off support.",
      "If Windows still misses the ADB interface, open Windows Optional Updates below to install the driver.",
    ],
  },
  {
    key: "vivo",
    labelVi: "Vivo / iQOO",
    labelEn: "Vivo / iQOO",
    headlineVi: "Funtouch / OriginOS cần bật Gỡ lỗi USB (Cài đặt bảo mật)",
    headlineEn: "Funtouch / OriginOS requires USB Debugging (Security settings)",
    stepsVi: [
      "Trong Tùy chọn nhà phát triển, bật 'Gỡ lỗi USB' và bật thêm 'Gỡ lỗi USB (Cài đặt bảo mật)'.",
      "Đổi chế độ kết nối USB trên điện thoại sang 'Truyền tệp (File Transfer)'.",
      "Nếu vẫn chưa hiện máy trên Windows, mở Windows Optional Updates bên dưới khi đang cắm cáp để cài driver ADB.",
    ],
    stepsEn: [
      "In Developer Options, enable both 'USB debugging' and 'USB debugging (Security settings)'.",
      "Switch the USB mode on your phone to 'File Transfer'.",
      "If Windows still cannot detect it, open Windows Optional Updates below while plugged in to install the ADB driver.",
    ],
  },
  {
    key: "google",
    labelVi: "Google Pixel",
    labelEn: "Google Pixel",
    headlineVi: "Pixel sử dụng Google USB Driver chính hãng trên Windows",
    headlineEn: "Pixel uses the official Google USB Driver on Windows",
    stepsVi: [
      "Bật 'Gỡ lỗi USB' trong Tùy chọn nhà phát triển và đổi chế độ USB sang 'Truyền tệp'.",
      "Nếu Windows không tự cài driver ADB, mở Windows Optional Updates hoặc tải Google USB Driver chính hãng bên dưới.",
      "Rút cáp, cắm lại và chọn 'Luôn cho phép từ máy tính này' trên Pixel.",
    ],
    stepsEn: [
      "Enable 'USB debugging' in Developer Options and set USB mode to 'File Transfer'.",
      "If Windows does not install the ADB driver automatically, open Windows Optional Updates or get the official Google USB Driver below.",
      "Replug the USB cable and tap 'Always allow from this computer' on your Pixel.",
    ],
    driverLabelVi: "Tải Google USB Driver chính hãng",
    driverLabelEn: "Download Official Google USB Driver",
    driverUrl: "https://developer.android.com/studio/run/win-usb",
  },
  {
    key: "other",
    labelVi: "Hãng khác",
    labelEn: "Other Brands",
    headlineVi: "Motorola, Sony, Huawei, Honor, ASUS và các dòng Android khác",
    headlineEn: "Motorola, Sony, Huawei, Honor, ASUS, and other Android devices",
    stepsVi: [
      "Bật 'Gỡ lỗi USB' trong Tùy chọn nhà phát triển và chọn chế độ USB 'Truyền tệp (MTP)'.",
      "Giữ cáp USB đang cắm, mở 'Windows Update → Bản cập nhật tùy chọn (Optional Updates)' để Windows tự tải driver Android ADB của hãng.",
      "Nếu máy đang dùng cùng Wi-Fi, bạn cũng có thể thử ghép nối không dây hoặc mở tab Kiểm tra (Doctor) để xem chi tiết.",
    ],
    stepsEn: [
      "Enable 'USB debugging' in Developer Options and switch USB mode to 'File Transfer (MTP)'.",
      "Keep the cable plugged in and open 'Windows Update → Optional Updates' so Windows fetches the OEM Android ADB driver.",
      "If both devices share the same Wi-Fi, you can also check Diagnostics (Doctor) for detailed readiness status.",
    ],
  },
];
