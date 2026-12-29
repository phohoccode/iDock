use super::{connect_interactive_wifi_tcp, DirectWifiTcpProvider};
use crate::coredevice_stream::{start_coredevice_mirror_over_tunnel, CoreDeviceMirrorSession};
use crate::usbmuxd::UsbmuxdClient;
use crate::wireless::store::forget_wireless_pairing;
use crate::wireless::{
    is_idevice_pairing_revoked_err, is_wifi_pairing_revoked_error, WirelessPairingMeta,
    WIFI_PAIRING_REVOKED_MARKER,
};
use idevice::pairing_file::PairingFile;
use idevice::remote_pairing::{
    connect_tls_psk_tunnel_native, RemotePairingLockdownService, RpPairingFile,
};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::IdeviceService;
use idock_core::{IdockError, Result, TelemetryTracker};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tracing::{info, warn};

/// Unicast Wi-Fi fallback (zero multicast mDNS required): connects directly to iPhone's
/// `lockdownd` on `ip:62078` using the existing Apple `usbmuxd` PairRecord and attempts:
/// 1. `RemotePairingLockdownService` (`com.apple.dt.remotepairingdeviced.lockdown`) ->
///    pair-verify -> `create_tcp_listener()` -> TLS-PSK `CdTunnel`,
/// 2. `CoreDeviceProxy` (`com.apple.internal.devicecompute.CoreDeviceProxy`) over Wi-Fi lockdown.
pub(super) async fn connect_via_unicast_lockdown(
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
        let tunnel_tcp = connect_interactive_wifi_tcp(tunnel_addr, Duration::from_secs(4))
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "wireless::unicast_tunnel_connect".into(),
                message: format!("CDTunnel TCP connect {tunnel_addr}: {e}"),
            })?;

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
        adapter.set_rto_bounds(
            Duration::from_millis(500),
            Duration::from_millis(400),
            Duration::from_millis(6400),
        );
        adapter.set_retransmit_counter(telemetry.tunnel_retransmits_counter());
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
    let mut adapter = cdp
        .create_software_tunnel()
        .map_err(|e| IdockError::Protocol {
            stage: "wireless::unicast_cdp_tunnel".into(),
            message: e.to_string(),
        })?;
    adapter.set_rto_bounds(
        Duration::from_millis(500),
        Duration::from_millis(400),
        Duration::from_millis(6400),
    );
    adapter.set_retransmit_counter(telemetry.tunnel_retransmits_counter());
    let handle = adapter.to_async_handle();
    info!("Unicast Wi-Fi CoreDeviceProxy tunnel established on {ip}:62078 (RSD port {rsd_port})!");
    Box::pin(start_coredevice_mirror_over_tunnel(
        handle, rsd_port, None, telemetry,
    ))
    .await
}
