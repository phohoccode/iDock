use super::DirectWifiTcpProvider;
use crate::usbmuxd::UsbmuxdClient;
use crate::wireless::discovery::{discover_wireless_coredevices, query_unicast_remotepairing_port};
use crate::wireless::store::{
    forget_wireless_pairing, load_saved_wireless_pairings, persist_wireless_meta,
};
use crate::wireless::{
    is_idevice_pairing_revoked_err, is_wifi_pairing_revoked_error, WirelessPairingMeta,
    WIFI_PAIRING_REVOKED_MARKER,
};
use idevice::pairing_file::PairingFile;
use idevice::remote_pairing::{
    connect_tls_psk_tunnel_native, RemotePairingClient, RpPairingFile, RpPairingSocket,
};
use idevice::{IdeviceError, IdeviceService};
use idock_core::{IdockError, Result};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::TcpStream;
use tracing::{info, warn};

/// Open wireless RSD tunnel handle reusable by non-mirror services (e.g. Native File & Media Bridge).
pub struct WirelessRsdTunnel {
    pub udid: String,
    pub device_name: String,
    pub adapter: idevice::tcp::handle::AdapterHandle,
    pub rsd: idevice::services::rsd::RsdHandshake,
    _keepalive: Option<Box<dyn std::any::Any + Send>>,
}

