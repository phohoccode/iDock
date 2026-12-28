use crate::adaptive::StreamingProfile;
use crate::file_bridge::{FileBridgeTransportMode, MediaViewMode};
use crate::i18n::AppLanguage;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransportPreference {
    Auto,
    Usb,
    Wifi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoBackendPreference {
    Auto,
    Airplay,
    Mjpeg,
    Mock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct IdockConfig {
    pub transport: TransportPreference,
    pub video_backend: VideoBackendPreference,
    pub usbmuxd_addr: String,
    pub wda_device_port: u16,
    pub wda_local_port: u16,
    pub wda_mjpeg_device_port: u16,
    pub wda_mjpeg_local_port: u16,
    pub airplay_name: String,
    pub airplay_rtsp_port: u16,
    pub airplay_mirror_port: u16,
    pub target_fps: u32,
    pub max_width: Option<u32>,
    pub enable_audio: bool,
    pub audio_volume: f32,
    pub audio_muted: bool,
    pub audio_output_device: Option<String>,
    pub auto_mute_iphone_on_connect: bool,
    pub enable_clipboard_sync: bool,
    pub vietnamese_input_mode: VietnameseInputMode,
    pub right_click_action: RightClickAction,
    pub default_phone_height: f64,
    pub default_always_on_top: bool,
    pub ui_theme: UiThemeMode,
    pub streaming_profile: StreamingProfile,
    pub file_bridge_export_dir: Option<String>,
    pub file_bridge_default_app: Option<String>,
    pub file_bridge_default_dir: Option<String>,
    pub file_bridge_transport: FileBridgeTransportMode,
    /// Preferred display layout (`Grid` or `List`) for the `Ảnh & Video` browser.
    #[serde(default)]
    pub file_bridge_media_view: MediaViewMode,
    /// Preferred UI language (`auto` detects from Windows locale, or explicit `vi` / `en`).
    #[serde(default)]
    pub language: AppLanguage,
    /// Optional explicit path to `adb.exe` for Android devices (empty = auto-discover).
    #[serde(default)]
    pub adb_path: Option<String>,
    /// Optional maximum long-edge resolution for Android video streams (`None` = native).
    #[serde(default)]
    pub android_max_size: Option<u32>,
    /// Target Android video encoder bitrate in Mbps (default 8 Mbps).
    #[serde(default = "default_android_bitrate_mbps")]
    pub android_bitrate_mbps: u32,
    /// Prefer HEVC/H.265 over H.264 for Android video streaming (default false for broadest HW decode).
    #[serde(default)]
    pub android_prefer_hevc: bool,
    /// Automatically turn off the physical Android screen when connecting.
    #[serde(default)]
    pub android_turn_screen_off: bool,
    /// Stream Android 11+ system audio (48 kHz RAW PCM -> WASAPI).
    #[serde(default = "default_true")]
    pub android_enable_audio: bool,
}

fn default_android_bitrate_mbps() -> u32 {
    8
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VietnameseInputMode {
    /// Transcode Vietnamese Unicode to VNI HID keystrokes (`e61`, `d9`, `uo75`), matching
    /// iOS's default Vietnamese hardware keyboard with zero `dtpasteboardd` prompts.
    #[default]
    Vni,
    /// Transcode Vietnamese Unicode to Telex HID keystrokes (`ees`, `dd`, `uowj`).
    Telex,
    /// Inject Unicode via CoreDevice `PasteboardService` (`dtpasteboardd`) + `Cmd+V`.
    Pasteboard,
}

impl VietnameseInputMode {
    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Vni => 0,
            Self::Telex => 1,
            Self::Pasteboard => 2,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Telex,
            2 => Self::Pasteboard,
            _ => Self::Vni,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RightClickAction {
    EdgeSwipeBack,
    Home,
    None,
}

impl Default for IdockConfig {
    fn default() -> Self {
        Self {
            transport: TransportPreference::Auto,
            video_backend: VideoBackendPreference::Auto,
            usbmuxd_addr: "127.0.0.1:27015".to_string(),
            wda_device_port: 8100,
            wda_local_port: 8100,
            wda_mjpeg_device_port: 9100,
            wda_mjpeg_local_port: 9100,
            airplay_name: "iDock Desktop".to_string(),
            airplay_rtsp_port: 7000,
            airplay_mirror_port: 7100,
            target_fps: 60,
            max_width: None,
            enable_audio: true,
            audio_volume: 0.90,
            audio_muted: false,
            audio_output_device: None,
            auto_mute_iphone_on_connect: true,
            enable_clipboard_sync: true,
            vietnamese_input_mode: VietnameseInputMode::Vni,
            right_click_action: RightClickAction::EdgeSwipeBack,
            default_phone_height: 820.0,
            default_always_on_top: false,
            ui_theme: UiThemeMode::Dark,
            streaming_profile: StreamingProfile::Auto,
            file_bridge_export_dir: None,
            file_bridge_default_app: None,
            file_bridge_default_dir: None,
            file_bridge_transport: FileBridgeTransportMode::Auto,
            file_bridge_media_view: MediaViewMode::Grid,
            language: AppLanguage::Auto,
            adb_path: None,
            android_max_size: None,
            android_bitrate_mbps: 8,
            android_prefer_hevc: false,
            android_turn_screen_off: false,
            android_enable_audio: true,
        }
    }
}

impl IdockConfig {
    /// Returns `%LOCALAPPDATA%\iDock\config.json` (or `~/.idock/config.json`) via CWD-independent policy (F27).
    pub fn config_path() -> PathBuf {
        crate::platform_paths::app_data_dir().join("config.json")
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::platform_paths::atomic_write_file(&path, json.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_config_without_streaming_profile_to_auto_default() {
        let legacy_json = r#"{
            "transport": "auto",
            "video_backend": "auto",
            "target_fps": 60,
            "ui_theme": "dark"
        }"#;
        let cfg: IdockConfig = serde_json::from_str(legacy_json).expect("legacy config must parse");
        assert_eq!(cfg.streaming_profile, StreamingProfile::Auto);
        assert_eq!(cfg.target_fps, 60);
        assert!(cfg.enable_audio);
        assert!((cfg.audio_volume - 0.90).abs() < 1e-6);
        assert!(!cfg.audio_muted);
        assert!(cfg.audio_output_device.is_none());
        assert_eq!(cfg.language, AppLanguage::Auto);
        assert!(cfg.auto_mute_iphone_on_connect);
        assert_eq!(cfg.vietnamese_input_mode, VietnameseInputMode::Vni);
    }
}
