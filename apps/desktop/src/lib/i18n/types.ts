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