/// Opens a lightweight encrypted Wi-Fi RSD tunnel to a paired iPhone using cached fast-path TCP
/// first, then unicast mDNS (`:5353`), then multicast mDNS (`_remotepairing._tcp.local.`).
pub async fn open_wireless_rsd_tunnel(
    target_ip: Option<&str>,
    target_udid: Option<&str>,
) -> Result<WirelessRsdTunnel> {
    let saved = load_saved_wireless_pairings().await;
    if saved.is_empty() {
        return Err(IdockError::DeviceNotFound(
            "Chưa có ghép đôi Wi-Fi. Hãy cắm cáp USB 1 lần hoặc ghép Wi-Fi trước.".into(),
        ));
    }

    let mut tried_fast: Option<(IpAddr, u16)> = None;
    let mut last_err: Option<IdockError> = None;

    // 1. Cached fast-path direct TCP
    for (rp, meta) in &saved {
        if let Some(u) = target_udid {
            if meta.udid != u {
                continue;
            }
        }
        let Some(ref ip_s) = meta.last_known_ip else {
            continue;
        };
        let Some(port) = meta.last_known_port else {
            continue;
        };
        if let Some(ip_f) = target_ip {
            if ip_s != ip_f {
                continue;
            }
        }
        let Ok(ip) = ip_s.parse::<IpAddr>() else {
            continue;
        };
        tried_fast = Some((ip, port));
        let mut rp_clone = rp.clone();
        let mut meta_clone = meta.clone();
        match connect_wireless_rsd_endpoint(
            ip,
            port,
            &mut rp_clone,
            &meta_clone,
            Duration::from_millis(1800),
        )
        .await
        {
            Ok(tunnel) => {
                meta_clone.last_known_ip = Some(ip.to_string());
                meta_clone.last_known_port = Some(port);
                persist_wireless_meta(&meta_clone);
                return Ok(tunnel);
            }
            Err(e) => {
                if is_wifi_pairing_revoked_error(&e.to_string()) {
                    return Err(e);
                }
                last_err = Some(e);
            }
        }
    }

    // 2. Unicast mDNS query to cached/target IP
    for (rp, meta) in &saved {
        if let Some(u) = target_udid {
            if meta.udid != u {
                continue;
            }
        }
        let ip_s = target_ip
            .map(str::to_string)
            .or_else(|| meta.last_known_ip.clone());
        let Some(ip_s) = ip_s else { continue };
        let Ok(ip) = ip_s.parse::<IpAddr>() else {
            continue;
        };
        if let Some(port) = query_unicast_remotepairing_port(ip, Duration::from_millis(750)).await {
            if tried_fast != Some((ip, port)) {
                let mut rp_clone = rp.clone();
                let mut meta_clone = meta.clone();
                if let Ok(tunnel) = connect_wireless_rsd_endpoint(
                    ip,
                    port,
                    &mut rp_clone,
                    &meta_clone,
                    Duration::from_millis(2200),
                )
                .await
                {
                    meta_clone.last_known_ip = Some(ip.to_string());
                    meta_clone.last_known_port = Some(port);
                    persist_wireless_meta(&meta_clone);
                    return Ok(tunnel);
                }
            }
        }
    }

    // 3. Multicast mDNS fallback
    let discovered = discover_wireless_coredevices(Duration::from_millis(1800)).await;
    for dev in discovered {
        if let Some(ip_f) = target_ip {
            if dev.ip.to_string() != ip_f {
                continue;
            }
        }
        if tried_fast == Some((dev.ip, dev.port)) {
            continue;
        }
        for (rp, meta) in &saved {
            if let Some(u) = target_udid {
                if meta.udid != u {
                    continue;
                }
            }
            if let Some(ref matched) = dev.matched_meta {
                if matched.udid != meta.udid {
                    continue;
                }
            }
            let mut rp_clone = rp.clone();
            let mut meta_clone = meta.clone();
            match connect_wireless_rsd_endpoint(
                dev.ip,
                dev.port,
                &mut rp_clone,
                &meta_clone,
                Duration::from_secs(3),
            )
            .await
            {
                Ok(tunnel) => {
                    meta_clone.last_known_ip = Some(dev.ip.to_string());
                    meta_clone.last_known_port = Some(dev.port);
                    persist_wireless_meta(&meta_clone);
                    return Ok(tunnel);
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        }
    }

    Err(last_err.unwrap_or_else(|| {
        IdockError::DeviceNotFound(
            "Không kết nối được iPhone qua Wi-Fi. Hãy cắm cáp USB hoặc mở màn hình iPhone cùng mạng Wi-Fi.".into(),
        )
    }))
}

async fn connect_wireless_rsd_endpoint(
    ip: IpAddr,
    port: u16,
    rp_file: &mut RpPairingFile,
    meta: &WirelessPairingMeta,
    tcp_timeout: Duration,
) -> Result<WirelessRsdTunnel> {
    let rp_addr = SocketAddr::new(ip, port);
    let tcp = tokio::time::timeout(tcp_timeout, TcpStream::connect(rp_addr))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::wifi_tcp_timeout".into(),
            message: format!("Timed out connecting to {rp_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::wifi_tcp".into(),
            message: e.to_string(),
        })?;
    let _ = tcp.set_nodelay(true);

    let mut client = RemotePairingClient::new(RpPairingSocket::new(tcp), &meta.host_name);
    tokio::time::timeout(Duration::from_secs(4), client.attempt_pair_verify())
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::pair_verify_timeout".into(),
            message: "Wi-Fi pair-verify timed out".into(),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::pair_verify".into(),
            message: e.to_string(),
        })?;
    tokio::time::timeout(Duration::from_secs(4), client.validate_pairing(rp_file))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::validate_timeout".into(),
            message: "Wi-Fi validate-pairing timed out".into(),
        })?
        .map_err(|e| {
            if is_idevice_pairing_revoked_err(&e) {
                let _ = forget_wireless_pairing(&meta.udid);
                IdockError::Protocol {
                    stage: "file_bridge::validate".into(),
                    message: format!("{WIFI_PAIRING_REVOKED_MARKER} {e}"),
                }
            } else {
                IdockError::Protocol {
                    stage: "file_bridge::validate".into(),
                    message: e.to_string(),
                }
            }
        })?;

    let tunnel_port = tokio::time::timeout(Duration::from_secs(4), client.create_tcp_listener())
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::listener_timeout".into(),
            message: "Timed out creating Wi-Fi tunnel listener".into(),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::listener".into(),
            message: e.to_string(),
        })?;

    let tunnel_addr = SocketAddr::new(ip, tunnel_port);
    let tunnel_tcp = tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(tunnel_addr))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::cdtunnel_tcp_timeout".into(),
            message: "Timed out connecting CDTunnel TCP".into(),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::cdtunnel_tcp".into(),
            message: e.to_string(),
        })?;
    let _ = tunnel_tcp.set_nodelay(true);

    let cd_tunnel = tokio::time::timeout(
        Duration::from_secs(5),
        connect_tls_psk_tunnel_native(tunnel_tcp, client.encryption_key()),
    )
    .await
    .map_err(|_| IdockError::Protocol {
        stage: "file_bridge::tls_psk_timeout".into(),
        message: "Timed out during Wi-Fi TLS-PSK handshake".into(),
    })?
    .map_err(|e| IdockError::Protocol {
        stage: "file_bridge::tls_psk".into(),
        message: e.to_string(),
    })?;

    let our_ip: IpAddr =
        cd_tunnel
            .info
            .client_address
            .parse()
            .map_err(|e| IdockError::Protocol {
                stage: "file_bridge::client_ip".into(),
                message: format!("{e}"),
            })?;
    let their_ip: IpAddr =
        cd_tunnel
            .info
            .server_address
            .parse()
            .map_err(|e| IdockError::Protocol {
                stage: "file_bridge::server_ip".into(),
                message: format!("{e}"),
            })?;
    let mtu = cd_tunnel.info.mtu as usize;
    let rsd_port = cd_tunnel.info.server_rsd_port;

    let mut adapter =
        idevice::tcp::adapter::Adapter::new(Box::new(cd_tunnel.into_inner()), our_ip, their_ip);
    adapter.set_mss(mtu.saturating_sub(60));
    let mut handle = adapter.to_async_handle();

    let rsd_stream = tokio::time::timeout(Duration::from_secs(4), handle.connect(rsd_port))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "file_bridge::rsd_connect_timeout".into(),
            message: "Timed out connecting RSD over Wi-Fi".into(),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::rsd_connect".into(),
            message: e.to_string(),
        })?;
    let rsd = tokio::time::timeout(
        Duration::from_secs(4),
        idevice::services::rsd::RsdHandshake::new(rsd_stream),
    )
    .await
    .map_err(|_| IdockError::Protocol {
        stage: "file_bridge::rsd_handshake_timeout".into(),
        message: "Timed out during Wi-Fi RSD handshake".into(),
    })?
    .map_err(|e| IdockError::Protocol {
        stage: "file_bridge::rsd_handshake".into(),
        message: e.to_string(),
    })?;

    Ok(WirelessRsdTunnel {
        udid: meta.udid.clone(),
        device_name: meta.device_name.clone(),
        adapter: handle,
        rsd,
        _keepalive: Some(Box::new(client)),
    })
}

