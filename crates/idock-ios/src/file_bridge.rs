//! Native iOS File & Media Bridge (`AFC` + `House Arrest` + `installation_proxy`).
//!
//! Supports three prioritized native transports with a 60-second warm session cache:
//! 1. **USB (`usbmuxd`)** — fastest, works without Developer Mode.
//! 2. **Direct Wi-Fi TCP (`ip:62078` via Apple PairRecord)** — native OS TCP (zero `CdTunnel`
//!    userspace TCP overhead), reaching full 5 GHz LAN throughput (~25–45 MB/s) and parallel `/DCIM` scan.
//! 3. **Encrypted Wi-Fi RSD (`RemotePairing` -> `CdTunnel`)** — automatic fallback when port 62078 is closed.

use crate::inspect::make_usbmuxd_provider;
use crate::usbmuxd::UsbmuxdClient;
use crate::wireless::{
    open_direct_wifi_lockdown_link, open_wireless_rsd_tunnel, DirectWifiTcpProvider,
    WirelessRsdTunnel,
};
use idevice::provider::{IdeviceProvider, UsbmuxdProvider};
use idevice::services::afc::opcode::AfcFopenMode;
use idevice::services::afc::AfcClient;
use idevice::services::house_arrest::HouseArrestClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::services::lockdown::LockdownClient;
use idevice::{IdeviceService, RsdService};
use idock_core::{
    classify_media_kind, is_already_exported_locally, sanitize_remote_name, ConnectionType,
    DeviceStorageInfo, FileBridgeOverview, FileBridgeTransport, FileBridgeTransportMode,
    IdockError, MediaItem, RemoteFileEntry, Result, ShareableApp, TransferDirection,
    TransferProgress, TransferSummary,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{Mutex, Semaphore};
use tokio::task::JoinSet;
use tracing::{debug, info, warn};

const FAST_CHUNK_BYTES: usize = 1024 * 1024; // 1 MiB for native OS TCP (USB & Direct Wi-Fi)
const TUNNEL_CHUNK_BYTES: usize = 256 * 1024; // 256 KiB for userspace CdTunnel Wi-Fi RSD
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(120);
const WARM_SESSION_TTL: Duration = Duration::from_secs(60);
const MAX_PARALLEL_DCIM_WORKERS: usize = 4;
/// Number of newest `/DCIM` items to fetch full size/date metadata for during Wi-Fi RSD Fast-Scan.
/// Keeps Wi-Fi overview load under ~2–3 seconds even on libraries with 2,000+ photos while listing
/// every single photo & video so older items remain previewable and downloadable.
const WIFI_FAST_STAT_LIMIT: usize = 150;
/// On USB / Direct Wi-Fi, libraries up to this count fetch full metadata for every file (~0.7s).
/// Above this threshold (e.g. 10,000–50,000 photos), only the newest `USB_FAST_STAT_LIMIT` items
/// are stat-ed upfront so the `Tệp tin` tab still opens in under ~1 second.
const USB_FULL_STAT_THRESHOLD: usize = 2_000;
const USB_FAST_STAT_LIMIT: usize = 1_000;

enum BridgeLink {
    Usb {
        provider: Arc<UsbmuxdProvider>,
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
    fn transport(&self) -> FileBridgeTransport {
        match self {
            Self::Usb { .. } => FileBridgeTransport::Usb,
            Self::WifiDirect { .. } | Self::WifiRsd { .. } => FileBridgeTransport::Wifi,
        }
    }

    fn transport_detail_vi(&self) -> &'static str {
        match self {
            Self::Usb { .. } => "Cáp USB tốc độ cao",
            Self::WifiDirect { .. } => "Wi-Fi trực tiếp tốc độ cao",
            Self::WifiRsd { .. } => "Wi-Fi mã hóa tốc độ cao",
        }
    }

    fn chunk_bytes(&self) -> usize {
        match self {
            Self::Usb { .. } | Self::WifiDirect { .. } => FAST_CHUNK_BYTES,
            Self::WifiRsd { .. } => TUNNEL_CHUNK_BYTES,
        }
    }

    fn device_name(&self) -> &str {
        match self {
            Self::Usb { device_name, .. } | Self::WifiDirect { device_name, .. } => device_name,
            Self::WifiRsd { tunnel } => &tunnel.device_name,
        }
    }

    fn parallel_provider(&self) -> Option<ParallelAfcProvider> {
        match self {
            Self::Usb { provider, .. } => Some(ParallelAfcProvider::Usb(Arc::clone(provider))),
            Self::WifiDirect { provider, .. } => {
                Some(ParallelAfcProvider::WifiDirect(Arc::clone(provider)))
            }
            Self::WifiRsd { .. } => None,
        }
    }

    async fn connect_afc(&mut self) -> Result<AfcClient> {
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

    async fn connect_house_arrest(&mut self, bundle_id: &str) -> Result<AfcClient> {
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

    async fn connect_installation_proxy(&mut self) -> Result<InstallationProxyClient> {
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
enum ParallelAfcProvider {
    Usb(Arc<UsbmuxdProvider>),
    WifiDirect(Arc<DirectWifiTcpProvider>),
}

impl ParallelAfcProvider {
    async fn connect_afc(&self) -> Result<AfcClient> {
        match self {
            Self::Usb(p) => AfcClient::connect(p.as_ref()).await,
            Self::WifiDirect(p) => AfcClient::connect(p.as_ref()).await,
        }
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::parallel_afc".into(),
            message: e.to_string(),
        })
    }
}

struct WarmBridgeSession {
    mode: FileBridgeTransportMode,
    target_udid: Option<String>,
    link: BridgeLink,
    warm_afc: Option<AfcClient>,
    last_used: Instant,
}

fn warm_session_pool() -> &'static Mutex<Option<WarmBridgeSession>> {
    static POOL: OnceLock<Mutex<Option<WarmBridgeSession>>> = OnceLock::new();
    POOL.get_or_init(|| Mutex::new(None))
}

/// Evicts any cached warm File Bridge connection (called on manual Refresh or transport mode switch).
pub async fn invalidate_file_bridge_cache() {
    let mut guard = warm_session_pool().lock().await;
    *guard = None;
}

async fn acquire_warm_session(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    force_fresh: bool,
) -> Result<WarmBridgeSession> {
    if !force_fresh {
        let mut guard = warm_session_pool().lock().await;
        if let Some(sess) = guard.take() {
            let same_mode = sess.mode == mode;
            let same_udid = sess.target_udid.as_deref() == target_udid;
            if same_mode && same_udid && sess.last_used.elapsed() < WARM_SESSION_TTL {
                return Ok(sess);
            }
        }
    } else {
        invalidate_file_bridge_cache().await;
    }

    let link = open_best_bridge_link(usbmuxd_addr, target_udid, mode).await?;
    Ok(WarmBridgeSession {
        mode,
        target_udid: target_udid.map(ToOwned::to_owned),
        link,
        warm_afc: None,
        last_used: Instant::now(),
    })
}

async fn return_warm_session(mut sess: WarmBridgeSession) {
    sess.last_used = Instant::now();
    let mut guard = warm_session_pool().lock().await;
    *guard = Some(sess);
}

/// Connects to the best available iPhone transport respecting `mode` (`Auto`, `Usb`, `Wifi`).
async fn open_best_bridge_link(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
) -> Result<BridgeLink> {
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
                if let Ok(provider) = make_usbmuxd_provider(usbmuxd_addr, &d.udid, d.device_id) {
                    let device_name = query_usb_device_name(provider.as_ref())
                        .await
                        .unwrap_or_else(|| "iPhone".to_string());
                    return Ok(BridgeLink::Usb {
                        provider,
                        device_name,
                    });
                }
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
    if let Ok(direct) = open_direct_wifi_lockdown_link(usbmuxd_addr, target_udid).await {
        return Ok(BridgeLink::WifiDirect {
            provider: Arc::new(direct.provider),
            device_name: direct.device_name,
        });
    }

    // Wi-Fi Tier 2: Encrypted CoreDevice RSD tunnel fallback
    match open_wireless_rsd_tunnel(None, target_udid).await {
        Ok(tunnel) => Ok(BridgeLink::WifiRsd {
            tunnel: Box::new(tunnel),
        }),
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

/// Loads device storage info, flattened newest-first `/DCIM` photos & videos (using up to 4
/// parallel AFC workers on USB / Direct Wi-Fi!), and all shareable apps (`UIFileSharingEnabled`).
pub async fn load_file_bridge_overview(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
) -> Result<FileBridgeOverview> {
    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await?;
    let transport = sess.link.transport();
    let transport_detail_vi = sess.link.transport_detail_vi().to_string();
    let device_name = sess.link.device_name().to_string();

    let mut afc = sess.link.connect_afc().await?;
    let (total_bytes, free_bytes) = match afc.get_device_info().await {
        Ok(info) => (info.total_bytes as u64, info.free_bytes as u64),
        Err(e) => {
            warn!("AFC get_device_info failed: {e}");
            (0, 0)
        }
    };

    // Fetch shareable apps FIRST (~0.2s single RPC) before scanning `/DCIM` so `Ứng dụng` is
    // always populated cleanly even on large Wi-Fi photo libraries.
    let apps = match sess.link.connect_installation_proxy().await {
        Ok(mut proxy) => list_file_sharing_apps(&mut proxy).await,
        Err(e) => {
            warn!("installation_proxy unavailable for app list: {e}");
            Vec::new()
        }
    };

    let (media, afc_healthy) = if let Some(parallel) = sess.link.parallel_provider() {
        (scan_dcim_media_parallel(&mut afc, parallel).await, true)
    } else {
        scan_dcim_media_fast_wifi(&mut afc).await
    };
    if afc_healthy {
        sess.warm_afc = Some(afc);
    }

    info!(
        "File Bridge overview loaded via {} ({}): {} media items, {} shareable apps",
        transport.label_vi(),
        transport_detail_vi,
        media.len(),
        apps.len()
    );

    return_warm_session(sess).await;

    Ok(FileBridgeOverview {
        storage: DeviceStorageInfo {
            total_bytes,
            free_bytes,
            transport,
            transport_detail_vi,
            device_name,
        },
        media,
        apps,
    })
}

async fn scan_dcim_media_parallel(
    afc: &mut AfcClient,
    provider: ParallelAfcProvider,
) -> Vec<MediaItem> {
    let Ok(top_dirs) = afc.list_dir("/DCIM").await else {
        return Vec::new();
    };
    let mut subdirs: Vec<String> = top_dirs
        .into_iter()
        .filter(|d| d != "." && d != ".." && !d.starts_with('.'))
        .collect();
    // Newest Apple DCIM folders first (e.g. 115APPLE -> ... -> 100APPLE)
    subdirs.sort_by(|a, b| b.cmp(a));

    // Phase 1: Fast directory listing across all `/DCIM/*` folders (~5–50 RPCs total, < 50ms on USB)
    let mut raw_entries: Vec<(String, String, idock_core::MediaKind)> = Vec::new();
    for dir_name in subdirs {
        let subdir = format!("/DCIM/{dir_name}");
        let Ok(mut entries) = afc.list_dir(&subdir).await else {
            continue;
        };
        entries.sort_by(|a, b| b.cmp(a));
        for name in entries {
            if name == "." || name == ".." {
                continue;
            }
            let Some(kind) = classify_media_kind(&name) else {
                continue;
            };
            raw_entries.push((format!("{subdir}/{name}"), name, kind));
        }
    }

    if raw_entries.is_empty() {
        return Vec::new();
    }

    // Decide how many newest items to `get_file_info` upfront:
    // - <= 2,000 items: full stat for every photo/video (~0.7s on USB)
    // - > 2,000 items (e.g. 10k–50k): stat newest 1,000 items in parallel (~0.4s) + lazy tail!
    let stat_limit = if raw_entries.len() <= USB_FULL_STAT_THRESHOLD {
        raw_entries.len()
    } else {
        USB_FAST_STAT_LIMIT.min(raw_entries.len())
    };
    let lazy_tail = raw_entries.split_off(stat_limit);

    // Phase 2: Fan out the upfront `get_file_info` batch across up to 4 parallel AFC workers
    let chunk_len = stat_limit.div_ceil(MAX_PARALLEL_DCIM_WORKERS).max(1);
    let sem = Arc::new(Semaphore::new(MAX_PARALLEL_DCIM_WORKERS));
    let mut set = JoinSet::new();
    let mut iter = raw_entries.into_iter();
    loop {
        let chunk: Vec<_> = iter.by_ref().take(chunk_len).collect();
        if chunk.is_empty() {
            break;
        }
        let permit_sem = Arc::clone(&sem);
        let prov = provider.clone();
        set.spawn(async move {
            let _permit = permit_sem.acquire_owned().await.ok()?;
            let mut worker_afc = prov.connect_afc().await.ok()?;
            let mut out = Vec::with_capacity(chunk.len());
            for (full_path, name, kind) in chunk {
                let Ok(info) = worker_afc.get_file_info(&full_path).await else {
                    continue;
                };
                if info.st_ifmt != "S_IFREG" {
                    continue;
                }
                let modified_unix = info.modified.and_utc().timestamp();
                let modified_label = info.modified.format("%d/%m/%Y %H:%M").to_string();
                out.push(MediaItem {
                    remote_path: full_path,
                    name,
                    size_bytes: info.size as u64,
                    modified_unix,
                    modified_label,
                    kind,
                });
            }
            Some(out)
        });
    }

    let mut all_items = Vec::with_capacity(stat_limit + lazy_tail.len());
    while let Some(joined) = set.join_next().await {
        if let Ok(Some(mut chunk)) = joined {
            all_items.append(&mut chunk);
        }
    }
    sort_media_newest_first(&mut all_items);

    for (full_path, name, kind) in lazy_tail {
        all_items.push(MediaItem {
            remote_path: full_path,
            name,
            size_bytes: 0,
            modified_unix: 0,
            modified_label: String::new(),
            kind,
        });
    }
    all_items
}

/// Fast Wi-Fi RSD `/DCIM` scanner:
/// 1. Lists `/DCIM` and every `/DCIM/10xAPPLE` folder (~5–10 RPCs total, ~0.3s) so ALL photos &
///    videos appear immediately, sorted newest-folder / newest-filename first.
/// 2. Calls `get_file_info` only for the newest `WIFI_FAST_STAT_LIMIT` (150) items (~1.5–2.5s)
///    so Wi-Fi never stalls or times out after 2 minutes on 2,000+ photo libraries.
async fn scan_dcim_media_fast_wifi(afc: &mut AfcClient) -> (Vec<MediaItem>, bool) {
    let Ok(top_dirs) = afc.list_dir("/DCIM").await else {
        return (Vec::new(), false);
    };
    let mut subdirs: Vec<String> = top_dirs
        .into_iter()
        .filter(|d| d != "." && d != ".." && !d.starts_with('.'))
        .collect();
    // Newest Apple DCIM folders first (e.g. 105APPLE -> 104APPLE -> ... -> 100APPLE)
    subdirs.sort_by(|a, b| b.cmp(a));

    let mut raw_entries: Vec<(String, String, idock_core::MediaKind)> = Vec::new();
    for dir_name in subdirs {
        let subdir = format!("/DCIM/{dir_name}");
        let Ok(mut entries) = afc.list_dir(&subdir).await else {
            continue;
        };
        entries.sort_by(|a, b| b.cmp(a));
        for name in entries {
            if name == "." || name == ".." {
                continue;
            }
            let Some(kind) = classify_media_kind(&name) else {
                continue;
            };
            raw_entries.push((format!("{subdir}/{name}"), name, kind));
        }
    }

    let mut items = Vec::with_capacity(raw_entries.len());
    let mut stat_count = 0usize;
    let mut stat_broken = false;

    for (full_path, name, kind) in raw_entries {
        if !stat_broken && stat_count < WIFI_FAST_STAT_LIMIT {
            match afc.get_file_info(&full_path).await {
                Ok(info) => {
                    if info.st_ifmt != "S_IFREG" {
                        continue;
                    }
                    let modified_unix = info.modified.and_utc().timestamp();
                    let modified_label = info.modified.format("%d/%m/%Y %H:%M").to_string();
                    items.push(MediaItem {
                        remote_path: full_path,
                        name,
                        size_bytes: info.size as u64,
                        modified_unix,
                        modified_label,
                        kind,
                    });
                    stat_count += 1;
                    continue;
                }
                Err(e) => {
                    warn!(
                        "Wi-Fi Fast-Scan get_file_info stopped at item #{stat_count} ({e}); keeping remaining filenames"
                    );
                    stat_broken = true;
                }
            }
        }
        items.push(MediaItem {
            remote_path: full_path,
            name,
            size_bytes: 0,
            modified_unix: 0,
            modified_label: String::new(),
            kind,
        });
    }

    // Sort the detailed newest prefix by exact capture timestamp while preserving newest-filename
    // order for the lazy older tail underneath.
    if stat_count > 1 {
        let prefix_len = stat_count.min(items.len());
        sort_media_newest_first(&mut items[..prefix_len]);
    }
    (items, !stat_broken)
}

fn sort_media_newest_first(items: &mut [MediaItem]) {
    items.sort_by(|a, b| {
        b.modified_unix
            .cmp(&a.modified_unix)
            .then_with(|| b.name.cmp(&a.name))
    });
}

async fn list_file_sharing_apps(proxy: &mut InstallationProxyClient) -> Vec<ShareableApp> {
    let Ok(apps_map) = proxy.get_apps(Some("User"), None).await else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (bundle_id, val) in apps_map {
        let Some(dict) = val.as_dictionary() else {
            continue;
        };
        let sharing_enabled = dict
            .get("UIFileSharingEnabled")
            .and_then(|v| v.as_boolean())
            .unwrap_or(false);
        if !sharing_enabled {
            continue;
        }
        let display_name = dict
            .get("CFBundleDisplayName")
            .and_then(|v| v.as_string())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                dict.get("CFBundleName")
                    .and_then(|v| v.as_string())
                    .filter(|s| !s.trim().is_empty())
            })
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| {
                bundle_id
                    .rsplit('.')
                    .next()
                    .unwrap_or(&bundle_id)
                    .to_string()
            });
        out.push(ShareableApp {
            bundle_id,
            display_name,
        });
    }
    out.sort_by(|a, b| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
    });
    out
}

