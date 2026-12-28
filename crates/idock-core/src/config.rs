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
    /// Target FPS mode for Android sessions (`Auto`, `60`, `90`, `120`; default `60`).
    /// Strictly separated from iOS `target_fps` so iOS remains unaffected at 60 FPS.
    #[serde(default)]
    pub android_target_fps: AndroidTargetFps,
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
    /// Show live downsampled screen preview thumbnails on device cards while mirroring (default true).
    #[serde(default = "default_true")]
    pub enable_live_device_snapshot: bool,
    /// Opt-in: persist last device screen snapshot PNG to local disk for standby preview (default false for privacy).
    #[serde(default)]
    pub remember_device_snapshot_on_disk: bool,
}

/// Android-only target frame rate preference, isolated from iOS (`target_fps`).
///
/// Serializes cleanly as `"auto"` or an integer (`60`, `90`, `120`, etc.) and defaults to `Fixed(60)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidTargetFps {
    Auto,
    Fixed(u32),
}

impl Default for AndroidTargetFps {
    fn default() -> Self {
        Self::Fixed(60)
    }
}

impl AndroidTargetFps {
    pub const fn is_auto(self) -> bool {
        matches!(self, Self::Auto)
    }

    /// Returns the explicit numeric FPS target, or `None` when in `Auto` mode.
    pub const fn fixed_fps(self) -> Option<u32> {
        match self {
            Self::Auto => None,
            Self::Fixed(v) => Some(v),
        }
    }

    /// Returns the upper-bound requested FPS used when acquiring a resource budget slot.
    pub const fn budget_request_fps(self) -> u32 {
        match self {
            Self::Auto => 120,
            Self::Fixed(v) => {
                if v < 15 {
                    15
                } else if v > 120 {
                    120
                } else {
                    v
                }
            }
        }
    }

    /// Normalized UI preset (`Auto`, `60`, `90`, `120`) for segmented controls.
    pub const fn normalized_preset(self) -> Self {
        match self {
            Self::Auto => Self::Auto,
            Self::Fixed(v) if v >= 105 => Self::Fixed(120),
            Self::Fixed(v) if v >= 75 => Self::Fixed(90),
            Self::Fixed(_) => Self::Fixed(60),
        }
    }
}

impl Serialize for AndroidTargetFps {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match *self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Fixed(v) => serializer.serialize_u32(v.clamp(15, 120)),
        }
    }
}

impl<'de> Deserialize<'de> for AndroidTargetFps {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = AndroidTargetFps;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("\"auto\" or an integer FPS between 15 and 120")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let trimmed = v.trim();
                if trimmed.eq_ignore_ascii_case("auto") {
                    return Ok(AndroidTargetFps::Auto);
                }
                if let Ok(num) = trimmed.parse::<u32>() {
                    return Ok(AndroidTargetFps::Fixed(num.clamp(15, 120)));
                }
                Err(E::custom(format!("invalid android_target_fps: {v}")))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v == 0 {
                    Ok(AndroidTargetFps::Auto)
                } else {
                    Ok(AndroidTargetFps::Fixed((v as u32).clamp(15, 120)))
                }
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v <= 0 {
                    Ok(AndroidTargetFps::Auto)
                } else {
                    Ok(AndroidTargetFps::Fixed((v as u32).clamp(15, 120)))
                }
            }
        }
        deserializer.deserialize_any(Visitor)
    }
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
            android_target_fps: AndroidTargetFps::default(),
            android_max_size: None,
            android_bitrate_mbps: 8,
            android_prefer_hevc: false,
            android_turn_screen_off: false,
            android_enable_audio: true,
            enable_live_device_snapshot: true,
            remember_device_snapshot_on_disk: false,
        }
    }
}

impl IdockConfig {
    /// Returns the bitrate ceiling (Mbps) to request from `MultiDeviceResourceBudget`.
    /// When the user keeps the default `8 Mbps`, allows the budget tier to provide headroom
    /// (`12–16 Mbps` on USB / `10–12 Mbps` on Wi-Fi) for 90/120 FPS auto-scaling, while
    /// strictly honoring any explicit custom bitrate set by the user.
    pub const fn android_budget_bitrate_ceiling_mbps(&self) -> u32 {
        if self.android_bitrate_mbps == 8 {
            24
        } else if self.android_bitrate_mbps < 2 {
            2
        } else if self.android_bitrate_mbps > 24 {
            24
        } else {
            self.android_bitrate_mbps
        }
    }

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
        assert_eq!(cfg.android_target_fps, AndroidTargetFps::Fixed(60));
        assert!(cfg.enable_live_device_snapshot);
        assert!(!cfg.remember_device_snapshot_on_disk);
    }

    #[test]
    fn android_target_fps_serializes_deserializes_and_stays_isolated_from_ios() {
        let mut cfg = IdockConfig::default();
        assert_eq!(cfg.target_fps, 60);
        assert_eq!(cfg.android_target_fps, AndroidTargetFps::Fixed(60));

        cfg.android_target_fps = AndroidTargetFps::Auto;
        let json = serde_json::to_string(&cfg).unwrap();
        assert!(json.contains("\"android_target_fps\":\"auto\""));
        let back: IdockConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.android_target_fps, AndroidTargetFps::Auto);
        assert_eq!(back.target_fps, 60);

        let high: IdockConfig = serde_json::from_str(r#"{"android_target_fps": 120}"#).unwrap();
        assert_eq!(high.android_target_fps, AndroidTargetFps::Fixed(120));
        assert_eq!(high.target_fps, 60);

        let clamped: IdockConfig = serde_json::from_str(r#"{"android_target_fps": 240}"#).unwrap();
        assert_eq!(clamped.android_target_fps, AndroidTargetFps::Fixed(120));
    }
}
