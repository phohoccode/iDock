export type TransportChannel = 'wifi' | 'usb' | 'airplay';
export type SimPlatform = 'ios' | 'android';
export type DoctorFilter = 'all' | 'ios' | 'android' | 'host';
export type HubTab = 'devices' | 'files' | 'doctor' | 'settings';
export type FilesSubTab = 'media' | 'folder';
export type FileTransportPref = 'auto' | 'usb' | 'wifi';
export type MediaFilter = 'all' | 'photo' | 'video';
export type MediaViewMode = 'grid' | 'list';

export type PhoneApp =
  | 'home'
  | 'notes'
  | 'music'
  | 'messages'
  | 'safari'
  | 'photos'
  | 'files'
  | 'calendar'
  | 'settings'
  | 'camera';
export type ActivePhoneApp = Exclude<PhoneApp, 'home'>;
export type CheckBadge = 'pass' | 'warn';

export interface DoctorCheckItem {
  id: string;
  platform: 'ios' | 'android' | 'host';
  title: string;
  summary: string;
  hint?: string;
  status: CheckBadge;
  fixable?: boolean;
}

export interface SimMediaItem {
  id: string;
  name: string;
  kind: 'photo' | 'video';
  size: string;
  backedUp: boolean;
  gradient: string;
}

export interface SimFolderItem {
  id: string;
  name: string;
  kind: 'folder' | 'file';
  size?: string;
  isDefault?: boolean;
}

export interface HeroSimCopy {
  deviceName: string;
  deviceSubtitle: string;
  androidDeviceName: string;
  androidDeviceSubtitle: string;
  disconnect: string;
  connect: string;
  switchDevice: string;
  showWindow: string;
  liveBadge: string;
  sectionControlCenter: string;
  tiles: {
    home: string;
    switcher: string;
    lock: string;
    screenOff: string;
    screenOn: string;
    screenshot: string;
    pin: string;
    zoomOut: string;
    zoomIn: string;
    rotate: string;
  };
  audioLabel: string;
  androidAudioLabel: string;
  refreshAudioLabel: string;
  mute: string;
  muted: string;
  doctorFilters: {
    all: string;
    ios: string;
    android: string;
    host: string;
  };
  androidScreenOffBanner: string;
  quickSetup: string;
  devModeTitle: string;
  devModeSub: string;
  devModeBadge: string;
  airplayTitle: string;
  airplaySub: string;
  airplayOpen: string;
  airplayActive: string;
  ddiTitle: string;
  ddiSub: string;
  ddiBadge: string;
  wirelessTitle: string;
  wirelessSubWifi: string;
  wirelessSubUsb: string;
  switchUsb: string;
  switchWifi: string;
  tabs: {
    devices: string;
    files: string;
    doctor: string;
    settings: string;
  };
  files: {
    header: string;
    auto: string;
    refresh: string;
    storageSummary: string;
    saveTo: string;
    open: string;
    change: string;
    mediaTab: string;
    folderTab: string;
    filterAll: string;
    filterPhoto: string;
    filterVideo: string;
    selectAll: string;
    clearSel: string;
    viewGrid: string;
    viewList: string;
    downloadSel: string;
    backupNew: string;
    folderTitle: string;
    folderPath: string;
    changeHost: string;
    newFolder: string;
    sendFile: string;
    dropMedia: string;
    dragFile: string;
    defaultBadge: string;
    downloadItem: string;
    deleteItem: string;
    doneBadge: string;
    dismiss: string;
  };
  doctorTitle: string;
  doctorSummaryWarn: string;
  doctorSummaryOk: string;
  rescan: string;
  fixNow: string;
  badgeOk: string;
  badgeWarn: string;
  settings: {
    audioSection: string;
    pcAudio: string;
    autoMute: string;
    autoMuteHint: string;
    volumeLabel: string;
    speakerLabel: string;
    windowSection: string;
    language: string;
    autoLanguage: string;
    themeLabel: string;
    darkMode: string;
    lightMode: string;
    pinTop: string;
    clipboardSync: string;
    windowSize: string;
    inputSection: string;
    typingMode: string;
  };
  mobileSwitchHub: string;
  mobileSwitchPhone: string;
  phoneDisconnectedTitle: string;
  phoneDisconnectedSub: string;
  phoneAirplayBanner: string;
  phoneLockedTitle: string;
  phoneLockedSub: string;
  phoneLockDate: string;
  phoneApps: {
    notes: string;
    music: string;
    messages: string;
    safari: string;
    photos: string;
    files: string;
    settings: string;
    calendar: string;
    camera: string;
  };
  notesSampleTitle: string;
  notesInitial: string;
  notesPlaceholder: string;
  notesQuickChips: string[];
  notesPasteBtn: string;
  musicTitle: string;
  musicArtist: string;
  musicHint: string;
  toasts: {
    home: string;
    switcher: string;
    locked: string;
    unlocked: string;
    screenshot: string;
    pinOn: string;
    pinOff: string;
    rotated: string;
    zoomed: string;
    disconnected: string;
    connected: string;
    airplayOn: string;
    airplayOff: string;
    airplayBlocked: string;
    hotswapWifi: string;
    hotswapUsb: string;
    fixed: string;
    rescanned: string;
    pasted: string;
    silentOn: string;
    silentOff: string;
    switcherCleared: string;
    hudOn: string;
    hudOff: string;
    backedUp: string;
    fileSent: string;
    folderCreated: string;
    fileDownloaded: string;
    fileDeleted: string;
    windowFocused: string;
    switchedAndroid: string;
    switchedIos: string;
    screenOff: string;
    screenOn: string;
    audioRefreshed: string;
  };
}
