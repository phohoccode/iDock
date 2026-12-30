export type DevicePlatform = "ios" | "android";
export type ConnectionType = "usb" | "wifi" | "mock";
export type UiThemeMode = "dark" | "light";
export type AppLanguage = "auto" | "vi" | "en";
export type ResolvedLanguage = "vi" | "en";
export type TransportPreference = "auto" | "usb" | "wifi";
export type VietnameseInputMode = "vni" | "telex" | "pasteboard";
export type RightClickAction = "edge_swipe_back" | "home" | "none";
export type StreamingProfile = "auto" | "low_latency" | "balanced" | "high_quality";
export type FileBridgeTransportMode = "auto" | "usb" | "wifi";
export type FileBridgeTransport = "usb" | "wifi";
export type MediaViewMode = "grid" | "list";
export type MediaFilter = "all" | "photos" | "videos";
export type MediaKind = "photo" | "video";
export type AndroidTargetFps = "auto" | number;
export type SessionState = "idle" | "discovering" | "probing" | "streaming" | "recovering" | "error";

export type HardwareButton =
  | "back"
  | "home"
  | "app_switcher"
  | "volume_up"
  | "volume_down"
  | "mute"
  | "lock"
  | "toggle_display_power"
  | "expand_notifications";

export type ErrorAction =
  | "none"
  | "open_air_play"
  | "open_doctor"
  | "reveal_developer_mode"
  | "mount_ddi"
  | "wifi_pair"
  | "rescan_devices";

export interface IdockConfig {
  transport: TransportPreference;
  video_backend: string;
  usbmuxd_addr: string;
  wda_device_port: number;
  wda_local_port: number;
  wda_mjpeg_device_port: number;
  wda_mjpeg_local_port: number;
  airplay_name: string;
  airplay_rtsp_port: number;
  airplay_mirror_port: number;
  target_fps: number;
  max_width: number | null;
  enable_audio: boolean;
  audio_volume: number;
  audio_muted: boolean;
  audio_output_device: string | null;
  auto_mute_iphone_on_connect: boolean;
  enable_clipboard_sync: boolean;
  vietnamese_input_mode: VietnameseInputMode;
  right_click_action: RightClickAction;
  default_phone_height: number;
  default_always_on_top: boolean;
  ui_theme: UiThemeMode;
  streaming_profile: StreamingProfile;
  file_bridge_export_dir: string | null;
  file_bridge_default_app: string | null;
  file_bridge_default_dir: string | null;
  file_bridge_transport: FileBridgeTransportMode;
  file_bridge_media_view: MediaViewMode;
  language: AppLanguage;
  adb_path: string | null;
  android_target_fps: AndroidTargetFps;
  android_max_size: number | null;
  android_bitrate_mbps: number;
  android_prefer_hevc: boolean;
  android_turn_screen_off: boolean;
  android_enable_audio: boolean;
}

export interface MergedDevice {
  udid: string;
  platform: DevicePlatform;
  physicalId: string;
  usbTransportId: string | null;
  wifiTransportId: string | null;
  name: string;
  model: string;
  osVersion: string;
  osSubtitle: string;
  batteryPercent: number | null;
  hasUsb: boolean;
  hasWifi: boolean;
  wifiIp: string | null;
  developerMode: boolean | null;
  ddiMounted: boolean;
  wifiPaired: boolean;
  readyZeroWda: boolean;
  androidUnauthorized: boolean;
}

export interface AndroidUsbOemHint {
  oemKey: string;
  oemName: string;
  vid: string;
  hasDriverProblem: boolean;
  hasAdbInterface: boolean;
  driverUrl: string | null;
  fixActionId: string;
}

