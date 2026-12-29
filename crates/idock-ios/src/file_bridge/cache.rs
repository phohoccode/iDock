use crate::fast_provider::{cache_usb_device_name, cached_usb_device_name, FastUsbmuxdProvider};
use crate::usbmuxd::UsbmuxdClient;
use crate::wireless::{
    open_direct_wifi_lockdown_link, open_wireless_rsd_tunnel, DirectWifiTcpProvider,
    WirelessRsdTunnel,
};
use idevice::provider::IdeviceProvider;
use idevice::services::afc::AfcClient;
use idevice::services::house_arrest::HouseArrestClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::services::lockdown::LockdownClient;
use idevice::{IdeviceService, RsdService};
use idock_core::{
    ConnectionType, FileBridgeTransport, FileBridgeTransportMode, IdockError, Result,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, Notify};

pub(super) const FAST_CHUNK_BYTES: usize = 1024 * 1024; // 1 MiB for native OS TCP (USB & Direct Wi-Fi)
pub(super) const TUNNEL_CHUNK_BYTES: usize = 512 * 1024; // 512 KiB for userspace CdTunnel Wi-Fi RSD (2x fewer RTTs)
pub(super) const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(120);
const WARM_SESSION_TTL: Duration = Duration::from_secs(60);

pub(super) enum BridgeLink {
    Usb {
        provider: Arc<FastUsbmuxdProvider>,
        device_name: String,
    },
    WifiDirect {
        provider: Arc<DirectWifiTcpProvider>,
        device_name: String,
    },
    WifiRsd {
        tunnel: Box<WirelessRsdTunnel>,
    },
}

impl BridgeLink {
    pub(super) fn transport(&self) -> FileBridgeTransport {
        match self {
            Self::Usb { .. } => FileBridgeTransport::Usb,
            Self::WifiDirect { .. } | Self::WifiRsd { .. } => FileBridgeTransport::Wifi,
        }
    }

    pub(super) fn transport_detail_vi(&self) -> &'static str {
        match self {
            Self::Usb { .. } => "Cáp USB tốc độ cao",
            Self::WifiDirect { .. } => "Wi-Fi trực tiếp tốc độ cao",
            Self::WifiRsd { .. } => "Wi-Fi mã hóa tốc độ cao",
        }
    }

    pub(super) fn chunk_bytes(&self) -> usize {
        match self {
            Self::Usb { .. } | Self::WifiDirect { .. } => FAST_CHUNK_BYTES,
            Self::WifiRsd { .. } => TUNNEL_CHUNK_BYTES,
        }
    }

    pub(super) fn download_pipeline_depth(&self) -> usize {
        match self {
            Self::Usb { .. } | Self::WifiDirect { .. } => 3,
            Self::WifiRsd { .. } => 2,
        }
    }

    pub(super) fn upload_pipeline_depth(&self) -> usize {
        match self {
            Self::Usb { .. } | Self::WifiDirect { .. } => 2,
            Self::WifiRsd { .. } => 2,
        }
    }

    pub(super) fn device_name(&self) -> &str {
        match self {
            Self::Usb { device_name, .. } | Self::WifiDirect { device_name, .. } => device_name,
            Self::WifiRsd { tunnel } => &tunnel.device_name,
        }
    }

    pub(super) fn parallel_provider(&self) -> Option<ParallelAfcProvider> {
        match self {
            Self::Usb { provider, .. } => Some(ParallelAfcProvider::Usb(Arc::clone(provider))),
            Self::WifiDirect { provider, .. } => {
                Some(ParallelAfcProvider::WifiDirect(Arc::clone(provider)))
            }
            Self::WifiRsd { .. } => None,
        }
    }

    pub(super) async fn connect_afc(&mut self) -> Result<AfcClient> {
        match self {
            Self::Usb { provider, .. } => {
                AfcClient::connect(provider.as_ref())
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::afc_usb".into(),
                        message: format!("Không mở được kênh ảnh/tệp USB: {e}"),
                    })
            }
            Self::WifiDirect { provider, .. } => AfcClient::connect(provider.as_ref())
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::afc_wifi_direct".into(),
                    message: format!("Không mở được kênh ảnh/tệp Wi-Fi trực tiếp: {e}"),
                }),
            Self::WifiRsd { tunnel } => {
                AfcClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::afc_wifi_rsd".into(),
                        message: format!("Không mở được kênh ảnh/tệp Wi-Fi: {e}"),
                    })
            }
        }
    }

    pub(super) async fn connect_house_arrest(&mut self, bundle_id: &str) -> Result<AfcClient> {
        let ha = match self {
            Self::Usb { provider, .. } => HouseArrestClient::connect(provider.as_ref())
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::house_arrest_usb".into(),
                    message: format!("Không mở được chia sẻ tệp ứng dụng qua USB: {e}"),
                })?,
            Self::WifiDirect { provider, .. } => HouseArrestClient::connect(provider.as_ref())
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::house_arrest_wifi_direct".into(),
                    message: format!("Không mở được chia sẻ tệp ứng dụng qua Wi-Fi trực tiếp: {e}"),
                })?,
            Self::WifiRsd { tunnel } => {
                HouseArrestClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::house_arrest_wifi_rsd".into(),
                        message: format!("Không mở được chia sẻ tệp ứng dụng qua Wi-Fi: {e}"),
                    })?
            }
        };
        ha.vend_documents(bundle_id)
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "file_bridge::vend_documents".into(),
                message: format!("Ứng dụng '{bundle_id}' không cho phép truy cập thư mục Tệp: {e}"),
            })
    }

    pub(super) async fn connect_installation_proxy(&mut self) -> Result<InstallationProxyClient> {
        match self {
            Self::Usb { provider, .. } => InstallationProxyClient::connect(provider.as_ref())
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::install_proxy_usb".into(),
                    message: e.to_string(),
                }),
            Self::WifiDirect { provider, .. } => {
                InstallationProxyClient::connect(provider.as_ref())
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::install_proxy_wifi_direct".into(),
                        message: e.to_string(),
                    })
            }
            Self::WifiRsd { tunnel } => {
                InstallationProxyClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::install_proxy_wifi_rsd".into(),
                        message: e.to_string(),
                    })
            }
        }
    }
}

