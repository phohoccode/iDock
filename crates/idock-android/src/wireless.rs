//! Android Wi-Fi connectivity:
//! - Android 11+ Wireless Debugging mDNS discovery (`_adb-tls-connect._tcp.local.` &
//!   `_adb-tls-pairing._tcp.local.`).
//! - Explicit user-initiated Wireless Debugging pairing (`adb pair <ip:port> <code>`).
//! - Explicit user-initiated classic ADB TCP/IP (`adb tcpip 5555` + `adb connect <ip>:5555`).
//!
//! Safety policy: NEVER enables `adb tcpip` automatically without explicit user action.

use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use crate::device::query_device_wifi_ip;
use idock_core::{IdockConfig, IdockError, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tracing::{debug, info};

pub const ADB_TLS_CONNECT_SERVICE: &str = "_adb-tls-connect._tcp.local.";
pub const ADB_TLS_PAIRING_SERVICE: &str = "_adb-tls-pairing._tcp.local.";
pub const DEFAULT_ADB_TCPIP_PORT: u16 = 5555;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WirelessAdbService {
    pub instance_name: String,
    pub ip: IpAddr,
    pub port: u16,
    pub is_pairing_service: bool,
}

impl WirelessAdbService {
    pub fn endpoint(&self) -> String {
        format!("{}:{}", self.ip, self.port)
    }
}

/// Discovers Android 11+ Wireless Debugging services advertised over LAN mDNS
/// (`_adb-tls-connect._tcp.local.` and `_adb-tls-pairing._tcp.local.`).
pub async fn discover_wireless_debugging_services(timeout: Duration) -> Vec<WirelessAdbService> {
    tokio::task::spawn_blocking(move || discover_mdns_blocking(timeout))
        .await
        .unwrap_or_default()
}

fn discover_mdns_blocking(timeout: Duration) -> Vec<WirelessAdbService> {
    let Ok(daemon) = ServiceDaemon::new() else {
        return Vec::new();
    };
    let Ok(rx_connect) = daemon.browse(ADB_TLS_CONNECT_SERVICE) else {
        let _ = daemon.shutdown();
        return Vec::new();
    };
    let rx_pair = daemon.browse(ADB_TLS_PAIRING_SERVICE).ok();

    let deadline = Instant::now() + timeout;
    let mut found: HashMap<(IpAddr, u16), WirelessAdbService> = HashMap::new();

    while Instant::now() < deadline {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(60));
        if let Ok(ServiceEvent::ServiceResolved(info)) = rx_connect.recv_timeout(remaining) {
            if let Some(ip) = pick_preferred_ip(info.get_addresses()) {
                let port = info.get_port();
                found.insert(
                    (ip, port),
                    WirelessAdbService {
                        instance_name: info.get_fullname().to_string(),
                        ip,
                        port,
                        is_pairing_service: false,
                    },
                );
            }
        }
        if let Some(ref rx_p) = rx_pair {
            while let Ok(ev) = rx_p.try_recv() {
                if let ServiceEvent::ServiceResolved(info) = ev {
                    if let Some(ip) = pick_preferred_ip(info.get_addresses()) {
                        let port = info.get_port();
                        found.insert(
                            (ip, port),
                            WirelessAdbService {
                                instance_name: info.get_fullname().to_string(),
                                ip,
                                port,
                                is_pairing_service: true,
                            },
                        );
                    }
                }
            }
        }
    }

    let _ = daemon.shutdown();
    found.into_values().collect()
}

fn pick_preferred_ip(addrs: &std::collections::HashSet<IpAddr>) -> Option<IpAddr> {
    addrs
        .iter()
        .copied()
        .find(|a| a.is_ipv4() && !a.is_loopback())
        .or_else(|| addrs.iter().copied().find(|a| !a.is_loopback()))
}

/// Attempts to attach ADB to already-paired Android 11+ Wireless Debugging devices discovered
/// via `_adb-tls-connect._tcp.local.`. Never modifies device USB/TCP settings.
pub async fn connect_discovered_wireless_debugging(
    adb: &AdbClient,
    scan_timeout: Duration,
) -> Vec<String> {
    let services = discover_wireless_debugging_services(scan_timeout).await;
    let mut connected = Vec::new();
    for svc in services.into_iter().filter(|s| !s.is_pairing_service) {
        let ep = svc.endpoint();
        match adb.connect_wifi(&ep).await {
            Ok(_) => {
                debug!("Connected Android 11+ Wireless Debugging endpoint {ep}");
                connected.push(ep);
            }
            Err(e) => {
                debug!("Wireless Debugging connect skipped for {ep}: {e}");
            }
        }
    }
    connected
}

