import { useCallback, useEffect, useRef, useState, type ComponentProps } from 'react';
import type ControlHubWindow from './ControlHubWindow';
import type FloatingPhoneWindow from './FloatingPhoneWindow';
import {
  HERO_SIM_COPY,
  initialChecks,
  initialFolderItems,
  initialMediaItems,
  SAMPLE_SEND_FILES,
} from './simCopy';
import type {
  ActivePhoneApp,
  DoctorFilter,
  FileTransportPref,
  FilesSubTab,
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

export { HERO_SIM_COPY } from './simCopy';
export type HeroPresetId = 'display' | 'input' | 'audio' | 'photos' | 'files' | 'handoff';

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

  // Files Tab State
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
      isVi ? `Đã gửi ${sample.name} → iDock` : `Sent ${sample.name} → iDock`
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