/// Normalizes any relative path inside an app's `House Arrest` container so it is strictly
/// rooted under `/Documents`.
pub fn normalize_documents_path(raw: &str) -> String {
    let trimmed = raw.trim().replace('\\', "/");
    let stripped = trimmed
        .trim_start_matches('/')
        .strip_prefix("Documents")
        .unwrap_or(trimmed.trim_start_matches('/'))
        .trim_start_matches('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in stripped.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            valid => parts.push(valid),
        }
    }
    if parts.is_empty() {
        "/Documents".to_string()
    } else {
        format!("/Documents/{}", parts.join("/"))
    }
}

/// Joins a child name onto a `/Documents/...` base directory safely.
pub fn join_documents_path(parent: &str, child_name: &str) -> Option<String> {
    let clean = sanitize_remote_name(child_name)?;
    let base = normalize_documents_path(parent);
    Some(format!("{base}/{clean}"))
}

/// Lists all files & folders inside an app's `/Documents` (reuses warm session with auto-retry).
pub async fn list_app_documents(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    rel_dir: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let dir_path = normalize_documents_path(rel_dir);
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        match list_app_documents_on_link(&mut sess.link, bundle_id, &dir_path).await {
            Ok(entries) => {
                return_warm_session(sess).await;
                return Ok(entries);
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session list_app_documents failed ({e}); reconnecting once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

async fn list_app_documents_on_link(
    link: &mut BridgeLink,
    bundle_id: &str,
    dir_path: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let mut afc = link.connect_house_arrest(bundle_id).await?;
    let names = match afc.list_dir(dir_path).await {
        Ok(list) => list,
        Err(_) if dir_path == "/Documents/iDock" => {
            // Auto-create the dedicated `/Documents/iDock` folder on first open so the user
            // always lands in a clean, ready-to-use `iDock` folder without manual setup.
            let _ = afc.mk_dir(dir_path).await;
            afc.list_dir(dir_path)
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::list_dir".into(),
                    message: format!("Không đọc được thư mục {dir_path}: {e}"),
                })?
        }
        Err(e) => {
            return Err(IdockError::Protocol {
                stage: "file_bridge::list_dir".into(),
                message: format!("Không đọc được thư mục {dir_path}: {e}"),
            })
        }
    };

    let mut entries = Vec::new();
    for name in names {
        if name == "." || name == ".." || name.starts_with('.') {
            continue;
        }
        let full_path = format!("{dir_path}/{name}");
        let Ok(info) = afc.get_file_info(&full_path).await else {
            continue;
        };
        let is_dir = info.st_ifmt == "S_IFDIR";
        let modified_unix = info.modified.and_utc().timestamp();
        let modified_label = info.modified.format("%d/%m/%Y %H:%M").to_string();
        entries.push(RemoteFileEntry {
            path: full_path,
            name,
            is_dir,
            size_bytes: if is_dir { 0 } else { info.size as u64 },
            modified_unix,
            modified_label,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| {
            if a.is_dir {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            } else {
                b.modified_unix
                    .cmp(&a.modified_unix)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }
        })
    });
    Ok(entries)
}

/// Creates a new subfolder inside an app's `/Documents` directory.
pub async fn create_app_folder(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    parent_dir: &str,
    folder_name: &str,
) -> Result<String> {
    let target = join_documents_path(parent_dir, folder_name).ok_or_else(|| {
        IdockError::Other(
            "Tên thư mục không hợp lệ (không được để trống hoặc chứa ký tự đặc biệt).".into(),
        )
    })?;
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let res = async {
            let mut afc = sess.link.connect_house_arrest(bundle_id).await?;
            afc.mk_dir(&target).await.map_err(|e| IdockError::Protocol {
                stage: "file_bridge::mk_dir".into(),
                message: format!("Không tạo được thư mục mới: {e}"),
            })
        }
        .await;
        match res {
            Ok(()) => {
                return_warm_session(sess).await;
                return Ok(target);
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session create_app_folder failed ({e}); retrying once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// Deletes a file or directory strictly inside an app's `/Documents/...` container.
pub async fn delete_app_entry(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    remote_path: &str,
    is_dir: bool,
) -> Result<()> {
    let clean = normalize_documents_path(remote_path);
    if clean == "/Documents" {
        return Err(IdockError::Other(
            "Không được phép xóa thư mục gốc Documents.".into(),
        ));
    }
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let res = async {
            let mut afc = sess.link.connect_house_arrest(bundle_id).await?;
            let r = if is_dir {
                afc.remove_all(&clean).await
            } else {
                afc.remove(&clean).await
            };
            r.map_err(|e| IdockError::Protocol {
                stage: "file_bridge::delete".into(),
                message: format!("Không xóa được mục đã chọn: {e}"),
            })
        }
        .await;
        match res {
            Ok(()) => {
                return_warm_session(sess).await;
                return Ok(());
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session delete_app_entry failed ({e}); retrying once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// Exports selected (or all new) original photos & videos from iPhone `/DCIM` to `dest_dir`.
#[allow(clippy::too_many_arguments)]
pub async fn export_dcim_media<F>(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    items: &[MediaItem],
    dest_dir: &Path,
    skip_existing: bool,
    cancel: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<TransferSummary>
where
    F: FnMut(TransferProgress),
{
    std::fs::create_dir_all(dest_dir).map_err(IdockError::Io)?;
    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let mut afc = match sess.warm_afc.take() {
        Some(existing) => existing,
        None => sess.link.connect_afc().await?,
    };

    let files_total = items.len();
    let bytes_total: u64 = items.iter().map(|i| i.size_bytes).sum();
    let mut files_done = 0usize;
    let mut files_transferred = 0usize;
    let mut files_skipped = 0usize;
    let mut bytes_done = 0u64;
    let mut bytes_transferred = 0u64;
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut cancelled = false;

    for item in items {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let safe_name = sanitize_remote_name(&item.name).unwrap_or_else(|| "media.bin".to_string());
        let final_path = dest_dir.join(&safe_name);

        if skip_existing && is_already_exported_locally(&final_path, item.size_bytes) {
            files_done += 1;
            files_skipped += 1;
            bytes_done = bytes_done.saturating_add(item.size_bytes);
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                on_progress(make_progress(
                    TransferDirection::Download,
                    &item.name,
                    files_done,
                    files_total,
                    files_skipped,
                    bytes_done,
                    bytes_total,
                    bytes_transferred,
                    started,
                ));
            }
            continue;
        }

        let tmp_path = dest_dir.join(format!("{safe_name}.idockpart"));
        let res = stream_afc_to_local(
            &mut afc,
            &item.remote_path,
            &tmp_path,
            chunk_size,
            &cancel,
            |chunk_bytes| {
                bytes_done = bytes_done.saturating_add(chunk_bytes);
                bytes_transferred = bytes_transferred.saturating_add(chunk_bytes);
                if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                    last_emit = Instant::now();
                    on_progress(make_progress(
                        TransferDirection::Download,
                        &item.name,
                        files_done,
                        files_total,
                        files_skipped,
                        bytes_done,
                        bytes_total,
                        bytes_transferred,
                        started,
                    ));
                }
            },
        )
        .await;

        match res {
            Ok(true) => {
                if final_path.exists() {
                    let _ = std::fs::remove_file(&final_path);
                }
                std::fs::rename(&tmp_path, &final_path).map_err(IdockError::Io)?;
                files_done += 1;
                files_transferred += 1;
            }
            Ok(false) => {
                let _ = std::fs::remove_file(&tmp_path);
                cancelled = true;
                break;
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp_path);
                return Err(e);
            }
        }
    }

    if !cancelled {
        sess.warm_afc = Some(afc);
        return_warm_session(sess).await;
    }

    on_progress(make_progress(
        TransferDirection::Download,
        "",
        files_done,
        files_total,
        files_skipped,
        bytes_done,
        bytes_total,
        bytes_transferred,
        started,
    ));

    Ok(TransferSummary {
        direction: TransferDirection::Download,
        files_transferred,
        files_skipped,
        bytes_transferred,
        destination_label: dest_dir.display().to_string(),
        destination_dir: Some(dest_dir.to_path_buf()),
        cancelled,
    })
}

/// Downloads a single file from an app's `/Documents` container to Windows `dest_dir`.
#[allow(clippy::too_many_arguments)]
pub async fn download_app_file<F>(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    remote_path: &str,
    size_bytes: u64,
    dest_dir: &Path,
    cancel: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<TransferSummary>
where
    F: FnMut(TransferProgress),
{
    std::fs::create_dir_all(dest_dir).map_err(IdockError::Io)?;
    let clean_remote = normalize_documents_path(remote_path);
    let file_name = clean_remote
        .rsplit('/')
        .next()
        .and_then(sanitize_remote_name)
        .unwrap_or_else(|| "file.bin".to_string());

    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let mut afc = match sess.link.connect_house_arrest(bundle_id).await {
        Ok(a) => a,
        Err(_) => {
            sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await?;
            sess.link.connect_house_arrest(bundle_id).await?
        }
    };

    let final_path = dest_dir.join(&file_name);
    let tmp_path = dest_dir.join(format!("{file_name}.idockpart"));
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut bytes_done = 0u64;

    let res = stream_afc_to_local(
        &mut afc,
        &clean_remote,
        &tmp_path,
        chunk_size,
        &cancel,
        |chunk| {
            bytes_done = bytes_done.saturating_add(chunk);
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                on_progress(make_progress(
                    TransferDirection::Download,
                    &file_name,
                    0,
                    1,
                    0,
                    bytes_done,
                    size_bytes.max(bytes_done),
                    bytes_done,
                    started,
                ));
            }
        },
    )
    .await;

    let cancelled = match res {
        Ok(true) => {
            if final_path.exists() {
                let _ = std::fs::remove_file(&final_path);
            }
            std::fs::rename(&tmp_path, &final_path).map_err(IdockError::Io)?;
            return_warm_session(sess).await;
            false
        }
        Ok(false) => {
            let _ = std::fs::remove_file(&tmp_path);
            true
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e);
        }
    };

    Ok(TransferSummary {
        direction: TransferDirection::Download,
        files_transferred: usize::from(!cancelled),
        files_skipped: 0,
        bytes_transferred: bytes_done,
        destination_label: dest_dir.display().to_string(),
        destination_dir: Some(dest_dir.to_path_buf()),
        cancelled,
    })
}

/// Uploads one or more local files (or folders, recursively) from Windows into an app's
/// `/Documents` directory on iPhone (`House Arrest`).
#[allow(clippy::too_many_arguments)]
pub async fn upload_files_to_app<F>(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    app_display_name: &str,
    remote_dir: &str,
    local_paths: &[PathBuf],
    cancel: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<TransferSummary>
where
    F: FnMut(TransferProgress),
{
    let base_remote = normalize_documents_path(remote_dir);
    let mut upload_plan: Vec<(PathBuf, String, u64)> = Vec::new();
    let mut dirs_to_create: Vec<String> = Vec::new();

    for local in local_paths {
        collect_upload_plan(local, &base_remote, &mut dirs_to_create, &mut upload_plan)?;
    }
    if upload_plan.is_empty() {
        return Err(IdockError::Other(
            "Không có tệp hợp lệ nào để gửi sang iPhone.".into(),
        ));
    }

    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let mut afc = match sess.link.connect_house_arrest(bundle_id).await {
        Ok(a) => a,
        Err(_) => {
            sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await?;
            sess.link.connect_house_arrest(bundle_id).await?
        }
    };

    ensure_remote_dir_chain(&mut afc, &base_remote).await;

    for remote_subdir in &dirs_to_create {
        if let Err(e) = afc.mk_dir(remote_subdir).await {
            debug!("mk_dir({remote_subdir}) returned {e} (may already exist)");
        }
    }

    let files_total = upload_plan.len();
    let bytes_total: u64 = upload_plan.iter().map(|(_, _, sz)| *sz).sum();
    let mut files_done = 0usize;
    let mut bytes_done = 0u64;
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut cancelled = false;

    for (local_path, remote_path, _) in &upload_plan {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let file_label = local_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();

        let completed = stream_local_to_afc(
            &mut afc,
            local_path,
            remote_path,
            chunk_size,
            &cancel,
            |chunk| {
                bytes_done = bytes_done.saturating_add(chunk);
                if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                    last_emit = Instant::now();
                    on_progress(make_progress(
                        TransferDirection::Upload,
                        &file_label,
                        files_done,
                        files_total,
                        0,
                        bytes_done,
                        bytes_total,
                        bytes_done,
                        started,
                    ));
                }
            },
        )
        .await?;

        if !completed {
            let _ = afc.remove(remote_path).await;
            cancelled = true;
            break;
        }
        files_done += 1;
    }

    if !cancelled {
        return_warm_session(sess).await;
    }

    on_progress(make_progress(
        TransferDirection::Upload,
        "",
        files_done,
        files_total,
        0,
        bytes_done,
        bytes_total,
        bytes_done,
        started,
    ));

    let sub_suffix = base_remote
        .strip_prefix("/Documents")
        .unwrap_or("")
        .trim_start_matches('/');
    let destination_label = if sub_suffix.is_empty() {
        format!("Tệp › Trên iPhone › {app_display_name}")
    } else {
        format!(
            "Tệp › Trên iPhone › {app_display_name} › {}",
            sub_suffix.replace('/', " › ")
        )
    };

    Ok(TransferSummary {
        direction: TransferDirection::Upload,
        files_transferred: files_done,
        files_skipped: 0,
        bytes_transferred: bytes_done,
        destination_label,
        destination_dir: None,
        cancelled,
    })
}

async fn ensure_remote_dir_chain(afc: &mut AfcClient, target: &str) {
    let clean = normalize_documents_path(target);
    let Some(rest) = clean.strip_prefix("/Documents/") else {
        return;
    };
    let mut acc = "/Documents".to_string();
    for seg in rest.split('/').filter(|s| !s.is_empty()) {
        acc.push('/');
        acc.push_str(seg);
        let _ = afc.mk_dir(&acc).await;
    }
}

/// Fetches a lightweight preview image (JPEG/PNG bytes) using the warm AFC connection (~50-120ms on Wi-Fi!).
pub async fn fetch_media_preview_bytes(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    remote_path: &str,
) -> Result<Vec<u8>> {
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let mut afc = match sess.warm_afc.take() {
            Some(existing) => existing,
            None => sess.link.connect_afc().await?,
        };
        match fetch_preview_on_afc(&mut afc, remote_path).await {
            Ok(bytes) => {
                sess.warm_afc = Some(afc);
                return_warm_session(sess).await;
                return Ok(bytes);
            }
            Err(IdockError::Other(msg)) => {
                // Non-transport error (e.g. no thumbnail available): keep warm AFC alive!
                sess.warm_afc = Some(afc);
                return_warm_session(sess).await;
                return Err(IdockError::Other(msg));
            }
            Err(e) if attempt == 0 => {
                warn!("Warm AFC preview failed ({e}); reconnecting once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

async fn fetch_preview_on_afc(afc: &mut AfcClient, remote_path: &str) -> Result<Vec<u8>> {
    const MAX_PREVIEW_BYTES: usize = 12 * 1024 * 1024;
    let thumb_dir = format!("/PhotoData/Thumbnails/V2{remote_path}");
    if let Ok(entries) = afc.list_dir(&thumb_dir).await {
        let mut best: Option<(String, usize)> = None;
        for name in entries {
            let lower = name.to_ascii_lowercase();
            if !(lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png")) {
                continue;
            }
            let full = format!("{thumb_dir}/{name}");
            if let Ok(info) = afc.get_file_info(&full).await {
                if info.st_ifmt == "S_IFREG"
                    && info.size > 0
                    && info.size <= 2 * 1024 * 1024
                    && best.as_ref().map(|(_, sz)| info.size > *sz).unwrap_or(true)
                {
                    best = Some((full, info.size));
                }
            }
        }
        if let Some((thumb_path, _)) = best {
            if let Ok(bytes) = read_afc_file_bounded(afc, &thumb_path, 2 * 1024 * 1024).await {
                if !bytes.is_empty() {
                    return Ok(bytes);
                }
            }
        }
    }

    let lower = remote_path.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png") {
        let bytes = read_afc_file_bounded(afc, remote_path, MAX_PREVIEW_BYTES).await?;
        if !bytes.is_empty() {
            return Ok(bytes);
        }
    }

    Err(IdockError::Other(
        "Chưa có ảnh xem trước sẵn trên iPhone cho tệp này — bấm \"Mở ngoài\" để xem trực tiếp bằng ứng dụng Windows."
            .into(),
    ))
}

/// Streams lightweight grid thumbnails (tiny pre-generated iOS JPEG thumbnails ~10–40 KB) for a
/// batch of visible `/DCIM` paths over a single warm AFC session. Calls `on_thumb(remote_path, bytes)`
/// progressively after each tile so grid tiles pop in smoothly one-by-one, and stops immediately
/// if `cancel` is triggered (e.g. user scrolled away or started a file transfer).
pub async fn fetch_media_thumbnails_batch<F>(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    remote_paths: &[String],
    cancel: Arc<AtomicBool>,
    mut on_thumb: F,
) -> Result<()>
where
    F: FnMut(String, Option<Vec<u8>>),
{
    if remote_paths.is_empty() || cancel.load(Ordering::Relaxed) {
        return Ok(());
    }

    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let mut afc = match sess.warm_afc.take() {
        Some(existing) => existing,
        None => sess.link.connect_afc().await?,
    };
    let mut afc_healthy = true;
    let mut reconnected_once = false;

    for path in remote_paths {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        match fetch_grid_thumb_on_afc(&mut afc, path).await {
            Ok(bytes_opt) => {
                on_thumb(path.clone(), bytes_opt);
            }
            Err(e) if !reconnected_once => {
                warn!("Thumbnail batch AFC error ({e}); reconnecting warm session once...");
                reconnected_once = true;
                match acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await {
                    Ok(mut fresh_sess) => match fresh_sess.link.connect_afc().await {
                        Ok(mut fresh_afc) => {
                            sess = fresh_sess;
                            match fetch_grid_thumb_on_afc(&mut fresh_afc, path).await {
                                Ok(bytes_opt) => {
                                    on_thumb(path.clone(), bytes_opt);
                                    afc = fresh_afc;
                                }
                                Err(_) => {
                                    afc = fresh_afc;
                                    afc_healthy = false;
                                    break;
                                }
                            }
                        }
                        Err(_) => {
                            afc_healthy = false;
                            break;
                        }
                    },
                    Err(_) => {
                        afc_healthy = false;
                        break;
                    }
                }
            }
            Err(_) => {
                afc_healthy = false;
                break;
            }
        }
    }

    if afc_healthy {
        sess.warm_afc = Some(afc);
        return_warm_session(sess).await;
    }
    Ok(())
}

fn is_afc_transport_error(err: &IdockError) -> bool {
    let lower = err.to_string().to_ascii_lowercase();
    lower.contains("socket")
        || lower.contains("eof")
        || lower.contains("timed out")
        || lower.contains("broken pipe")
        || lower.contains("connection reset")
        || lower.contains("connection aborted")
        || lower.contains("closed")
}

/// Ultra-fast grid thumbnail reader (~1–2 RPCs on iOS): tries Apple's tiny pre-generated square
/// thumbnails (`5005.JPG` / `5003.JPG`, ~10–35 KB) directly before falling back to `list_dir`.
/// Returns `Ok(None)` when the device genuinely has no thumbnail for the file (vs `Err` on I/O loss).
async fn fetch_grid_thumb_on_afc(
    afc: &mut AfcClient,
    remote_path: &str,
) -> Result<Option<Vec<u8>>> {
    const MAX_GRID_THUMB_BYTES: usize = 512 * 1024;
    const MAX_RAW_PHOTO_FALLBACK: usize = 3 * 1024 * 1024;
    let thumb_dir = format!("/PhotoData/Thumbnails/V2{remote_path}");

    // Fast path: direct open of Apple's standard small square/grid JPEG variants (1 RPC!)
    for variant in ["5005.JPG", "5003.JPG", "5001.JPG", "5005.jpg", "5003.jpg"] {
        let candidate = format!("{thumb_dir}/{variant}");
        match read_afc_file_bounded(afc, &candidate, MAX_GRID_THUMB_BYTES).await {
            Ok(bytes) if !bytes.is_empty() => return Ok(Some(bytes)),
            Ok(_) => {}
            Err(e) if is_afc_transport_error(&e) => return Err(e),
            Err(_) => {}
        }
    }

    // Fallback: list thumbnail folder and pick the first small JPEG/PNG without extra stat RPCs
    match afc.list_dir(&thumb_dir).await {
        Ok(entries) => {
            for name in entries {
                let lower = name.to_ascii_lowercase();
                if !(lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png"))
                {
                    continue;
                }
                let full = format!("{thumb_dir}/{name}");
                match read_afc_file_bounded(afc, &full, MAX_GRID_THUMB_BYTES).await {
                    Ok(bytes) if !bytes.is_empty() => return Ok(Some(bytes)),
                    Ok(_) => {}
                    Err(e) if is_afc_transport_error(&e) => return Err(e),
                    Err(_) => {}
                }
            }
        }
        Err(e) => {
            let wrapped = IdockError::Protocol {
                stage: "file_bridge::thumb_list".into(),
                message: e.to_string(),
            };
            if is_afc_transport_error(&wrapped) {
                return Err(wrapped);
            }
        }
    }

    // Final fallback for standalone JPG/PNG photos without a `/PhotoData` thumbnail entry
    let lower = remote_path.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png") {
        match read_afc_file_bounded(afc, remote_path, MAX_RAW_PHOTO_FALLBACK).await {
            Ok(bytes) if !bytes.is_empty() => return Ok(Some(bytes)),
            Ok(_) => {}
            Err(e) if is_afc_transport_error(&e) => return Err(e),
            Err(_) => {}
        }
    }

    Ok(None)
}

/// Downloads a single `/DCIM` photo or video into `%TEMP%\idock-preview\` so the user can open it
/// in Windows Photos / Media Player.
pub async fn download_media_to_temp(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    item: &MediaItem,
) -> Result<PathBuf> {
    let cache_dir = std::env::temp_dir().join("idock-preview");
    std::fs::create_dir_all(&cache_dir).map_err(IdockError::Io)?;
    let safe_name = sanitize_remote_name(&item.name).unwrap_or_else(|| "preview.bin".to_string());
    let final_path = cache_dir.join(&safe_name);
    if is_already_exported_locally(&final_path, item.size_bytes) {
        return Ok(final_path);
    }

    let tmp_path = cache_dir.join(format!("{safe_name}.idockpart"));
    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let mut afc = match sess.warm_afc.take() {
        Some(existing) => existing,
        None => sess.link.connect_afc().await?,
    };
    let cancel = AtomicBool::new(false);
    let res = stream_afc_to_local(
        &mut afc,
        &item.remote_path,
        &tmp_path,
        chunk_size,
        &cancel,
        |_| {},
    )
    .await;
    match res {
        Ok(true) => {
            if final_path.exists() {
                let _ = std::fs::remove_file(&final_path);
            }
            std::fs::rename(&tmp_path, &final_path).map_err(IdockError::Io)?;
            sess.warm_afc = Some(afc);
            return_warm_session(sess).await;
            Ok(final_path)
        }
        Ok(false) => {
            let _ = std::fs::remove_file(&tmp_path);
            Err(IdockError::Other("Đã hủy tải xem trước.".into()))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp_path);
            Err(e)
        }
    }
}

async fn read_afc_file_bounded(
    afc: &mut AfcClient,
    remote_path: &str,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let mut fd = afc
        .open(remote_path, AfcFopenMode::RdOnly)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::preview_open".into(),
            message: e.to_string(),
        })?;
    let mut out = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match fd.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if out.len().saturating_add(n) > max_bytes {
                    let _ = fd.close().await;
                    return Err(IdockError::Other(
                        "Tệp quá lớn để xem trước nhanh — bấm \"Mở ngoài\" để xem.".into(),
                    ));
                }
                out.extend_from_slice(&buf[..n]);
            }
            Err(e) => {
                let _ = fd.close().await;
                return Err(IdockError::Protocol {
                    stage: "file_bridge::preview_read".into(),
                    message: e.to_string(),
                });
            }
        }
    }
    let _ = fd.close().await;
    Ok(out)
}

fn collect_upload_plan(
    local: &Path,
    remote_parent: &str,
    dirs_to_create: &mut Vec<String>,
    files: &mut Vec<(PathBuf, String, u64)>,
) -> Result<()> {
    let meta = std::fs::metadata(local).map_err(IdockError::Io)?;
    let raw_name = local
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| IdockError::Other("Tên tệp cục bộ không hợp lệ.".into()))?;
    let Some(remote_target) = join_documents_path(remote_parent, raw_name) else {
        return Ok(());
    };

    if meta.is_file() {
        files.push((local.to_path_buf(), remote_target, meta.len()));
    } else if meta.is_dir() {
        dirs_to_create.push(remote_target.clone());
        let rd = std::fs::read_dir(local).map_err(IdockError::Io)?;
        for entry in rd.flatten() {
            collect_upload_plan(&entry.path(), &remote_target, dirs_to_create, files)?;
        }
    }
    Ok(())
}