#[derive(Clone)]
pub(super) enum ParallelAfcProvider {
    Usb(Arc<FastUsbmuxdProvider>),
    WifiDirect(Arc<DirectWifiTcpProvider>),
}

impl ParallelAfcProvider {
    pub(super) async fn connect_afc(&self) -> Result<AfcClient> {
        match self {
            Self::Usb(p) => AfcClient::connect(p.as_ref()).await,
            Self::WifiDirect(p) => AfcClient::connect(p.as_ref()).await,
        }
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::parallel_afc".into(),
            message: e.to_string(),
        })
    }

    pub(super) async fn connect_house_arrest(&self, bundle_id: &str) -> Result<AfcClient> {
        let ha = match self {
            Self::Usb(p) => HouseArrestClient::connect(p.as_ref()).await,
            Self::WifiDirect(p) => HouseArrestClient::connect(p.as_ref()).await,
        }
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::parallel_house_arrest".into(),
            message: e.to_string(),
        })?;
        ha.vend_documents(bundle_id)
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "file_bridge::parallel_vend_documents".into(),
                message: e.to_string(),
            })
    }
}

pub(super) struct WarmBridgeSession {
    mode: FileBridgeTransportMode,
    target_udid: Option<String>,
    pub(super) link: BridgeLink,
    pub(super) warm_afc: Option<AfcClient>,
    warm_house_arrest: HashMap<String, AfcClient>,
    last_used: Instant,
}

impl WarmBridgeSession {
    pub(super) async fn take_or_connect_house_arrest(
        &mut self,
        bundle_id: &str,
    ) -> Result<AfcClient> {
        if let Some(existing) = self.warm_house_arrest.remove(bundle_id) {
            return Ok(existing);
        }
        self.link.connect_house_arrest(bundle_id).await
    }

    pub(super) fn return_house_arrest(&mut self, bundle_id: &str, afc: AfcClient) {
        // Keep at most 4 warm app containers to respect iOS `afcd` FD limits
        if self.warm_house_arrest.len() >= 4 && !self.warm_house_arrest.contains_key(bundle_id) {
            if let Some(oldest_key) = self.warm_house_arrest.keys().next().cloned() {
                self.warm_house_arrest.remove(&oldest_key);
            }
        }
        self.warm_house_arrest.insert(bundle_id.to_string(), afc);
    }
}

fn warm_session_pool() -> &'static Mutex<Option<WarmBridgeSession>> {
    static POOL: OnceLock<Mutex<Option<WarmBridgeSession>>> = OnceLock::new();
    POOL.get_or_init(|| Mutex::new(None))
}

fn warm_session_notify() -> &'static Notify {
    static NOTIFY: OnceLock<Notify> = OnceLock::new();
    NOTIFY.get_or_init(Notify::new)
}

static WARM_SESSION_CHECKED_OUT: AtomicBool = AtomicBool::new(false);

/// Evicts any cached warm File Bridge connection (called on manual Refresh or transport mode switch).
pub async fn invalidate_file_bridge_cache() {
    let mut guard = warm_session_pool().lock().await;
    *guard = None;
}

