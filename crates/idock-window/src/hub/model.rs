use crate::MirrorWindowOptions;
use idock_core::{
    ConnectionType, HardwareButton, IdockConfig, InputBackend, Result, TelemetryTracker, VideoFrame,
};
use idock_diagnostics::{DiagnosticReport, FixAction};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::watch;

/// Enriched device card discovered over USB or Wi-Fi.
#[derive(Debug, Clone)]
pub struct HubDeviceEntry {
    pub udid: String,
    pub device_id: Option<u32>,
    pub name: String,
    pub model: String,
    pub ios_version: String,
    pub battery_percent: Option<u8>,
    pub connection: ConnectionType,
    pub address: String,
    pub developer_mode: Option<bool>,
    pub ddi_mounted: bool,
    pub wifi_paired: bool,
    pub ready_zero_wda: bool,
}

/// Deduplicated Hero iPhone combining USB + Wi-Fi links for the same physical UDID.
#[derive(Debug, Clone)]
pub(crate) struct MergedDevice {
    pub(crate) udid: String,
    pub(crate) name: String,
    pub(crate) model: String,
    pub(crate) ios_version: String,
    pub(crate) battery_percent: Option<u8>,
    pub(crate) has_usb: bool,
    pub(crate) has_wifi: bool,
    pub(crate) wifi_ip: Option<String>,
    pub(crate) developer_mode: Option<bool>,
    pub(crate) ddi_mounted: bool,
    pub(crate) wifi_paired: bool,
    pub(crate) ready_zero_wda: bool,
}

pub(super) fn merge_devices_by_udid(raw: &[HubDeviceEntry]) -> Vec<MergedDevice> {
    let mut map: BTreeMap<String, MergedDevice> = BTreeMap::new();
    for d in raw {
        let entry = map.entry(d.udid.clone()).or_insert_with(|| MergedDevice {
            udid: d.udid.clone(),
            name: d.name.clone(),
            model: d.model.clone(),
            ios_version: d.ios_version.clone(),
            battery_percent: d.battery_percent,
            has_usb: false,
            has_wifi: false,
            wifi_ip: None,
            developer_mode: d.developer_mode,
            ddi_mounted: d.ddi_mounted,
            wifi_paired: d.wifi_paired,
            ready_zero_wda: d.ready_zero_wda,
        });
        match d.connection {
            ConnectionType::Usb => {
                entry.has_usb = true;
                entry.name = d.name.clone();
                entry.model = d.model.clone();
                entry.ios_version = d.ios_version.clone();
                if d.battery_percent.is_some() {
                    entry.battery_percent = d.battery_percent;
                }
                if d.developer_mode.is_some() {
                    entry.developer_mode = d.developer_mode;
                }
                entry.ddi_mounted = entry.ddi_mounted || d.ddi_mounted;
            }
            ConnectionType::Wifi => {
                entry.has_wifi = true;
                entry.wifi_ip = Some(d.address.clone());
            }
            ConnectionType::Mock => {}
        }
        entry.wifi_paired = entry.wifi_paired || d.wifi_paired;
        entry.ready_zero_wda = entry.ready_zero_wda || d.ready_zero_wda;
    }
    map.into_values().collect()
}

#[derive(Debug, Clone)]
pub enum HubMirrorRequest {
    AutoBest,
    Device {
        udid: String,
        connection: ConnectionType,
        ip: Option<String>,
    },
    AirPlayViewOnly,
}

pub struct HubMirrorLaunch {
    pub options: MirrorWindowOptions,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub input: Arc<dyn InputBackend>,
    pub telemetry: TelemetryTracker,
    pub retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    pub audio_ctrl: Option<idock_core::LiveAudioController>,
}

#[derive(Debug, Clone)]
pub struct HubDoctorSummary {
    pub report: DiagnosticReport,
}

/// Backend hooks implemented by `idock-cli` so `idock-window` stays decoupled from iOS/video crates.
pub trait HubBackendCallbacks: Send + Sync + 'static {
    fn scan_devices(&self, config: &IdockConfig) -> Vec<HubDeviceEntry>;
    fn start_mirror(&self, req: HubMirrorRequest, config: &IdockConfig) -> Result<HubMirrorLaunch>;
    fn mount_ddi(&self, config: &IdockConfig) -> Result<String>;
    fn wifi_pair(&self, config: &IdockConfig) -> Result<String>;
    fn reveal_developer_mode(&self, config: &IdockConfig) -> Result<String>;
    fn run_doctor(&self, config: &IdockConfig) -> HubDoctorSummary;
    fn apply_doctor_fix(&self, action: &FixAction) -> Result<String>;
    fn list_audio_devices(&self) -> Vec<String> {
        Vec::new()
    }
    fn ffmpeg_available(&self) -> bool {
        false
    }
}

pub(super) enum HubEvent {
    PhoneFrameReady,
    HubRepaint,
    DevicesLoaded(Vec<HubDeviceEntry>),
    MirrorStarted(std::result::Result<HubMirrorLaunch, String>),
    ActionFinished {
        ok: bool,
        message: String,
        rescan: bool,
    },
    DoctorFinished(HubDoctorSummary),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HubTab {
    Devices,
    Doctor,
    Settings,
}

#[derive(Debug, Clone)]
pub(super) struct DynamicToast {
    pub(super) is_error: bool,
    pub(super) text: String,
    pub(super) expires_at: Instant,
}


pub(crate) enum UiIntent {
    DragWindow,
    MinimizeWindow,
    CloseApp,
    RescanDevices,
    StartMirror(HubMirrorRequest),
    StopMirror,
    RetryWifiNow,
    DismissConnectError,
    OpenDoctorTab,
    MountDdi,
    WifiPair,
    RevealDeveloperMode,
    RunDoctor,
    ApplyDoctorFix(FixAction),
    PhoneButton(HardwareButton),
    PhoneScreenshot,
    PhoneToggleTop,
    PhoneRotate,
    PhoneScale(f64),
    ToggleMiniMode,
    RefreshAudioDevices,
    SaveConfig,
    ResetConfig,
}
