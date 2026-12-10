use crate::coredevice_stream::{start_coredevice_mirror_over_tunnel, CoreDeviceMirrorSession};
use crate::inspect::{inspect_usb_device, make_usbmuxd_provider};
use idevice::remote_pairing::{
    connect_tls_psk_tunnel_native, PeerDevice, RemotePairingClient, RemotePairingLockdownService,
    RpPairingFile, RpPairingSocket,
};
use idevice::IdeviceService;
use idock_core::{IdockError, Result, TelemetryTracker};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tracing::{debug, info, warn};

pub const REMOTE_PAIRING_MDNS_TYPE: &str = "_remotepairing._tcp.local.";

/// Saved metadata for a wirelessly paired CoreDevice iPhone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WirelessPairingMeta {
    pub udid: String,
    pub device_name: String,
    pub model: String,
    pub ios_version: String,
    pub host_name: String,
    pub remotepairing_udid: Option<String>,
    pub last_known_ip: Option<String>,
}

/// An iPhone discovered on LAN advertising Apple's `_remotepairing._tcp.local.` service.
#[derive(Debug, Clone)]
pub struct DiscoveredWirelessDevice {
    pub instance_name: String,
    pub ip: IpAddr,
    pub port: u16,
    pub identifier: Option<String>,
    pub auth_tag: Option<String>,
    /// Matched saved pairing metadata if `authTag` cryptographically matched a local `RpPairingFile`.
    pub matched_meta: Option<WirelessPairingMeta>,
}

/// Active wireless CoreDevice session with metadata for window title & telemetry.
pub struct WirelessMirrorSession {
    pub udid: String,
    pub device_name: String,
    pub ios_version: String,
    pub ip: IpAddr,
    pub session: CoreDeviceMirrorSession,
}

/// Returns `%LOCALAPPDATA%\iDock\wireless` (CWD-independent via `platform_paths`, F27).
pub fn wireless_store_dir() -> PathBuf {
    idock_core::platform_paths::app_data_dir().join("wireless")
}

/// Explicitly revokes and removes locally stored wireless RemotePairing keys and metadata for `udid` (F15).
pub fn forget_wireless_pairing(udid: &str) -> Result<bool> {
    let dir = wireless_store_dir();
    let rp_path = pairing_file_path(&dir, udid);
    let meta_path = meta_file_path(&dir, udid);
    let mut removed = false;
    if rp_path.exists() {
        std::fs::remove_file(&rp_path)?;
        removed = true;
    }
    if meta_path.exists() {
        std::fs::remove_file(&meta_path)?;
        removed = true;
    }
    Ok(removed)
}

fn default_host_name() -> String {
    let comp = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Windows".to_string());
    format!("iDock-{comp}")
}

fn pairing_file_path(dir: &Path, udid: &str) -> PathBuf {
    dir.join(format!("{udid}.rppairing.plist"))
}

fn meta_file_path(dir: &Path, udid: &str) -> PathBuf {
    dir.join(format!("{udid}.meta.json"))
}

/// Loads all saved wireless pairing records (`(RpPairingFile, WirelessPairingMeta)`) from disk.
pub async fn load_saved_wireless_pairings() -> Vec<(RpPairingFile, WirelessPairingMeta)> {
    let dir = wireless_store_dir();
    let Ok(mut rd) = tokio::fs::read_dir(&dir).await else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(meta_str) = tokio::fs::read_to_string(&path).await else {
            continue;
        };
        let Ok(meta) = serde_json::from_str::<WirelessPairingMeta>(&meta_str) else {
            continue;
        };
        let rp_path = pairing_file_path(&dir, &meta.udid);
        if let Ok(rp) = RpPairingFile::read_from_file(&rp_path).await {
            out.push((rp, meta));
        }
    }
    out
}

