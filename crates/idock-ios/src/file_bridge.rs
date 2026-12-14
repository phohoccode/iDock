//! Native iOS File & Media Bridge (`AFC` + `House Arrest` + `installation_proxy`).
//!
//! Works over both USB (`usbmuxd`) and Wi-Fi (CoreDevice RSD tunnel) on non-jailbroken iPhones:
//! - **Photos & Videos (`/DCIM`, read-only):** Flattens Apple's `100APPLE`/`101APPLE` folders,
//!   sorts newest-first, exports 100% original files in 256 KiB chunks with live throughput and
//!   smart duplicate skipping (no quality loss, no database risk).
//! - **App File Sharing (`House Arrest` `/Documents`, full 2-way):** Lists all apps with
//!   `UIFileSharingEnabled`, browses subdirectories, uploads files/folders (including drag-and-drop),
//!   downloads to Windows, creates folders, and deletes entries strictly under `/Documents`.

use crate::inspect::make_usbmuxd_provider;
use crate::usbmuxd::UsbmuxdClient;
use crate::wireless::{open_wireless_rsd_tunnel, WirelessRsdTunnel};
use idevice::provider::{IdeviceProvider, UsbmuxdProvider};
use idevice::services::afc::opcode::AfcFopenMode;
use idevice::services::afc::AfcClient;
use idevice::services::house_arrest::HouseArrestClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idevice::services::lockdown::LockdownClient;
use idevice::{IdeviceService, RsdService};
use idock_core::{
    classify_media_kind, is_already_exported_locally, sanitize_remote_name, ConnectionType,
    DeviceStorageInfo, FileBridgeOverview, FileBridgeTransport, IdockError, MediaItem,
    RemoteFileEntry, Result, ShareableApp, TransferDirection, TransferProgress, TransferSummary,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{debug, info, warn};

const TRANSFER_CHUNK_BYTES: usize = 256 * 1024;
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(120);

enum BridgeLink {
    Usb {
        provider: Arc<UsbmuxdProvider>,
        device_name: String,
    },
    Wifi {
        tunnel: Box<WirelessRsdTunnel>,
    },
}

impl BridgeLink {
    fn transport(&self) -> FileBridgeTransport {
        match self {
            Self::Usb { .. } => FileBridgeTransport::Usb,
            Self::Wifi { .. } => FileBridgeTransport::Wifi,
        }
    }

    fn device_name(&self) -> &str {
        match self {
            Self::Usb { device_name, .. } => device_name,
            Self::Wifi { tunnel } => &tunnel.device_name,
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
            Self::Wifi { tunnel } => AfcClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::afc_wifi".into(),
                    message: format!("Không mở được kênh ảnh/tệp Wi-Fi: {e}"),
                }),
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
            Self::Wifi { tunnel } => {
                HouseArrestClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::house_arrest_wifi".into(),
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
            Self::Wifi { tunnel } => {
                InstallationProxyClient::connect_rsd(&mut tunnel.adapter, &mut tunnel.rsd)
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "file_bridge::install_proxy_wifi".into(),
                        message: e.to_string(),
                    })
            }
        }
    }
}