async fn stream_afc_to_local<F>(
    afc: &mut AfcClient,
    remote_path: &str,
    local_path: &Path,
    chunk_bytes: usize,
    cancel: &AtomicBool,
    mut on_chunk: F,
) -> Result<bool>
where
    F: FnMut(u64),
{
    let mut remote_fd = afc
        .open(remote_path, AfcFopenMode::RdOnly)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::afc_open_read".into(),
            message: format!("Không mở được tệp trên iPhone ({remote_path}): {e}"),
        })?;

    let mut local_file = tokio::fs::File::create(local_path)
        .await
        .map_err(IdockError::Io)?;

    let mut buf = vec![0u8; chunk_bytes];
    let mut finished = true;
    let mut io_err: Option<IdockError> = None;

    loop {
        if cancel.load(Ordering::Relaxed) {
            finished = false;
            break;
        }
        match remote_fd.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if let Err(e) = local_file.write_all(&buf[..n]).await {
                    io_err = Some(IdockError::Io(e));
                    break;
                }
                on_chunk(n as u64);
            }
            Err(e) => {
                io_err = Some(IdockError::Protocol {
                    stage: "file_bridge::afc_read".into(),
                    message: format!("Lỗi đọc dữ liệu từ iPhone: {e}"),
                });
                break;
            }
        }
    }

    let _ = local_file.flush().await;
    drop(local_file);
    let _ = remote_fd.close().await;

    if let Some(err) = io_err {
        return Err(err);
    }
    Ok(finished)
}

