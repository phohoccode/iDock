import type { ResolvedLanguage } from "./types";

export interface UiStrings {
  // Tabs
  tabDevices: string;
  tabFiles: string;
  tabDoctor: string;
  tabSettings: string;

  // Header & Window
  tooltipRescan: string;
  tooltipMiniMode: string;
  tooltipExpandMode: string;
  tooltipMinimize: string;
  tooltipMaximize: string;
  tooltipRestore: string;
  tooltipClose: string;
  islandReady: string;
  islandScanning: string;
  islandConnecting: string;
  islandSwitching: string;
  islandScreensActive: (n: number) => string;

  // Devices View
  sectionDevices: string;
  emptyNoDeviceTitle: string;
  emptyNoDeviceDesc: string;
  btnRescan: string;
  btnConnect: string;
  btnConnecting: string;
  btnSwitchDevice: string;
  btnSwitching: string;
  btnDisconnect: string;
  btnShowWindow: string;
  tooltipShowWindow: string;
  toastWindowFocused: string;
  btnEnableWifi: string;
  btnEnablingWifi: string;
  btnWorking: string;
  toastEnablingWifi: (name: string) => string;
  btnPairWifi: string;
  btnActivate: string;
  btnShowOnIphone: string;
  badgeUsb: string;
  badgeWifi: string;
  badgeMirroring: string;
  badgeUnauthorized: string;
  hintAndroidUnauthorized: string;
  hintDeveloperModeOff: string;
  hintDdiNeeded: string;
  hintPairWifiIos: string;
  hintEnableWifiAndroid: string;

  // Multi-session & Controls
  sectionQuickControls: string;
  activeSessionLabel: string;
  ctrlBack: string;
  ctrlHome: string;
  ctrlApps: string;
  ctrlRotate: string;
  ctrlScreenOff: string;
  ctrlScreenOn: string;
  ctrlVolDown: string;
  ctrlVolUp: string;
  ctrlScreenshot: string;
  ctrlPin: string;
  ctrlPinned: string;
  ctrlSmaller: string;
  ctrlLarger: string;
  ctrlLock: string;
  ctrlNotif: string;
  btnRetryWifi: string;
  recoveringWifiTitle: string;

  // Audio card
  sectionAudio: string;
  audioPcOutput: string;
  audioMute: string;
  audioUnmute: string;
  audioAutoMutePhone: string;
  audioDefaultDevice: string;
  audioOutputDevice: string;

  // AirPlay secondary
  airplayTitle: string;
  airplayDesc: string;
  airplayBtn: string;
  airplaySwitchBtn: string;
  airplayRunning: string;
  airplayViewOnlyHint: string;

  // Files View
  sectionFiles: string;
  transportAuto: string;
  transportUsb: string;
  transportWifi: string;
  storageUsedOf: (used: string, total: string) => string;
  storageFree: (free: string) => string;
  exportFolderLabel: string;
  btnChangeFolder: string;
  btnOpenFolder: string;
  btnSwitchToAuto: string;
  tooltipRefreshAudio: string;
  subTabPhotos: string;
  subTabIdockFolder: string;
  filterAll: string;
  filterPhotos: string;
  filterVideos: string;
  viewGrid: string;
  viewList: string;
  btnSelectAll: string;
  btnClearSelect: string;
  btnExportSelected: (n: number) => string;
  btnExportNew: string;
  skipExistingLabel: string;
  badgeSaved: string;
  loadingFiles: string;
  emptyMedia: string;
  emptyFolder: string;
  btnUploadFiles: string;
  btnNewFolder: string;
  newFolderPlaceholder: string;
  btnCreate: string;
  btnCancel: string;
  btnDelete: string;
  confirmDeleteTitle: string;
  btnDownload: string;
  btnOpenExternal: string;
  hostAppLabel: string;
  transferringDownload: string;
  transferringUpload: string;
  transferCancel: string;
  transferDone: (ok: number, skipped: number) => string;
  transferCancelled: string;
  airdropDropTitle: string;
  airdropDropSubtitle: (device: string) => string;
  previewVideoHint: string;

