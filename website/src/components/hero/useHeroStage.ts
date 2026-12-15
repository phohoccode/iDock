import { useCallback, useEffect, useRef, useState, type ComponentProps } from 'react';
import type ControlHubWindow from './ControlHubWindow';
import type FloatingPhoneWindow from './FloatingPhoneWindow';
import type {
  ActivePhoneApp,
  DoctorCheckItem,
  FileTransportPref,
  FilesSubTab,
  HeroSimCopy,
  HubTab,
  MediaFilter,
  MediaViewMode,
  PhoneApp,
  SimFolderItem,
  SimMediaItem,
  TransportChannel,
} from './types';
import { musicAudioEngine, SIM_TRACKS } from './webAudioSynth';

export type HeroPresetId = 'display' | 'input' | 'audio' | 'photos' | 'files' | 'handoff';

export const HERO_SIM_COPY: Record<'en' | 'vi', HeroSimCopy> = {
  vi: {
    deviceName: 'iPhone của tôi',
    deviceSubtitle: 'iPhone 16 Pro · iOS 18',
    disconnect: 'Ngắt',
    connect: 'Kết nối',
    sectionControlCenter: 'ĐIỀU KHIỂN NHANH',
    tiles: {
      home: 'Home',
      switcher: 'Đa nhiệm',
      lock: 'Khóa máy',
      screenshot: 'Chụp ảnh',
      pin: 'Ghim nổi',
      zoomOut: 'Thu nhỏ',
      zoomIn: 'Phóng to',
      rotate: 'Xoay 90°',
    },
    audioLabel: 'Âm thanh iPhone',
    mute: 'Tắt tiếng',
    muted: 'Đã tắt tiếng',
    quickSetup: 'THIẾT LẬP NHANH',
    devModeTitle: 'Chế độ nhà phát triển',
    devModeSub: 'Đã bật — sẵn sàng chuột & bàn phím PC',
    devModeBadge: 'Đã bật',
    airplayTitle: 'Chỉ xem màn hình (AirPlay)',
    airplaySub: 'Chiếu hình + âm thanh không cần cấu hình',
    airplayOpen: 'Chỉ xem AirPlay',
    airplayActive: 'Đang AirPlay',
    ddiTitle: 'Kết nối iPhone nâng cao',
    ddiSub: 'Đã sẵn sàng điều khiển mượt 60 hình/giây',
    ddiBadge: 'Sẵn sàng',
    wirelessTitle: 'Chuyển nhanh USB ↔ Wi-Fi',
    wirelessSubWifi: 'Đang kết nối & điều khiển qua Wi-Fi',
    wirelessSubUsb: 'Đang kết nối trực tiếp qua cáp USB',
    switchUsb: 'Chuyển qua USB',
    switchWifi: 'Chuyển qua Wi-Fi',
    tabs: {
      devices: 'Thiết bị',
      files: 'Tệp tin',
      doctor: 'Kiểm tra',
      settings: 'Cài đặt',
    },
    files: {
      header: 'TỆP TIN & ẢNH',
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
      downloadSel: 'Tải chọn',
      backupNew: 'Sao lưu mới',
      folderTitle: 'Thư mục iDock trên iPhone',
      folderPath: 'Mở trên iPhone: Tệp › Trên iPhone › iDock',
      changeHost: 'Đổi nơi chứa',
      newFolder: 'Thư mục mới',
      sendFile: 'Gửi tệp',
      defaultBadge: 'Mặc định',
      downloadItem: 'Tải',
      deleteItem: 'Xóa',
      doneBadge: 'Hoàn tất',
      dismiss: 'Đóng',
    },
    doctorTitle: 'KIỂM TRA HỆ THỐNG',
    doctorSummaryWarn: 'Hệ thống cơ bản sẵn sàng, có vài điểm nhỏ nên kiểm tra.',
    doctorSummaryOk: 'Tất cả tầng kết nối đã sẵn sàng — mượt mà qua USB & Wi-Fi.',
    rescan: 'Quét lại',
    fixNow: 'Sửa ngay',
    badgeOk: 'Tốt',
    badgeWarn: 'Lưu ý',
    settings: {
      audioSection: 'ÂM THANH',
      pcAudio: 'Phát âm thanh iPhone ra loa máy tính',
      autoMute: 'Tự tắt loa iPhone khi kết nối',
      autoMuteHint: 'Tránh vọng tiếng khi nghe âm thanh qua loa máy tính.',
      volumeLabel: 'Âm lượng',
      speakerLabel: 'Loa đầu ra',
      refreshLabel: 'Làm mới',
      windowSection: 'GIAO DIỆN & CỬA SỔ',
      themeLabel: 'Giao diện',
      darkMode: 'Tối',
      lightMode: 'Sáng',
      pinTop: 'Ghim iPhone luôn nổi trên cùng',
      clipboardSync: 'Sao chép & dán hai chiều (Ctrl+C / V)',
      windowSize: 'Kích thước cửa sổ mặc định',
      inputSection: 'BÀN PHÍM',
      typingMode: 'Kiểu gõ tiếng Việt',
    },
    mobileSwitchHub: 'Bảng điều khiển',
    mobileSwitchPhone: 'Màn hình iPhone',
    phoneDisconnectedTitle: 'Chưa kết nối iPhone',
    phoneDisconnectedSub: 'Bấm Kết nối ở Bảng điều khiển để bắt đầu.',
    phoneAirplayBanner: 'AirPlay Chỉ xem · Hỗ trợ hình + âm thanh trên PC',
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
      connected: 'Đã kết nối lại mượt mà',
      airplayOn: 'Đang chạy AirPlay (Chỉ xem)',
      airplayOff: 'Đã quay lại điều khiển đầy đủ',
      airplayBlocked: 'AirPlay chỉ xem — chuyển USB/Wi-Fi để chạm',
      hotswapWifi: 'Đã chuyển sang Wi-Fi mượt mà',
      hotswapUsb: 'Đã chuyển sang cáp USB siêu nét',
      fixed: 'Đã mở quyền tường lửa Windows',
      rescanned: 'Đã quét xong hệ thống',
      pasted: 'Đã dán nội dung từ máy tính',
      silentOn: 'Đã bật chế độ Im lặng',
      silentOff: 'Đã bật chuông iPhone',
      switcherCleared: 'Đã đóng các ứng dụng đang mở',
      hudOn: 'Đã bật HUD thông số (60 FPS)',
      hudOff: 'Đã ẩn HUD thông số',
      backedUp: 'Đã sao lưu ảnh gốc 100%',
      fileSent: 'Đã gửi tệp sang Thư mục iDock',
      folderCreated: 'Đã tạo thư mục con mới',
      fileDownloaded: 'Đã lưu tệp về Windows',
      fileDeleted: 'Đã xóa khỏi Thư mục iDock',
    },
  },
  en: {
    deviceName: 'My iPhone',
    deviceSubtitle: 'iPhone 16 Pro · iOS 18',
    disconnect: 'Disconnect',
    connect: 'Connect',
    sectionControlCenter: 'QUICK CONTROLS',
    tiles: {
      home: 'Home',
      switcher: 'Switcher',
      lock: 'Lock',
      screenshot: 'Capture',
      pin: 'Pin Top',
      zoomOut: 'Smaller',
      zoomIn: 'Larger',
      rotate: 'Rotate 90°',
    },
    audioLabel: 'iPhone Audio',
    mute: 'Mute',
    muted: 'Muted',
    quickSetup: 'QUICK SETUP',
    devModeTitle: 'Developer Mode',
    devModeSub: 'Enabled — mouse & keyboard ready',
    devModeBadge: 'Active',
    airplayTitle: 'View-Only Screen (AirPlay)',
    airplaySub: 'Video + audio without phone setup',
    airplayOpen: 'AirPlay View',
    airplayActive: 'AirPlay On',
    ddiTitle: 'iPhone Direct Link',
    ddiSub: 'Ready for smooth 60fps control',
    ddiBadge: 'Ready',
    wirelessTitle: 'Switch USB ↔ Wi-Fi',
    wirelessSubWifi: 'Connected & controlling over Wi-Fi',
    wirelessSubUsb: 'Streaming live over USB cable',
    switchUsb: 'Switch to USB',
    switchWifi: 'Switch to Wi-Fi',
    tabs: {
      devices: 'Devices',
      files: 'Files',
      doctor: 'Checks',
      settings: 'Settings',
    },
    files: {
      header: 'FILES & PHOTOS',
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
      defaultBadge: 'Default',
      downloadItem: 'Save',
      deleteItem: 'Delete',
      doneBadge: 'Done',
      dismiss: 'Close',
    },
    doctorTitle: 'SYSTEM DIAGNOSTICS',
    doctorSummaryWarn: 'System is mostly ready, with 1 minor item worth checking.',
    doctorSummaryOk: 'All checks passed — ready for smooth USB & Wi-Fi sessions.',
    rescan: 'Rescan',
    fixNow: 'Fix Now',
    badgeOk: 'Good',
    badgeWarn: 'Check',
    settings: {
      audioSection: 'AUDIO',
      pcAudio: 'Play iPhone audio on PC speakers',
      autoMute: 'Auto-mute iPhone speaker on connect',
      autoMuteHint: 'Prevents echo while listening on your Windows speakers.',
      volumeLabel: 'Volume',
      speakerLabel: 'Output Speaker',
      refreshLabel: 'Refresh',
      windowSection: 'APPEARANCE & WINDOW',
      themeLabel: 'Theme',
      darkMode: 'Dark',
      lightMode: 'Light',
      pinTop: 'Keep iPhone window always on top',
      clipboardSync: 'Two-way copy & paste (Ctrl+C / V)',
      windowSize: 'Default window height',
      inputSection: 'KEYBOARD',
      typingMode: 'Vietnamese typing mode',
    },
    mobileSwitchHub: 'Control Hub',
    mobileSwitchPhone: 'iPhone Screen',
    phoneDisconnectedTitle: 'iPhone Disconnected',
    phoneDisconnectedSub: 'Click Connect in Control Hub to start.',
    phoneAirplayBanner: 'AirPlay View-Only · PC video + audio active',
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
      connected: 'Reconnected smoothly',
      airplayOn: 'Switched to AirPlay',
      airplayOff: 'Returned to Full Control',
      airplayBlocked: 'AirPlay is view-only — use USB/Wi-Fi to tap',
      hotswapWifi: 'Switched to smooth Wi-Fi',
      hotswapUsb: 'Switched to crisp USB cable',
      fixed: 'Added Windows Firewall rule',
      rescanned: 'System check completed',
      pasted: 'Pasted from your PC',
      silentOn: 'Silent mode enabled',
      silentOff: 'Ringer enabled',
      switcherCleared: 'Closed open apps',
      hudOn: 'Live HUD enabled (60 FPS)',
      hudOff: 'Live HUD hidden',
      backedUp: 'Backed up original photos',
      fileSent: 'Sent file to iDock folder',
      folderCreated: 'Created new subfolder',
      fileDownloaded: 'Saved file to Windows',
      fileDeleted: 'Removed from iDock folder',
    },
  },
};

