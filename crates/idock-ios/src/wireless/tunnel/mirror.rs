use super::connect_interactive_wifi_tcp;
use super::unicast::connect_via_unicast_lockdown;
use crate::coredevice_stream::{start_coredevice_mirror_over_tunnel, CoreDeviceMirrorSession};
use crate::wireless::discovery::{discover_wireless_coredevices, query_unicast_remotepairing_port};
use crate::wireless::store::{
    forget_wireless_pairing, load_saved_wireless_pairings, persist_wireless_meta,
};
use crate::wireless::{
    is_idevice_pairing_revoked_err, is_wifi_pairing_revoked_error, DiscoveredWirelessDevice,
    WirelessMirrorSession, WirelessPairingMeta, REMOTE_PAIRING_MDNS_TYPE,
    WIFI_PAIRING_REVOKED_MARKER,
};
use idevice::remote_pairing::{
    connect_tls_psk_tunnel_native, RemotePairingClient, RpPairingFile, RpPairingSocket,
};
use idock_core::{IdockError, Result, TelemetryTracker};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::TcpStream;
use tracing::{info, warn};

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
    let tunnel_tcp = connect_interactive_wifi_tcp(tunnel_addr, Duration::from_secs(4))
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::tunnel_tcp_connect".into(),
            message: format!("CDTunnel TCP connect {tunnel_addr}: {e}"),
        })?;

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
    // Wi-Fi CdTunnel runs over reliable outer TCP where iOS AWDL/Wi-Fi RF spikes routinely reach
    // 200-350 ms; RFC 6298 adaptive RTO with a 400ms floor / 500ms initial prevents spurious
    // TCP-over-TCP retransmission storms while preserving fast recovery on real stalls.
    adapter.set_rto_bounds(
        Duration::from_millis(500),
        Duration::from_millis(400),
        Duration::from_millis(6400),
    );
    adapter.set_retransmit_counter(telemetry.tunnel_retransmits_counter());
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