/// Verified direct native-OS TCP Wi-Fi link (`ip:62078` via Apple `lockdownd` PairRecord).
/// Bypasses userspace `CdTunnel` completely so Wi-Fi AFC / House Arrest reaches full LAN speed.
#[derive(Debug, Clone)]
pub struct DirectWifiLockdownLink {
    pub udid: String,
    pub device_name: String,
    pub ip: IpAddr,
    pub provider: DirectWifiTcpProvider,
}

/// In-memory session cache of UDIDs where iOS rejected `com.apple.afc` over direct Wi-Fi TCP 62078
/// (standard on iOS 17+/26+ where wireless AFC is served via CoreDevice RSD `com.apple.afc.shim.remote`).
/// Prevents wasting 400ms+ re-probing port 62078 on subsequent File Bridge requests.
fn direct_wifi_afc_blocked_udids() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    static BLOCKED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
        std::sync::OnceLock::new();
    BLOCKED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

/// Probes and opens a direct native-OS TCP Wi-Fi `lockdownd` + `AFC` provider (`ip:62078`) for a
/// paired iPhone. Verifies an actual `afc.get_device_info()` read so devices that accept lockdown
/// but close Wi-Fi AFC (iOS 17+/26+) immediately fall back to Wi-Fi CoreDevice RSD cleanly.
pub async fn open_direct_wifi_lockdown_link(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
) -> Result<(DirectWifiLockdownLink, idevice::services::afc::AfcClient)> {
    let saved = load_saved_wireless_pairings().await;
    if saved.is_empty() {
        return Err(IdockError::DeviceNotFound(
            "Chưa có ghép đôi Wi-Fi. Hãy cắm cáp USB 1 lần và ghép Wi-Fi trước.".into(),
        ));
    }

    let mux = UsbmuxdClient::new(usbmuxd_addr);
    let mut candidates: Vec<(IpAddr, WirelessPairingMeta)> = Vec::new();
    for (_, meta) in &saved {
        if let Some(u) = target_udid {
            if meta.udid != u {
                continue;
            }
        }
        if direct_wifi_afc_blocked_udids()
            .lock()
            .map(|set| set.contains(&meta.udid))
            .unwrap_or(false)
        {
            continue;
        }
        if let Some(ref ip_s) = meta.last_known_ip {
            if let Ok(ip) = ip_s.parse::<IpAddr>() {
                candidates.push((ip, meta.clone()));
            }
        }
    }

    // If no unblocked cached IP exists, check if all matching devices are known RSD-only
    if candidates.is_empty() {
        let any_unblocked = saved.iter().any(|(_, meta)| {
            target_udid.map(|u| u == meta.udid).unwrap_or(true)
                && !direct_wifi_afc_blocked_udids()
                    .lock()
                    .map(|set| set.contains(&meta.udid))
                    .unwrap_or(false)
        });
        if !any_unblocked {
            return Err(IdockError::DeviceNotFound(
                "Thiết bị dùng Wi-Fi CoreDevice RSD (bỏ qua cổng 62078).".into(),
            ));
        }
        let discovered = discover_wireless_coredevices(Duration::from_millis(1200)).await;
        for dev in discovered {
            if let Some(ref meta) = dev.matched_meta {
                if target_udid.map(|u| u == meta.udid).unwrap_or(true) {
                    candidates.push((dev.ip, meta.clone()));
                }
            }
        }
    }

    let mut last_err = None;
    for (ip, mut meta) in candidates {
        let pair_bytes = match mux.read_pair_record_bytes(&meta.udid).await {
            Ok(b) => b,
            Err(e) => {
                last_err = Some(e);
                continue;
            }
        };
        let pairing_file = match PairingFile::from_bytes(&pair_bytes) {
            Ok(pf) => pf,
            Err(e) => {
                last_err = Some(IdockError::Protocol {
                    stage: "file_bridge::parse_pair".into(),
                    message: e.to_string(),
                });
                continue;
            }
        };

        let provider = DirectWifiTcpProvider {
            addr: ip,
            pairing_file: pairing_file.clone(),
            label: meta.host_name.clone(),
            connect_timeout: Duration::from_millis(1500),
        };

        // End-to-end probe: verify BOTH `lockdownd` AND an actual `com.apple.afc` read succeed,
        // returning the verified `AfcClient` directly so callers don't pay a second handshake!
        let probe_ok = tokio::time::timeout(Duration::from_millis(2400), async {
            let mut afc = idevice::services::afc::AfcClient::connect(&provider).await?;
            let _ = afc.get_device_info().await?;
            Ok::<idevice::services::afc::AfcClient, IdeviceError>(afc)
        })
        .await;

        match probe_ok {
            Ok(Ok(afc)) => {
                meta.last_known_ip = Some(ip.to_string());
                persist_wireless_meta(&meta);
                info!(
                    "Direct Wi-Fi TCP 62078 AFC File Bridge verified for {} ({ip}) — zero CdTunnel overhead!",
                    meta.device_name
                );
                return Ok((
                    DirectWifiLockdownLink {
                        udid: meta.udid,
                        device_name: meta.device_name,
                        ip,
                        provider,
                    },
                    afc,
                ));
            }
            Ok(Err(e)) => {
                warn!(
                    "Direct Wi-Fi TCP {ip}:62078 AFC rejected ({e}); caching RSD-first for {} and falling back to Wi-Fi RSD",
                    meta.device_name
                );
                if let Ok(mut set) = direct_wifi_afc_blocked_udids().lock() {
                    set.insert(meta.udid.clone());
                }
                last_err = Some(IdockError::Protocol {
                    stage: "file_bridge::direct_wifi_probe".into(),
                    message: e.to_string(),
                });
            }
            Err(_) => {
                warn!("Direct Wi-Fi TCP {ip}:62078 AFC probe timed out; falling back to Wi-Fi RSD");
                last_err = Some(IdockError::Protocol {
                    stage: "file_bridge::direct_wifi_timeout".into(),
                    message: format!("Timed out probing {ip}:62078"),
                });
            }
        }
    }

    Err(last_err.unwrap_or_else(|| {
        IdockError::DeviceNotFound("Không mở được kết nối Wi-Fi TCP trực tiếp.".into())
    }))
}