function initialChecks(locale: 'en' | 'vi'): DoctorCheckItem[] {
  const isVi = locale === 'vi';
  return [
    {
      id: 'amds',
      title: isVi ? 'Dịch vụ kết nối Apple' : 'Apple Devices Service',
      summary: isVi ? 'Ứng dụng hỗ trợ kết nối iPhone của Apple đang chạy bình thường.' : 'Apple USB connection service is running normally.',
      status: 'pass',
    },
    {
      id: 'devmode',
      title: isVi ? 'Chế độ nhà phát triển' : 'Developer Mode',
      summary: isVi ? 'Đã bật — sẵn sàng điều khiển chuột và bàn phím từ máy tính.' : 'Enabled — ready for mouse and keyboard control.',
      status: 'pass',
    },
    {
      id: 'control',
      title: isVi ? 'Quyền điều khiển iPhone' : 'iPhone Control Permission',
      summary: isVi ? 'iPhone đã sẵn sàng truyền hình ảnh và nhận thao tác trực tiếp.' : 'iPhone is ready for live display and direct input.',
      status: 'pass',
    },
    {
      id: 'firewall',
      title: isVi ? 'Tường lửa & tìm iPhone' : 'Firewall & Discovery',
      summary: isVi ? 'Tường lửa Windows có thể đang chặn kết nối Wi-Fi hoặc AirPlay.' : 'Windows Firewall may block wireless Wi-Fi or AirPlay discovery.',
      hint: isVi ? 'Bấm Sửa ngay để tự động mở quyền cho iDock.' : 'Click Fix Now to allow iDock in Windows Firewall.',
      status: 'warn',
      fixable: true,
    },
    {
      id: 'gpu',
      title: isVi ? 'Card đồ họa hiển thị' : 'Graphics Hardware Decode',
      summary: isVi ? 'Card đồ họa hỗ trợ tăng tốc hiển thị mượt mà.' : 'GPU hardware video acceleration is ready.',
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
  const copy = HERO_SIM_COPY[locale];
  const isVi = locale === 'vi';
  const speakers = isVi
    ? ['Mặc định hệ thống', 'Loa Realtek Audio', 'Tai nghe USB']
    : ['System Default', 'Realtek Speakers', 'USB Headset'];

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
  const [speakerName, setSpeakerName] = useState(speakers[0]);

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
  const [checks, setChecks] = useState<DoctorCheckItem[]>(() => initialChecks(locale));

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
        flashToast(isVi ? `Âm thanh PC: ${pcVolume}%` : `PC Audio: ${pcVolume}%`);
      } else if (preset === 'photos') {
        setLandscape(false);
        setHubTab('files');
        setFilesSubTab('media');
        setMediaViewMode('grid');
        setMobilePane('hub');
        flashToast(isVi ? 'Lưới ảnh 4 cột · Xuất ảnh gốc' : '4-Column Photo Grid');
      } else if (preset === 'files') {
        setLandscape(false);
        setHubTab('files');
        setFilesSubTab('folder');
        setActiveApp('files');
        setRecentApps((prev) => ['files', ...prev.filter((item) => item !== 'files')]);
        setMobilePane('hub');
        flashToast(isVi ? 'Thư mục iDock đồng bộ hai chiều' : 'Two-way iDock Folder');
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
    setChecks((prev) =>
      prev.map((c) =>
        c.id === id
          ? {
              ...c,
              status: 'pass',
              summary: isVi
                ? 'Đã mở quyền tường lửa Windows cho Wi-Fi & AirPlay.'
                : 'Allowed iDock through Windows Firewall for Wi-Fi & AirPlay.',
            }
          : c
      )
    );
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

  const handleDownloadSelectedMedia = () => {
    setHasInteracted(true);
    if (selectedMediaIds.length === 0) return;
    const count = selectedMediaIds.length;
    setMediaItems((prev) =>
      prev.map((item) => (selectedMediaIds.includes(item.id) ? { ...item, backedUp: true } : item))
    );
    setSelectedMediaIds([]);
    setFilesBanner(
      isVi ? `Đã xuất ${count} mục gốc → ...\\Pictures\\iDock` : `Exported ${count} original items → ...\\Pictures\\iDock`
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

  const controlHubProps: ComponentProps<typeof ControlHubWindow> = {
    copy,
    locale,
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
    speakerName,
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
      setSpeakerName(s);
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
    copy,
    locale,
    screenshotsBase,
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
      const clip = isVi ? ' [Đã dán từ PC]' : ' [Pasted from PC]';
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
    setSpeakerName(speakers[0]);
    setFileTransport('auto');
    setFilesSubTab('media');
    setMediaFilter('all');
    setMediaViewMode('grid');
    setMediaItems(initialMediaItems());
    setSelectedMediaIds(['m1', 'm3']);
    setFolderItems(initialFolderItems());
    setFilesBanner(null);
    setNoteText(copy.notesInitial);
    setMusicPlaying(true);
    setTrackIndex(0);
    setFlash(false);
    setHubToast(null);
    setPhoneHudToast(null);
    setVolumeHudVisible(false);
    setPhoneRingerLevel(70);
    setDoctorRunning(false);
    setChecks(initialChecks(locale));
    setHasInteracted(false);
  }, [copy.notesInitial, locale, speakers]);

  return {
    copy,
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
