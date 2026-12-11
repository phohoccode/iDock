use crate::coredevice_stream::{start_coredevice_mirror_over_tunnel, CoreDeviceMirrorSession};
use crate::inspect::{inspect_usb_device, make_usbmuxd_provider};
use crate::usbmuxd::UsbmuxdClient;
use idevice::pairing_file::PairingFile;
use idevice::provider::IdeviceProvider;
use idevice::remote_pairing::errors::RemotePairingError;
use idevice::remote_pairing::{
    connect_tls_psk_tunnel_native, PeerDevice, RemotePairingClient, RemotePairingLockdownService,
    RpPairingFile, RpPairingSocket,
};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::lockdown::LockdownClient;
use idevice::{Idevice, IdeviceError, IdeviceService};
use idock_core::{IdockError, Result, TelemetryTracker};
use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tracing::{debug, info, warn};

pub const REMOTE_PAIRING_MDNS_TYPE: &str = "_remotepairing._tcp.local.";
pub const WIFI_PAIRING_REVOKED_MARKER: &str = "[WIFI_PAIRING_REVOKED]";

/// Result of verifying a locally saved Wi-Fi RemotePairing record against a USB-connected iPhone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WirelessPairingStatus {
    /// iPhone cryptographically verified the saved pairing key (and woke `_remotepairing._tcp`).
    Valid,
    /// iPhone explicitly rejected the saved pairing key (unpaired from iPhone); local stale files were cleared.
    Revoked,
    /// Could not confirm right now (iPhone locked, busy, or transient timeout); local files preserved.
    Indeterminate,
    /// No local Wi-Fi pairing record exists for this UDID.
    Missing,
}

fn is_idevice_pairing_revoked_err(err: &IdeviceError) -> bool {
    if matches!(
        err,
        IdeviceError::RemotePairing(
            RemotePairingError::PairVerifyFailed | RemotePairingError::PairingRejected(_)
        )
    ) {
        return true;
    }
    let s = err.to_string().to_ascii_lowercase();
    s.contains("pairverifyfailed")
        || s.contains("pair verify failed")
        || s.contains("pairingrejected")
        || s.contains("pairing rejected")
}

/// Returns `true` if an error string indicates the iPhone cryptographically rejected/revoked
/// the saved Wi-Fi RemotePairing key (so retrying Wi-Fi without re-pairing via USB is futile).
pub fn is_wifi_pairing_revoked_error(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    lower.contains("wifi_pairing_revoked")
        || lower.contains("pairverifyfailed")
        || lower.contains("pair verify failed")
        || lower.contains("pairingrejected")
        || lower.contains("pairing rejected")
        || lower.contains("pair verification rejected")
}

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
    #[serde(default)]
    pub last_known_port: Option<u16>,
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

/// Ensures iOS `com.apple.mobile.wireless_lockdown` has `EnableWifiConnections = true` and
/// `EnableWifiDebugging = true` while connected over USB so `_remotepairing._tcp` and Wi-Fi
/// lockdown (TCP 62078) stay awake for instant USB -> Wi-Fi hot-swap.
pub(crate) async fn ensure_ios_wifi_lockdown_enabled(provider: &dyn IdeviceProvider) {
    let fut = async {
        let Ok(mut lc) = LockdownClient::connect(provider).await else {
            return;
        };
        let Ok(pf) = provider.get_pairing_file().await else {
            return;
        };
        if lc.start_session(&pf).await.is_ok() {
            let _ = lc
                .set_value(
                    "EnableWifiConnections",
                    plist::Value::Boolean(true),
                    Some("com.apple.mobile.wireless_lockdown"),
                )
                .await;
            let _ = lc
                .set_value(
                    "EnableWifiDebugging",
                    plist::Value::Boolean(true),
                    Some("com.apple.mobile.wireless_lockdown"),
                )
                .await;
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), fut).await;
}

