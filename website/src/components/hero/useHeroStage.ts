import { useCallback, useEffect, useRef, useState, type ComponentProps } from 'react';
import type ControlHubWindow from './ControlHubWindow';
import type FloatingPhoneWindow from './FloatingPhoneWindow';
import type {
  ActivePhoneApp,
  DoctorCheckItem,
  DoctorFilter,
  FileTransportPref,
  FilesSubTab,
  HeroSimCopy,
  HubTab,
  MediaFilter,
  MediaViewMode,
  PhoneApp,
  SimFolderItem,
  SimMediaItem,
  SimPlatform,
  TransportChannel,
} from './types';
import { musicAudioEngine, SIM_TRACKS } from './webAudioSynth';

export type HeroPresetId = 'display' | 'input' | 'audio' | 'photos' | 'files' | 'handoff';

export const HERO_SIM_COPY: Record<'en' | 'vi', HeroSimCopy> = {
  vi: {
    deviceName: 'iPhone của tôi',
    deviceSubtitle: 'iPhone 16 Pro · iOS 18',
    androidDeviceName: 'Android của tôi',
    androidDeviceSubtitle: 'Android 14 · Không dây',
    disconnect: 'Ngắt',
    connect: 'Chiếu màn hình',
    switchDevice: 'Chuyển sang',
    showWindow: 'Hiện cửa sổ',
    liveBadge: 'Đang chiếu',
    sectionControlCenter: 'ĐIỀU KHIỂN NHANH',
    tiles: {
      home: 'Home',
      switcher: 'Đa nhiệm',
      lock: 'Khóa máy',
      screenOff: 'Tắt màn',
      screenOn: 'Bật màn',
      screenshot: 'Chụp ảnh',
      pin: 'Ghim nổi',
      zoomOut: 'Thu nhỏ',
      zoomIn: 'Phóng to',
      rotate: 'Xoay 90°',
    },
    audioLabel: 'Âm thanh iPhone',
    androidAudioLabel: 'Âm thanh Android',
    refreshAudioLabel: 'Làm mới thiết bị phát',
    mute: 'Tắt tiếng',
    muted: 'Đã tắt tiếng',
    doctorFilters: {
      all: 'Tất cả',
      ios: 'iPhone',
      android: 'Android',
      host: 'Máy tính',
    },
    androidScreenOffBanner: 'Màn hình máy thật đang tắt',
    quickSetup: 'THIẾT LẬP NHANH',
    devModeTitle: 'Chế độ nhà phát triển',
    devModeSub: 'Đã bật để dùng chuột và bàn phím',
    devModeBadge: 'Đã bật',
    airplayTitle: 'Chỉ xem màn hình (AirPlay)',
    airplaySub: 'Xem và nghe trên máy tính',
    airplayOpen: 'Chỉ xem AirPlay',
    airplayActive: 'Đang AirPlay',
    ddiTitle: 'Điều khiển iPhone',
    ddiSub: 'Sẵn sàng nhận thao tác',
    ddiBadge: 'Sẵn sàng',
    wirelessTitle: 'Dùng cáp hoặc Wi-Fi',
    wirelessSubWifi: 'Đang dùng Wi-Fi',
    wirelessSubUsb: 'Đang dùng cáp USB',
    switchUsb: 'Chuyển qua USB',
    switchWifi: 'Chuyển qua Wi-Fi',
    tabs: {
      devices: 'Thiết bị',
      files: 'Tệp tin',
      doctor: 'Kiểm tra',
      settings: 'Cài đặt',
    },
    files: {
      header: 'ẢNH VÀ TỆP',
      auto: 'Tự động',
      refresh: 'Làm mới',
      storageSummary: '162.0 GB / 256.0 GB · Trống 94.0 GB',
      saveTo: 'Lưu về',
      open: 'Mở',
      change: 'Đổi',
      mediaTab: 'Ảnh & Video',
      folderTab: 'Thư mục iDock',
      filterAll: 'Tất cả',
      filterPhoto: 'Ảnh',
      filterVideo: 'Video',
      selectAll: 'Chọn tất cả',
      clearSel: 'Bỏ chọn',
      viewGrid: 'Lưới',
      viewList: 'Danh sách',
      downloadSel: 'Lưu',
      backupNew: 'Sao lưu mới',
      folderTitle: 'Thư mục iDock trên iPhone',
      folderPath: 'Mở trên iPhone: Tệp › Trên iPhone › iDock',
      changeHost: 'Đổi nơi chứa',
      newFolder: 'Thư mục mới',
      sendFile: 'Gửi tệp',
      dropMedia: 'Kéo ảnh vào đây để thử lưu về máy',
      dragFile: 'Kéo tệp mẫu vào thư mục bên dưới',
      defaultBadge: 'Mặc định',
      downloadItem: 'Tải',
      deleteItem: 'Xóa',
      doneBadge: 'Hoàn tất',
      dismiss: 'Đóng',
    },
    doctorTitle: 'KIỂM TRA KẾT NỐI',
    doctorSummaryWarn: 'Có một mục cần kiểm tra.',
    doctorSummaryOk: 'Đã sẵn sàng kết nối.',
    rescan: 'Quét lại',
    fixNow: 'Sửa ngay',
    badgeOk: 'Tốt',
    badgeWarn: 'Lưu ý',
    settings: {
      audioSection: 'ÂM THANH',
      pcAudio: 'Nghe qua loa máy tính',
      autoMute: 'Tự tắt loa iPhone khi kết nối',
      autoMuteHint: 'Tránh vọng tiếng khi nghe âm thanh qua loa máy tính.',
      volumeLabel: 'Âm lượng',
      speakerLabel: 'Chọn loa',
      windowSection: 'GIAO DIỆN & CỬA SỔ',
      language: 'Ngôn ngữ',
      autoLanguage: 'Tự động',
      themeLabel: 'Giao diện',
      darkMode: 'Tối',
      lightMode: 'Sáng',
      pinTop: 'Ghim iPhone luôn nổi trên cùng',
      clipboardSync: 'Sao chép và dán hai chiều',
      windowSize: 'Kích thước cửa sổ mặc định',
      inputSection: 'BÀN PHÍM',
      typingMode: 'Kiểu gõ tiếng Việt',
    },
    mobileSwitchHub: 'Điều khiển',
    mobileSwitchPhone: 'iPhone',
    phoneDisconnectedTitle: 'Chưa kết nối iPhone',
    phoneDisconnectedSub: 'Chọn Kết nối trong bảng điều khiển.',
    phoneAirplayBanner: 'AirPlay chỉ cho phép xem và nghe',
    phoneLockedTitle: 'Đã khóa màn hình iPhone',
    phoneLockedSub: 'Chạm để mở khóa',
    phoneLockDate: 'Thứ Ba, 15 tháng 12',
    phoneApps: {
      notes: 'Ghi chú',
      music: 'Nhạc',
      messages: 'Tin nhắn',
      safari: 'Safari',
      photos: 'Ảnh',
      files: 'Tệp',
      settings: 'Cài đặt',
      calendar: 'Lịch',
      camera: 'Camera',
    },
    notesSampleTitle: 'Ghi chú tiếng Việt (iDock)',
    notesInitial: 'Xin chào! Đang gõ tiếng Việt từ bàn phím laptop sang iPhone.',
    notesPlaceholder: 'Thử gõ chữ hoặc bấm nút dán bên dưới...',
    notesQuickChips: ['Tiếng Việt có dấu', 'Gõ rất mượt!'],
    notesPasteBtn: 'Dán Ctrl+V',
    musicTitle: 'Midnight City (Live)',
    musicArtist: 'Đang phát ra loa Windows',
    musicHint: 'Thử kéo âm lượng hoặc bấm Xoay 90° bên trái',
    toasts: {
      home: 'Đã bấm nút Home',
      switcher: 'Mở trình đa nhiệm',
      locked: 'Đã khóa màn hình',
      unlocked: 'Đã mở khóa iPhone',
      screenshot: 'Đã lưu ảnh chụp màn hình',
      pinOn: 'Đã ghim cửa sổ trên cùng',
      pinOff: 'Đã bỏ ghim cửa sổ',
      rotated: 'Đã xoay khung iPhone 90°',
      zoomed: 'Đã đổi tỉ lệ cửa sổ',
      disconnected: 'Đã ngắt kết nối',
      connected: 'Đã kết nối lại',
      airplayOn: 'Đang chạy AirPlay (Chỉ xem)',
      airplayOff: 'Đã quay lại điều khiển đầy đủ',
      airplayBlocked: 'Dùng cáp hoặc Wi-Fi để điều khiển',
      hotswapWifi: 'Đã chuyển sang Wi-Fi',
      hotswapUsb: 'Đã chuyển sang cáp USB',
      fixed: 'Đã mở quyền tường lửa Windows',
      rescanned: 'Đã kiểm tra xong',
      pasted: 'Đã dán nội dung từ máy tính',
      silentOn: 'Đã bật chế độ Im lặng',
      silentOff: 'Đã bật chuông iPhone',
      switcherCleared: 'Đã đóng các ứng dụng đang mở',
      hudOn: 'Đã hiện thông số mẫu',
      hudOff: 'Đã ẩn thông số',
      backedUp: 'Đã sao lưu ảnh gốc 100%',
      fileSent: 'Đã gửi tệp sang Thư mục iDock',
      folderCreated: 'Đã tạo thư mục con mới',
      fileDownloaded: 'Đã lưu tệp về Windows',
      fileDeleted: 'Đã xóa khỏi Thư mục iDock',
      windowFocused: 'Đã hiện cửa sổ chiếu',
      switchedAndroid: 'Đã chuyển sang Android',
      switchedIos: 'Đã chuyển sang iPhone',
      screenOff: 'Đã tắt màn hình máy thật',
      screenOn: 'Đã bật lại màn hình máy',
      audioRefreshed: 'Đã cập nhật 3 thiết bị phát',
    },
  },
  en: {
    deviceName: 'My iPhone',
    deviceSubtitle: 'iPhone 16 Pro · iOS 18',
    androidDeviceName: 'My Android',
    androidDeviceSubtitle: 'Android 14 · Wireless',
    disconnect: 'Stop',
    connect: 'Mirror Screen',
    switchDevice: 'Switch',
    showWindow: 'Show Window',
    liveBadge: 'Live',
    sectionControlCenter: 'QUICK CONTROLS',
    tiles: {
      home: 'Home',
      switcher: 'Switcher',
      lock: 'Lock',
      screenOff: 'Screen Off',
      screenOn: 'Screen On',
      screenshot: 'Capture',
      pin: 'Pin Top',
      zoomOut: 'Smaller',
      zoomIn: 'Larger',
      rotate: 'Rotate 90°',
    },
    audioLabel: 'iPhone Audio',
    androidAudioLabel: 'Android Audio',
    refreshAudioLabel: 'Refresh audio output devices',
    mute: 'Mute',
    muted: 'Muted',
    doctorFilters: {
      all: 'All',
      ios: 'iPhone',
      android: 'Android',
      host: 'PC',
    },
    androidScreenOffBanner: 'Physical screen is off',
    quickSetup: 'QUICK SETUP',
    devModeTitle: 'Developer Mode',
    devModeSub: 'Ready for mouse and keyboard control',
    devModeBadge: 'Active',
    airplayTitle: 'View-Only Screen (AirPlay)',
    airplaySub: 'Watch and listen on your computer',
    airplayOpen: 'AirPlay View',
    airplayActive: 'AirPlay On',
    ddiTitle: 'Control your iPhone',
    ddiSub: 'Ready for your input',
    ddiBadge: 'Ready',
    wirelessTitle: 'Use USB or Wi-Fi',
    wirelessSubWifi: 'Connected over Wi-Fi',
    wirelessSubUsb: 'Connected by USB',
    switchUsb: 'Switch to USB',
    switchWifi: 'Switch to Wi-Fi',
    tabs: {
      devices: 'Devices',
      files: 'Files',
      doctor: 'Checks',
      settings: 'Settings',
    },
    files: {
      header: 'PHOTOS AND FILES',
      auto: 'Auto',
      refresh: 'Refresh',
      storageSummary: '162.0 GB / 256.0 GB · 94.0 GB free',
      saveTo: 'Save to',
      open: 'Open',
      change: 'Change',
      mediaTab: 'Photos & Videos',
      folderTab: 'iDock Folder',
      filterAll: 'All',
      filterPhoto: 'Photos',
      filterVideo: 'Videos',
      selectAll: 'Select all',
      clearSel: 'Clear',
      viewGrid: 'Grid',
      viewList: 'List',
      downloadSel: 'Save',
      backupNew: 'Backup new',
      folderTitle: 'iDock folder on iPhone',
      folderPath: 'Open on iPhone: Files › On My iPhone › iDock',
      changeHost: 'Change location',
      newFolder: 'New folder',
      sendFile: 'Send file',
      dropMedia: 'Drop a photo here to try saving it to your PC',
      dragFile: 'Drag a sample file to the folder below',
      defaultBadge: 'Default',
      downloadItem: 'Save',
      deleteItem: 'Delete',
      doneBadge: 'Done',
      dismiss: 'Close',
    },
    doctorTitle: 'CONNECTION CHECKS',
    doctorSummaryWarn: 'One item needs your attention.',
    doctorSummaryOk: 'Ready to connect.',
    rescan: 'Rescan',
    fixNow: 'Fix Now',
    badgeOk: 'Good',
    badgeWarn: 'Check',
    settings: {
      audioSection: 'AUDIO',
      pcAudio: 'Play sound on computer',
      autoMute: 'Auto-mute iPhone speaker on connect',
      autoMuteHint: 'Prevents echo while listening on your Windows speakers.',
      volumeLabel: 'Volume',
      speakerLabel: 'Output device',
      windowSection: 'APPEARANCE & WINDOW',
      language: 'Language',
      autoLanguage: 'Auto',
      themeLabel: 'Theme',
      darkMode: 'Dark',
      lightMode: 'Light',
      pinTop: 'Keep iPhone window always on top',
      clipboardSync: 'Copy and paste both ways',
      windowSize: 'Default window height',
      inputSection: 'KEYBOARD',
      typingMode: 'Vietnamese typing',
    },
    mobileSwitchHub: 'Controls',
    mobileSwitchPhone: 'iPhone',
    phoneDisconnectedTitle: 'iPhone Disconnected',
    phoneDisconnectedSub: 'Select Connect in the control panel.',
    phoneAirplayBanner: 'AirPlay lets you watch and listen only',
    phoneLockedTitle: 'iPhone Locked',
    phoneLockedSub: 'Tap to unlock',
    phoneLockDate: 'Tuesday, Dec 15',
    phoneApps: {
      notes: 'Notes',
      music: 'Music',
      messages: 'Messages',
      safari: 'Safari',
      photos: 'Photos',
      files: 'Files',
      settings: 'Settings',
      calendar: 'Calendar',
      camera: 'Camera',
    },
    notesSampleTitle: 'Live Laptop Typing (iDock)',
    notesInitial: 'Hello! Typing directly from my Windows laptop keyboard into iPhone.',
    notesPlaceholder: 'Type here or click Paste Ctrl+V...',
    notesQuickChips: ['Xin chào!', 'Super smooth!'],
    notesPasteBtn: 'Paste Ctrl+V',
    musicTitle: 'Midnight City (Live)',
    musicArtist: 'Playing on Windows Speakers',
    musicHint: 'Try adjusting Volume or Rotate 90° on the left',
    toasts: {
      home: 'Sent Home button',
      switcher: 'Opened App Switcher',
      locked: 'Locked iPhone screen',
      unlocked: 'Unlocked iPhone',
      screenshot: 'Saved screenshot',
      pinOn: 'Pinned window on top',
      pinOff: 'Unpinned window',
      rotated: 'Rotated window 90°',
      zoomed: 'Updated window scale',
      disconnected: 'Session disconnected',
      connected: 'Reconnected',
      airplayOn: 'Switched to AirPlay',
      airplayOff: 'Returned to Full Control',
      airplayBlocked: 'Use USB or Wi-Fi for control',
      hotswapWifi: 'Switched to Wi-Fi',
      hotswapUsb: 'Switched to USB',
      fixed: 'Added Windows Firewall rule',
      rescanned: 'Checks complete',
      pasted: 'Pasted from your PC',
      silentOn: 'Silent mode enabled',
      silentOff: 'Ringer enabled',
      switcherCleared: 'Closed open apps',
      hudOn: 'Showing sample readings',
      hudOff: 'Readings hidden',
      backedUp: 'Backed up original photos',
      fileSent: 'Sent file to iDock folder',
      folderCreated: 'Created new subfolder',
      fileDownloaded: 'Saved file to Windows',
      fileDeleted: 'Removed from iDock folder',
      windowFocused: 'Showing mirror window',
      switchedAndroid: 'Switched to Android',
      switchedIos: 'Switched to iPhone',
      screenOff: 'Phone screen turned off',
      screenOn: 'Phone screen turned on',
      audioRefreshed: 'Updated 3 audio output devices',
    },
  },
};