/// Lists saved wireless pairing metadata synchronously (for CLI/TUI summaries).
pub fn list_saved_wireless_meta() -> Vec<WirelessPairingMeta> {
    let dir = wireless_store_dir();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Ok(raw) = std::fs::read_to_string(&path) {
                if let Ok(meta) = serde_json::from_str::<WirelessPairingMeta>(&raw) {
                    out.push(meta);
                }
            }
        }
    }
    out
}

/// Performs one-time USB-assisted Wireless RemotePairing (`com.apple.dt.remotepairingdeviced.lockdown`)
/// with a connected iPhone and stores the Ed25519 + `alt_irk` pairing keys locally.
///
/// Once paired, the USB cable can be unplugged and iDock will connect over Wi-Fi directly using
/// Apple's `_remotepairing._tcp` + TLS-PSK CDTunnel + RSD Zero-WDA pipeline!
pub async fn pair_wireless_over_usb(
    usbmuxd_addr: &str,
    udid: &str,
    device_id: u32,
) -> Result<WirelessPairingMeta> {
    let dir = wireless_store_dir();
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::mkdir".into(),
            message: e.to_string(),
        })?;

    // Inspect live device metadata over USB first
    let profile = inspect_usb_device(usbmuxd_addr, udid, device_id).await?;
    let host_name = default_host_name();
    let rp_path = pairing_file_path(&dir, udid);

    let mut rp_file = match RpPairingFile::read_from_file(&rp_path).await {
        Ok(existing) => {
            info!(
                "Loaded existing wireless pairing record for {}",
                profile.device_name
            );
            existing
        }
        Err(_) => RpPairingFile::generate(&host_name),
    };

    let provider = make_usbmuxd_provider(usbmuxd_addr, udid, device_id)?;
    let rp_service = RemotePairingLockdownService::connect(provider.as_ref())
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::lockdown_connect".into(),
            message: format!(
                "Could not connect to com.apple.dt.remotepairingdeviced.lockdown: {e}"
            ),
        })?;

    let mut client = rp_service
        .into_client(&host_name)
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::into_client".into(),
            message: e.to_string(),
        })?;

    info!(
        "Starting Wireless RemotePairing with {} (iOS {})... If iPhone prompts to Allow/Trust, tap Allow on the iPhone screen.",
        profile.device_name, profile.ios_version
    );

    client
        .connect(&mut rp_file, || async { "000000".to_string() })
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::pair".into(),
            message: format!("RemotePairing handshake failed: {e}"),
        })?;

    rp_file
        .write_to_file(&rp_path)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::save_rppairing".into(),
            message: e.to_string(),
        })?;

    let remotepairing_udid = client
        .paired_peer_device()
        .ok()
        .map(|p| p.remotepairing_udid.clone());

    let meta = WirelessPairingMeta {
        udid: udid.to_string(),
        device_name: profile.device_name,
        model: profile.marketing_model,
        ios_version: profile.ios_version,
        host_name,
        remotepairing_udid,
        last_known_ip: None,
    };

    let meta_json = serde_json::to_string_pretty(&meta).map_err(|e| IdockError::Protocol {
        stage: "wireless::serialize_meta".into(),
        message: e.to_string(),
    })?;
    idock_core::platform_paths::atomic_write_file(
        &meta_file_path(&dir, udid),
        meta_json.as_bytes(),
    )
    .map_err(|e| IdockError::Protocol {
        stage: "wireless::save_meta".into(),
        message: e.to_string(),
    })?;

    info!(
        "Wireless pairing saved to {} (alt_irk present: {})",
        rp_path.display(),
        rp_file.alt_irk.is_some()
    );
    Ok(meta)
}

/// Discovers iPhones on the local Wi-Fi network advertising `_remotepairing._tcp.local.`
/// and cryptographically matches them against locally saved `RpPairingFile` records.
pub async fn discover_wireless_coredevices(timeout: Duration) -> Vec<DiscoveredWirelessDevice> {
    let saved = load_saved_wireless_pairings().await;
    tokio::task::spawn_blocking(move || discover_wireless_mdns_blocking(timeout, &saved))
        .await
        .unwrap_or_default()
}