/// Verifies a locally saved Wi-Fi `RpPairingFile` over an active USB connection without
/// triggering any iPhone pairing prompt (`attempt_pair_verify` + `validate_pairing` only).
///
/// - `Valid`: iPhone still trusts the saved key (and `_remotepairing._tcp` is woken up).
/// - `Revoked`: iPhone explicitly rejected the saved key (e.g. user unpaired Mac from iPhone);
///   stale local `.rppairing.plist` and `.meta.json` are automatically deleted so the UI immediately
///   offers fresh re-pairing.
/// - `Indeterminate`: USB/lockdown transient failure or locked screen; local files are preserved.
pub async fn verify_wireless_pairing_over_usb(
    usbmuxd_addr: &str,
    udid: &str,
    device_id: u32,
) -> WirelessPairingStatus {
    let dir = wireless_store_dir();
    let rp_path = pairing_file_path(&dir, udid);
    if !rp_path.exists() {
        return WirelessPairingStatus::Missing;
    }
    let Ok(mut rp_file) = RpPairingFile::read_from_file(&rp_path).await else {
        return WirelessPairingStatus::Missing;
    };
    let host_name = std::fs::read_to_string(meta_file_path(&dir, udid))
        .ok()
        .and_then(|s| serde_json::from_str::<WirelessPairingMeta>(&s).ok())
        .map(|m| m.host_name)
        .unwrap_or_else(default_host_name);

    let Ok(provider) = make_usbmuxd_provider(usbmuxd_addr, udid, device_id) else {
        return WirelessPairingStatus::Indeterminate;
    };

    let fut = async {
        ensure_ios_wifi_lockdown_enabled(provider.as_ref()).await;
        let Ok(rp_svc) = RemotePairingLockdownService::connect(provider.as_ref()).await else {
            return WirelessPairingStatus::Indeterminate;
        };
        let Ok(mut client) = rp_svc.into_client(&host_name) else {
            return WirelessPairingStatus::Indeterminate;
        };
        if let Err(e) = client.attempt_pair_verify().await {
            return if is_idevice_pairing_revoked_err(&e) {
                WirelessPairingStatus::Revoked
            } else {
                WirelessPairingStatus::Indeterminate
            };
        }
        match client.validate_pairing(&mut rp_file).await {
            Ok(()) => WirelessPairingStatus::Valid,
            Err(e) if is_idevice_pairing_revoked_err(&e) => WirelessPairingStatus::Revoked,
            Err(_) => WirelessPairingStatus::Indeterminate,
        }
    };

    match tokio::time::timeout(Duration::from_secs(4), fut).await {
        Ok(WirelessPairingStatus::Valid) => {
            info!(
                "Verified & woke iOS RemotePairing Wi-Fi listener over USB for {}",
                udid
            );
            WirelessPairingStatus::Valid
        }
        Ok(WirelessPairingStatus::Revoked) => {
            warn!(
                "iPhone revoked saved Wi-Fi RemotePairing record for {}; clearing stale local pairing files",
                udid
            );
            let _ = forget_wireless_pairing(udid);
            WirelessPairingStatus::Revoked
        }
        _ => {
            debug!("USB RemotePairing verification indeterminate for {udid}");
            WirelessPairingStatus::Indeterminate
        }
    }
}

