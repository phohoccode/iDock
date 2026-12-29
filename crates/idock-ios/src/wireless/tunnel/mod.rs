mod mirror;
mod rsd;
mod unicast;

pub use mirror::start_wireless_coredevice_mirror_session;
pub use rsd::{
    open_direct_wifi_lockdown_link, open_wireless_rsd_tunnel, DirectWifiLockdownLink,
    WirelessRsdTunnel,
};

use idevice::pairing_file::PairingFile;
use idevice::provider::IdeviceProvider;
use idevice::{Idevice, IdeviceError};
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::time::Duration;
use tokio::net::TcpStream;

#[derive(Debug, Clone)]
pub struct DirectWifiTcpProvider {
    pub(crate) addr: IpAddr,
    pub(crate) pairing_file: PairingFile,
    pub(crate) label: String,
    pub(crate) connect_timeout: Duration,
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

/// Interactive send-buffer cap (`128 KiB`) for the Wi-Fi `CdTunnel` TCP socket.
/// Enough for multiple 16 KiB MTU bursts while preventing kernel-side outbound bufferbloat
/// (`2 MiB` pinned buffers previously disabled Windows TCP Receive Window Auto-Tuning and
/// allowed >2.6 seconds of stale Mode-5 video/control queueing under Wi-Fi contention).
pub(crate) const WIFI_CDTUNNEL_INTERACTIVE_SNDBUF: u32 = 128 * 1024;

/// Connects a low-latency interactive Wi-Fi `CdTunnel` TCP socket:
/// - Leaves `SO_RCVBUF` untouched so Windows TCP Receive Window Auto-Tuning adapts dynamically
///   to actual Wi-Fi BDP without bufferbloat.
/// - Caps `SO_SNDBUF` to `128 KiB` so outbound HID/control packets cannot queue behind megabytes
///   of stale buffered data.
/// - Enables `TCP_NODELAY`.
pub(crate) async fn connect_interactive_wifi_tcp(
    addr: SocketAddr,
    timeout: Duration,
) -> std::io::Result<TcpStream> {
    let socket = match addr {
        SocketAddr::V4(_) => tokio::net::TcpSocket::new_v4()?,
        SocketAddr::V6(_) => tokio::net::TcpSocket::new_v6()?,
    };
    let _ = socket.set_send_buffer_size(WIFI_CDTUNNEL_INTERACTIVE_SNDBUF);
    let stream = tokio::time::timeout(timeout, socket.connect(addr))
        .await
        .map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::TimedOut, "TCP connect timed out")
        })??;
    let _ = stream.set_nodelay(true);
    Ok(stream)
}