fn discover_wireless_mdns_blocking(
    timeout: Duration,
    saved: &[(RpPairingFile, WirelessPairingMeta)],
) -> Vec<DiscoveredWirelessDevice> {
    let Ok(mdns) = ServiceDaemon::new() else {
        warn!("Failed starting mDNS daemon for _remotepairing._tcp discovery");
        return Vec::new();
    };
    let Ok(receiver) = mdns.browse(REMOTE_PAIRING_MDNS_TYPE) else {
        let _ = mdns.shutdown();
        return Vec::new();
    };

    let mut found: HashMap<String, DiscoveredWirelessDevice> = HashMap::new();
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match receiver.recv_timeout(remaining.min(Duration::from_millis(120))) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                // Prefer IPv4 address on Windows LANs; fall back to non-link-local / any IPv6
                let chosen_ip = info
                    .get_addresses()
                    .iter()
                    .find(|ip| ip.is_ipv4())
                    .or_else(|| info.get_addresses().iter().next())
                    .copied();
                let Some(ip) = chosen_ip else { continue };
                let port = info.get_port();
                let fullname = info.get_fullname().to_string();
                let instance_short = fullname
                    .strip_suffix(&format!(".{REMOTE_PAIRING_MDNS_TYPE}"))
                    .or_else(|| fullname.split('.').next())
                    .unwrap_or(&fullname)
                    .to_string();

                let props = info.get_properties();
                let txt_identifier = props
                    .get_property_val_str("identifier")
                    .or_else(|| props.get_property_val_str("service_identifier"))
                    .map(str::to_string);
                let txt_auth_tag = props
                    .get_property_val_str("authTag")
                    .or_else(|| props.get_property_val_str("authtag"))
                    .map(str::to_string);

                let matched_meta = find_matching_pairing(
                    saved,
                    txt_identifier.as_deref(),
                    &instance_short,
                    txt_auth_tag.as_deref(),
                );

                debug!(
                    "mDNS _remotepairing._tcp resolved: {} -> {}:{} (id={:?}, authTag={}, matched={})",
                    instance_short,
                    ip,
                    port,
                    txt_identifier,
                    txt_auth_tag.is_some(),
                    matched_meta.is_some()
                );

                let is_matched = matched_meta.is_some();
                found.insert(
                    fullname,
                    DiscoveredWirelessDevice {
                        instance_name: instance_short,
                        ip,
                        port,
                        identifier: txt_identifier,
                        auth_tag: txt_auth_tag,
                        matched_meta,
                    },
                );
                // Early exit as soon as we get a cryptographic authTag match to our saved pairing
                if is_matched && saved.len() == 1 {
                    break;
                }
            }
            Ok(_) => {}
            Err(_) => {
                if !found.is_empty() && Instant::now() + Duration::from_millis(300) >= deadline {
                    break;
                }
            }
        }
    }

    let _ = mdns.shutdown();
    let mut list: Vec<DiscoveredWirelessDevice> = found.into_values().collect();
    // Sort matched devices first
    list.sort_by_key(|d| d.matched_meta.is_none());
    list
}

fn find_matching_pairing(
    saved: &[(RpPairingFile, WirelessPairingMeta)],
    txt_identifier: Option<&str>,
    instance_short: &str,
    auth_tag: Option<&str>,
) -> Option<WirelessPairingMeta> {
    let tag = auth_tag?;
    for (rp, meta) in saved {
        let Some(irk) = rp.alt_irk() else { continue };
        if let Some(id) = txt_identifier {
            if PeerDevice::validate_auth_tag(irk, id, tag) {
                return Some(meta.clone());
            }
        }
        if PeerDevice::validate_auth_tag(irk, instance_short, tag) {
            return Some(meta.clone());
        }
    }
    None
}