/// Silently wakes iOS `remotepairingdeviced` over USB using an already-saved `RpPairingFile`
/// (`attempt_pair_verify` + `validate_pairing` only — NEVER invokes `pair()`, so it never shows
/// any Trust/Allow prompt on the iPhone). Automatically clears local pairing files if iPhone
/// explicitly reports the pairing was revoked.
pub async fn wake_ios_remote_pairing_over_usb(
    usbmuxd_addr: &str,
    udid: &str,
    device_id: u32,
) -> bool {
    matches!(
        verify_wireless_pairing_over_usb(usbmuxd_addr, udid, device_id).await,
        WirelessPairingStatus::Valid
    )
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

    // Always clear any stale/revoked local pairing record and generate a brand-new Ed25519
    // identity so re-pairing after the user unpaired iDock on the iPhone succeeds cleanly.
    if forget_wireless_pairing(udid).unwrap_or(false) {
        info!(
            "Cleared previous wireless pairing record for {} before fresh USB pairing",
            profile.device_name
        );
    }
    let mut rp_file = RpPairingFile::generate(&host_name);

    let provider = make_usbmuxd_provider(usbmuxd_addr, udid, device_id)?;
    ensure_ios_wifi_lockdown_enabled(provider.as_ref()).await;

    info!(
        "Starting fresh Wireless RemotePairing with {} (iOS {})... If iPhone prompts to Allow/Trust, tap Allow on the iPhone screen.",
        profile.device_name, profile.ios_version
    );

    let mut remotepairing_udid: Option<String> = None;
    let mut last_pair_err: Option<IdockError> = None;
    for attempt in 1..=2 {
        let rp_service = match RemotePairingLockdownService::connect(provider.as_ref()).await {
            Ok(svc) => svc,
            Err(e) => {
                last_pair_err = Some(IdockError::Protocol {
                    stage: "wireless::lockdown_connect".into(),
                    message: format!(
                        "Could not connect to com.apple.dt.remotepairingdeviced.lockdown: {e}"
                    ),
                });
                if attempt == 1 {
                    tokio::time::sleep(Duration::from_millis(350)).await;
                    continue;
                }
                break;
            }
        };

        let mut client = match rp_service.into_client(&host_name) {
            Ok(c) => c,
            Err(e) => {
                last_pair_err = Some(IdockError::Protocol {
                    stage: "wireless::into_client".into(),
                    message: e.to_string(),
                });
                break;
            }
        };

        // Attempt 1 runs standard `connect()` (handshake -> verify -> setupManualPairing).
        // Attempt 2 opens a fresh lockdown socket and goes directly from handshake into `pair()`
        // in case iOS closed the socket upon rejecting `verifyManualPairing` for a fresh keypair.
        let pair_res = if attempt == 1 {
            client
                .connect(&mut rp_file, || async { "000000".to_string() })
                .await
        } else {
            match client.attempt_pair_verify().await {
                Ok(_) => {
                    client
                        .pair(&mut rp_file, || async { "000000".to_string() })
                        .await
                }
                Err(e) => Err(e),
            }
        };

        match pair_res {
            Ok(()) => {
                remotepairing_udid = client
                    .paired_peer_device()
                    .ok()
                    .map(|p| p.remotepairing_udid.clone());
                last_pair_err = None;
                break;
            }
            Err(e) => {
                warn!(
                    "USB RemotePairing attempt {attempt}/2 failed for {}: {e}",
                    profile.device_name
                );
                last_pair_err = Some(IdockError::Protocol {
                    stage: "wireless::pair".into(),
                    message: format!("RemotePairing handshake failed: {e}"),
                });
                if attempt == 1 {
                    // Generate a fresh keypair and retry once on a clean lockdown socket in case
                    // `remotepairingdeviced` was still settling after a prior revocation.
                    rp_file = RpPairingFile::generate(&host_name);
                    tokio::time::sleep(Duration::from_millis(400)).await;
                }
            }
        }
    }

    if let Some(err) = last_pair_err {
        return Err(err);
    }

    rp_file
        .write_to_file(&rp_path)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::save_rppairing".into(),
            message: e.to_string(),
        })?;

    let mut meta = WirelessPairingMeta {
        udid: udid.to_string(),
        device_name: profile.device_name,
        model: profile.marketing_model,
        ios_version: profile.ios_version,
        host_name,
        remotepairing_udid,
        last_known_ip: None,
        last_known_port: None,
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

    // Immediately pre-warm the fresh Wi-Fi mDNS endpoint cache so unplugging USB connects
    // on the very first attempt without stale IP/port residues.
    if let Some((ip, port)) =
        probe_cached_wireless_endpoint(udid, Duration::from_millis(1800)).await
    {
        meta.last_known_ip = Some(ip.to_string());
        meta.last_known_port = Some(port);
    }

    info!(
        "Wireless pairing saved to {} (alt_irk present: {}, cached_wifi={:?}:{:?})",
        rp_path.display(),
        rp_file.alt_irk.is_some(),
        meta.last_known_ip,
        meta.last_known_port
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

/// Background pre-warm probe: discovers the live `_remotepairing._tcp` `(ip, port)` for `udid`
/// while USB is active and persists it to `meta.json` so subsequent USB -> Wi-Fi hot-swap can
/// take the direct-TCP fast path (<500ms) without waiting on cold mDNS resolution.
pub async fn probe_cached_wireless_endpoint(
    udid: &str,
    timeout: Duration,
) -> Option<(IpAddr, u16)> {
    let discovered = discover_wireless_coredevices(timeout).await;
    let found = discovered.into_iter().find(|d| {
        d.matched_meta
            .as_ref()
            .map(|m| m.udid == udid)
            .unwrap_or(false)
    })?;

    if let Some(mut meta) = found.matched_meta {
        let ip_str = found.ip.to_string();
        if meta.last_known_ip.as_deref() != Some(ip_str.as_str())
            || meta.last_known_port != Some(found.port)
        {
            meta.last_known_ip = Some(ip_str);
            meta.last_known_port = Some(found.port);
            let dir = wireless_store_dir();
            if let Ok(json) = serde_json::to_string_pretty(&meta) {
                let _ = idock_core::platform_paths::atomic_write_file(
                    &meta_file_path(&dir, &meta.udid),
                    json.as_bytes(),
                );
            }
        }
    }

    info!(
        "Pre-warmed wireless endpoint cache for {} -> {}:{}",
        udid, found.ip, found.port
    );
    Some((found.ip, found.port))
}

/// Connects wirelessly to a paired iPhone over Wi-Fi (`_remotepairing._tcp` -> `RemotePairingClient`
/// -> TLS-PSK `CdTunnel` -> Userspace TCP Stack -> RSD -> Zero-WDA HEVC 60fps + 120Hz Native HID).
///
/// Uses a two-stage strategy for fast USB -> Wi-Fi failover:
/// 1. **Direct TCP Fast-Path**: If `meta.json` has a cached `(last_known_ip, last_known_port)` for
///    the target UDID, attempts an immediate TCP connect (1.5s connect timeout) with zero mDNS wait.
/// 2. **mDNS Fallback**: If no cached endpoint exists or the cached port rotated/failed, browses
///    `_remotepairing._tcp.local.` and tries every matching endpoint.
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

    let mut last_err: Option<IdockError> = None;
    let mut tried_fast_addr: Option<(IpAddr, u16)> = None;

    // Stage 1: Fast-Path Direct TCP using cached (last_known_ip, last_known_port) — zero mDNS delay!
    for (rp, meta) in &saved {
        if let Some(u_filter) = target_udid {
            if meta.udid != u_filter {
                continue;
            }
        }
        let Some(ref cached_ip_str) = meta.last_known_ip else {
            continue;
        };
        let Some(cached_port) = meta.last_known_port else {
            continue;
        };
        if let Some(ip_filter) = target_ip {
            if cached_ip_str != ip_filter {
                continue;
            }
        }
        let Ok(cached_ip) = cached_ip_str.parse::<IpAddr>() else {
            continue;
        };

        tried_fast_addr = Some((cached_ip, cached_port));
        let cached_ep = DiscoveredWirelessDevice {
            instance_name: meta.udid.clone(),
            ip: cached_ip,
            port: cached_port,
            identifier: meta.remotepairing_udid.clone(),
            auth_tag: None,
            matched_meta: Some(meta.clone()),
        };
        let mut rp_clone = rp.clone();
        let mut meta_clone = meta.clone();
        info!(
            "Fast-path Wi-Fi connect to cached endpoint {} ({}:{})...",
            meta_clone.device_name, cached_ip, cached_port
        );
        match Box::pin(connect_single_wireless_candidate(
            &cached_ep,
            &mut rp_clone,
            &meta_clone,
            telemetry.clone(),
            Duration::from_millis(1500),
        ))
        .await
        {
            Ok(session) => {
                meta_clone.last_known_ip = Some(cached_ip.to_string());
                meta_clone.last_known_port = Some(cached_port);
                persist_wireless_meta(&meta_clone);
                return Ok(WirelessMirrorSession {
                    udid: meta_clone.udid,
                    device_name: meta_clone.device_name,
                    ios_version: meta_clone.ios_version,
                    ip: cached_ip,
                    session,
                });
            }
            Err(e) => {
                // If iOS itself explicitly rejected start_media_stream due to device state
                // (e.g. CoreDeviceError 9022 active phone/VoIP call or locked screen), return
                // immediately instead of wasting seconds falling back to mDNS discovery!
                if e.to_string().contains("[DEVICE_BUSY:")
                    || is_wifi_pairing_revoked_error(&e.to_string())
                {
                    return Err(e);
                }
                warn!(
                    "Fast-path cached Wi-Fi endpoint {}:{} failed ({e}); falling back to mDNS discovery...",
                    cached_ip, cached_port
                );
                last_err = Some(e);
            }
        }
    }

    // Stage 2: Fresh mDNS discovery (`_remotepairing._tcp.local.`)
    info!("Scanning Wi-Fi LAN for paired iPhone ({REMOTE_PAIRING_MDNS_TYPE})...");
    let discovered = discover_wireless_coredevices(Duration::from_millis(2400)).await;
    if discovered.is_empty() {
        // Stage 2.5 + Stage 3: Unicast mDNS (:5353) + Unicast TCP 62078 Lockdown fallback
        // (bypasses routers/APs that drop UDP multicast 224.0.0.251:5353!)
        for (rp, meta) in &saved {
            if let Some(u_filter) = target_udid {
                if meta.udid != u_filter {
                    continue;
                }
            }
            let ip_str = target_ip
                .map(str::to_string)
                .or_else(|| meta.last_known_ip.clone());
            let Some(ip_str) = ip_str else { continue };
            let Ok(ip) = ip_str.parse::<IpAddr>() else {
                continue;
            };
            let mut rp_clone = rp.clone();
            let mut meta_clone = meta.clone();

            // Stage 2.5: Direct unicast mDNS query to `ip:5353` for `_remotepairing._tcp.local.`
            if let Some(fresh_port) =
                query_unicast_remotepairing_port(ip, Duration::from_millis(700)).await
            {
                if tried_fast_addr != Some((ip, fresh_port)) {
                    info!(
                        "Unicast mDNS ({}:5353) discovered fresh _remotepairing port {} for {}!",
                        ip, fresh_port, meta_clone.device_name
                    );
                    let ep = DiscoveredWirelessDevice {
                        instance_name: meta_clone.udid.clone(),
                        ip,
                        port: fresh_port,
                        identifier: meta_clone.remotepairing_udid.clone(),
                        auth_tag: None,
                        matched_meta: Some(meta_clone.clone()),
                    };
                    match Box::pin(connect_single_wireless_candidate(
                        &ep,
                        &mut rp_clone,
                        &meta_clone,
                        telemetry.clone(),
                        Duration::from_millis(2000),
                    ))
                    .await
                    {
                        Ok(session) => {
                            meta_clone.last_known_ip = Some(ip.to_string());
                            meta_clone.last_known_port = Some(fresh_port);
                            persist_wireless_meta(&meta_clone);
                            return Ok(WirelessMirrorSession {
                                udid: meta_clone.udid,
                                device_name: meta_clone.device_name,
                                ios_version: meta_clone.ios_version,
                                ip,
                                session,
                            });
                        }
                        Err(e) => {
                            if e.to_string().contains("[DEVICE_BUSY:")
                                || is_wifi_pairing_revoked_error(&e.to_string())
                            {
                                return Err(e);
                            }
                            warn!(
                                "Unicast mDNS endpoint {}:{} failed ({e}); continuing to Unicast Lockdown...",
                                ip, fresh_port
                            );
                        }
                    }
                }
            }

            info!(
                "mDNS returned 0 endpoints; trying Unicast Wi-Fi Lockdown (TCP {}:62078) for {}...",
                ip, meta_clone.device_name
            );
            match Box::pin(connect_via_unicast_lockdown(
                ip,
                &mut rp_clone,
                &meta_clone,
                telemetry.clone(),
            ))
            .await
            {
                Ok(session) => {
                    meta_clone.last_known_ip = Some(ip.to_string());
                    persist_wireless_meta(&meta_clone);
                    return Ok(WirelessMirrorSession {
                        udid: meta_clone.udid,
                        device_name: meta_clone.device_name,
                        ios_version: meta_clone.ios_version,
                        ip,
                        session,
                    });
                }
                Err(e) => {
                    if e.to_string().contains("[DEVICE_BUSY:")
                        || is_wifi_pairing_revoked_error(&e.to_string())
                    {
                        return Err(e);
                    }
                    warn!(
                        "Unicast Wi-Fi Lockdown ({}:62078) failed for {}: {e}",
                        ip, meta_clone.device_name
                    );
                    last_err = Some(e);
                }
            }
        }

        return Err(last_err.unwrap_or_else(|| {
            IdockError::DeviceNotFound(
                "Không tìm thấy iPhone phát `_remotepairing._tcp` trên Wi-Fi. Đảm bảo iPhone và PC cùng mạng Wi-Fi, màn hình iPhone đang bật, và đã chạy `idock wifi-pair`."
                    .into(),
            )
        }));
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
        if tried_fast_addr == Some((dev.ip, dev.port)) {
            continue;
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
        return Err(last_err.unwrap_or_else(|| {
            IdockError::DeviceNotFound(format!(
                "Không tìm thấy iPhone khớp bộ lọc Wi-Fi (phát hiện {} thiết bị `_remotepairing._tcp` trên LAN).",
                discovered.len()
            ))
        }));
    }

    for (endpoint, mut rp_file, mut meta) in candidates {
        info!(
            "Connecting Wireless CoreDevice to {} at {}:{}...",
            meta.device_name, endpoint.ip, endpoint.port
        );
        match Box::pin(connect_single_wireless_candidate(
            &endpoint,
            &mut rp_file,
            &meta,
            telemetry.clone(),
            Duration::from_secs(4),
        ))
        .await
        {
            Ok(session) => {
                // Persist last known IP & port atomically for subsequent fast-path hot-swaps
                meta.last_known_ip = Some(endpoint.ip.to_string());
                meta.last_known_port = Some(endpoint.port);
                persist_wireless_meta(&meta);
                return Ok(WirelessMirrorSession {
                    udid: meta.udid,
                    device_name: meta.device_name,
                    ios_version: meta.ios_version,
                    ip: endpoint.ip,
                    session,
                });
            }
            Err(e) => {
                if e.to_string().contains("[DEVICE_BUSY:")
                    || is_wifi_pairing_revoked_error(&e.to_string())
                {
                    return Err(e);
                }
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

fn persist_wireless_meta(meta: &WirelessPairingMeta) {
    let dir = wireless_store_dir();
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = idock_core::platform_paths::atomic_write_file(
            &meta_file_path(&dir, &meta.udid),
            json.as_bytes(),
        );
    }
}

async fn connect_single_wireless_candidate(
    endpoint: &DiscoveredWirelessDevice,
    rp_file: &mut RpPairingFile,
    meta: &WirelessPairingMeta,
    telemetry: TelemetryTracker,
    tcp_connect_timeout: Duration,
) -> Result<CoreDeviceMirrorSession> {
    let rp_addr = SocketAddr::new(endpoint.ip, endpoint.port);
    let tcp = tokio::time::timeout(tcp_connect_timeout, TcpStream::connect(rp_addr))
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

    // Fast cryptographic X25519 pair-verify (no popup on iPhone!) with strict bounded timeouts
    tokio::time::timeout(Duration::from_secs(4), client.attempt_pair_verify())
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::attempt_pair_verify_timeout".into(),
            message: format!("Timed out during RemotePairing pair-verify with {rp_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::attempt_pair_verify".into(),
            message: e.to_string(),
        })?;
    tokio::time::timeout(Duration::from_secs(4), client.validate_pairing(rp_file))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::validate_pairing_timeout".into(),
            message: format!("Timed out validating RemotePairing keys with {rp_addr}"),
        })?
        .map_err(|e| {
            if is_idevice_pairing_revoked_err(&e) {
                warn!(
                    "iPhone {} rejected Wi-Fi pair-verify ({e}); clearing revoked local pairing files",
                    meta.udid
                );
                let _ = forget_wireless_pairing(&meta.udid);
                IdockError::Protocol {
                    stage: "wireless::validate_pairing".into(),
                    message: format!(
                        "{WIFI_PAIRING_REVOKED_MARKER} Pair verification rejected (re-run `idock wifi-pair` via USB): {e}"
                    ),
                }
            } else {
                IdockError::Protocol {
                    stage: "wireless::validate_pairing".into(),
                    message: format!("Pair verification rejected (re-run `idock wifi-pair` via USB): {e}"),
                }
            }
        })?;

    // Ask iPhone to open an encrypted wireless CDTunnel TCP listener
    let tunnel_port = tokio::time::timeout(Duration::from_secs(4), client.create_tcp_listener())
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::create_tcp_listener_timeout".into(),
            message: format!("Timed out waiting for iPhone CDTunnel listener on {rp_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::create_tcp_listener".into(),
            message: e.to_string(),
        })?;
    info!(
        "iPhone opened wireless CDTunnel listener on {}:{}",
        endpoint.ip, tunnel_port
    );

    let tunnel_addr = SocketAddr::new(endpoint.ip, tunnel_port);
    let tunnel_tcp = tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(tunnel_addr))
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
    let cd_tunnel = tokio::time::timeout(
        Duration::from_secs(5),
        connect_tls_psk_tunnel_native(tunnel_tcp, client.encryption_key()),
    )
    .await
    .map_err(|_| IdockError::Protocol {
        stage: "wireless::tls_psk_timeout".into(),
        message: format!("Timed out during TLS-PSK CDTunnel handshake with {tunnel_addr}"),
    })?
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
    Box::pin(start_coredevice_mirror_over_tunnel(
        handle,
        rsd_port,
        Some(Box::new(client)),
        telemetry,
    ))
    .await
}

