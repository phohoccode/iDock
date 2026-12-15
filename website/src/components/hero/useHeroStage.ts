import { useCallback, useEffect, useRef, useState, type ComponentProps } from 'react';
import type ControlHubWindow from './ControlHubWindow';
import type FloatingPhoneWindow from './FloatingPhoneWindow';
import type {
  ActivePhoneApp,
  DoctorCheckItem,
  HeroSimCopy,
  HubTab,
  PhoneApp,
  TransportChannel,
} from './types';
import { musicAudioEngine, SIM_TRACKS } from './webAudioSynth';

export type HeroPresetId = 'display' | 'input' | 'audio' | 'handoff';

export const HERO_SIM_COPY: Record<'en' | 'vi', HeroSimCopy> = {
  vi: {
    deviceName: 'iPhone của tôi',
    deviceSubtitle: 'iPhone 16 Pro · Kết nối nhanh',
    disconnect: 'Ngắt',
    connect: 'Kết nối',
    sectionControlCenter: 'TRUNG TÂM ĐIỀU KHIỂN',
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
    airplayOpen: 'Mở AirPlay',
    airplayActive: 'Đang bật',
    ddiTitle: 'Kết nối iPhone nâng cao',
    ddiSub: 'Đã sẵn sàng điều khiển mượt 60 hình/giây',
    ddiBadge: 'Sẵn sàng',
    wirelessTitle: 'Chuyển nhanh USB ↔ Wi-Fi',
    wirelessSubWifi: 'Đang kết nối & điều khiển qua Wi-Fi',
    wirelessSubUsb: 'Đang kết nối trực tiếp qua cáp USB',
    switchUsb: 'Qua USB',
    switchWifi: 'Qua Wi-Fi',
    tabs: {
      devices: 'Thiết bị',
      doctor: 'Kiểm tra',
      settings: 'Cài đặt',
    },
    doctorTitle: 'KIỂM TRA KẾT NỐI TỰ ĐỘNG',
    rescan: 'Quét lại',
    fixNow: 'Sửa ngay',
    badgeOk: 'OK',
    badgeWarn: 'CHÚ Ý',
    settings: {
      audioSection: 'ÂM THANH',
      pcAudio: 'Phát âm thanh iPhone ra loa PC',
      autoMute: 'Tự động tắt loa iPhone khi kết nối',
      autoMuteHint: 'Giảm loa trên iPhone để tránh bị vọng tiếng, trong khi loa máy tính vẫn nghe rõ.',
      speakerLabel: 'Loa phát trên Windows',
      inputSection: 'GÕ TIẾNG VIỆT & BÀN PHÍM',
      typingMode: 'Kiểu gõ bàn phím',
      themeSection: 'GIAO DIỆN',
      darkMode: 'Tối',
      lightMode: 'Sáng',
    },
    mobileSwitchHub: 'Bảng điều khiển',
    mobileSwitchPhone: 'Màn hình iPhone',
    phoneDisconnectedTitle: 'Chưa kết nối iPhone',
    phoneDisconnectedSub: 'Bấm Kết nối ở Bảng điều khiển để bắt đầu.',
    phoneAirplayBanner: 'AirPlay Chỉ xem · Hỗ trợ hình + âm thanh trên PC',
    phoneLockedTitle: 'Đã khóa màn hình iPhone',
    phoneLockedSub: 'Chạm để mở khóa',
    phoneApps: {
      notes: 'Ghi chú',
      music: 'Nhạc',
      messages: 'Tin nhắn',
      safari: 'Safari',
      photos: 'Ảnh',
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
      fixed: 'Đã mở cổng tường lửa Windows',
      rescanned: 'Đã hoàn tất kiểm tra máy tính',
      pasted: 'Đã dán nội dung từ máy tính',
      silentOn: 'Đã bật chế độ Im lặng',
      silentOff: 'Đã bật chuông iPhone',
      switcherCleared: 'Đã đóng các ứng dụng đang mở',
    },
  },
  en: {
    deviceName: 'My iPhone',
    deviceSubtitle: 'iPhone 16 Pro · Instant Link',
    disconnect: 'Disconnect',
    connect: 'Connect',
    sectionControlCenter: 'CONTROL CENTER',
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
    audioLabel: 'iPhone Audio on PC',
    mute: 'Mute',
    muted: 'Muted',
    quickSetup: 'QUICK SETUP',
    devModeTitle: 'Developer Mode',
    devModeSub: 'Enabled — mouse & keyboard ready',
    devModeBadge: 'Active',
    airplayTitle: 'View-Only Screen (AirPlay)',
    airplaySub: 'Video + audio without phone setup',
    airplayOpen: 'Open AirPlay',
    airplayActive: 'Active',
    ddiTitle: 'iPhone Direct Link',
    ddiSub: 'Ready for smooth 60fps control',
    ddiBadge: 'Ready',
    wirelessTitle: 'Switch USB ↔ Wi-Fi',
    wirelessSubWifi: 'Connected & controlling over Wi-Fi',
    wirelessSubUsb: 'Streaming live over USB cable',
    switchUsb: 'Use USB',
    switchWifi: 'Use Wi-Fi',
    tabs: {
      devices: 'Devices',
      doctor: 'Diagnostics',
      settings: 'Settings',
    },
    doctorTitle: 'AUTOMATIC CONNECTION CHECK',
    rescan: 'Rescan',
    fixNow: 'Fix Now',
    badgeOk: 'OK',
    badgeWarn: 'WARN',
    settings: {
      audioSection: 'AUDIO',
      pcAudio: 'Play iPhone audio on PC speakers',
      autoMute: 'Auto-silence iPhone speaker on connect',
      autoMuteHint: 'Lowers your iPhone speaker to prevent echo while keeping PC sound clear.',
      speakerLabel: 'Windows Output Speaker',
      inputSection: 'VIETNAMESE & KEYBOARD',
      typingMode: 'Keyboard Input Mode',
      themeSection: 'APPEARANCE',
      darkMode: 'Dark',
      lightMode: 'Light',
    },
    mobileSwitchHub: 'Control Panel',
    mobileSwitchPhone: 'iPhone Screen',
    phoneDisconnectedTitle: 'iPhone Disconnected',
    phoneDisconnectedSub: 'Click Connect in the Control Panel to start.',
    phoneAirplayBanner: 'AirPlay View-Only · PC video + audio active',
    phoneLockedTitle: 'iPhone Locked',
    phoneLockedSub: 'Tap to unlock',
    phoneApps: {
      notes: 'Notes',
      music: 'Music',
      messages: 'Messages',
      safari: 'Safari',
      photos: 'Photos',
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
      rescanned: 'Connection check completed',
      pasted: 'Pasted from your PC',
      silentOn: 'Silent mode enabled',
      silentOff: 'Ringer enabled',
      switcherCleared: 'Closed open apps',
    },
  },
};