function initialChecks(locale: 'en' | 'vi'): DoctorCheckItem[] {
  const isVi = locale === 'vi';
  return [
    {
      id: 'amds',
      platform: 'ios',
      title: isVi ? 'Kết nối iPhone qua cáp' : 'iPhone USB connection',
      summary: isVi ? 'Apple Devices đang chạy bình thường.' : 'Apple Devices is ready to connect your iPhone.',
      status: 'pass',
    },
    {
      id: 'android-usb',
      platform: 'android',
      title: isVi ? 'Kết nối Android (Gỡ lỗi USB)' : 'Android USB & Wi-Fi',
      summary: isVi ? 'Sẵn sàng chiếu màn hình, âm thanh và tệp tin cho Android.' : 'Ready to mirror screen, audio and files for Android.',
      status: 'pass',
    },
    {
      id: 'devmode',
      platform: 'ios',
      title: isVi ? 'Chế độ nhà phát triển' : 'Developer Mode',
      summary: isVi ? 'Đã bật — sẵn sàng điều khiển chuột và bàn phím từ máy tính.' : 'Enabled — ready for mouse and keyboard control.',
      status: 'pass',
    },
    {
      id: 'firewall',
      platform: 'host',
      title: isVi ? 'Tìm điện thoại qua Wi-Fi' : 'Find phones over Wi-Fi',
      summary: isVi ? 'Tường lửa Windows có thể đang chặn kết nối Wi-Fi hoặc AirPlay.' : 'Windows Firewall may be blocking Wi-Fi or AirPlay.',
      hint: isVi ? 'Bấm Sửa ngay để tự động mở quyền cho iDock.' : 'Click Fix Now to allow iDock in Windows Firewall.',
      status: 'warn',
      fixable: true,
    },
    {
      id: 'gpu',
      platform: 'host',
      title: isVi ? 'Hiển thị hình ảnh' : 'Video playback',
      summary: isVi ? 'Máy tính có thể hiển thị video mượt từ điện thoại.' : 'Your computer can display smooth video from your phone.',
      status: 'pass',
    },
  ];
}

