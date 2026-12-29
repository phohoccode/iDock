//! Native Android File & Media Bridge over pure-Rust ADB (`sync:LIST`, `sync:RECV`, `sync:SEND`).
//!
//! Features:
//! - Storage summary (`df -k /sdcard`) + USB/Wi-Fi transport detection
//! - Fast single-call `/sdcard/DCIM` + `/sdcard/Pictures` media scan for Photos & Videos grid
//! - Direct thumbnail & inline preview fetching via bounded ADB `sync:RECV`
//! - Two-way file browsing, upload (with recursive folder support + Android MediaScanner broadcast),
//!   download, folder creation, and safe path-validated deletion under `/sdcard/`.

use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use chrono::{Local, TimeZone};
use idock_core::{
    classify_media_kind, is_already_exported_locally, sanitize_remote_name, DeviceStorageInfo,
    FileBridgeOverview, FileBridgeTransport, IdockConfig, IdockError, MediaItem, MediaKind,
    RemoteFileEntry, Result, ShareableApp, TransferDirection, TransferProgress, TransferSummary,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{debug, info};

pub const ANDROID_ROOT_IDOCK: &str = "android:idock";
pub const ANDROID_ROOT_DOWNLOAD: &str = "android:download";
pub const ANDROID_ROOT_DOCUMENTS: &str = "android:documents";
pub const ANDROID_ROOT_DCIM: &str = "android:dcim";
pub const ANDROID_ROOT_SDCARD: &str = "android:sdcard";

pub const ANDROID_DEFAULT_IDOCK_DIR: &str = "/sdcard/Download/iDock";

const MAX_PREVIEW_BYTES: usize = 20 * 1024 * 1024;
const MAX_THUMB_BYTES: usize = 14 * 1024 * 1024;
const MAX_WIFI_THUMB_BYTES: usize = 10 * 1024 * 1024;
const WIFI_THUMB_INTER_ITEM_DELAY: Duration = Duration::from_millis(35);
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(120);

/// Returns the standard Android shared-storage locations exposed in the `Tệp tin` tab.
pub fn android_storage_roots() -> Vec<ShareableApp> {
    vec![
        ShareableApp {
            bundle_id: ANDROID_ROOT_IDOCK.to_string(),
            display_name: "iDock".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DOWNLOAD.to_string(),
            display_name: "Download".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DOCUMENTS.to_string(),
            display_name: "Documents".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DCIM.to_string(),
            display_name: "DCIM".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_SDCARD.to_string(),
            display_name: "Bộ nhớ trong".to_string(),
        },
    ]
}

/// Maps a virtual root identifier (`android:idock`, `android:download`, ...) to its base `/sdcard` path.
pub fn android_root_base_dir(root_id: &str) -> &'static str {
    match root_id {
        ANDROID_ROOT_IDOCK => ANDROID_DEFAULT_IDOCK_DIR,
        ANDROID_ROOT_DOWNLOAD => "/sdcard/Download",
        ANDROID_ROOT_DOCUMENTS => "/sdcard/Documents",
        ANDROID_ROOT_DCIM => "/sdcard/DCIM",
        ANDROID_ROOT_SDCARD => "/sdcard",
        _ => ANDROID_DEFAULT_IDOCK_DIR,
    }
}

/// Resolves a UI directory path (including legacy iOS-style `/Documents/iDock` defaults) into a
/// validated canonical Android path strictly within `/sdcard`.
pub fn resolve_android_dir(root_id: &str, rel_dir: &str) -> Result<String> {
    let trimmed = rel_dir.trim();
    let candidate = if trimmed.is_empty()
        || trimmed == "/Documents"
        || trimmed == "/Documents/iDock"
        || trimmed == "/"
    {
        android_root_base_dir(root_id).to_string()
    } else if let Some(sub) = trimmed.strip_prefix("/Documents/iDock/") {
        format!("{ANDROID_DEFAULT_IDOCK_DIR}/{sub}")
    } else if let Some(sub) = trimmed.strip_prefix("/Documents/") {
        format!("{}/{sub}", android_root_base_dir(root_id))
    } else if trimmed == "/sdcard" || trimmed.starts_with("/sdcard/") {
        trimmed.to_string()
    } else {
        format!(
            "{}/{}",
            android_root_base_dir(root_id).trim_end_matches('/'),
            trimmed.trim_start_matches('/')
        )
    };
    validate_sdcard_path(&candidate, true)
}