  // Doctor View
  sectionDoctor: string;
  btnRunCheck: string;
  checkingEnv: string;
  doctorPass: string;
  doctorWarn: string;
  doctorFail: string;
  doctorSkipped: string;
  doctorTechDetails: string;
  doctorFilterAll: string;
  doctorFilterAndroid: string;
  doctorFilterIos: string;
  doctorFilterHost: string;
  doctorGroupAndroid: string;
  doctorGroupIos: string;
  doctorGroupHost: string;
  btnAutoFix: string;
  fixing: string;
  toastNoFrameForShot: string;

  // Settings View
  settingsAudioTitle: string;
  settingsAppearanceTitle: string;
  settingsControlsTitle: string;
  settingsAndroidTitle: string;
  settingsAboutTitle: string;
  themeLabel: string;
  themeDark: string;
  themeLight: string;
  langLabel: string;
  langAuto: string;
  alwaysOnTopLabel: string;
  clipboardSyncLabel: string;
  defaultHeightLabel: string;
  vnTypingLabel: string;
  vnPasteLabel: string;
  rightClickLabel: string;
  rightClickBack: string;
  rightClickHome: string;
  rightClickNone: string;
  streamingProfileLabel: string;
  profileAuto: string;
  profileLowLatency: string;
  profileBalanced: string;
  profileHighQuality: string;
  androidFpsLabel: string;
  androidMaxSizeLabel: string;
  androidNative: string;
  androidBitrateLabel: string;
  androidAudioLabel: string;
  androidScreenOffLabel: string;
  androidHevcLabel: string;
  btnResetDefaults: string;
  aboutDesc: string;
  toastSaved: string;
  toastScreenshotSaved: (name: string) => string;
  toastResetDone: string;
  toastAudioDevicesRefreshed: (count: number) => string;
}

