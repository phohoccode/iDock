use crate::multi_device::PhysicalDeviceId;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Operating system platform of a connected mobile device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DevicePlatform {
    #[default]
    Ios,
    Android,
}

impl DevicePlatform {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ios => "iOS",
            Self::Android => "Android",
        }
    }
}

impl fmt::Display for DevicePlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    Usb,
    Wifi,
    Mock,
}

impl fmt::Display for ConnectionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionType::Usb => write!(f, "USB"),
            ConnectionType::Wifi => write!(f, "Wi-Fi"),
            ConnectionType::Mock => write!(f, "Mock"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceState {
    Discovered,
    Paired,
    NeedsTrust,
    NeedsDeveloperMode,
    Unauthorized,
    Offline,
    Ready,
    Streaming,
    Disconnected,
}

impl fmt::Display for DeviceState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceState::Discovered => write!(f, "Discovered"),
            DeviceState::Paired => write!(f, "Paired"),
            DeviceState::NeedsTrust => write!(f, "Needs Trust"),
            DeviceState::NeedsDeveloperMode => write!(f, "Dev Mode Off"),
            DeviceState::Unauthorized => write!(f, "Unauthorized"),
            DeviceState::Offline => write!(f, "Offline"),
            DeviceState::Ready => write!(f, "Ready"),
            DeviceState::Streaming => write!(f, "Streaming"),
            DeviceState::Disconnected => write!(f, "Disconnected"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub udid: String,
    #[serde(default)]
    pub platform: DevicePlatform,
    /// Canonical hardware serial used to deduplicate USB and Wi-Fi links for the same physical device.
    #[serde(default)]
    pub physical_id: Option<String>,
    pub device_id: Option<u32>,
    pub name: String,
    pub product_type: Option<String>,
    pub ios_version: Option<String>,
    pub connection: ConnectionType,
    pub ip_address: Option<String>,
    pub state: DeviceState,
}

impl DeviceInfo {
    pub fn short_udid(&self) -> String {
        if self.udid.len() <= 10 {
            self.udid.clone()
        } else {
            format!("{}…{}", &self.udid[..6], &self.udid[self.udid.len() - 4..])
        }
    }

    pub fn canonical_physical_id(&self) -> PhysicalDeviceId {
        let raw = self.physical_id.as_deref().unwrap_or(&self.udid);
        PhysicalDeviceId::new(self.platform, raw)
    }

    pub fn os_version_display(&self) -> String {
        match (&self.ios_version, self.platform) {
            (Some(v), DevicePlatform::Ios) if !v.is_empty() => format!("iOS {v}"),
            (Some(v), DevicePlatform::Android) if !v.is_empty() => format!("Android {v}"),
            (_, p) => p.label().to_string(),
        }
    }
}
