use super::paths::{connect_adb, resolve_android_dir, sh_single_quote, validate_sdcard_path};
use idock_core::{
    is_already_exported_locally, sanitize_remote_name, IdockConfig, IdockError, MediaItem, Result,
    TransferDirection, TransferProgress, TransferSummary,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(120);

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