/// Validates and normalizes an Android path, guaranteeing it stays strictly inside `/sdcard`
/// with zero `..` traversal or NUL bytes.
pub fn validate_sdcard_path(raw: &str, allow_root: bool) -> Result<String> {
    if raw.contains('\0') {
        return Err(IdockError::Other("Invalid NUL byte in Android path".into()));
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                return Err(IdockError::Other(
                    "Path traversal ('..') is not allowed on Android storage".into(),
                ));
            }
            other => parts.push(other),
        }
    }
    if parts.first().copied() != Some("sdcard") {
        return Err(IdockError::Other(format!(
            "Android file operations are restricted to /sdcard (got '{raw}')"
        )));
    }
    if !allow_root && parts.len() < 2 {
        return Err(IdockError::Other(
            "Cannot modify or delete /sdcard root directly".into(),
        ));
    }
    Ok(format!("/{}", parts.join("/")))
}

/// Safely single-quote escapes an argument for Android `/system/bin/sh`.
pub fn sh_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

fn format_unix_label(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_default()
}

fn is_wifi_serial(serial: &str) -> bool {
    serial.contains(':') || serial.contains("_adb-tls-connect")
}

/// Parses Android `df -k /sdcard` output into `(total_bytes, free_bytes)`.
pub fn parse_df_k_output(raw: &str) -> (u64, u64) {
    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        // Toybox/Busybox `df -k`: Filesystem 1K-blocks Used Available Use% Mounted
        if cols.len() >= 4 {
            if let (Ok(total_kb), Ok(avail_kb)) = (cols[1].parse::<u64>(), cols[3].parse::<u64>()) {
                return (total_kb.saturating_mul(1024), avail_kb.saturating_mul(1024));
            }
        }
        // Wrapped line case where filesystem name was printed on previous line
        if cols.len() >= 3 {
            if let (Ok(total_kb), Ok(avail_kb)) = (cols[0].parse::<u64>(), cols[2].parse::<u64>()) {
                return (total_kb.saturating_mul(1024), avail_kb.saturating_mul(1024));
            }
        }
    }
    (0, 0)
}

/// Parses `stat -c '%Y|%s|%n'` lines emitted by the Android `/sdcard/DCIM` + `/sdcard/Pictures` scan.
pub fn parse_android_media_scan(raw: &str) -> Vec<MediaItem> {
    let mut items = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.splitn(3, '|');
        let (Some(mtime_s), Some(size_s), Some(path_s)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let remote_path = path_s.trim();
        if !remote_path.starts_with("/sdcard/") || remote_path.contains("/.") {
            continue;
        }
        let name = remote_path.rsplit('/').next().unwrap_or(remote_path);
        let Some(kind) = classify_media_kind(name) else {
            continue;
        };
        let modified_unix = mtime_s.trim().parse::<i64>().unwrap_or(0);
        let size_bytes = size_s.trim().parse::<u64>().unwrap_or(0);
        items.push(MediaItem {
            remote_path: remote_path.to_string(),
            name: name.to_string(),
            size_bytes,
            modified_unix,
            modified_label: format_unix_label(modified_unix),
            kind,
        });
    }
    items.sort_by(|a, b| {
        b.modified_unix
            .cmp(&a.modified_unix)
            .then_with(|| b.name.cmp(&a.name))
    });
    items
}

async fn connect_adb(config: &IdockConfig) -> Result<AdbClient> {
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    if !adb.ensure_server_if_installed().await? {
        return Err(IdockError::Other(
            "Không tìm thấy ADB (Android Platform Tools). Cài ADB hoặc chạy `idock doctor --fix`."
                .into(),
        ));
    }
    Ok(adb)
}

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