function initialMediaItems(): SimMediaItem[] {
  return [
    { id: 'm1', name: 'IMG_4821.HEIC', kind: 'photo', size: '3.3 MB', backedUp: true, gradient: 'linear-gradient(155deg, #fb923c 0%, #f97316 45%, #7c2d12 100%)' },
    { id: 'm2', name: 'VID_4820.MOV', kind: 'video', size: '50.5 MB', backedUp: false, gradient: 'linear-gradient(155deg, #38bdf8 0%, #0284c7 48%, #0c4a6e 100%)' },
    { id: 'm3', name: 'IMG_4819.HEIC', kind: 'photo', size: '2.8 MB', backedUp: false, gradient: 'linear-gradient(155deg, #2dd4bf 0%, #0f766e 50%, #134e4a 100%)' },
    { id: 'm4', name: 'IMG_4818.JPG', kind: 'photo', size: '3.9 MB', backedUp: true, gradient: 'linear-gradient(155deg, #f9a8d4 0%, #db2777 52%, #500724 100%)' },
    { id: 'm5', name: 'IMG_4817.HEIC', kind: 'photo', size: '1.9 MB', backedUp: false, gradient: 'linear-gradient(155deg, #86efac 0%, #15803d 55%, #052e16 100%)' },
    { id: 'm6', name: 'VID_4816.MP4', kind: 'video', size: '17.6 MB', backedUp: false, gradient: 'linear-gradient(155deg, #c084fc 0%, #7e22ce 50%, #3b0764 100%)' },
    { id: 'm7', name: 'IMG_4815.HEIC', kind: 'photo', size: '3.0 MB', backedUp: true, gradient: 'linear-gradient(155deg, #fcd34d 0%, #d97706 52%, #451a03 100%)' },
    { id: 'm8', name: 'IMG_4814.JPG', kind: 'photo', size: '2.5 MB', backedUp: false, gradient: 'linear-gradient(155deg, #93c5fd 0%, #2563eb 52%, #172554 100%)' },
  ];
}

