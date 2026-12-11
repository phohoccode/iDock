export type TransportChannel = 'wifi' | 'usb' | 'airplay';
export type HubTab = 'devices' | 'doctor' | 'settings';
export type PhoneApp =
  | 'home'
  | 'notes'
  | 'music'
  | 'messages'
  | 'safari'
  | 'photos'
  | 'calendar'
  | 'settings'
  | 'camera';
export type ActivePhoneApp = Exclude<PhoneApp, 'home'>;
export type CheckBadge = 'pass' | 'warn';

export interface DoctorCheckItem {
  id: string;
  title: string;
  summary: string;
  status: CheckBadge;
  fixable?: boolean;
}

export interface HeroSimCopy {
  deviceName: string;
  deviceSubtitle: string;
  disconnect: string;
  connect: string;
  sectionControlCenter: string;
  tiles: {
    home: string;
    switcher: string;
    lock: string;
    screenshot: string;
    pin: string;
    zoomOut: string;
    zoomIn: string;
    rotate: string;
  };
  audioLabel: string;
  mute: string;
  muted: string;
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
    doctor: string;
    settings: string;
  };
  doctorTitle: string;
  rescan: string;
  fixNow: string;
  badgeOk: string;
  badgeWarn: string;
  settings: {
    audioSection: string;
    pcAudio: string;
    autoMute: string;
    autoMuteHint: string;
    speakerLabel: string;
    inputSection: string;
    typingMode: string;
    themeSection: string;
    darkMode: string;
    lightMode: string;
  };
  mobileSwitchHub: string;
  mobileSwitchPhone: string;
  phoneDisconnectedTitle: string;
  phoneDisconnectedSub: string;
  phoneAirplayBanner: string;
  phoneLockedTitle: string;
  phoneLockedSub: string;
  phoneApps: {
    notes: string;
    music: string;
    messages: string;
    safari: string;
    photos: string;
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
  };
}