/// Connects to the best available iPhone transport for file operations:
/// 1. USB via `usbmuxd` (fastest, works even without Developer Mode),
/// 2. Wi-Fi via encrypted CoreDevice RSD tunnel (works wirelessly when paired).
async fn open_best_bridge_link(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
) -> Result<BridgeLink> {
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

    match open_wireless_rsd_tunnel(None, target_udid).await {
        Ok(tunnel) => Ok(BridgeLink::Wifi {
            tunnel: Box::new(tunnel),
        }),
        Err(e) => Err(IdockError::DeviceNotFound(format!(
            "Chưa tìm thấy iPhone để truyền tệp. Hãy cắm cáp USB (bấm Tin cậy) hoặc đảm bảo iPhone đã ghép Wi-Fi và đang mở màn hình. ({e})"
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

/// Loads device storage info, flattened newest-first `/DCIM` photos & videos, and all apps
/// supporting native iOS File Sharing (`UIFileSharingEnabled`).
pub async fn load_file_bridge_overview(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
) -> Result<FileBridgeOverview> {
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let transport = link.transport();
    let device_name = link.device_name().to_string();

    let mut afc = link.connect_afc().await?;
    let (total_bytes, free_bytes) = match afc.get_device_info().await {
        Ok(info) => (info.total_bytes as u64, info.free_bytes as u64),
        Err(e) => {
            warn!("AFC get_device_info failed: {e}");
            (0, 0)
        }
    };

    let media = scan_dcim_media(&mut afc).await;
    drop(afc);

    let apps = match link.connect_installation_proxy().await {
        Ok(mut proxy) => list_file_sharing_apps(&mut proxy).await,
        Err(e) => {
            warn!("installation_proxy unavailable for app list: {e}");
            Vec::new()
        }
    };

    info!(
        "File Bridge overview loaded via {}: {} media items, {} shareable apps",
        transport.label_vi(),
        media.len(),
        apps.len()
    );

    Ok(FileBridgeOverview {
        storage: DeviceStorageInfo {
            total_bytes,
            free_bytes,
            transport,
            device_name,
        },
        media,
        apps,
    })
}

async fn scan_dcim_media(afc: &mut AfcClient) -> Vec<MediaItem> {
    let mut items = Vec::new();
    let Ok(top_dirs) = afc.list_dir("/DCIM").await else {
        return items;
    };

    for dir_name in top_dirs {
        if dir_name == "." || dir_name == ".." || dir_name.starts_with('.') {
            continue;
        }
        let subdir = format!("/DCIM/{dir_name}");
        let Ok(entries) = afc.list_dir(&subdir).await else {
            continue;
        };
        for name in entries {
            if name == "." || name == ".." {
                continue;
            }
            let Some(kind) = classify_media_kind(&name) else {
                continue;
            };
            let full_path = format!("{subdir}/{name}");
            let Ok(info) = afc.get_file_info(&full_path).await else {
                continue;
            };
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
        }
    }

    // Sort newest first, tie-break by filename descending so burst shots stay ordered cleanly
    items.sort_by(|a, b| {
        b.modified_unix
            .cmp(&a.modified_unix)
            .then_with(|| b.name.cmp(&a.name))
    });
    items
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

/// Lists all files & folders inside an app's `/Documents` (or nested subdirectory).
pub async fn list_app_documents(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    bundle_id: &str,
    rel_dir: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_house_arrest(bundle_id).await?;
    let dir_path = normalize_documents_path(rel_dir);

    let names = afc
        .list_dir(&dir_path)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::list_dir".into(),
            message: format!("Không đọc được thư mục {dir_path}: {e}"),
        })?;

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

    // Folders first (A-Z), then files newest-first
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
    bundle_id: &str,
    parent_dir: &str,
    folder_name: &str,
) -> Result<String> {
    let target = join_documents_path(parent_dir, folder_name).ok_or_else(|| {
        IdockError::Other(
            "Tên thư mục không hợp lệ (không được để trống hoặc chứa ký tự đặc biệt).".into(),
        )
    })?;
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_house_arrest(bundle_id).await?;
    afc.mk_dir(&target)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "file_bridge::mk_dir".into(),
            message: format!("Không tạo được thư mục mới: {e}"),
        })?;
    Ok(target)
}

/// Deletes a file or directory strictly inside an app's `/Documents/...` container.
pub async fn delete_app_entry(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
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
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_house_arrest(bundle_id).await?;
    let res = if is_dir {
        afc.remove_all(&clean).await
    } else {
        afc.remove(&clean).await
    };
    res.map_err(|e| IdockError::Protocol {
        stage: "file_bridge::delete".into(),
        message: format!("Không xóa được mục đã chọn: {e}"),
    })
}

/// Exports selected (or all new) original photos & videos from iPhone `/DCIM` to `dest_dir`.
/// Uses atomic `.idockpart` temporary files so cancelled downloads never leave corrupt media.
#[allow(clippy::too_many_arguments)]
pub async fn export_dcim_media<F>(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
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
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_afc().await?;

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

    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_house_arrest(bundle_id).await?;

    let final_path = dest_dir.join(&file_name);
    let tmp_path = dest_dir.join(format!("{file_name}.idockpart"));
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut bytes_done = 0u64;

    let res = stream_afc_to_local(&mut afc, &clean_remote, &tmp_path, &cancel, |chunk| {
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
    })
    .await;

    let cancelled = match res {
        Ok(true) => {
            if final_path.exists() {
                let _ = std::fs::remove_file(&final_path);
            }
            std::fs::rename(&tmp_path, &final_path).map_err(IdockError::Io)?;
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

    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_house_arrest(bundle_id).await?;

    // Ensure the target subfolder chain exists (e.g. /Documents/iDock) even if deleted earlier on iPhone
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

        let completed = stream_local_to_afc(&mut afc, local_path, remote_path, &cancel, |chunk| {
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
        })
        .await?;

        if !completed {
            let _ = afc.remove(remote_path).await;
            cancelled = true;
            break;
        }
        files_done += 1;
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

/// Fetches a lightweight preview image (JPEG/PNG bytes) for an iPhone `/DCIM` photo or video.
///
/// Strategy (fast & works for HEIC + MOV/MP4 without downloading 50 MB videos!):
/// 1. Check Apple's pre-generated JPEG thumbnails at `/PhotoData/Thumbnails/V2{remote_path}`
///    (preferring medium-size preview like `5005.JPG` / `5003.JPG` / largest `.JPG`).
/// 2. Fall back to reading `.jpg` / `.jpeg` / `.png` directly when `<= 12 MiB`.
pub async fn fetch_media_preview_bytes(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    remote_path: &str,
) -> Result<Vec<u8>> {
    const MAX_PREVIEW_BYTES: usize = 12 * 1024 * 1024;
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_afc().await?;

    // 1. Try iOS pre-generated JPEG thumbnail directory: `/PhotoData/Thumbnails/V2/DCIM/100APPLE/IMG_xxxx.HEIC/`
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
                if info.st_ifmt == "S_IFREG" && info.size > 0 && info.size <= 2 * 1024 * 1024 {
                    if best.as_ref().map(|(_, sz)| info.size > *sz).unwrap_or(true) {
                        best = Some((full, info.size));
                    }
                }
            }
        }
        if let Some((thumb_path, _)) = best {
            if let Ok(bytes) = read_afc_file_bounded(&mut afc, &thumb_path, 2 * 1024 * 1024).await {
                if !bytes.is_empty() {
                    return Ok(bytes);
                }
            }
        }
    }

    // 2. Fallback: read JPEG/PNG directly from `/DCIM`
    let lower = remote_path.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".png") {
        let bytes = read_afc_file_bounded(&mut afc, remote_path, MAX_PREVIEW_BYTES).await?;
        if !bytes.is_empty() {
            return Ok(bytes);
        }
    }

    Err(IdockError::Other(
        "Chưa có ảnh xem trước sẵn trên iPhone cho tệp này — bấm \"Mở ngoài\" để xem trực tiếp bằng ứng dụng Windows."
            .into(),
    ))
}

/// Downloads a single `/DCIM` photo or video into a temp preview cache (`%TEMP%\idock-preview\`)
/// so the user can view full-resolution HEIC or play MOV/MP4 directly in Windows Photos/Player.
pub async fn download_media_to_temp(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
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
    let mut link = open_best_bridge_link(usbmuxd_addr, target_udid).await?;
    let mut afc = link.connect_afc().await?;
    let cancel = AtomicBool::new(false);
    let res = stream_afc_to_local(&mut afc, &item.remote_path, &tmp_path, &cancel, |_| {}).await;
    match res {
        Ok(true) => {
            if final_path.exists() {
                let _ = std::fs::remove_file(&final_path);
            }
            std::fs::rename(&tmp_path, &final_path).map_err(IdockError::Io)?;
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

/// Streams a remote AFC file to a local Windows file in 256 KiB chunks.
/// Returns `Ok(true)` if finished, `Ok(false)` if cancelled cleanly.
async fn stream_afc_to_local<F>(
    afc: &mut AfcClient,
    remote_path: &str,
    local_path: &Path,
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

    let mut buf = vec![0u8; TRANSFER_CHUNK_BYTES];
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

/// Streams a local Windows file to a remote AFC file in 256 KiB chunks.
/// Returns `Ok(true)` if finished, `Ok(false)` if cancelled cleanly.
async fn stream_local_to_afc<F>(
    afc: &mut AfcClient,
    local_path: &Path,
    remote_path: &str,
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

    let mut buf = vec![0u8; TRANSFER_CHUNK_BYTES];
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