function initialFolderItems(): SimFolderItem[] {
  return [
    { id: 'f1', name: 'CongViec', kind: 'folder', isDefault: true },
    { id: 'f2', name: 'BaoCao_Q4_2026.pdf', kind: 'file', size: '4.6 MB' },
    { id: 'f3', name: 'Slide_GioiThieu.pptx', kind: 'file', size: '11.9 MB' },
    { id: 'f4', name: 'GhiChu_Hop.txt', kind: 'file', size: '18 KB' },
  ];
}

const SAMPLE_SEND_FILES = [
  { name: 'HopDong_2026.pdf', size: '2.4 MB' },
  { name: 'Anh_DuLich_Goc.zip', size: '14.2 MB' },
  { name: 'TaiLieu_ThuyetTrinh.pptx', size: '6.8 MB' },
];

export function useHeroStage({
  locale,
  screenshotsBase = '/screenshots/',
}: {
  locale: 'en' | 'vi';
  screenshotsBase?: string;
}) {
  // In the simulation the page locale stands in for the Windows language.
  const [language, setLanguage] = useState<'auto' | 'vi' | 'en'>('auto');
  const hubLocale = language === 'auto' ? locale : language;
  const copy = HERO_SIM_COPY[hubLocale];
  const isVi = hubLocale === 'vi';
  const speakers = isVi
    ? ['Mặc định hệ thống', 'Loa Realtek Audio', 'Tai nghe USB']
    : ['System Default', 'Realtek Speakers', 'USB Headset'];

  const [platform, setPlatform] = useState<SimPlatform>('ios');
  const [androidScreenOff, setAndroidScreenOff] = useState(false);
  const [doctorFilter, setDoctorFilter] = useState<DoctorFilter>('all');
  const [refreshingAudio, setRefreshingAudio] = useState(false);

  const [channel, setChannel] = useState<TransportChannel>('wifi');
  const [connected, setConnected] = useState(true);
  const [hubTab, setHubTab] = useState<HubTab>('devices');
  const [hubDark, setHubDark] = useState(true);
  const [mobilePane, setMobilePane] = useState<'hub' | 'phone'>('phone');

  const [pinned, setPinned] = useState(true);
  const [landscape, setLandscape] = useState(false);
  const [zoomLevel, setZoomLevel] = useState<0 | 1 | 2>(1);
  const [locked, setLocked] = useState(false);
  const [appSwitcher, setAppSwitcher] = useState(false);
  const [activeApp, setActiveApp] = useState<PhoneApp>('home');
  const [recentApps, setRecentApps] = useState<ActivePhoneApp[]>(['files', 'notes', 'music', 'messages']);
  const [hudVisible, setHudVisible] = useState(false);

  const [silent, setSilent] = useState(false);
  const [pcAudioEnabled, setPcAudioEnabled] = useState(true);
  const [pcMuted, setPcMuted] = useState(false);
  const [pcVolume, setPcVolume] = useState(90);
  const [autoMutePhone, setAutoMutePhone] = useState(true);
  const [clipboardSync, setClipboardSync] = useState(true);
  const [windowHeightPx, setWindowHeightPx] = useState(820);
  const [typingMode, setTypingMode] = useState<'vni' | 'telex'>('vni');
  const [speakerIndex, setSpeakerIndex] = useState(0);

  // v0.6.0 Files Tab State
  const [fileTransport, setFileTransport] = useState<FileTransportPref>('auto');
  const [filesSubTab, setFilesSubTab] = useState<FilesSubTab>('media');
  const [mediaFilter, setMediaFilter] = useState<MediaFilter>('all');
  const [mediaViewMode, setMediaViewMode] = useState<MediaViewMode>('grid');
  const [mediaItems, setMediaItems] = useState<SimMediaItem[]>(() => initialMediaItems());
  const [selectedMediaIds, setSelectedMediaIds] = useState<string[]>(['m1', 'm3']);
  const [folderItems, setFolderItems] = useState<SimFolderItem[]>(() => initialFolderItems());
  const [filesBanner, setFilesBanner] = useState<string | null>(null);
  const sendCounterRef = useRef(0);
  const folderCounterRef = useRef(1);

  const [noteText, setNoteText] = useState(copy.notesInitial);
  const [musicPlaying, setMusicPlaying] = useState(true);
  const [trackIndex, setTrackIndex] = useState(0);
  const [flash, setFlash] = useState(false);
  const [hasInteracted, setHasInteracted] = useState(false);

  const [hubToast, setHubToast] = useState<{ text: string; isError?: boolean } | null>(null);
  const [phoneHudToast, setPhoneHudToast] = useState<string | null>(null);
  const [volumeHudVisible, setVolumeHudVisible] = useState(false);
  const [phoneRingerLevel, setPhoneRingerLevel] = useState(70);

  const [doctorRunning, setDoctorRunning] = useState(false);
  const [firewallFixed, setFirewallFixed] = useState(false);
  const checks = initialChecks(hubLocale);
  const firewall = checks.find((item) => item.id === 'firewall');
  if (firewallFixed && firewall) {
    firewall.status = 'pass';
    firewall.fixable = false;
    firewall.hint = undefined;
    firewall.summary = isVi ? 'Đã cho phép iDock qua tường lửa Windows.' : 'Allowed iDock through Windows Firewall.';
  }

  const toastTimerRef = useRef<number | null>(null);
  const phoneToastTimerRef = useRef<number | null>(null);
  const volHudTimerRef = useRef<number | null>(null);

  const flashToast = useCallback((text: string, isError = false) => {
    setHubToast({ text, isError });
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setHubToast(null), 2000);
  }, []);

  const flashPhoneToast = useCallback((text: string) => {
    setPhoneHudToast(text);
    if (phoneToastTimerRef.current) window.clearTimeout(phoneToastTimerRef.current);
    phoneToastTimerRef.current = window.setTimeout(() => setPhoneHudToast(null), 1700);
  }, []);

  const applyPreset = useCallback(
    (preset: HeroPresetId) => {
      setHasInteracted(true);
      setConnected(true);
      setLocked(false);
      setAppSwitcher(false);
      setFilesBanner(null);

      if (preset === 'display') {
        setHubTab('devices');
        setChannel('wifi');
        setActiveApp('home');
        setLandscape((v) => !v);
        flashToast(copy.toasts.rotated);
      } else if (preset === 'input') {
        setHubTab('devices');
        setChannel('usb');
        setLandscape(false);
        setActiveApp('notes');
        setRecentApps((prev) => ['notes', ...prev.filter((item) => item !== 'notes')]);
        flashToast(isVi ? 'Sẵn sàng gõ tiếng Việt & dán chữ' : 'Typing & Paste Ready');
      } else if (preset === 'audio') {
        setHubTab('devices');
        setPcAudioEnabled(true);
        setPcMuted(false);
        setMusicPlaying(true);
        setActiveApp('music');
        setRecentApps((prev) => ['music', ...prev.filter((item) => item !== 'music')]);
        setLandscape(true);
        flashToast(isVi ? `Âm lượng: ${pcVolume}%` : `Volume: ${pcVolume}%`);
      } else if (preset === 'photos') {
        setLandscape(false);
        setHubTab('files');
        setFilesSubTab('media');
        setMediaViewMode('grid');
        setMobilePane('hub');
        flashToast(isVi ? 'Chọn ảnh để lưu bản gốc' : 'Choose photos to save');
      } else if (preset === 'files') {
        setLandscape(false);
        setHubTab('files');
        setFilesSubTab('folder');
        setActiveApp('files');
        setRecentApps((prev) => ['files', ...prev.filter((item) => item !== 'files')]);
        setMobilePane('hub');
        flashToast(isVi ? 'Thử kéo tệp vào thư mục iDock' : 'Try dragging a file into iDock');
      } else if (preset === 'handoff') {
        setHubTab('devices');
        setLandscape(false);
        setActiveApp('home');
        setChannel((prev) => {
          const next = prev === 'usb' ? 'wifi' : 'usb';
          flashToast(next === 'wifi' ? copy.toasts.hotswapWifi : copy.toasts.hotswapUsb);
          return next;
        });
      }
    },
    [copy, flashToast, isVi, pcVolume]
  );

  useEffect(() => {
    const onPreset = (ev: Event) => {
      const preset = (ev as CustomEvent<{ preset?: string }>).detail?.preset;
      if (
        preset === 'display' ||
        preset === 'input' ||
        preset === 'audio' ||
        preset === 'photos' ||
        preset === 'files' ||
        preset === 'handoff'
      ) {
        applyPreset(preset);
      }
    };

    window.addEventListener('idock:hero-preset', onPreset);
    return () => window.removeEventListener('idock:hero-preset', onPreset);
  }, [applyPreset]);

  useEffect(() => {
    const playing =
      connected && !locked && activeApp === 'music' && musicPlaying && pcAudioEnabled && !pcMuted;
    const track = SIM_TRACKS[((trackIndex % SIM_TRACKS.length) + SIM_TRACKS.length) % SIM_TRACKS.length];
    musicAudioEngine.sync(playing, pcVolume / 100, track);
  }, [connected, locked, activeApp, musicPlaying, pcAudioEnabled, pcMuted, pcVolume, trackIndex]);

  useEffect(() => {
    return () => {
      musicAudioEngine.stop();
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
      if (phoneToastTimerRef.current) window.clearTimeout(phoneToastTimerRef.current);
      if (volHudTimerRef.current) window.clearTimeout(volHudTimerRef.current);
    };
  }, []);

  const handleToggleConnect = () => {
    setHasInteracted(true);
    const next = !connected;
    setConnected(next);
    if (!next) {
      setLocked(false);
      setAppSwitcher(false);
      flashToast(copy.toasts.disconnected, true);
    } else {
      flashToast(copy.toasts.connected);
    }
  };

  const ensureControllable = () => {
    if (!connected) {
      flashToast(copy.phoneDisconnectedTitle, true);
      return false;
    }
    if (channel === 'airplay') {
      flashToast(copy.toasts.airplayBlocked, true);
      flashPhoneToast(copy.toasts.airplayBlocked);
      return false;
    }
    return true;
  };

  const handleHome = () => {
    setHasInteracted(true);
    if (!ensureControllable()) return;
    setLocked(false);
    setAppSwitcher(false);
    setActiveApp('home');
    flashToast(copy.toasts.home);
  };

  const handleSwitcher = () => {
    setHasInteracted(true);
    if (!ensureControllable()) return;
    setLocked(false);
    setAppSwitcher((v) => !v);
    flashToast(copy.toasts.switcher);
  };

  const handleToggleLock = () => {
    setHasInteracted(true);
    if (!ensureControllable()) return;
    setAppSwitcher(false);
    const next = !locked;
    setLocked(next);
    flashToast(next ? copy.toasts.locked : copy.toasts.unlocked);
  };

  const handleScreenshot = () => {
    setHasInteracted(true);
    if (!connected) {
      flashToast(copy.phoneDisconnectedTitle, true);
      return;
    }
    setFlash(true);
    window.setTimeout(() => setFlash(false), 200);
    flashToast(copy.toasts.screenshot);
    flashPhoneToast(copy.toasts.screenshot);
  };

  const handleTogglePin = () => {
    setHasInteracted(true);
    const next = !pinned;
    setPinned(next);
    flashToast(next ? copy.toasts.pinOn : copy.toasts.pinOff);
  };

  const handleZoom = (delta: -1 | 1) => {
    setHasInteracted(true);
    const next = Math.max(0, Math.min(2, zoomLevel + delta)) as 0 | 1 | 2;
    setZoomLevel(next);
    flashToast(copy.toasts.zoomed);
  };

  const handleRotate = () => {
    setHasInteracted(true);
    setLandscape((v) => !v);
    flashToast(copy.toasts.rotated);
  };

  const handleToggleHud = () => {
    setHasInteracted(true);
    setHudVisible((prev) => {
      const next = !prev;
      flashToast(next ? copy.toasts.hudOn : copy.toasts.hudOff);
      return next;
    });
  };

  const handleSideButton = (btn: 'silent' | 'volUp' | 'volDown' | 'power') => {
    setHasInteracted(true);
    if (!ensureControllable()) return;
    if (btn === 'power') {
      handleToggleLock();
      return;
    }
    if (btn === 'silent') {
      const next = !silent;
      setSilent(next);
      flashToast(next ? copy.toasts.silentOn : copy.toasts.silentOff);
      flashPhoneToast(next ? copy.toasts.silentOn : copy.toasts.silentOff);
      return;
    }
    const delta = btn === 'volUp' ? 12 : -12;
    const nextRinger = Math.max(0, Math.min(100, phoneRingerLevel + delta));
    setPhoneRingerLevel(nextRinger);
    setVolumeHudVisible(true);
    if (volHudTimerRef.current) window.clearTimeout(volHudTimerRef.current);
    volHudTimerRef.current = window.setTimeout(() => setVolumeHudVisible(false), 1500);
  };

  const handleToggleAirPlay = () => {
    setHasInteracted(true);
    setConnected(true);
    if (channel === 'airplay') {
      setChannel('wifi');
      flashToast(copy.toasts.airplayOff);
    } else {
      setChannel('airplay');
      setAppSwitcher(false);
      flashToast(copy.toasts.airplayOn);
    }
  };

  const handleSwitchTransport = () => {
    setHasInteracted(true);
    setConnected(true);
    const next = channel === 'usb' ? 'wifi' : 'usb';
    setChannel(next);
    flashToast(next === 'wifi' ? copy.toasts.hotswapWifi : copy.toasts.hotswapUsb);
  };

  const handleRescanDoctor = () => {
    setHasInteracted(true);
    setHubTab('doctor');
    setDoctorRunning(true);
    window.setTimeout(() => {
      setDoctorRunning(false);
      flashToast(copy.toasts.rescanned);
    }, 550);
  };

  const handleFixDoctor = (id: string) => {
    setHasInteracted(true);
    if (id === 'firewall') setFirewallFixed(true);
    flashToast(copy.toasts.fixed);
  };

  // v0.6.0 Files Tab Handlers
  const handleToggleMediaSelect = (id: string) => {
    setHasInteracted(true);
    setSelectedMediaIds((prev) => (prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id]));
  };

  const handleToggleSelectAllMedia = () => {
    setHasInteracted(true);
    const visibleIds = mediaItems
      .filter((item) => mediaFilter === 'all' || item.kind === mediaFilter)
      .map((item) => item.id);
    const allSelected = visibleIds.length > 0 && visibleIds.every((id) => selectedMediaIds.includes(id));
    setSelectedMediaIds(allSelected ? [] : visibleIds);
  };

  const handleDownloadSelectedMedia = (id?: string) => {
    const ids = id ? [id] : selectedMediaIds;
    if (!ids.length) return;
    setHasInteracted(true);
    const count = ids.length;
    setMediaItems((prev) =>
      prev.map((item) => (ids.includes(item.id) ? { ...item, backedUp: true } : item))
    );
    setSelectedMediaIds((prev) => prev.filter((item) => !ids.includes(item)));
    setFilesBanner(
      isVi ? `Đã lưu ${count} bản gốc vào thư mục iDock trên máy tính` : `Saved ${count} ${count === 1 ? 'original' : 'originals'} to the iDock folder on your computer`
    );
    flashToast(copy.toasts.backedUp);
  };

  const handleBackupNewMedia = () => {
    setHasInteracted(true);
    const unbackedCount = mediaItems.filter((item) => !item.backedUp).length;
    setMediaItems((prev) => prev.map((item) => ({ ...item, backedUp: true })));
    setSelectedMediaIds([]);
    setFilesBanner(
      unbackedCount > 0
        ? isVi
          ? `Đã sao lưu ${unbackedCount} ảnh & video mới về Windows`
          : `Backed up ${unbackedCount} new original items to Windows`
        : isVi
        ? 'Tất cả ảnh & video đã được sao lưu gốc'
        : 'All photos & videos are already backed up'
    );
    flashToast(copy.toasts.backedUp);
  };

  const handleSendSampleFile = () => {
    setHasInteracted(true);
    const sample = SAMPLE_SEND_FILES[sendCounterRef.current % SAMPLE_SEND_FILES.length];
    sendCounterRef.current += 1;
    const newItem: SimFolderItem = {
      id: `sent-${Date.now()}-${sendCounterRef.current}`,
      name: sample.name,
      kind: 'file',
      size: sample.size,
    };
    setFolderItems((prev) => [newItem, ...prev]);
    setFilesBanner(
      isVi
        ? `Đã gửi ${sample.name} → iDock`
        : `Sent ${sample.name} → iDock`
    );
    flashToast(copy.toasts.fileSent);
    if (connected && channel !== 'airplay') {
      setLocked(false);
      setAppSwitcher(false);
      setActiveApp('files');
      flashPhoneToast(isVi ? `Nhận tệp: ${sample.name}` : `Received: ${sample.name}`);
    }
  };

  const handleCreateFolder = () => {
    setHasInteracted(true);
    const num = folderCounterRef.current++;
    const name = isVi ? `DuAn_${num}` : `Project_${num}`;
    setFolderItems((prev) => [{ id: `dir-${Date.now()}-${num}`, name, kind: 'folder' }, ...prev]);
    setFilesBanner(isVi ? `Đã tạo thư mục ${name} trong iDock` : `Created folder ${name} in iDock`);
    flashToast(copy.toasts.folderCreated);
  };

  const handleDownloadFolderItem = (item: SimFolderItem) => {
    setHasInteracted(true);
    setFilesBanner(
      isVi ? `Đã lưu ${item.name} về máy tính Windows` : `Saved ${item.name} to Windows`
    );
    flashToast(copy.toasts.fileDownloaded);
  };

  const handleDeleteFolderItem = (id: string) => {
    setHasInteracted(true);
    setFolderItems((prev) => prev.filter((item) => item.id !== id));
    flashToast(copy.toasts.fileDeleted);
  };

  const handleRefreshFiles = () => {
    setHasInteracted(true);
    flashToast(isVi ? 'Đã làm mới danh sách tệp' : 'Refreshed files list');
  };

  const handleSwitchPlatform = (target: SimPlatform) => {
    setHasInteracted(true);
    setPlatform(target);
    setConnected(true);
    setLocked(false);
    setAppSwitcher(false);
    setAndroidScreenOff(false);
    if (target === 'android' && channel === 'airplay') {
      setChannel('wifi');
    }
    const msg = target === 'android' ? copy.toasts.switchedAndroid : copy.toasts.switchedIos;
    flashToast(msg);
    flashPhoneToast(msg);
  };

  const handleFocusWindow = () => {
    setHasInteracted(true);
    flashToast(copy.toasts.windowFocused);
    flashPhoneToast(copy.toasts.windowFocused);
  };

  const handleToggleAndroidScreenOff = () => {
    setHasInteracted(true);
    setAndroidScreenOff((prev) => {
      const next = !prev;
      const msg = next ? copy.toasts.screenOff : copy.toasts.screenOn;
      flashToast(msg);
      flashPhoneToast(msg);
      return next;
    });
  };

  const handleRefreshAudio = () => {
    if (refreshingAudio) return;
    setHasInteracted(true);
    setRefreshingAudio(true);
    window.setTimeout(() => {
      setRefreshingAudio(false);
      flashToast(copy.toasts.audioRefreshed);
    }, 420);
  };

  const controlHubProps: ComponentProps<typeof ControlHubWindow> = {
    copy,
    locale: hubLocale,
    language,
    onLanguageChange: (next) => {
      setLanguage(next);
      setFilesBanner(null);
      setHubToast(null);
      setHasInteracted(true);
    },
    platform,
    androidScreenOff,
    doctorFilter,
    refreshingAudio,
    channel,
    connected,
    hubTab,
    hubDark,
    pinned,
    landscape,
    zoomLevel,
    pcAudioEnabled,
    pcMuted,
    pcVolume,
    autoMutePhone,
    clipboardSync,
    windowHeightPx,
    typingMode,
    speakerName: speakers[speakerIndex],
    speakers,
    toast: hubToast,
    doctorRunning,
    checks,
    fileTransport,
    filesSubTab,
    mediaFilter,
    mediaViewMode,
    mediaItems,
    selectedMediaIds,
    folderItems,
    filesBanner,
    onSetHubTab: (t) => {
      setHasInteracted(true);
      setHubTab(t);
    },
    onToggleConnect: handleToggleConnect,
    onSwitchPlatform: handleSwitchPlatform,
    onFocusWindow: handleFocusWindow,
    onToggleAndroidScreenOff: handleToggleAndroidScreenOff,
    onSetDoctorFilter: (f) => {
      setHasInteracted(true);
      setDoctorFilter(f);
    },
    onRefreshAudio: handleRefreshAudio,
    onHome: handleHome,
    onSwitcher: handleSwitcher,
    onToggleLock: handleToggleLock,
    onScreenshot: handleScreenshot,
    onTogglePin: handleTogglePin,
    onZoomOut: () => handleZoom(-1),
    onZoomIn: () => handleZoom(1),
    onRotate: handleRotate,
    onTogglePcAudio: () => {
      setHasInteracted(true);
      setPcAudioEnabled((v) => !v);
    },
    onToggleMute: () => {
      setHasInteracted(true);
      setPcMuted((m) => !m);
    },
    onVolumeChange: (v) => {
      setHasInteracted(true);
      setPcMuted(false);
      setPcAudioEnabled(true);
      setPcVolume(v);
    },
    onToggleAutoMutePhone: () => {
      setHasInteracted(true);
      setAutoMutePhone((v) => !v);
    },
    onToggleClipboardSync: () => {
      setHasInteracted(true);
      setClipboardSync((v) => !v);
    },
    onWindowHeightChange: (px) => {
      setHasInteracted(true);
      setWindowHeightPx(px);
    },
    onSpeakerChange: (s) => {
      setHasInteracted(true);
      setSpeakerIndex(speakers.indexOf(s));
      flashToast(s);
    },
    onTypingModeChange: (m) => {
      setHasInteracted(true);
      setTypingMode(m);
      flashToast(m.toUpperCase());
    },
    onThemeChange: (d) => {
      setHasInteracted(true);
      setHubDark(d);
    },
    onToggleAirPlay: handleToggleAirPlay,
    onSwitchTransport: handleSwitchTransport,
    onRescanDoctor: handleRescanDoctor,
    onFixDoctor: handleFixDoctor,
    onSetFileTransport: (pref) => {
      setHasInteracted(true);
      setFileTransport(pref);
    },
    onSetFilesSubTab: (tab) => {
      setHasInteracted(true);
      setFilesSubTab(tab);
    },
    onSetMediaFilter: (filter) => {
      setHasInteracted(true);
      setMediaFilter(filter);
    },
    onSetMediaViewMode: (mode) => {
      setHasInteracted(true);
      setMediaViewMode(mode);
    },
    onToggleMediaSelect: handleToggleMediaSelect,
    onToggleSelectAllMedia: handleToggleSelectAllMedia,
    onDownloadSelectedMedia: handleDownloadSelectedMedia,
    onBackupNewMedia: handleBackupNewMedia,
    onCreateFolder: handleCreateFolder,
    onSendSampleFile: handleSendSampleFile,
    onDownloadFolderItem: handleDownloadFolderItem,
    onDeleteFolderItem: handleDeleteFolderItem,
    onDismissBanner: () => setFilesBanner(null),
    onRefreshFiles: handleRefreshFiles,
  };

  const phoneWindowProps: ComponentProps<typeof FloatingPhoneWindow> = {
    copy: HERO_SIM_COPY[locale],
    locale,
    screenshotsBase,
    platform,
    androidScreenOff,
    channel,
    connected,
    pinned,
    landscape,
    zoomLevel,
    locked,
    appSwitcher,
    activeApp,
    recentApps,
    silent,
    pcAudioEnabled,
    pcMuted,
    pcVolume,
    autoMutePhone,
    typingMode,
    noteText,
    musicPlaying,
    trackIndex,
    flash,
    hudToast: phoneHudToast,
    volumeHudVisible,
    phoneRingerLevel,
    hasInteracted,
    hudVisible,
    folderItems,
    onToggleHud: handleToggleHud,
    onUserInteract: () => setHasInteracted(true),
    onOpenApp: (app) => {
      setHasInteracted(true);
      setAppSwitcher(false);
      setActiveApp(app);
      if (app !== 'home') {
        setRecentApps((prev) => [app, ...prev.filter((item) => item !== app)]);
      }
    },
    onCloseRecentApp: (app) => {
      setHasInteracted(true);
      if (app === 'music') {
        setMusicPlaying(false);
      }
      const nextRecent = recentApps.filter((item) => item !== app);
      setRecentApps(nextRecent);
      if (nextRecent.length === 0) {
        setAppSwitcher(false);
        setActiveApp('home');
      } else if (activeApp === app) {
        setActiveApp('home');
      }
      const closedLabel = isVi ? `Đã đóng ${copy.phoneApps[app]}` : `Closed ${copy.phoneApps[app]}`;
      flashToast(closedLabel);
      flashPhoneToast(closedLabel);
    },
    onClearAllApps: () => {
      setHasInteracted(true);
      setMusicPlaying(false);
      setRecentApps([]);
      setActiveApp('home');
      setAppSwitcher(false);
      flashToast(copy.toasts.switcherCleared);
      flashPhoneToast(copy.toasts.switcherCleared);
    },
    onGoHome: handleHome,
    onOpenSwitcher: () => {
      setHasInteracted(true);
      if (!ensureControllable()) return;
      setLocked(false);
      setAppSwitcher(true);
      flashToast(copy.toasts.switcher);
    },
    onUnlock: () => {
      setLocked(false);
      flashToast(copy.toasts.unlocked);
    },
    onToggleSideButton: handleSideButton,
    onClosePhone: handleToggleConnect,
    onNoteChange: (val) => setNoteText(val),
    onInsertQuickNote: (chip) => setNoteText((prev) => (prev.trim() ? `${prev.trim()} ${chip}` : chip)),
    onPasteNote: () => {
      const clip = isVi ? ' [Đã dán từ máy tính]' : ' [Pasted from PC]';
      setNoteText((prev) => prev + clip);
      flashToast(copy.toasts.pasted);
      flashPhoneToast(copy.toasts.pasted);
    },
    onToggleMusic: () => setMusicPlaying((p) => !p),
    onStepTrack: (delta) => {
      setHasInteracted(true);
      setTrackIndex((i) => (i + delta + SIM_TRACKS.length) % SIM_TRACKS.length);
    },
    onCapturePhoto: handleScreenshot,
    onTapIconFeedback: (lbl) => {
      flashPhoneToast(lbl);
    },
  };

  const resetDemo = useCallback(() => {
    musicAudioEngine.stop();
    setPlatform('ios');
    setAndroidScreenOff(false);
    setDoctorFilter('all');
    setRefreshingAudio(false);
    setChannel('wifi');
    setConnected(true);
    setHubTab('devices');
    setHubDark(true);
    setMobilePane('phone');
    setPinned(true);
    setLandscape(false);
    setZoomLevel(1);
    setLocked(false);
    setAppSwitcher(false);
    setActiveApp('home');
    setRecentApps(['files', 'notes', 'music', 'messages']);
    setHudVisible(false);
    setSilent(false);
    setPcAudioEnabled(true);
    setPcMuted(false);
    setPcVolume(90);
    setAutoMutePhone(true);
    setClipboardSync(true);
    setWindowHeightPx(820);
    setTypingMode('vni');
    setSpeakerIndex(0);
    setLanguage('auto');
    sendCounterRef.current = 0;
    folderCounterRef.current = 1;
    setFileTransport('auto');
    setFilesSubTab('media');
    setMediaFilter('all');
    setMediaViewMode('grid');
    setMediaItems(initialMediaItems());
    setSelectedMediaIds(['m1', 'm3']);
    setFolderItems(initialFolderItems());
    setFilesBanner(null);
    setNoteText(HERO_SIM_COPY[locale].notesInitial);
    setMusicPlaying(true);
    setTrackIndex(0);
    setFlash(false);
    setHubToast(null);
    setPhoneHudToast(null);
    setVolumeHudVisible(false);
    setPhoneRingerLevel(70);
    setDoctorRunning(false);
    setFirewallFixed(false);
    setHasInteracted(false);
  }, [locale]);

  return {
    copy: HERO_SIM_COPY[locale],
    channel,
    connected,
    landscape,
    activeApp,
    musicPlaying,
    mobilePane,
    setMobilePane,
    applyPreset,
    resetDemo,
    hasInteracted,
    controlHubProps,
    phoneWindowProps,
  };
}
