use crate::MirrorWindowOptions;
use idock_core::{
    ConnectionType, DevicePlatform, FileBridgeTransportMode, InputBackend, ResourceLease,
    SessionId, TelemetryTracker, VideoFrame,
};
use idock_diagnostics::DiagnosticReport;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// Enriched device card discovered over USB or Wi-Fi (iOS or Android).
#[derive(Debug, Clone)]
pub struct HubDeviceEntry {
    pub udid: String,
    pub platform: DevicePlatform,
    /// Canonical hardware identifier used to deduplicate USB and Wi-Fi transports for the same
    /// physical phone (iOS UDID, or Android `ro.serialno` / hardware serial).
    pub physical_id: String,
    /// Transport-specific endpoint identifier (e.g. ADB USB serial or `192.168.1.42:37219`).
    pub transport_id: String,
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
    pub android_unauthorized: bool,
}

/// Deduplicated physical phone combining USB + Wi-Fi transports for the same physical device.
#[derive(Debug, Clone)]
pub struct MergedDevice {
    pub udid: String,
    pub platform: DevicePlatform,
    pub physical_id: String,
    pub usb_transport_id: Option<String>,
    pub wifi_transport_id: Option<String>,
    pub name: String,
    pub model: String,
    pub ios_version: String,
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

impl MergedDevice {
    pub fn os_subtitle(&self) -> String {
        match self.platform {
            DevicePlatform::Ios => format!("{} · iOS {}", self.model, self.ios_version),
            DevicePlatform::Android => format!("{} · Android {}", self.model, self.ios_version),
        }
    }

    pub fn preferred_transport_id(&self, pref_conn: ConnectionType) -> String {
        match pref_conn {
            ConnectionType::Usb => self
                .usb_transport_id
                .clone()
                .or_else(|| self.wifi_transport_id.clone())
                .unwrap_or_else(|| self.udid.clone()),
            ConnectionType::Wifi => self
                .wifi_transport_id
                .clone()
                .or_else(|| self.usb_transport_id.clone())
                .unwrap_or_else(|| self.udid.clone()),
            ConnectionType::Mock => self.udid.clone(),
        }
    }

    /// Resolves `(transport_id, is_wifi)` for the `Tệp tin` tab while strictly honoring explicit
    /// `USB` and `Wi-Fi` transport choices (`Auto` prefers USB then falls back to Wi-Fi).
    pub fn file_bridge_transport_id(
        &self,
        mode: FileBridgeTransportMode,
    ) -> std::result::Result<(String, bool), FileBridgeTransportMismatch> {
        match mode {
            FileBridgeTransportMode::Usb => {
                if !self.has_usb {
                    return Err(FileBridgeTransportMismatch::NeedUsb);
                }
                let id = if self.platform == DevicePlatform::Android {
                    self.usb_transport_id
                        .clone()
                        .ok_or(FileBridgeTransportMismatch::NeedUsb)?
                } else {
                    self.udid.clone()
                };
                Ok((id, false))
            }
            FileBridgeTransportMode::Wifi => {
                if self.platform == DevicePlatform::Android {
                    if !self.has_wifi {
                        return Err(FileBridgeTransportMismatch::NeedWifi);
                    }
                    let id = self
                        .wifi_transport_id
                        .clone()
                        .ok_or(FileBridgeTransportMismatch::NeedWifi)?;
                    Ok((id, true))
                } else {
                    // iOS backend validates saved Wi-Fi pairing / usbmuxd network reachability.
                    Ok((self.udid.clone(), true))
                }
            }
            FileBridgeTransportMode::Auto => {
                if self.has_usb {
                    let id = if self.platform == DevicePlatform::Android {
                        self.usb_transport_id
                            .clone()
                            .unwrap_or_else(|| self.udid.clone())
                    } else {
                        self.udid.clone()
                    };
                    Ok((id, false))
                } else if self.has_wifi {
                    let id = if self.platform == DevicePlatform::Android {
                        self.wifi_transport_id
                            .clone()
                            .unwrap_or_else(|| self.udid.clone())
                    } else {
                        self.udid.clone()
                    };
                    Ok((id, true))
                } else {
                    Ok((self.udid.clone(), false))
                }
            }
        }
    }
}

/// Reason why a device cannot serve File Bridge under an explicit `USB` or `Wi-Fi` selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileBridgeTransportMismatch {
    NeedUsb,
    NeedWifi,
}

