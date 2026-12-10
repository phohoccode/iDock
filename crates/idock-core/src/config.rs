use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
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
        }
    }
}