export interface LiveSession {
  sessionId: number;
  physicalId: string;
  udid: string;
  platform: DevicePlatform;
  title: string;
  state: SessionState;
  fps: number;
  decodeMs: number;
  bitrateKbps: number;
  backend: string;
  alwaysOnTop: boolean;
  isLandscape: boolean;
  displayPowerOn: boolean;
  audioEnabled: boolean;
  audioMuted: boolean;
  audioVolume: number;
  hasAudioCtrl: boolean;
  canRetryWifi: boolean;
  isRecovering: boolean;
  isAirplay: boolean;
  recoveryNote: string | null;
  isWifi: boolean;
}

export interface SessionsPayload {
  sessions: LiveSession[];
  activeSessionId: number | null;
  notice?: string | null;
}

export interface AudioStatePayload {
  enabled: boolean;
  volume: number;
  muted: boolean;
  deviceName: string | null;
  autoMuteIphoneOnConnect: boolean;
}

export interface LocalizedError {
  code: string;
  title: string;
  message: string;
  action: ErrorAction;
  actionLabel: string | null;
}

export interface ActionResult {
  ok: boolean;
  message: string;
  error: LocalizedError | null;
}

export interface BootstrapState {
  version: string;
  config: IdockConfig;
  resolvedLang: ResolvedLanguage;
  exportDir: string;
  audioDevices: string[];
  devices: MergedDevice[];
  sessions: LiveSession[];
  activeSessionId: number | null;
  ffmpegAvailable: boolean;
}

export interface DeviceStorageInfo {
  total_bytes: number;
  free_bytes: number;
  transport: FileBridgeTransport;
  transport_detail_vi: string;
  device_name: string;
}

export interface MediaItem {
  remote_path: string;
  name: string;
  size_bytes: number;
  modified_unix: number;
  modified_label: string;
  kind: MediaKind;
}

export interface ShareableApp {
  bundle_id: string;
  display_name: string;
}

export interface RemoteFileEntry {
  path: string;
  name: string;
  is_dir: boolean;
  size_bytes: number;
  modified_unix: number;
  modified_label: string;
}

export interface FileBridgeOverview {
  storage: DeviceStorageInfo;
  media: MediaItem[];
  apps: ShareableApp[];
}

export interface ResolvedFileTarget {
  platform: DevicePlatform;
  physicalId: string;
  transportId: string;
  displayName: string;
  isWifi: boolean;
}

export interface FileOverviewResponse {
  target: ResolvedFileTarget;
  overview: FileBridgeOverview;
  localExportedFiles: Record<string, number>;
}

export interface TransferProgress {
  direction: "download" | "upload";
  current_file: string;
  files_done: number;
  files_total: number;
  files_skipped: number;
  bytes_done: number;
  bytes_total: number;
  speed_mbps: number;
}

export interface TransferSummary {
  direction: "download" | "upload";
  files_succeeded: number;
  files_skipped: number;
  files_failed: number;
  total_bytes: number;
  cancelled: boolean;
  destination_label: string;
  destination_path: string | null;
  error_detail: string | null;
}

export type CheckStatus = "pass" | "warn" | "fail" | "skipped";

export interface FixAction {
  id: string;
  description: string;
  requires_admin: boolean;
  command_preview: string;
}

export interface DiagnosticCheck {
  code: string;
  layer: string;
  title: string;
  status: CheckStatus;
  summary: string;
  details: string | null;
  remediation: string | null;
  fix_action: FixAction | null;
  duration_ms: number;
}

export interface DiagnosticReport {
  schema_version: string;
  generated_at: string;
  os: string;
  arch: string;
  checks: DiagnosticCheck[];
  redacted: boolean;
}

export interface DoctorSummary {
  report: DiagnosticReport;
  passCount: number;
  warnCount: number;
  failCount: number;
}

export interface DragHoverEvent {
  hovering: boolean;
  physicalId: string | null;
}

export interface FilesDroppedEvent {
  physicalId: string;
  paths: string[];
}

export type HubTab = "devices" | "files" | "doctor" | "settings";

export interface ToastNotice {
  id: number;
  isError: boolean;
  text: string;
}