async fn stream_local_to_afc<F>(
    afc: &mut AfcClient,
    local_path: &Path,
    remote_path: &str,
    chunk_bytes: usize,
    cancel: &AtomicBool,
    mut on_chunk: F,
) -> Result<bool>
where
    F: FnMut(u64),
{
    let mut local_file = tokio::fs::File::open(local_path)
        .await
        .map_err(IdockError::Io)?;
    let mut remote_fd =
        afc.open(remote_path, AfcFopenMode::Wr)
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "file_bridge::afc_open_write".into(),
                message: format!("Không tạo được tệp trên iPhone ({remote_path}): {e}"),
            })?;

    let mut buf = vec![0u8; chunk_bytes];
    let mut finished = true;
    let mut io_err: Option<IdockError> = None;

    loop {
        if cancel.load(Ordering::Relaxed) {
            finished = false;
            break;
        }
        match local_file.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if let Err(e) = remote_fd.write_all(&buf[..n]).await {
                    io_err = Some(IdockError::Protocol {
                        stage: "file_bridge::afc_write".into(),
                        message: format!("Lỗi ghi tệp sang iPhone: {e}"),
                    });
                    break;
                }
                on_chunk(n as u64);
            }
            Err(e) => {
                io_err = Some(IdockError::Io(e));
                break;
            }
        }
    }

    let _ = remote_fd.close().await;
    if let Some(err) = io_err {
        return Err(err);
    }
    Ok(finished)
}