#[derive(Debug)]
struct DirectWifiTcpProvider {
    addr: IpAddr,
    pairing_file: PairingFile,
    label: String,
    connect_timeout: Duration,
}

impl IdeviceProvider for DirectWifiTcpProvider {
    fn connect(
        &self,
        port: u16,
    ) -> Pin<Box<dyn Future<Output = std::result::Result<Idevice, IdeviceError>> + Send>> {
        let addr = self.addr;
        let label = self.label.clone();
        let timeout = self.connect_timeout;
        Box::pin(async move {
            let sock = SocketAddr::new(addr, port);
            let stream = tokio::time::timeout(timeout, TcpStream::connect(sock))
                .await
                .map_err(|_| {
                    IdeviceError::Socket(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        format!("TCP connect timed out: {sock}"),
                    ))
                })??;
            let _ = stream.set_nodelay(true);
            Ok(Idevice::new(Box::new(stream), label))
        })
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn get_pairing_file(
        &self,
    ) -> Pin<Box<dyn Future<Output = std::result::Result<PairingFile, IdeviceError>> + Send>> {
        let pf = self.pairing_file.clone();
        Box::pin(async move { Ok(pf) })
    }
}

/// Unicast Wi-Fi fallback (zero multicast mDNS required): connects directly to iPhone's
/// `lockdownd` on `ip:62078` using the existing Apple `usbmuxd` PairRecord and attempts:
/// 1. `RemotePairingLockdownService` (`com.apple.dt.remotepairingdeviced.lockdown`) ->
///    pair-verify -> `create_tcp_listener()` -> TLS-PSK `CdTunnel`,
/// 2. `CoreDeviceProxy` (`com.apple.internal.devicecompute.CoreDeviceProxy`) over Wi-Fi lockdown.
async fn connect_via_unicast_lockdown(
    ip: IpAddr,
    rp_file: &mut RpPairingFile,
    meta: &WirelessPairingMeta,
    telemetry: TelemetryTracker,
) -> Result<CoreDeviceMirrorSession> {
    let mux = UsbmuxdClient::new("127.0.0.1:27015");
    let pair_bytes = mux.read_pair_record_bytes(&meta.udid).await?;
    let pairing_file = PairingFile::from_bytes(&pair_bytes).map_err(|e| IdockError::Protocol {
        stage: "wireless::parse_pair_record".into(),
        message: format!("Failed parsing usbmuxd PairRecord: {e}"),
    })?;

    let provider = DirectWifiTcpProvider {
        addr: ip,
        pairing_file,
        label: meta.host_name.clone(),
        connect_timeout: Duration::from_secs(3),
    };

    // Attempt A: RemotePairingLockdownService over TCP 62078 -> create_tcp_listener() -> TLS-PSK CdTunnel.
    // Wrapped in an inner async block so ANY failure (e.g. pair_verify socket close on iOS 27.3 Wi-Fi)
    // logs a warning and cleanly falls through to Attempt B (`CoreDeviceProxy` directly over TCP 62078)
    // instead of returning early.
    let attempt_a: Result<CoreDeviceMirrorSession> = async {
        let rp_svc = tokio::time::timeout(
            Duration::from_secs(5),
            RemotePairingLockdownService::connect(&provider),
        )
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::unicast_rp_connect_timeout".into(),
            message: format!("Timed out connecting RemotePairingLockdownService on {ip}:62078"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::unicast_rp_connect".into(),
            message: e.to_string(),
        })?;

        info!(
            "Unicast Wi-Fi Lockdown connected to com.apple.dt.remotepairingdeviced.lockdown on {ip}:62078!"
        );
        let mut client = rp_svc
            .into_client(&meta.host_name)
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::unicast_into_client".into(),
                message: e.to_string(),
            })?;

        tokio::time::timeout(Duration::from_secs(4), client.attempt_pair_verify())
            .await
            .map_err(|_| IdockError::Protocol {
                stage: "wireless::unicast_pair_verify_timeout".into(),
                message: format!("Timed out pair-verify over {ip}:62078"),
            })?
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::unicast_pair_verify".into(),
                message: e.to_string(),
            })?;

        tokio::time::timeout(Duration::from_secs(4), client.validate_pairing(rp_file))
            .await
            .map_err(|_| IdockError::Protocol {
                stage: "wireless::unicast_validate_timeout".into(),
                message: format!("Timed out validate_pairing over {ip}:62078"),
            })?
            .map_err(|e| {
                if is_idevice_pairing_revoked_err(&e) {
                    warn!(
                        "iPhone {} rejected unicast Wi-Fi pair-verify ({e}); clearing revoked local pairing files",
                        meta.udid
                    );
                    let _ = forget_wireless_pairing(&meta.udid);
                    IdockError::Protocol {
                        stage: "wireless::unicast_validate".into(),
                        message: format!(
                            "{WIFI_PAIRING_REVOKED_MARKER} Pair verification rejected over {ip}:62078: {e}"
                        ),
                    }
                } else {
                    IdockError::Protocol {
                        stage: "wireless::unicast_validate".into(),
                        message: e.to_string(),
                    }
                }
            })?;

        let tunnel_port =
            tokio::time::timeout(Duration::from_secs(4), client.create_tcp_listener())
                .await
                .map_err(|_| IdockError::Protocol {
                    stage: "wireless::unicast_listener_timeout".into(),
                    message: format!("Timed out waiting for CDTunnel listener on {ip}:62078"),
                })?
                .map_err(|e| IdockError::Protocol {
                    stage: "wireless::unicast_listener".into(),
                    message: e.to_string(),
                })?;

        info!(
            "Unicast Wi-Fi Lockdown opened TLS-PSK CDTunnel listener on {ip}:{tunnel_port}!"
        );
        let tunnel_addr = SocketAddr::new(ip, tunnel_port);
        let tunnel_tcp = tokio::time::timeout(Duration::from_secs(4), TcpStream::connect(tunnel_addr))
            .await
            .map_err(|_| IdockError::Protocol {
                stage: "wireless::unicast_tunnel_timeout".into(),
                message: format!("Timed out connecting to CDTunnel {tunnel_addr}"),
            })?
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::unicast_tunnel_connect".into(),
                message: format!("CDTunnel TCP connect {tunnel_addr}: {e}"),
            })?;
        let _ = tunnel_tcp.set_nodelay(true);

        let cd_tunnel = tokio::time::timeout(
            Duration::from_secs(5),
            connect_tls_psk_tunnel_native(tunnel_tcp, client.encryption_key()),
        )
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::unicast_tls_psk_timeout".into(),
            message: format!("Timed out TLS-PSK CDTunnel handshake on {tunnel_addr}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::unicast_tls_psk".into(),
            message: e.to_string(),
        })?;

        let our_ip: IpAddr = cd_tunnel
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
            "Unicast Wireless TLS-PSK CDTunnel established ({our_ip} <-> {their_ip}, RSD port {rsd_port}, MTU {mtu})"
        );
        let stream = cd_tunnel.into_inner();
        let mut adapter = idevice::tcp::adapter::Adapter::new(Box::new(stream), our_ip, their_ip);
        adapter.set_mss(mtu.saturating_sub(60));
        let handle = adapter.to_async_handle();
        Box::pin(start_coredevice_mirror_over_tunnel(
            handle,
            rsd_port,
            Some(Box::new(client)),
            telemetry.clone(),
        ))
        .await
    }
    .await;

    match attempt_a {
        Ok(session) => return Ok(session),
        Err(e) => {
            if e.to_string().contains("[DEVICE_BUSY:")
                || is_wifi_pairing_revoked_error(&e.to_string())
            {
                return Err(e);
            }
            warn!(
                "Unicast RemotePairingLockdownService on {ip}:62078 failed ({e}); falling through to CoreDeviceProxy over Wi-Fi..."
            );
        }
    }

    // Attempt B: CoreDeviceProxy directly over Wi-Fi lockdownd (TCP 62078)
    let cdp = tokio::time::timeout(Duration::from_secs(5), CoreDeviceProxy::connect(&provider))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "wireless::unicast_cdp_timeout".into(),
            message: format!("Timed out connecting CoreDeviceProxy over {ip}:62078"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::unicast_cdp".into(),
            message: format!("CoreDeviceProxy over Wi-Fi {ip}:62078 rejected: {e}"),
        })?;
    let rsd_port = cdp.tunnel_info().server_rsd_port;
    let handle = cdp
        .create_software_tunnel()
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::unicast_cdp_tunnel".into(),
            message: e.to_string(),
        })?
        .to_async_handle();
    info!("Unicast Wi-Fi CoreDeviceProxy tunnel established on {ip}:62078 (RSD port {rsd_port})!");
    Box::pin(start_coredevice_mirror_over_tunnel(
        handle, rsd_port, None, telemetry,
    ))
    .await
}