function initialChecks(locale: 'en' | 'vi'): DoctorCheckItem[] {
  const isVi = locale === 'vi';
  return [
    {
      id: 'amds',
      title: isVi ? '1. Kết nối Apple Devices' : '1. Apple Devices Service',
      summary: isVi ? 'Dịch vụ kết nối iPhone qua USB đang chạy bình thường.' : 'Apple USB connection service is running normally.',
      status: 'pass',
    },
    {
      id: 'pair',
      title: isVi ? '2. Ghép đôi & Tin cậy (USB / Wi-Fi)' : '2. Device Trust & Wireless Pairing',
      summary: isVi ? 'iPhone đã tin cậy máy tính và sẵn sàng kết nối không dây.' : 'iPhone trusts this PC and is ready for wireless control.',
      status: 'pass',
    },
    {
      id: 'devmode',
      title: isVi ? '3. Chế độ nhà phát triển trên iPhone' : '3. iPhone Developer Mode',
      summary: isVi ? 'Đã bật trên iPhone, sẵn sàng điều khiển chuột và bàn phím.' : 'Enabled on iPhone, ready for mouse and keyboard control.',
      status: 'pass',
    },
    {
      id: 'ddi',
      title: isVi ? '4. Kết nối điều khiển trực tiếp' : '4. Direct iPhone Control Link',
      summary: isVi ? 'Đã thiết lập kết nối an toàn trực tiếp giữa iPhone và PC.' : 'Direct local link between iPhone and PC is ready.',
      status: 'pass',
    },
    {
      id: 'firewall',
      title: isVi ? '5. Tường lửa Windows & Tìm Wi-Fi' : '5. Windows Firewall & Wi-Fi Discovery',
      summary: isVi ? 'Nên cho phép tìm thiết bị trong mạng nội bộ để nối Wi-Fi nhanh hơn.' : 'Allow local network discovery for faster Wi-Fi connection.',
      status: 'warn',
      fixable: true,
    },
    {
      id: 'gpu',
      title: isVi ? '6. Xử lý hình ảnh & Âm thanh PC' : '6. Windows Graphics & Audio',
      summary: isVi ? 'Máy tính sẵn sàng hiển thị mượt 60 hình/giây và phát âm thanh.' : 'PC is ready for smooth 60fps display and built-in audio.',
      status: 'pass',
    },
  ];
}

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
  const [recentApps, setRecentApps] = useState<ActivePhoneApp[]>(['notes', 'music', 'messages', 'safari']);

  const [silent, setSilent] = useState(false);
  const [pcAudioEnabled, setPcAudioEnabled] = useState(true);
  const [pcMuted, setPcMuted] = useState(false);
  const [pcVolume, setPcVolume] = useState(90);
  const [autoMutePhone, setAutoMutePhone] = useState(true);
  const [typingMode, setTypingMode] = useState<'vni' | 'telex'>('vni');
  const [speakerName, setSpeakerName] = useState(speakers[0]);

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
    toastTimerRef.current = window.setTimeout(() => setHubToast(null), 1900);
  }, []);

  const flashPhoneToast = useCallback((text: string) => {
    setPhoneHudToast(text);
    if (phoneToastTimerRef.current) window.clearTimeout(phoneToastTimerRef.current);
    phoneToastTimerRef.current = window.setTimeout(() => setPhoneHudToast(null), 1600);
  }, []);

  const applyPreset = useCallback(
    (preset: HeroPresetId) => {
      setHasInteracted(true);
      setConnected(true);
      setLocked(false);
      setAppSwitcher(false);
      setHubTab('devices');

      if (preset === 'display') {
        setChannel('wifi');
        setActiveApp('home');
        setLandscape((v) => !v);
        flashToast(copy.toasts.rotated);
      } else if (preset === 'input') {
        setChannel('usb');
        setLandscape(false);
        setActiveApp('notes');
        setRecentApps((prev) => ['notes', ...prev.filter((item) => item !== 'notes')]);
        flashToast(isVi ? 'Sẵn sàng gõ tiếng Việt & dán chữ' : 'Typing & Paste Ready');
      } else if (preset === 'audio') {
        setPcAudioEnabled(true);
        setPcMuted(false);
        setMusicPlaying(true);
        setActiveApp('music');
        setRecentApps((prev) => ['music', ...prev.filter((item) => item !== 'music')]);
        setLandscape(true);
        flashToast(isVi ? `Âm thanh PC: ${pcVolume}%` : `PC Audio: ${pcVolume}%`);
      } else if (preset === 'handoff') {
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
      if (preset === 'display' || preset === 'input' || preset === 'audio' || preset === 'handoff') {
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
                ? 'Đã cho phép iDock tìm iPhone qua Wi-Fi trên Tường lửa Windows.'
                : 'Allowed iDock through Windows Firewall for Wi-Fi.',
            }
          : c
      )
    );
    flashToast(copy.toasts.fixed);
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
    typingMode,
    speakerName,
    speakers,
    toast: hubToast,
    doctorRunning,
    checks,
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
    setRecentApps(['notes', 'music', 'messages', 'safari']);
    setSilent(false);
    setPcAudioEnabled(true);
    setPcMuted(false);
    setPcVolume(90);
    setAutoMutePhone(true);
    setTypingMode('vni');
    setSpeakerName(speakers[0]);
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
