use super::cache::{acquire_warm_session, return_warm_session, ParallelAfcProvider};
use idevice::services::afc::AfcClient;
use idevice::services::installation_proxy::InstallationProxyClient;
use idock_core::{
    classify_media_kind, DeviceStorageInfo, FileBridgeOverview, FileBridgeTransportMode, MediaItem,
    Result, ShareableApp,
};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tracing::{info, warn};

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

    // Phase 2: Fan out the upfront `get_file_info` batch across up to 4 parallel AFC workers.
    // Any batch whose worker failed to connect is returned as `Err(chunk)` and recovered on `afc`
    // so we NEVER silently lose 25% of photos!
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
            let Ok(_permit) = permit_sem.acquire_owned().await else {
                return Err(chunk);
            };
            let Ok(mut worker_afc) = prov.connect_afc().await else {
                return Err(chunk);
            };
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
            Ok(out)
        });
    }

    let mut all_items = Vec::with_capacity(stat_limit + lazy_tail.len());
    let mut failed_batches = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(Ok(mut chunk)) => all_items.append(&mut chunk),
            Ok(Err(chunk)) => failed_batches.push(chunk),
            Err(_) => {}
        }
    }
    for chunk in failed_batches {
        for (full_path, name, kind) in chunk {
            let Ok(info) = afc.get_file_info(&full_path).await else {
                continue;
            };
            if info.st_ifmt != "S_IFREG" {
                continue;
            }
            let modified_unix = info.modified.and_utc().timestamp();
            let modified_label = info.modified.format("%d/%m/%Y %H:%M").to_string();
            all_items.push(MediaItem {
                remote_path: full_path,
                name,
                size_bytes: info.size as u64,
                modified_unix,
                modified_label,
                kind,
            });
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