/// Sends an RFC 6762 unicast-response (`QU` bit) mDNS PTR query for `_remotepairing._tcp.local.`
/// directly to `ip:5353` so routers that drop LAN multicast `224.0.0.251:5353` still yield the
/// iPhone's live ephemeral RemotePairing TCP port.
async fn query_unicast_remotepairing_port(ip: IpAddr, timeout: Duration) -> Option<u16> {
    let bind_addr: SocketAddr = match ip {
        IpAddr::V4(_) => SocketAddr::from(([0, 0, 0, 0], 0)),
        IpAddr::V6(_) => SocketAddr::from(([0u16; 8], 0)),
    };
    let sock = tokio::net::UdpSocket::bind(bind_addr).await.ok()?;
    let target = SocketAddr::new(ip, 5353);
    // DNS header (12B, QDCOUNT=1) + `_remotepairing._tcp.local.` + QTYPE=PTR(12) + QCLASS=IN|QU(0x8001)
    let query: [u8; 43] = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 14, b'_', b'r',
        b'e', b'm', b'o', b't', b'e', b'p', b'a', b'i', b'r', b'i', b'n', b'g', 4, b'_', b't',
        b'c', b'p', 5, b'l', b'o', b'c', b'a', b'l', 0, 0x00, 0x0C, 0x80, 0x01,
    ];
    let _ = sock.send_to(&query, target).await.ok()?;
    let mut buf = [0u8; 1500];
    let (n, _) = tokio::time::timeout(timeout, sock.recv_from(&mut buf))
        .await
        .ok()?
        .ok()?;
    parse_mdns_srv_port(&buf[..n])
}

