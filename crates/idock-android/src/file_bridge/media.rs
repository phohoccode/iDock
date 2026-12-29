use super::paths::{
    android_storage_roots, connect_adb, format_unix_label, is_wifi_serial,
    parse_android_media_scan, parse_df_k_output, resolve_android_dir, sh_single_quote,
    validate_sdcard_path, ANDROID_DEFAULT_IDOCK_DIR,
};
use idock_core::{
    classify_media_kind, is_already_exported_locally, sanitize_remote_name, DeviceStorageInfo,
    FileBridgeOverview, FileBridgeTransport, IdockConfig, IdockError, MediaItem, MediaKind,
    RemoteFileEntry, Result,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, info};

const MAX_PREVIEW_BYTES: usize = 20 * 1024 * 1024;
const MAX_THUMB_BYTES: usize = 14 * 1024 * 1024;
const MAX_WIFI_THUMB_BYTES: usize = 10 * 1024 * 1024;
const WIFI_THUMB_INTER_ITEM_DELAY: Duration = Duration::from_millis(35);

/// Loads Android storage capacity, `/sdcard/DCIM` + `/sdcard/Pictures` + `/sdcard/Movies` media
/// items, and shared storage roots over pure-Rust ADB.
pub async fn load_android_file_bridge_overview(
    config: &IdockConfig,
    serial: &str,
) -> Result<FileBridgeOverview> {
    let adb = connect_adb(config).await?;
    let is_wifi = is_wifi_serial(serial);

    let (model_res, df_res, media_res) = tokio::join!(
        adb.shell(serial, "getprop ro.product.model"),
        adb.shell(serial, "df -k /sdcard"),
        adb.shell_with_timeout(
            serial,
            "find /sdcard/DCIM /sdcard/Pictures /sdcard/Movies -maxdepth 4 -type f ! -path '*/.*' -exec stat -c '%Y|%s|%n' {} + 2>/dev/null",
            Duration::from_secs(15),
        ),
    );

    let device_name = model_res
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Android".to_string());
    let (total_bytes, free_bytes) = df_res
        .ok()
        .map(|raw| parse_df_k_output(&raw))
        .unwrap_or((0, 0));

    let media = match media_res {
        Ok(raw) => parse_android_media_scan(&raw),
        Err(e) => {
            debug!("Android media scan warning on {serial}: {e}");
            Vec::new()
        }
    };

    let transport = if is_wifi {
        FileBridgeTransport::Wifi
    } else {
        FileBridgeTransport::Usb
    };
    let transport_detail_vi = if is_wifi {
        "ADB Wi-Fi tốc độ cao".to_string()
    } else {
        "ADB USB tốc độ cao".to_string()
    };

    info!(
        "Loaded Android File Bridge overview for {} ({}): {} media items, {}/{} bytes free",
        device_name,
        serial,
        media.len(),
        free_bytes,
        total_bytes
    );

    Ok(FileBridgeOverview {
        storage: DeviceStorageInfo {
            total_bytes,
            free_bytes,
            transport,
            transport_detail_vi,
            device_name,
        },
        media,
        apps: android_storage_roots(),
    })
}