/// Connects wirelessly to a paired iPhone over Wi-Fi (`_remotepairing._tcp` -> `RemotePairingClient`
/// -> TLS-PSK `CdTunnel` -> Userspace TCP Stack -> RSD -> Zero-WDA HEVC 60fps + 120Hz Native HID).
pub async fn start_wireless_coredevice_mirror_session(
    target_ip: Option<&str>,
    target_udid: Option<&str>,
    telemetry: TelemetryTracker,
) -> Result<WirelessMirrorSession> {
    let saved = load_saved_wireless_pairings().await;
    if saved.is_empty() {
        return Err(IdockError::DeviceNotFound(
            "Chưa có khóa ghép đôi Wi-Fi. Hãy cắm cáp USB 1 lần và chạy `idock wifi-pair` trước."
                .into(),
        ));
    }

    info!("Scanning Wi-Fi LAN for paired iPhone ({REMOTE_PAIRING_MDNS_TYPE})...");
    let discovered = discover_wireless_coredevices(Duration::from_millis(2600)).await;
    if discovered.is_empty() {
        return Err(IdockError::DeviceNotFound(
            "Không tìm thấy iPhone phát `_remotepairing._tcp` trên Wi-Fi. Đảm bảo iPhone và PC cùng mạng Wi-Fi, màn hình iPhone đang bật, và đã chạy `idock wifi-pair`."
                .into(),
        ));
    }

    // Build prioritized candidate list: (discovered_endpoint, rp_file, meta)
    let mut candidates: Vec<(DiscoveredWirelessDevice, RpPairingFile, WirelessPairingMeta)> =
        Vec::new();

    for dev in &discovered {
        if let Some(ip_filter) = target_ip {
            if dev.ip.to_string() != ip_filter {
                continue;
            }
        }

        // 1. Cryptographically matched pairing via authTag
        if let Some(ref matched) = dev.matched_meta {
            if let Some(u_filter) = target_udid {
                if matched.udid != u_filter {
                    continue;
                }
            }
            if let Some((rp, meta)) = saved.iter().find(|(_, m)| m.udid == matched.udid) {
                candidates.push((dev.clone(), rp.clone(), meta.clone()));
                continue;
            }
        }

        // 2. Fallback: try saved pairings directly against this endpoint (validates via X25519)
        for (rp, meta) in &saved {
            if let Some(u_filter) = target_udid {
                if meta.udid != u_filter {
                    continue;
                }
            }
            candidates.push((dev.clone(), rp.clone(), meta.clone()));
        }
    }

    if candidates.is_empty() {
        return Err(IdockError::DeviceNotFound(format!(
            "Không tìm thấy iPhone khớp bộ lọc Wi-Fi (phát hiện {} thiết bị `_remotepairing._tcp` trên LAN).",
            discovered.len()
        )));
    }

    let mut last_err: Option<IdockError> = None;

    for (endpoint, mut rp_file, mut meta) in candidates {
        info!(
            "Connecting Wireless CoreDevice to {} at {}:{}...",
            meta.device_name, endpoint.ip, endpoint.port
        );
        match connect_single_wireless_candidate(&endpoint, &mut rp_file, &meta, telemetry.clone())
            .await
        {
            Ok(session) => {
                // Persist last known IP atomically for diagnostics
                meta.last_known_ip = Some(endpoint.ip.to_string());
                let dir = wireless_store_dir();
                if let Ok(json) = serde_json::to_string_pretty(&meta) {
                    let _ = idock_core::platform_paths::atomic_write_file(
                        &meta_file_path(&dir, &meta.udid),
                        json.as_bytes(),
                    );
                }
                return Ok(WirelessMirrorSession {
                    udid: meta.udid,
                    device_name: meta.device_name,
                    ios_version: meta.ios_version,
                    ip: endpoint.ip,
                    session,
                });
            }
            Err(e) => {
                warn!(
                    "Wireless candidate {}:{} ({}) failed: {e}",
                    endpoint.ip, endpoint.port, meta.device_name
                );
                last_err = Some(e);
            }
        }
    }

    Err(last_err.unwrap_or_else(|| {
        IdockError::DeviceNotFound("Không thể thiết lập đường hầm CoreDevice qua Wi-Fi.".into())
    }))
}