fn skip_dns_name(packet: &[u8], mut off: usize) -> Option<usize> {
    let mut steps = 0usize;
    while off < packet.len() && steps < 128 {
        steps += 1;
        let len = packet[off];
        if len == 0 {
            return Some(off + 1);
        }
        if (len & 0xC0) == 0xC0 {
            return if off + 2 <= packet.len() {
                Some(off + 2)
            } else {
                None
            };
        }
        off += 1 + len as usize;
    }
    None
}

/// Extracts the first non-zero `SRV` (type 33) port from an mDNS response packet.
fn parse_mdns_srv_port(packet: &[u8]) -> Option<u16> {
    if packet.len() < 12 {
        return None;
    }
    let qdcount = u16::from_be_bytes([packet[4], packet[5]]) as usize;
    let ancount = u16::from_be_bytes([packet[6], packet[7]]) as usize;
    let nscount = u16::from_be_bytes([packet[8], packet[9]]) as usize;
    let arcount = u16::from_be_bytes([packet[10], packet[11]]) as usize;
    let mut off = 12usize;

    for _ in 0..qdcount {
        off = skip_dns_name(packet, off)?;
        off = off.checked_add(4)?;
        if off > packet.len() {
            return None;
        }
    }

    let total_rr = ancount.saturating_add(nscount).saturating_add(arcount);
    for _ in 0..total_rr {
        off = skip_dns_name(packet, off)?;
        if off + 10 > packet.len() {
            return None;
        }
        let rtype = u16::from_be_bytes([packet[off], packet[off + 1]]);
        let rdlen = u16::from_be_bytes([packet[off + 8], packet[off + 9]]) as usize;
        off += 10;
        if off + rdlen > packet.len() {
            return None;
        }
        // SRV record: priority (2) + weight (2) + port (2) + target
        if rtype == 33 && rdlen >= 6 {
            let port = u16::from_be_bytes([packet[off + 4], packet[off + 5]]);
            if port > 0 {
                return Some(port);
            }
        }
        off += rdlen;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unicast_mdns_srv_port_with_compression_pointer() {
        // Minimal DNS response: 0 questions, 1 SRV answer using pointer 0xC0 0x0C -> port 51234
        let mut pkt = vec![
            0x00, 0x00, 0x84, 0x00, // ID=0, QR=1 AA=1
            0x00, 0x00, // QDCOUNT=0
            0x00, 0x01, // ANCOUNT=1
            0x00, 0x00, // NSCOUNT=0
            0x00, 0x00, // ARCOUNT=0
            // Name: "\x03ios\x00"
            0x03, b'i', b'o', b's', 0x00, // TYPE=SRV (33), CLASS=IN (1)
            0x00, 0x21, 0x00, 0x01, // TTL=120
            0x00, 0x00, 0x00, 0x78, // RDLENGTH=8 (prio+weight+port+ptr)
            0x00, 0x08, // priority=0, weight=0, port=51234 (0xC822), target=ptr(0xC00C)
            0x00, 0x00, 0x00, 0x00, 0xC8, 0x22, 0xC0, 0x0C,
        ];
        assert_eq!(parse_mdns_srv_port(&pkt), Some(51234));
        pkt.truncate(10);
        assert_eq!(parse_mdns_srv_port(&pkt), None);
    }

    #[test]
    fn detects_wifi_pairing_revoked_errors_without_false_positives_on_transient_io() {
        assert!(is_wifi_pairing_revoked_error(WIFI_PAIRING_REVOKED_MARKER));
        assert!(is_wifi_pairing_revoked_error(
            "RemotePairing error: PairVerifyFailed"
        ));
        assert!(is_wifi_pairing_revoked_error(
            "Pair verification rejected (re-run `idock wifi-pair` via USB)"
        ));
        assert!(!is_wifi_pairing_revoked_error("device socket io failed"));
        assert!(!is_wifi_pairing_revoked_error("TCP connect timed out"));
    }
}