/// Lists files and subdirectories inside an Android `/sdcard` directory via pure-Rust ADB `sync:LIST`.
pub async fn list_android_documents(
    config: &IdockConfig,
    serial: &str,
    root_id: &str,
    rel_dir: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let adb = connect_adb(config).await?;
    let target_dir = resolve_android_dir(root_id, rel_dir)?;

    // Ensure default iDock folder exists on first visit so users see an immediately ready drop folder.
    if target_dir == ANDROID_DEFAULT_IDOCK_DIR {
        let _ = adb
            .shell(
                serial,
                &format!("mkdir -p {}", sh_single_quote(&target_dir)),
            )
            .await;
    }

    let entries = adb.sync_list(serial, &target_dir).await?;
    let mut out: Vec<RemoteFileEntry> = entries
        .into_iter()
        .filter(|e| !e.name.starts_with('.'))
        .map(|e| {
            let is_dir = e.is_dir();
            let full_path = format!("{}/{}", target_dir.trim_end_matches('/'), e.name);
            let mtime = e.mtime as i64;
            RemoteFileEntry {
                path: full_path,
                name: e.name,
                is_dir,
                size_bytes: e.size as u64,
                modified_unix: mtime,
                modified_label: format_unix_label(mtime),
            }
        })
        .collect();

    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

/// Creates a new subdirectory under an Android `/sdcard` parent directory.
pub async fn create_android_folder(
    config: &IdockConfig,
    serial: &str,
    root_id: &str,
    parent_dir: &str,
    folder_name: &str,
) -> Result<String> {
    let clean = sanitize_remote_name(folder_name)
        .ok_or_else(|| IdockError::Other("Tên thư mục không hợp lệ".into()))?;
    let adb = connect_adb(config).await?;
    let parent = resolve_android_dir(root_id, parent_dir)?;
    let full = validate_sdcard_path(&format!("{}/{clean}", parent.trim_end_matches('/')), false)?;
    adb.shell(serial, &format!("mkdir -p {}", sh_single_quote(&full)))
        .await?;
    Ok(full)
}

/// Deletes a file or directory safely inside `/sdcard` (strictly refuses `/sdcard` root or paths outside).
pub async fn delete_android_entry(
    config: &IdockConfig,
    serial: &str,
    _root_id: &str,
    remote_path: &str,
    is_dir: bool,
) -> Result<()> {
    let adb = connect_adb(config).await?;
    let validated = validate_sdcard_path(remote_path, false)?;
    // Never allow deleting top-level system media roots (`/sdcard/DCIM`, `/sdcard/Download`, etc.)
    if matches!(
        validated.as_str(),
        "/sdcard/DCIM"
            | "/sdcard/Download"
            | "/sdcard/Documents"
            | "/sdcard/Pictures"
            | "/sdcard/Movies"
    ) {
        return Err(IdockError::Other(
            "Không cho phép xóa thư mục hệ thống gốc trên Android".into(),
        ));
    }
    let flag = if is_dir { "-rf" } else { "-f" };
    adb.shell(
        serial,
        &format!("rm {flag} {}", sh_single_quote(&validated)),
    )
    .await?;
    Ok(())
}

/// Fetches bounded preview bytes for an Android photo (`<= 20 MiB`).
pub async fn fetch_android_media_preview_bytes(
    config: &IdockConfig,
    serial: &str,
    remote_path: &str,
) -> Result<Vec<u8>> {
    let validated = validate_sdcard_path(remote_path, false)?;
    let name = validated.rsplit('/').next().unwrap_or("");
    if classify_media_kind(name) == Some(MediaKind::Video) {
        return Err(IdockError::Other(
            "Xem trước video trực tiếp chưa hỗ trợ trên Android — bấm 'Mở ngoài' để phát bằng Windows."
                .into(),
        ));
    }
    let adb = connect_adb(config).await?;
    let never_cancel = AtomicBool::new(false);
    adb.sync_recv_bounded(serial, &validated, MAX_PREVIEW_BYTES, &never_cancel)
        .await
}

/// Lazily fetches thumbnail bytes for visible Android gallery tiles via bounded `sync:RECV`.
/// Photos (`<= 14 MiB` USB / `<= 10 MiB` Wi-Fi) are streamed directly into the parallel
/// decode/disk-cache pipeline; over Wi-Fi a short inter-item yield keeps ADB TCP bandwidth
/// responsive for concurrent screen mirroring. Videos yield `None` immediately.
pub async fn fetch_android_media_thumbnails_batch<F>(
    config: &IdockConfig,
    serial: &str,
    remote_paths: &[String],
    cancel: Arc<AtomicBool>,
    on_thumb: F,
) -> Result<()>
where
    F: Fn(String, Option<Vec<u8>>) + Send + Sync + 'static,
{
    let adb = connect_adb(config).await?;
    let is_wifi = is_wifi_serial(serial);
    let max_bytes = if is_wifi {
        MAX_WIFI_THUMB_BYTES
    } else {
        MAX_THUMB_BYTES
    };
    for (idx, path) in remote_paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        if classify_media_kind(name) != Some(MediaKind::Photo) {
            on_thumb(path.clone(), None);
            continue;
        }
        let Ok(validated) = validate_sdcard_path(path, false) else {
            on_thumb(path.clone(), None);
            continue;
        };
        let bytes_opt = adb
            .sync_recv_bounded(serial, &validated, max_bytes, &cancel)
            .await
            .ok();
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        on_thumb(path.clone(), bytes_opt);
        if is_wifi && idx + 1 < remote_paths.len() && !cancel.load(Ordering::Relaxed) {
            tokio::time::sleep(WIFI_THUMB_INTER_ITEM_DELAY).await;
        }
    }
    Ok(())
}

/// Downloads a single Android media item to `%TEMP%\idock-preview` so Windows Photos/Media Player can open it.
pub async fn download_android_media_to_temp(
    config: &IdockConfig,
    serial: &str,
    item: &MediaItem,
) -> Result<PathBuf> {
    let adb = connect_adb(config).await?;
    let remote = validate_sdcard_path(&item.remote_path, false)?;
    let temp_dir = std::env::temp_dir().join("idock-preview");
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| IdockError::Other(format!("Không tạo được thư mục tạm: {e}")))?;
    let clean_name = sanitize_remote_name(&item.name).unwrap_or_else(|| "android_media".into());
    let dest = temp_dir.join(clean_name);
    if is_already_exported_locally(&dest, item.size_bytes) {
        return Ok(dest);
    }
    let mut file = tokio::fs::File::create(&dest)
        .await
        .map_err(|e| IdockError::Other(format!("Không tạo được tệp xem trước: {e}")))?;
    let never_cancel = AtomicBool::new(false);
    adb.sync_recv_to_writer(serial, &remote, &mut file, &never_cancel, |_| {})
        .await?;
    Ok(dest)
}
