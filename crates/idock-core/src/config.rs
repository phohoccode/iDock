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
    pub enable_clipboard_sync: bool,
    pub right_click_action: RightClickAction,
    pub default_phone_height: f64,
    pub default_always_on_top: bool,
    pub ui_theme: UiThemeMode,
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
            enable_clipboard_sync: true,
            right_click_action: RightClickAction::EdgeSwipeBack,
            default_phone_height: 820.0,
            default_always_on_top: false,
            ui_theme: UiThemeMode::Dark,
        }
    }
}

impl IdockConfig {
    /// Returns `%LOCALAPPDATA%\iDock\config.json` (or `~/.idock/config.json`).
    pub fn config_path() -> PathBuf {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            PathBuf::from(local).join("iDock").join("config.json")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".idock").join("config.json")
        } else {
            PathBuf::from(".idock").join("config.json")
        }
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
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(path, json)
    }
}