#[allow(clippy::too_many_arguments)]
fn make_progress(
    direction: TransferDirection,
    current_file: &str,
    files_done: usize,
    files_total: usize,
    files_skipped: usize,
    bytes_done: u64,
    bytes_total: u64,
    bytes_transferred: u64,
    started: Instant,
) -> TransferProgress {
    let elapsed = started.elapsed().as_secs_f64().max(0.05);
    let speed_mbps = (bytes_transferred as f64 / (1024.0 * 1024.0) / elapsed) as f32;
    TransferProgress {
        direction,
        current_file: current_file.to_string(),
        files_done,
        files_total,
        files_skipped,
        bytes_done,
        bytes_total,
        speed_mbps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_documents_paths_and_prevents_root_escape() {
        assert_eq!(normalize_documents_path(""), "/Documents");
        assert_eq!(normalize_documents_path("/"), "/Documents");
        assert_eq!(normalize_documents_path("/Documents"), "/Documents");
        assert_eq!(
            normalize_documents_path("/Documents/Work/../../secret"),
            "/Documents/secret"
        );
        assert_eq!(
            normalize_documents_path("Work\\Sub\\."),
            "/Documents/Work/Sub"
        );
    }

    #[test]
    fn joins_sanitized_child_names_under_documents() {
        assert_eq!(
            join_documents_path("/Documents/Work", "report.pdf"),
            Some("/Documents/Work/report.pdf".to_string())
        );
        assert_eq!(join_documents_path("/Documents", ".."), None);
    }
}