/// Exports selected Android photos & videos from `/sdcard/DCIM` / `/sdcard/Pictures` to `dest_dir`.
#[allow(clippy::too_many_arguments)]
pub async fn export_android_dcim_media<F>(
    config: &IdockConfig,
    serial: &str,
    items: &[MediaItem],
    dest_dir: &Path,
    skip_existing: bool,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<TransferSummary>
where
    F: Fn(TransferProgress) + Send + Sync + 'static,
{
    let adb = connect_adb(config).await?;
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| IdockError::Other(format!("Không tạo được thư mục đích: {e}")))?;

    let files_total = items.len();
    let bytes_total: u64 = items.iter().map(|i| i.size_bytes).sum();
    let mut files_transferred = 0usize;
    let mut files_skipped = 0usize;
    let mut bytes_done = 0u64;
    let mut cancelled = false;
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;

    for (idx, item) in items.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let clean_name = sanitize_remote_name(&item.name).unwrap_or_else(|| format!("media_{idx}"));
        let dest_path = dest_dir.join(&clean_name);
        if skip_existing && is_already_exported_locally(&dest_path, item.size_bytes) {
            files_skipped += 1;
            bytes_done = bytes_done.saturating_add(item.size_bytes);
            continue;
        }
        let remote = validate_sdcard_path(&item.remote_path, false)?;
        let part_path = dest_dir.join(format!(".{clean_name}.idock.part"));
        let mut file = tokio::fs::File::create(&part_path)
            .await
            .map_err(|e| IdockError::Other(format!("Không tạo được tệp tạm: {e}")))?;

        let cur_name = item.name.clone();
        let recv_res = adb
            .sync_recv_to_writer(serial, &remote, &mut file, &cancel, |chunk| {
                bytes_done = bytes_done.saturating_add(chunk);
                if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                    last_emit = Instant::now();
                    let elapsed = started.elapsed().as_secs_f64().max(0.05);
                    let speed_mbps = (bytes_done as f64 / (1024.0 * 1024.0) / elapsed) as f32;
                    on_progress(TransferProgress {
                        direction: TransferDirection::Download,
                        current_file: cur_name.clone(),
                        files_done: files_transferred + files_skipped,
                        files_total,
                        files_skipped,
                        bytes_done,
                        bytes_total,
                        speed_mbps,
                    });
                }
            })
            .await;

        drop(file);
        match recv_res {
            Ok(_) => {
                let _ = tokio::fs::rename(&part_path, &dest_path).await;
                files_transferred += 1;
            }
            Err(e) => {
                let _ = tokio::fs::remove_file(&part_path).await;
                if cancel.load(Ordering::Relaxed) || e.to_string().contains("transfer_cancelled") {
                    cancelled = true;
                    break;
                }
                return Err(e);
            }
        }
    }

    Ok(TransferSummary {
        direction: TransferDirection::Download,
        files_transferred,
        files_skipped,
        bytes_transferred: bytes_done,
        destination_label: dest_dir.display().to_string(),
        destination_dir: Some(dest_dir.to_path_buf()),
        cancelled,
    })
}

/// Downloads a single file from Android `/sdcard` to `dest_dir` via pure-Rust ADB `sync:RECV`.
#[allow(clippy::too_many_arguments)]
pub async fn download_android_file<F>(
    config: &IdockConfig,
    serial: &str,
    _root_id: &str,
    remote_path: &str,
    size_bytes: u64,
    dest_dir: &Path,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<TransferSummary>
where
    F: Fn(TransferProgress) + Send + Sync + 'static,
{
    let adb = connect_adb(config).await?;
    let remote = validate_sdcard_path(remote_path, false)?;
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| IdockError::Other(format!("Không tạo được thư mục đích: {e}")))?;

    let raw_name = remote.rsplit('/').next().unwrap_or("file");
    let clean_name = sanitize_remote_name(raw_name).unwrap_or_else(|| "file".to_string());
    let dest_path = dest_dir.join(&clean_name);
    let part_path = dest_dir.join(format!(".{clean_name}.idock.part"));
    let mut file = tokio::fs::File::create(&part_path)
        .await
        .map_err(|e| IdockError::Other(format!("Không tạo được tệp tạm: {e}")))?;

    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut bytes_done = 0u64;
    let cur_name = clean_name.clone();

    let recv_res = adb
        .sync_recv_to_writer(serial, &remote, &mut file, &cancel, |chunk| {
            bytes_done = bytes_done.saturating_add(chunk);
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                let elapsed = started.elapsed().as_secs_f64().max(0.05);
                let speed_mbps = (bytes_done as f64 / (1024.0 * 1024.0) / elapsed) as f32;
                on_progress(TransferProgress {
                    direction: TransferDirection::Download,
                    current_file: cur_name.clone(),
                    files_done: 0,
                    files_total: 1,
                    files_skipped: 0,
                    bytes_done,
                    bytes_total: size_bytes,
                    speed_mbps,
                });
            }
        })
        .await;

    drop(file);
    match recv_res {
        Ok(total) => {
            tokio::fs::rename(&part_path, &dest_path)
                .await
                .map_err(|e| IdockError::Other(format!("Không lưu được tệp: {e}")))?;
            Ok(TransferSummary {
                direction: TransferDirection::Download,
                files_transferred: 1,
                files_skipped: 0,
                bytes_transferred: total,
                destination_label: dest_dir.display().to_string(),
                destination_dir: Some(dest_dir.to_path_buf()),
                cancelled: false,
            })
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&part_path).await;
            if cancel.load(Ordering::Relaxed) || e.to_string().contains("transfer_cancelled") {
                Ok(TransferSummary {
                    direction: TransferDirection::Download,
                    files_transferred: 0,
                    files_skipped: 0,
                    bytes_transferred: bytes_done,
                    destination_label: dest_dir.display().to_string(),
                    destination_dir: Some(dest_dir.to_path_buf()),
                    cancelled: true,
                })
            } else {
                Err(e)
            }
        }
    }
}