pub(super) async fn acquire_warm_session(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    force_fresh: bool,
) -> Result<WarmBridgeSession> {
    if !force_fresh {
        // Try immediate checkout; if a cancelling background thumbnail worker currently holds
        // the warm session, wait briefly (<= 250ms) for graceful handoff instead of paying a
        // 2-4s cold Wi-Fi RSD reconnect!
        for wait_try in 0..2 {
            let notified = warm_session_notify().notified();
            {
                let mut guard = warm_session_pool().lock().await;
                if let Some(sess) = guard.take() {
                    let same_mode = sess.mode == mode;
                    let same_udid = sess.target_udid.as_deref() == target_udid;
                    if same_mode && same_udid && sess.last_used.elapsed() < WARM_SESSION_TTL {
                        WARM_SESSION_CHECKED_OUT.store(true, Ordering::Release);
                        return Ok(sess);
                    }
                }
            }
            if wait_try == 0 && WARM_SESSION_CHECKED_OUT.load(Ordering::Acquire) {
                let _ = tokio::time::timeout(Duration::from_millis(250), notified).await;
            } else {
                break;
            }
        }
    } else {
        invalidate_file_bridge_cache().await;
    }

    let (link, probed_afc) = open_best_bridge_link(usbmuxd_addr, target_udid, mode).await?;
    WARM_SESSION_CHECKED_OUT.store(true, Ordering::Release);
    Ok(WarmBridgeSession {
        mode,
        target_udid: target_udid.map(ToOwned::to_owned),
        link,
        warm_afc: probed_afc,
        warm_house_arrest: HashMap::new(),
        last_used: Instant::now(),
    })
}

pub(super) async fn return_warm_session(mut sess: WarmBridgeSession) {
    sess.last_used = Instant::now();
    {
        let mut guard = warm_session_pool().lock().await;
        *guard = Some(sess);
    }
    WARM_SESSION_CHECKED_OUT.store(false, Ordering::Release);
    warm_session_notify().notify_one();
}

/// Connects to the best available iPhone transport respecting `mode` (`Auto`, `Usb`, `Wifi`).
async fn open_best_bridge_link(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
) -> Result<(BridgeLink, Option<AfcClient>)> {
    if matches!(
        mode,
        FileBridgeTransportMode::Auto | FileBridgeTransportMode::Usb
    ) {
        let mux = UsbmuxdClient::new(usbmuxd_addr);
        if let Ok(devs) = mux.list_devices().await {
            let usb_match = devs.into_iter().find(|d| {
                d.connection_type == ConnectionType::Usb
                    && target_udid.map(|u| u == d.udid).unwrap_or(true)
            });
            if let Some(d) = usb_match {
                let provider =
                    Arc::new(FastUsbmuxdProvider::new(usbmuxd_addr, &d.udid, d.device_id));
                let device_name = if let Some(cached) = cached_usb_device_name(&d.udid) {
                    cached
                } else {
                    let queried = query_usb_device_name(provider.as_ref())
                        .await
                        .unwrap_or_else(|| "iPhone".to_string());
                    cache_usb_device_name(&d.udid, &queried);
                    queried
                };
                return Ok((
                    BridgeLink::Usb {
                        provider,
                        device_name,
                    },
                    None,
                ));
            }
        }
        if mode == FileBridgeTransportMode::Usb {
            return Err(IdockError::DeviceNotFound(
                "Chưa thấy iPhone qua cáp USB. Hãy cắm cáp (bấm Tin cậy) hoặc đổi sang Tự động / Wi-Fi."
                    .into(),
            ));
        }
    }

    // Wi-Fi Tier 1: Direct native-OS TCP (`ip:62078`) — zero CdTunnel overhead (~25-45 MB/s)!
    if let Ok((direct, probed_afc)) =
        open_direct_wifi_lockdown_link(usbmuxd_addr, target_udid).await
    {
        return Ok((
            BridgeLink::WifiDirect {
                provider: Arc::new(direct.provider),
                device_name: direct.device_name,
            },
            Some(probed_afc),
        ));
    }

    // Wi-Fi Tier 2: Encrypted CoreDevice RSD tunnel fallback
    match open_wireless_rsd_tunnel(None, target_udid).await {
        Ok(tunnel) => Ok((
            BridgeLink::WifiRsd {
                tunnel: Box::new(tunnel),
            },
            None,
        )),
        Err(e) => Err(IdockError::DeviceNotFound(format!(
            "Chưa kết nối được iPhone qua Wi-Fi. Hãy đảm bảo đã ghép Wi-Fi, cùng mạng và màn hình iPhone đang sáng (hoặc cắm cáp USB). ({e})"
        ))),
    }
}

async fn query_usb_device_name(provider: &dyn IdeviceProvider) -> Option<String> {
    let pf = provider.get_pairing_file().await.ok()?;
    let mut lockdown = LockdownClient::connect(provider).await.ok()?;
    lockdown.start_session(&pf).await.ok()?;
    lockdown
        .get_value(Some("DeviceName"), None)
        .await
        .ok()
        .and_then(|v| v.as_string().map(ToOwned::to_owned))
}