async fn connect_single_wireless_candidate(
    endpoint: &DiscoveredWirelessDevice,
    rp_file: &mut RpPairingFile,
    meta: &WirelessPairingMeta,
    telemetry: TelemetryTracker,
) -> Result<CoreDeviceMirrorSession> {
    let rp_addr = SocketAddr::new(endpoint.ip, endpoint.port);
    let tcp = tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(rp_addr))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::tcp_timeout".into(),
            message: format!("Timed out connecting to {rp_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::tcp_connect".into(),
            message: format!("TCP connect {rp_addr}: {e}"),
        })?;
    let _ = tcp.set_nodelay(true);

    let mut client = RemotePairingClient::new(RpPairingSocket::new(tcp), &meta.host_name);

    // Fast cryptographic X25519 pair-verify (no popup on iPhone!)
    client
        .attempt_pair_verify()
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::attempt_pair_verify".into(),
            message: e.to_string(),
        })?;
    client
        .validate_pairing(rp_file)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::validate_pairing".into(),
            message: format!("Pair verification rejected (re-run `idock wifi-pair` via USB): {e}"),
        })?;

    // Ask iPhone to open an encrypted wireless CDTunnel TCP listener
    let tunnel_port = client
        .create_tcp_listener()
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::create_tcp_listener".into(),
            message: e.to_string(),
        })?;
    info!(
        "iPhone opened wireless CDTunnel listener on {}:{}",
        endpoint.ip, tunnel_port
    );

    let tunnel_addr = SocketAddr::new(endpoint.ip, tunnel_port);
    let tunnel_tcp = tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(tunnel_addr))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::tunnel_tcp_timeout".into(),
            message: format!("Timed out connecting to CDTunnel {tunnel_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::tunnel_tcp_connect".into(),
            message: format!("CDTunnel TCP connect {tunnel_addr}: {e}"),
        })?;
    let _ = tunnel_tcp.set_nodelay(true);

    // Pure-Rust TLS 1.2 PSK + CDTunnel handshake
    let cd_tunnel = connect_tls_psk_tunnel_native(tunnel_tcp, client.encryption_key())
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::tls_psk_cdtunnel".into(),
            message: e.to_string(),
        })?;

    let our_ip: IpAddr =
        cd_tunnel
            .info
            .client_address
            .parse()
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::parse_client_ip".into(),
                message: format!("invalid tunnel client IP: {e}"),
            })?;
    let their_ip: IpAddr =
        cd_tunnel
            .info
            .server_address
            .parse()
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::parse_server_ip".into(),
                message: format!("invalid tunnel server IP: {e}"),
            })?;
    let mtu = cd_tunnel.info.mtu as usize;
    let rsd_port = cd_tunnel.info.server_rsd_port;
    info!(
        "Wireless TLS-PSK CDTunnel established ({our_ip} <-> {their_ip}, RSD port {rsd_port}, MTU {mtu})"
    );

    let stream = cd_tunnel.into_inner();
    let mut adapter = idevice::tcp::adapter::Adapter::new(Box::new(stream), our_ip, their_ip);
    adapter.set_mss(mtu.saturating_sub(60));
    let handle = adapter.to_async_handle();

    // Launch the exact same Zero-WDA HEVC 60fps + 120Hz Native HID engine over Wi-Fi!
    // Keep `client` alive for the duration of the session so iOS does not tear down the tunnel.
    start_coredevice_mirror_over_tunnel(handle, rsd_port, Some(Box::new(client)), telemetry).await
}