fn collect_local_upload_items(
    local_paths: &[PathBuf],
    remote_base: &str,
) -> Vec<(PathBuf, String, u64)> {
    fn walk(src: &Path, remote_parent: &str, out: &mut Vec<(PathBuf, String, u64)>) {
        let Some(raw_name) = src.file_name().and_then(|n| n.to_str()) else {
            return;
        };
        let Some(clean_name) = sanitize_remote_name(raw_name) else {
            return;
        };
        let remote_target = format!("{}/{clean_name}", remote_parent.trim_end_matches('/'));
        if src.is_dir() {
            if let Ok(rd) = std::fs::read_dir(src) {
                for entry in rd.flatten() {
                    walk(&entry.path(), &remote_target, out);
                }
            }
        } else if let Ok(meta) = std::fs::metadata(src) {
            if meta.is_file() {
                out.push((src.to_path_buf(), remote_target, meta.len()));
            }
        }
    }

    let mut out = Vec::new();
    for p in local_paths {
        walk(p, remote_base, &mut out);
    }
    out
}

/// Uploads files (and folders recursively) from Windows to an Android `/sdcard` directory via
/// pure-Rust ADB `sync:SEND` and notifies Android MediaScanner so files appear immediately.
#[allow(clippy::too_many_arguments)]
pub async fn upload_files_to_android<F>(
    config: &IdockConfig,
    serial: &str,
    root_id: &str,
    _app_display_name: &str,
    remote_dir: &str,
    local_paths: &[PathBuf],
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<TransferSummary>
where
    F: Fn(TransferProgress) + Send + Sync + 'static,
{
    let adb = connect_adb(config).await?;
    let target_dir = resolve_android_dir(root_id, remote_dir)?;
    let _ = adb
        .shell(
            serial,
            &format!("mkdir -p {}", sh_single_quote(&target_dir)),
        )
        .await;

    let work = collect_local_upload_items(local_paths, &target_dir);
    let files_total = work.len();
    let bytes_total: u64 = work.iter().map(|(_, _, sz)| *sz).sum();
    let mut files_transferred = 0usize;
    let mut bytes_done = 0u64;
    let mut cancelled = false;
    let started = Instant::now();
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut ensured_dirs = std::collections::HashSet::new();
    ensured_dirs.insert(target_dir.clone());

    for (local_path, remote_path, _file_size) in work {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let validated_remote = validate_sdcard_path(&remote_path, false)?;
        if let Some(parent) = validated_remote
            .rsplit_once('/')
            .map(|(p, _)| p.to_string())
        {
            if ensured_dirs.insert(parent.clone()) {
                let _ = adb
                    .shell(serial, &format!("mkdir -p {}", sh_single_quote(&parent)))
                    .await;
            }
        }

        let mut file = tokio::fs::File::open(&local_path)
            .await
            .map_err(|e| IdockError::Other(format!("Không đọc được tệp cục bộ: {e}")))?;
        let cur_name = local_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();

        let send_res = adb
            .sync_send_stream(
                serial,
                &validated_remote,
                &mut file,
                0o644,
                &cancel,
                |chunk| {
                    bytes_done = bytes_done.saturating_add(chunk);
                    if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                        last_emit = Instant::now();
                        let elapsed = started.elapsed().as_secs_f64().max(0.05);
                        let speed_mbps = (bytes_done as f64 / (1024.0 * 1024.0) / elapsed) as f32;
                        on_progress(TransferProgress {
                            direction: TransferDirection::Upload,
                            current_file: cur_name.clone(),
                            files_done: files_transferred,
                            files_total,
                            files_skipped: 0,
                            bytes_done,
                            bytes_total,
                            speed_mbps,
                        });
                    }
                },
            )
            .await;

        match send_res {
            Ok(_) => {
                files_transferred += 1;
                // Trigger Android MediaScanner so uploaded photos/documents appear right away
                let scan_uri = format!("file://{validated_remote}");
                let _ = adb
                    .shell(
                        serial,
                        &format!(
                            "am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d {} >/dev/null 2>&1",
                            sh_single_quote(&scan_uri)
                        ),
                    )
                    .await;
            }
            Err(e) => {
                if cancel.load(Ordering::Relaxed) || e.to_string().contains("transfer_cancelled") {
                    cancelled = true;
                    break;
                }
                return Err(e);
            }
        }
    }

    let dest_label = target_dir
        .strip_prefix("/sdcard/")
        .unwrap_or(&target_dir)
        .replace('/', " › ");

    Ok(TransferSummary {
        direction: TransferDirection::Upload,
        files_transferred,
        files_skipped: 0,
        bytes_transferred: bytes_done,
        destination_label: format!("Android › {dest_label}"),
        destination_dir: None,
        cancelled,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sdcard_paths_and_blocks_traversal_and_system_roots() {
        assert_eq!(
            validate_sdcard_path("/sdcard/Download/iDock/test.pdf", false).unwrap(),
            "/sdcard/Download/iDock/test.pdf"
        );
        assert!(validate_sdcard_path("/sdcard/../etc/passwd", false).is_err());
        assert!(validate_sdcard_path("/data/local/tmp/foo", false).is_err());
        assert!(validate_sdcard_path("/sdcard", false).is_err());
        assert_eq!(validate_sdcard_path("/sdcard", true).unwrap(), "/sdcard");

        // Legacy iOS default `/Documents/iDock` maps cleanly to Android iDock folder
        assert_eq!(
            resolve_android_dir(ANDROID_ROOT_IDOCK, "/Documents/iDock").unwrap(),
            "/sdcard/Download/iDock"
        );
        assert_eq!(
            resolve_android_dir(ANDROID_ROOT_DOWNLOAD, "/Documents").unwrap(),
            "/sdcard/Download"
        );
    }

    #[test]
    fn parses_android_df_k_and_media_scan_newest_first() {
        let df_sample = "\
Filesystem     1K-blocks     Used Available Use% Mounted on
/dev/fuse      115800000 42300000  73500000  37% /storage/emulated
";
        let (total, free) = parse_df_k_output(df_sample);
        assert_eq!(total, 115_800_000 * 1024);
        assert_eq!(free, 73_500_000 * 1024);

        let scan_sample = "\
1700000100|4200000|/sdcard/DCIM/Camera/IMG_20260101_100000.jpg
1700000200|15800000|/sdcard/DCIM/Camera/VID_20260101_100100.mp4
1700000250|22400000|/sdcard/Movies/ScreenRecording_01.mp4
1700000300|1200|/sdcard/DCIM/.thumbnails/123.jpg
1700000400|500|/sdcard/DCIM/Camera/note.txt
";
        let items = parse_android_media_scan(scan_sample);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "ScreenRecording_01.mp4");
        assert_eq!(items[0].kind, MediaKind::Video);
        assert_eq!(items[1].name, "VID_20260101_100100.mp4");
        assert_eq!(items[1].kind, MediaKind::Video);
        assert_eq!(items[2].name, "IMG_20260101_100000.jpg");
        assert_eq!(items[2].kind, MediaKind::Photo);
    }

    #[test]
    fn single_quote_escaping_handles_spaces_and_apostrophes() {
        assert_eq!(
            sh_single_quote("/sdcard/Download/My 'File' (1).jpg"),
            "'/sdcard/Download/My '\\''File'\\'' (1).jpg'"
        );
    }
}
