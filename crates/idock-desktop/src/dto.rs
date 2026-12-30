use idock_core::{
    AudioControlState, ConnectionType, DevicePlatform, ErrorAction, FileBridgeTransportMode,
    IdockConfig, LocalizedError, ResolvedLanguage, SessionState,
};
use idock_diagnostics::DiagnosticReport;
use idock_window::MergedDevice;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergedDeviceDto {
    pub udid: String,
    pub platform: DevicePlatform,
    pub physical_id: String,
    pub usb_transport_id: Option<String>,
    pub wifi_transport_id: Option<String>,
    pub name: String,
    pub model: String,
    pub os_version: String,
    pub os_subtitle: String,
    pub battery_percent: Option<u8>,
    pub has_usb: bool,
    pub has_wifi: bool,
    pub wifi_ip: Option<String>,
    pub developer_mode: Option<bool>,
    pub ddi_mounted: bool,
    pub wifi_paired: bool,
    pub ready_zero_wda: bool,
    pub android_unauthorized: bool,
}

impl From<&MergedDevice> for MergedDeviceDto {
    fn from(d: &MergedDevice) -> Self {
        Self {
            udid: d.udid.clone(),
            platform: d.platform,
            physical_id: d.physical_id.clone(),
            usb_transport_id: d.usb_transport_id.clone(),
            wifi_transport_id: d.wifi_transport_id.clone(),
            name: d.name.clone(),
            model: d.model.clone(),
            os_version: d.ios_version.clone(),
            os_subtitle: d.os_subtitle(),
            battery_percent: d.battery_percent,
            has_usb: d.has_usb,
            has_wifi: d.has_wifi,
            wifi_ip: d.wifi_ip.clone(),
            developer_mode: d.developer_mode,
            ddi_mounted: d.ddi_mounted,
            wifi_paired: d.wifi_paired,
            ready_zero_wda: d.ready_zero_wda,
            android_unauthorized: d.android_unauthorized,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStateDto {
    pub enabled: bool,
    pub volume: f32,
    pub muted: bool,
    pub device_name: Option<String>,
    pub auto_mute_iphone_on_connect: bool,
}

impl From<&AudioControlState> for AudioStateDto {
    fn from(a: &AudioControlState) -> Self {
        Self {
            enabled: a.enabled,
            volume: a.volume,
            muted: a.muted,
            device_name: a.device_name.clone(),
            auto_mute_iphone_on_connect: a.auto_mute_iphone_on_connect,
        }
    }
}

impl From<AudioStateDto> for AudioControlState {
    fn from(a: AudioStateDto) -> Self {
        Self {
            enabled: a.enabled,
            volume: a.volume.clamp(0.0, 1.0),
            muted: a.muted,
            device_name: a.device_name,
            auto_mute_iphone_on_connect: a.auto_mute_iphone_on_connect,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSessionDto {
    pub session_id: u64,
    pub physical_id: String,
    pub udid: String,
    pub platform: DevicePlatform,
    pub title: String,
    pub state: SessionState,
    pub fps: u32,
    pub decode_ms: f32,
    pub bitrate_kbps: u32,
    pub backend: String,
    pub always_on_top: bool,
    pub is_landscape: bool,
    pub display_power_on: bool,
    pub audio_enabled: bool,
    pub audio_muted: bool,
    pub audio_volume: f32,
    pub has_audio_ctrl: bool,
    pub can_retry_wifi: bool,
    pub is_recovering: bool,
    pub is_airplay: bool,
    pub recovery_note: Option<String>,
    pub is_wifi: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsPayloadDto {
    pub sessions: Vec<LiveSessionDto>,
    pub active_session_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedErrorDto {
    pub code: String,
    pub title: String,
    pub message: String,
    pub action: ErrorAction,
    pub action_label: Option<String>,
}

impl LocalizedErrorDto {
    pub fn from_localized(err: &LocalizedError, lang: ResolvedLanguage) -> Self {
        Self {
            code: err.code.to_string(),
            title: err.title(lang).to_string(),
            message: err.message(lang).to_string(),
            action: err.action,
            action_label: err.action.button_label(lang).map(str::to_string),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapStateDto {
    pub version: String,
    pub config: IdockConfig,
    pub resolved_lang: String,
    pub export_dir: String,
    pub audio_devices: Vec<String>,
    pub devices: Vec<MergedDeviceDto>,
    pub sessions: Vec<LiveSessionDto>,
    pub active_session_id: Option<u64>,
    pub ffmpeg_available: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartMirrorRequestDto {
    pub kind: String, // "auto" | "device" | "airplay"
    pub udid: Option<String>,
    pub platform: Option<DevicePlatform>,
    pub physical_id: Option<String>,
    pub transport_id: Option<String>,
    pub connection: Option<ConnectionType>,
    pub ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResultDto {
    pub ok: bool,
    pub message: String,
    pub error: Option<LocalizedErrorDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileTargetDto {
    pub physical_id: Option<String>,
    pub transport_mode: FileBridgeTransportMode,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedFileTargetDto {
    pub platform: DevicePlatform,
    pub physical_id: String,
    pub transport_id: String,
    pub display_name: String,
    pub is_wifi: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileOverviewResponseDto {
    pub target: ResolvedFileTargetDto,
    pub overview: idock_core::FileBridgeOverview,
    pub local_exported_files: std::collections::HashMap<String, u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorSummaryDto {
    pub report: DiagnosticReport,
    pub pass_count: usize,
    pub warn_count: usize,
    pub fail_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DragHoverEventDto {
    pub hovering: bool,
    pub physical_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesDroppedEventDto {
    pub physical_id: String,
    pub paths: Vec<String>,
}
