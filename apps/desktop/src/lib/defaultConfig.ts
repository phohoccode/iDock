import type { IdockConfig, ResolvedLanguage } from "./types";

export const DEFAULT_CONFIG: IdockConfig = {
  transport: "auto",
  video_backend: "auto",
  usbmuxd_addr: "127.0.0.1:27015",
  wda_device_port: 8100,
  wda_local_port: 8100,
  wda_mjpeg_device_port: 9100,
  wda_mjpeg_local_port: 9100,
  airplay_name: "iDock",
  airplay_rtsp_port: 7100,
  airplay_mirror_port: 7101,
  target_fps: 60,
  max_width: null,
  enable_audio: true,
  audio_volume: 0.9,
  audio_muted: false,
  audio_output_device: null,
  auto_mute_iphone_on_connect: true,
  enable_clipboard_sync: true,
  vietnamese_input_mode: "vni",
  right_click_action: "edge_swipe_back",
  default_phone_height: 840,
  default_always_on_top: false,
  ui_theme: "dark",
  streaming_profile: "auto",
  file_bridge_export_dir: null,
  file_bridge_default_app: null,
  file_bridge_default_dir: null,
  file_bridge_transport: "auto",
  file_bridge_media_view: "grid",
  language: "auto",
  adb_path: null,
  android_target_fps: 60,
  android_max_size: null,
  android_bitrate_mbps: 8,
  android_prefer_hevc: false,
  android_turn_screen_off: false,
  android_enable_audio: true,
};

export function resolveLang(
  cfgLang: IdockConfig["language"],
  fallback: ResolvedLanguage,
): ResolvedLanguage {
  if (cfgLang === "vi") return "vi";
  if (cfgLang === "en") return "en";
  return fallback;
}