const VI: UiStrings = {
  tabDevices: "Thiết bị",
  tabFiles: "Tệp tin",
  tabDoctor: "Kiểm tra",
  tabSettings: "Cài đặt",

  tooltipRescan: "Quét lại thiết bị (F5)",
  tooltipMiniMode: "Thu gọn thành thanh điều khiển nổi",
  tooltipExpandMode: "Mở rộng cửa sổ đầy đủ",
  tooltipMinimize: "Thu nhỏ",
  tooltipMaximize: "Phóng to",
  tooltipRestore: "Khôi phục kích thước",
  tooltipClose: "Đóng iDock",
  islandReady: "iDock · Sẵn sàng",
  islandScanning: "Đang quét thiết bị…",
  islandConnecting: "Đang kết nối màn hình…",
  islandSwitching: "Đang chuyển thiết bị…",
  islandScreensActive: (n) => `${n} màn hình đang bật`,

  sectionDevices: "THIẾT BỊ CỦA BẠN",
  emptyNoDeviceTitle: "Chưa thấy điện thoại nào",
  emptyNoDeviceDesc:
    "Cắm cáp USB hoặc kết nối iPhone / Android cùng mạng Wi-Fi, rồi mở khóa màn hình để bắt đầu.",
  btnRescan: "Quét lại",
  btnConnect: "Chiếu màn hình",
  btnConnecting: "Đang mở…",
  btnSwitchDevice: "Chuyển sang",
  btnSwitching: "Đang chuyển…",
  btnDisconnect: "Ngắt",
  btnShowWindow: "Hiện cửa sổ",
  tooltipShowWindow: "Đưa cửa sổ chiếu màn hình lên trên",
  toastWindowFocused: "Đã hiện cửa sổ chiếu",
  btnEnableWifi: "Bật Wi-Fi",
  btnEnablingWifi: "Đang bật…",
  btnWorking: "Đang xử lý…",
  toastEnablingWifi: (name) => `Đang bật Wi-Fi cho ${name}…`,
  btnPairWifi: "Ghép Wi-Fi",
  btnActivate: "Kích hoạt",
  btnShowOnIphone: "Hiện trên iPhone",
  badgeUsb: "USB",
  badgeWifi: "Wi-Fi",
  badgeMirroring: "Đang chiếu",
  badgeUnauthorized: "Chưa cấp quyền",
  hintAndroidUnauthorized: "Hãy bấm Cho phép Gỡ lỗi USB trên màn hình điện thoại Android.",
  hintDeveloperModeOff: "Cần bật Chế độ nhà phát triển trong Cài đặt trên iPhone.",
  hintDdiNeeded: "Cần kích hoạt kết nối một lần để điều khiển mượt bằng chuột & bàn phím.",
  hintPairWifiIos: "Ghép Wi-Fi một lần qua cáp để lần sau chiếu không cần dây.",
  hintEnableWifiAndroid: "Bật kết nối Wi-Fi để sử dụng Android không cần cắm cáp.",

  sectionQuickControls: "ĐIỀU KHIỂN NHANH",
  activeSessionLabel: "Đang điều khiển",
  ctrlBack: "Quay lại",
  ctrlHome: "Trang chính",
  ctrlApps: "Đa nhiệm",
  ctrlRotate: "Xoay",
  ctrlScreenOff: "Tắt màn",
  ctrlScreenOn: "Bật màn",
  ctrlVolDown: "Giảm âm",
  ctrlVolUp: "Tăng âm",
  ctrlScreenshot: "Chụp ảnh",
  ctrlPin: "Ghim nổi",
  ctrlPinned: "Đang ghim",
  ctrlSmaller: "Thu nhỏ",
  ctrlLarger: "Phóng to",
  ctrlLock: "Khóa máy",
  ctrlNotif: "Thông báo",
  btnRetryWifi: "Thử lại Wi-Fi",
  recoveringWifiTitle: "Kết nối Wi-Fi tạm gián đoạn",

  sectionAudio: "ÂM THANH",
  audioPcOutput: "Phát âm thanh sang loa PC",
  audioMute: "Tắt tiếng",
  audioUnmute: "Bật tiếng",
  audioAutoMutePhone: "Tắt loa điện thoại khi phát sang PC",
  audioDefaultDevice: "Loa mặc định của Windows",
  audioOutputDevice: "Thiết bị phát",

  airplayTitle: "Chiếu nhanh AirPlay",
  airplayDesc: "Không cần cáp · Chỉ xem & nghe",
  airplayBtn: "Mở AirPlay",
  airplaySwitchBtn: "Chuyển AirPlay",
  airplayRunning: "Đang bật",
  airplayViewOnlyHint: "AirPlay chỉ hỗ trợ xem màn hình & nghe âm thanh, dùng các nút cửa sổ bên dưới.",

  sectionFiles: "TỆP TIN & ẢNH",
  transportAuto: "Tự động",
  transportUsb: "USB",
  transportWifi: "Wi-Fi",
  storageUsedOf: (used, total) => `Đã dùng ${used} / ${total}`,
  storageFree: (free) => `Còn trống ${free}`,
  exportFolderLabel: "Lưu về",
  btnChangeFolder: "Đổi",
  btnOpenFolder: "Mở",
  btnSwitchToAuto: "Chuyển sang Tự động",
  tooltipRefreshAudio: "Làm mới danh sách thiết bị âm thanh",
  subTabPhotos: "Ảnh & Video",
  subTabIdockFolder: "Thư mục iDock",
  filterAll: "Tất cả",
  filterPhotos: "Ảnh",
  filterVideos: "Video",
  viewGrid: "Lưới",
  viewList: "Danh sách",
  btnSelectAll: "Chọn tất cả",
  btnClearSelect: "Bỏ chọn",
  btnExportSelected: (n) => `Lưu ${n} mục về máy`,
  btnExportNew: "Lưu ảnh mới",
  skipExistingLabel: "Bỏ qua ảnh đã có",
  badgeSaved: "Đã lưu",
  loadingFiles: "Đang đọc thư viện ảnh và tệp trên điện thoại…",
  emptyMedia: "Chưa thấy ảnh hoặc video nào trong thư mục Camera.",
  emptyFolder: "Thư mục này đang trống. Kéo thả tệp vào đây hoặc bấm Gửi tệp.",
  btnUploadFiles: "Gửi tệp",
  btnNewFolder: "Thư mục mới",
  newFolderPlaceholder: "Nhập tên thư mục…",
  btnCreate: "Tạo",
  btnCancel: "Hủy",
  btnDelete: "Xóa",
  confirmDeleteTitle: "Xác nhận xóa mục này trên điện thoại?",
  btnDownload: "Tải về PC",
  btnOpenExternal: "Mở bằng ứng dụng mặc định",
  hostAppLabel: "Vị trí lưu",
  transferringDownload: "Đang tải tệp về máy tính…",
  transferringUpload: "Đang gửi tệp sang điện thoại…",
  transferCancel: "Dừng",
  transferDone: (ok, skipped) =>
    skipped > 0
      ? `Hoàn tất ${ok} tệp (bỏ qua ${skipped} tệp đã có)`
      : `Hoàn tất chuyển ${ok} tệp`,
  transferCancelled: "Đã hủy quá trình chuyển tệp.",
  airdropDropTitle: "Thả tệp để gửi ngay sang điện thoại",
  airdropDropSubtitle: (dev) => `Sẽ gửi vào thư mục iDock trên ${dev}`,
  previewVideoHint: "Bấm Mở bằng ứng dụng mặc định để xem video đầy đủ",

  sectionDoctor: "KIỂM TRA HỆ THỐNG",
  btnRunCheck: "Kiểm tra lại",
  checkingEnv: "Đang kiểm tra kết nối, driver và phần cứng…",
  doctorPass: "Đạt",
  doctorWarn: "Lưu ý",
  doctorFail: "Cần sửa",
  doctorSkipped: "Chưa áp dụng",
  doctorTechDetails: "Chi tiết kỹ thuật",
  doctorFilterAll: "Tất cả",
  doctorFilterAndroid: "Android",
  doctorFilterIos: "iPhone",
  doctorFilterHost: "Máy tính",
  doctorGroupAndroid: "ANDROID",
  doctorGroupIos: "IPHONE",
  doctorGroupHost: "MÁY TÍNH & MẠNG",
  btnAutoFix: "Tự động sửa",
  fixing: "Đang sửa…",
  toastNoFrameForShot: "Chưa có hình ảnh màn hình để chụp",

  settingsAudioTitle: "Âm thanh",
  settingsAppearanceTitle: "Giao diện & Cửa sổ",
  settingsControlsTitle: "Gõ tiếng Việt & Điều khiển",
  settingsAndroidTitle: "Tối ưu Android",
  settingsAboutTitle: "Giới thiệu iDock",
  themeLabel: "Giao diện",
  themeDark: "Tối",
  themeLight: "Sáng",
  langLabel: "Ngôn ngữ",
  langAuto: "Tự động",
  alwaysOnTopLabel: "Ghim cửa sổ điện thoại trên cùng",
  clipboardSyncLabel: "Đồng bộ sao chép / dán hai chiều",
  defaultHeightLabel: "Chiều cao cửa sổ mặc định",
  vnTypingLabel: "Kiểu gõ tiếng Việt",
  vnPasteLabel: "Dán tự động",
  rightClickLabel: "Chuột phải trên màn hình",
  rightClickBack: "Quay lại",
  rightClickHome: "Trang chính",
  rightClickNone: "Tắt",
  streamingProfileLabel: "Chất lượng hình ảnh",
  profileAuto: "Tự động",
  profileLowLatency: "Siêu nhạy",
  profileBalanced: "Cân bằng",
  profileHighQuality: "Siêu mượt · Sắc nét",
  androidFpsLabel: "Tần số quét",
  androidMaxSizeLabel: "Độ phân giải tối đa",
  androidNative: "Gốc",
  androidBitrateLabel: "Độ nét luồng hình ảnh",
  androidAudioLabel: "Âm thanh Android (từ Android 11)",
  androidScreenOffLabel: "Tự tắt màn hình Android khi chiếu",
  androidHevcLabel: "Giảm băng thông truyền hình ảnh",
  btnResetDefaults: "Khôi phục mặc định",
  aboutDesc: "Chiếu màn hình, điều khiển và chuyển ảnh/tệp mượt mà cho iPhone & Android trên Windows.",
  toastSaved: "Đã lưu cài đặt",
  toastScreenshotSaved: (name) => `Đã lưu ảnh chụp: ${name}`,
  toastResetDone: "Đã khôi phục cài đặt mặc định",
  toastAudioDevicesRefreshed: (count) =>
    count > 0 ? `Đã cập nhật ${count} thiết bị phát` : "Không tìm thấy thiết bị phát nào",
};