/// Adaptive gallery thumbnail batching policy: keeps full 16-item speed over USB, while
/// gently throttling Wi-Fi (especially during active screen mirroring) to preserve video smoothness.
pub fn thumbnail_batch_policy(is_wifi: bool, mirror_active: bool) -> (usize, Duration) {
    if !is_wifi {
        (16, Duration::from_millis(100))
    } else if mirror_active {
        (3, Duration::from_millis(240))
    } else {
        (6, Duration::from_millis(160))
    }
}

pub fn merge_devices_by_udid(raw: &[HubDeviceEntry]) -> Vec<MergedDevice> {
    let mut map: BTreeMap<(u8, String), MergedDevice> = BTreeMap::new();
    for d in raw {
        let canonical = if d.physical_id.trim().is_empty() {
            d.udid.clone()
        } else {
            d.physical_id.clone()
        };
        let plat_ord = match d.platform {
            DevicePlatform::Ios => 0u8,
            DevicePlatform::Android => 1u8,
        };
        let key = (plat_ord, canonical.clone());
        let transport = if d.transport_id.trim().is_empty() {
            d.udid.clone()
        } else {
            d.transport_id.clone()
        };
        let entry = map.entry(key).or_insert_with(|| MergedDevice {
            udid: d.udid.clone(),
            platform: d.platform,
            physical_id: canonical,
            usb_transport_id: None,
            wifi_transport_id: None,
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
            android_unauthorized: d.android_unauthorized,
        });
        match d.connection {
            ConnectionType::Usb => {
                entry.has_usb = true;
                entry.usb_transport_id = Some(transport);
                entry.udid = d.udid.clone();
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
                entry.android_unauthorized = d.android_unauthorized;
            }
            ConnectionType::Wifi => {
                entry.has_wifi = true;
                entry.wifi_transport_id = Some(transport);
                entry.wifi_ip = Some(d.address.clone());
                if entry.battery_percent.is_none() && d.battery_percent.is_some() {
                    entry.battery_percent = d.battery_percent;
                }
            }
            ConnectionType::Mock => {}
        }
        entry.wifi_paired = entry.wifi_paired || d.wifi_paired;
        entry.ready_zero_wda = entry.ready_zero_wda || d.ready_zero_wda;
    }
    map.into_values().collect()
}

/// Snapshot of one currently open floating mirror session passed to Hub views.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct LiveSessionSummary {
    pub(crate) session_id: SessionId,
    pub(crate) physical_id: String,
    pub(crate) udid: String,
    pub(crate) platform: DevicePlatform,
    pub(crate) title: String,
    pub(crate) fps: f32,
    pub(crate) decode_ms: f32,
    pub(crate) bitrate_kbps: u32,
    pub(crate) backend: String,
    pub(crate) always_on_top: bool,
    pub(crate) is_landscape: bool,
    pub(crate) display_power_on: bool,
    pub(crate) audio_enabled: bool,
    pub(crate) audio_muted: bool,
    pub(crate) audio_volume: f32,
    pub(crate) has_audio_ctrl: bool,
    pub(crate) can_retry_wifi: bool,
    pub(crate) recovery_note: Option<String>,
    pub(crate) snap: idock_core::TelemetrySnapshot,
}

#[derive(Debug, Clone)]
pub enum HubMirrorRequest {
    AutoBest,
    Device {
        udid: String,
        platform: DevicePlatform,
        physical_id: String,
        transport_id: Option<String>,
        connection: ConnectionType,
        ip: Option<String>,
    },
    AirPlayViewOnly,
}

pub struct HubMirrorLaunch {
    pub session_id: SessionId,
    pub udid: String,
    pub physical_id: String,
    pub platform: DevicePlatform,
    pub options: MirrorWindowOptions,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub input: Arc<dyn InputBackend>,
    pub telemetry: TelemetryTracker,
    pub retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    pub audio_ctrl: Option<idock_core::LiveAudioController>,
    pub budget_tx: Option<watch::Sender<idock_core::SessionBudgetAllocation>>,
    pub resource_lease: Option<ResourceLease>,
    pub startup_notice: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HubDoctorSummary {
    pub report: DiagnosticReport,
}