/// Explicit user-initiated action: enables classic ADB over TCP/IP (port 5555) on a USB-attached
/// Android device and connects ADB to `<device_ip>:5555` so the user can unplug the USB cable.
///
/// MUST ONLY be called from an explicit user action (button click or CLI command).
pub async fn enable_android_wifi_tcpip(usb_serial: &str, config: &IdockConfig) -> Result<String> {
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    if !adb.ensure_server_if_installed().await? {
        return Err(IdockError::Other(
            "Không tìm thấy ADB (Android Platform Tools).".into(),
        ));
    }

    let ip = query_device_wifi_ip(&adb, usb_serial).await.ok_or_else(|| {
        IdockError::Other(
            "Không tìm thấy địa chỉ IP Wi-Fi của thiết bị Android. Hãy đảm bảo máy đang kết nối cùng mạng Wi-Fi với PC."
                .into(),
        )
    })?;

    info!(
        "User-initiated ADB TCP/IP {} enable on USB serial {} (Wi-Fi IP {})",
        DEFAULT_ADB_TCPIP_PORT, usb_serial, ip
    );
    let _ = adb.enable_tcpip(usb_serial, DEFAULT_ADB_TCPIP_PORT).await?;

    // Give adbd on Android time to restart listening on TCP 5555 before connecting.
    let endpoint = format!("{ip}:{DEFAULT_ADB_TCPIP_PORT}");
    let mut last_err = None;
    for attempt in 0..5 {
        tokio::time::sleep(Duration::from_millis(if attempt == 0 { 900 } else { 500 })).await;
        match adb.connect_wifi(&endpoint).await {
            Ok(_) => {
                info!("Android Wi-Fi TCP/IP ready at {endpoint}");
                return Ok(format!(
                    "Đã bật và kết nối Android Wi-Fi tại {endpoint}. Bạn có thể rút cáp USB."
                ));
            }
            Err(e) => {
                last_err = Some(e);
            }
        }
    }

    Err(last_err.unwrap_or_else(|| {
        IdockError::Other(format!(
            "Đã bật tcpip:{DEFAULT_ADB_TCPIP_PORT} nhưng không thể kết nối tới {endpoint}."
        ))
    }))
}

/// Explicit user-initiated action: pairs with Android 11+ Wireless Debugging using the 6-digit
/// pairing code and `<ip>:<pair_port>` shown on the phone, then connects to the active TLS port.
pub async fn pair_android_wireless_debugging(
    pair_endpoint: &str,
    pairing_code: &str,
    config: &IdockConfig,
) -> Result<String> {
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    if !adb.ensure_server_if_installed().await? {
        return Err(IdockError::Other(
            "Không tìm thấy ADB (Android Platform Tools).".into(),
        ));
    }

    let pair_msg = adb
        .pair_wireless(pair_endpoint.trim(), pairing_code.trim())
        .await?;
    info!("Android 11+ Wireless Debugging paired: {pair_msg}");

    // Discover the device's `_adb-tls-connect._tcp.local.` service on the same host IP
    let pair_ip = pair_endpoint
        .rsplit_once(':')
        .and_then(|(h, _)| h.parse::<IpAddr>().ok());
    let services = discover_wireless_debugging_services(Duration::from_millis(1200)).await;
    for svc in services.into_iter().filter(|s| !s.is_pairing_service) {
        if pair_ip.is_none() || pair_ip == Some(svc.ip) {
            let ep = svc.endpoint();
            if adb.connect_wifi(&ep).await.is_ok() {
                return Ok(format!(
                    "Đã ghép đôi và kết nối Android Wireless Debugging tại {ep}."
                ));
            }
        }
    }

    Ok(format!("Đã ghép đôi Wireless Debugging ({pair_msg})."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn prefers_non_loopback_ipv4_for_wireless_adb_service() {
        let mut set = HashSet::new();
        set.insert(IpAddr::V4(Ipv4Addr::LOCALHOST));
        set.insert(IpAddr::V6(Ipv6Addr::LOCALHOST));
        set.insert(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 55)));
        assert_eq!(
            pick_preferred_ip(&set),
            Some(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 55)))
        );
    }
}