const EN: UiStrings = {
  tabDevices: "Devices",
  tabFiles: "Files",
  tabDoctor: "Diagnostics",
  tabSettings: "Settings",

  tooltipRescan: "Rescan devices (F5)",
  tooltipMiniMode: "Switch to floating Mini Bar",
  tooltipExpandMode: "Expand full Control Hub",
  tooltipMinimize: "Minimize",
  tooltipMaximize: "Maximize",
  tooltipRestore: "Restore Size",
  tooltipClose: "Close iDock",
  islandReady: "iDock · Ready",
  islandScanning: "Scanning devices…",
  islandConnecting: "Connecting screen…",
  islandSwitching: "Switching device…",
  islandScreensActive: (n) => `${n} active screens`,

  sectionDevices: "YOUR DEVICES",
  emptyNoDeviceTitle: "No Phone Detected Yet",
  emptyNoDeviceDesc:
    "Connect your iPhone or Android via USB or join the same Wi-Fi network, then unlock your phone.",
  btnRescan: "Rescan",
  btnConnect: "Mirror Screen",
  btnConnecting: "Opening…",
  btnSwitchDevice: "Switch",
  btnSwitching: "Switching…",
  btnDisconnect: "Stop",
  btnShowWindow: "Show Window",
  tooltipShowWindow: "Bring the mirror window to the front",
  toastWindowFocused: "Showing mirror window",
  btnEnableWifi: "Enable Wi-Fi",
  btnEnablingWifi: "Enabling…",
  btnWorking: "Working…",
  toastEnablingWifi: (name) => `Enabling Wi-Fi for ${name}…`,
  btnPairWifi: "Pair Wi-Fi",
  btnActivate: "Activate",
  btnShowOnIphone: "Show on iPhone",
  badgeUsb: "USB",
  badgeWifi: "Wi-Fi",
  badgeMirroring: "Live",
  badgeUnauthorized: "Unauthorized",
  hintAndroidUnauthorized: "Tap Allow on the USB Debugging prompt on your Android phone.",
  hintDeveloperModeOff: "Turn on Developer Mode in iPhone Settings to enable full control.",
  hintDdiNeeded: "One-time activation is required for smooth mouse & keyboard control.",
  hintPairWifiIos: "Pair Wi-Fi once over USB to mirror wirelessly next time.",
  hintEnableWifiAndroid: "Enable Wi-Fi mode to mirror and transfer files without a cable.",

  sectionQuickControls: "QUICK CONTROLS",
  activeSessionLabel: "Controlling",
  ctrlBack: "Back",
  ctrlHome: "Home",
  ctrlApps: "Apps",
  ctrlRotate: "Rotate",
  ctrlScreenOff: "Screen Off",
  ctrlScreenOn: "Screen On",
  ctrlVolDown: "Vol -",
  ctrlVolUp: "Vol +",
  ctrlScreenshot: "Capture",
  ctrlPin: "Pin on Top",
  ctrlPinned: "Pinned",
  ctrlSmaller: "Smaller",
  ctrlLarger: "Larger",
  ctrlLock: "Lock",
  ctrlNotif: "Alerts",
  btnRetryWifi: "Retry Wi-Fi",
  recoveringWifiTitle: "Wi-Fi connection interrupted",

  sectionAudio: "AUDIO",
  audioPcOutput: "Play phone audio on PC",
  audioMute: "Mute",
  audioUnmute: "Unmute",
  audioAutoMutePhone: "Mute phone speaker on connect",
  audioDefaultDevice: "Windows Default",
  audioOutputDevice: "Output Device",

  airplayTitle: "Quick AirPlay",
  airplayDesc: "Cable-free · View & listen only",
  airplayBtn: "Start AirPlay",
  airplaySwitchBtn: "Switch to AirPlay",
  airplayRunning: "Active",
  airplayViewOnlyHint: "AirPlay supports viewing & audio only; use the window controls below.",

  sectionFiles: "FILES & PHOTOS",
  transportAuto: "Auto",
  transportUsb: "USB",
  transportWifi: "Wi-Fi",
  storageUsedOf: (used, total) => `${used} of ${total} used`,
  storageFree: (free) => `${free} free`,
  exportFolderLabel: "Export to",
  btnChangeFolder: "Change",
  btnOpenFolder: "Open",
  btnSwitchToAuto: "Switch to Auto",
  tooltipRefreshAudio: "Refresh audio output devices",
  subTabPhotos: "Photos & Videos",
  subTabIdockFolder: "iDock Folder",
  filterAll: "All",
  filterPhotos: "Photos",
  filterVideos: "Videos",
  viewGrid: "Grid",
  viewList: "List",
  btnSelectAll: "Select All",
  btnClearSelect: "Clear",
  btnExportSelected: (n) => `Save ${n} to PC`,
  btnExportNew: "Save New Photos",
  skipExistingLabel: "Skip already saved",
  badgeSaved: "Saved",
  loadingFiles: "Reading photo library and folders from phone…",
  emptyMedia: "No photos or videos found in Camera Roll yet.",
  emptyFolder: "This folder is empty. Drag & drop files here or click Send Files.",
  btnUploadFiles: "Send Files",
  btnNewFolder: "New Folder",
  newFolderPlaceholder: "Folder name…",
  btnCreate: "Create",
  btnCancel: "Cancel",
  btnDelete: "Delete",
  confirmDeleteTitle: "Delete this item from the phone?",
  btnDownload: "Save to PC",
  btnOpenExternal: "Open in Default App",
  hostAppLabel: "Location",
  transferringDownload: "Saving files to PC…",
  transferringUpload: "Sending files to phone…",
  transferCancel: "Stop",
  transferDone: (ok, skipped) =>
    skipped > 0
      ? `Completed ${ok} files (${skipped} skipped)`
      : `Transferred ${ok} files`,
  transferCancelled: "File transfer cancelled.",
  airdropDropTitle: "Drop files to send instantly",
  airdropDropSubtitle: (dev) => `Sending to iDock folder on ${dev}`,
  previewVideoHint: "Click Open in Default App to play full video",

  sectionDoctor: "SYSTEM DIAGNOSTICS",
  btnRunCheck: "Re-run Checks",
  checkingEnv: "Checking connection, drivers, and hardware acceleration…",
  doctorPass: "Passed",
  doctorWarn: "Notice",
  doctorFail: "Action Needed",
  doctorSkipped: "Not Applicable",
  doctorTechDetails: "Technical details",
  doctorFilterAll: "All",
  doctorFilterAndroid: "Android",
  doctorFilterIos: "iPhone",
  doctorFilterHost: "This PC",
  doctorGroupAndroid: "ANDROID",
  doctorGroupIos: "IPHONE",
  doctorGroupHost: "PC & NETWORK",
  btnAutoFix: "Auto-Fix",
  fixing: "Fixing…",
  toastNoFrameForShot: "No screen frame ready to capture yet",

  settingsAudioTitle: "Audio",
  settingsAppearanceTitle: "Appearance & Window",
  settingsControlsTitle: "Typing & Controls",
  settingsAndroidTitle: "Android Tuning",
  settingsAboutTitle: "About iDock",
  themeLabel: "Appearance",
  themeDark: "Dark",
  themeLight: "Light",
  langLabel: "Language",
  langAuto: "Auto",
  alwaysOnTopLabel: "Keep phone window on top",
  clipboardSyncLabel: "Two-way clipboard sync",
  defaultHeightLabel: "Default window height",
  vnTypingLabel: "Vietnamese Typing",
  vnPasteLabel: "Clipboard",
  rightClickLabel: "Right-click action",
  rightClickBack: "Back",
  rightClickHome: "Home",
  rightClickNone: "Off",
  streamingProfileLabel: "Video Quality",
  profileAuto: "Auto",
  profileLowLatency: "Fastest",
  profileBalanced: "Balanced",
  profileHighQuality: "Ultra Smooth",
  androidFpsLabel: "Frame Rate",
  androidMaxSizeLabel: "Max Resolution",
  androidNative: "Native",
  androidBitrateLabel: "Video Clarity",
  androidAudioLabel: "Android Audio (Android 11+)",
  androidScreenOffLabel: "Turn off Android screen while mirroring",
  androidHevcLabel: "Bandwidth-saving video mode",
  btnResetDefaults: "Reset to Defaults",
  aboutDesc: "Smooth screen mirroring, control, and file transfer for iPhone & Android on Windows.",
  toastSaved: "Settings saved",
  toastScreenshotSaved: (name) => `Saved screenshot: ${name}`,
  toastResetDone: "Restored default settings",
  toastAudioDevicesRefreshed: (count) =>
    count > 0
      ? `Updated ${count} audio output device${count > 1 ? "s" : ""}`
      : "No audio output devices found",
};

export function getStrings(lang: ResolvedLanguage): UiStrings {
  return lang === "en" ? EN : VI;
}
