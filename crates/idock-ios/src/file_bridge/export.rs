use super::apps::normalize_documents_path;
use super::cache::{acquire_warm_session, return_warm_session, PROGRESS_EMIT_INTERVAL};
use crate::afc_fast::fast_stream_afc_to_local;
use idevice::services::afc::AfcClient;
use idock_core::{
    is_already_exported_locally, sanitize_remote_name, FileBridgeTransportMode, IdockError,
    MediaItem, Result, TransferDirection, TransferProgress, TransferSummary,
};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

const MAX_PARALLEL_EXPORT_WORKERS: usize = 3;

/// Exports selected (or all new) original photos & videos from iPhone `/DCIM` to `dest_dir`.
/// Uses pipelined AFC I/O with overlapped disk writes and up to 3 parallel AFC workers on USB /
/// Direct Wi-Fi for multi-file batches.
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
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(IdockError::Io)?;
    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let pipe_depth = sess.link.download_pipeline_depth();
    let parallel_prov = sess.link.parallel_provider();
    let mut afc = match sess.warm_afc.take() {
        Some(existing) => existing,
        None => sess.link.connect_afc().await?,
    };

    let files_total = items.len();
    let bytes_total: u64 = items.iter().map(|i| i.size_bytes).sum();
    let started = Instant::now();
    let mut speed_est = SpeedEstimator::new(started);

    // Offload local skip-existing metadata sweep off the Tokio worker thread!
    let dest_owned = dest_dir.to_path_buf();
    let items_owned: Vec<MediaItem> = items.to_vec();
    let (to_download, mut files_skipped, skipped_bytes) = tokio::task::spawn_blocking(move || {
        let mut pending = Vec::with_capacity(items_owned.len());
        let mut skipped = 0usize;
        let mut s_bytes = 0u64;
        for item in items_owned {
            let safe_name =
                sanitize_remote_name(&item.name).unwrap_or_else(|| "media.bin".to_string());
            let final_path = dest_owned.join(&safe_name);
            if skip_existing && is_already_exported_locally(&final_path, item.size_bytes) {
                skipped += 1;
                s_bytes = s_bytes.saturating_add(item.size_bytes);
            } else {
                pending.push((item, safe_name, final_path));
            }
        }
        (pending, skipped, s_bytes)
    })
    .await
    .map_err(|e| IdockError::Other(format!("Export plan scan error: {e}")))?;

    let mut files_done = files_skipped;
    let mut files_transferred = 0usize;
    let mut bytes_done = skipped_bytes;
    let mut bytes_transferred = 0u64;
    let mut cancelled = false;

    if let Some(prov) = parallel_prov.filter(|_| to_download.len() >= 2) {
        let worker_count = to_download.len().min(MAX_PARALLEL_EXPORT_WORKERS);
        let work_queue = Arc::new(Mutex::new(std::collections::VecDeque::from(to_download)));
        let shared_bytes_done = Arc::new(AtomicU64::new(bytes_done));
        let shared_bytes_tx = Arc::new(AtomicU64::new(0));
        let shared_files_done = Arc::new(AtomicUsize::new(files_done));
        let shared_files_tx = Arc::new(AtomicUsize::new(0));
        let shared_current = Arc::new(std::sync::Mutex::new(String::new()));
        let (prog_tx, mut prog_rx) = tokio::sync::mpsc::channel::<()>(16);

        let mut workers: JoinSet<Result<(Option<AfcClient>, bool)>> = JoinSet::new();
        let mut primary_afc = Some(afc);

        for w_idx in 0..worker_count {
            let q = Arc::clone(&work_queue);
            let prov_c = prov.clone();
            let dest_c = dest_dir.to_path_buf();
            let cancel_c = Arc::clone(&cancel);
            let b_done = Arc::clone(&shared_bytes_done);
            let b_tx = Arc::clone(&shared_bytes_tx);
            let f_done = Arc::clone(&shared_files_done);
            let f_tx = Arc::clone(&shared_files_tx);
            let cur_name = Arc::clone(&shared_current);
            let p_tx = prog_tx.clone();
            let mut local_afc = if w_idx == 0 { primary_afc.take() } else { None };

            workers.spawn(async move {
                let mut client = match local_afc.take() {
                    Some(c) => c,
                    None => match prov_c.connect_afc().await {
                        Ok(c) => c,
                        Err(_) => return Ok((None, false)),
                    },
                };
                let mut was_cancelled = false;
                loop {
                    if cancel_c.load(Ordering::Relaxed) {
                        was_cancelled = true;
                        break;
                    }
                    let next_item = { q.lock().await.pop_front() };
                    let Some((item, safe_name, final_path)) = next_item else {
                        break;
                    };
                    if let Ok(mut guard) = cur_name.lock() {
                        *guard = item.name.clone();
                    }
                    let tmp_path = dest_c.join(format!("{safe_name}.w{w_idx}.idockpart"));
                    let b_done_cb = Arc::clone(&b_done);
                    let b_tx_cb = Arc::clone(&b_tx);
                    let p_tx_cb = p_tx.clone();
                    let res = fast_stream_afc_to_local(
                        &mut client,
                        &item.remote_path,
                        &tmp_path,
                        item.size_bytes,
                        chunk_size,
                        pipe_depth,
                        &cancel_c,
                        |n| {
                            b_done_cb.fetch_add(n, Ordering::Relaxed);
                            b_tx_cb.fetch_add(n, Ordering::Relaxed);
                            let _ = p_tx_cb.try_send(());
                        },
                    )
                    .await;
                    match res {
                        Ok(true) => {
                            let _ = tokio::fs::remove_file(&final_path).await;
                            tokio::fs::rename(&tmp_path, &final_path)
                                .await
                                .map_err(IdockError::Io)?;
                            f_done.fetch_add(1, Ordering::Relaxed);
                            f_tx.fetch_add(1, Ordering::Relaxed);
                            let _ = p_tx.try_send(());
                        }
                        Ok(false) => {
                            let _ = tokio::fs::remove_file(&tmp_path).await;
                            was_cancelled = true;
                            break;
                        }
                        Err(e) => {
                            let _ = tokio::fs::remove_file(&tmp_path).await;
                            return Err(e);
                        }
                    }
                }
                Ok((Some(client), was_cancelled))
            });
        }
        drop(prog_tx);

        let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
        while prog_rx.recv().await.is_some() {
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                let bd = shared_bytes_done.load(Ordering::Relaxed);
                let bt = shared_bytes_tx.load(Ordering::Relaxed);
                let fd = shared_files_done.load(Ordering::Relaxed);
                let cur = shared_current.lock().map(|g| g.clone()).unwrap_or_default();
                on_progress(make_progress_ewma(
                    TransferDirection::Download,
                    &cur,
                    fd,
                    files_total,
                    files_skipped,
                    bd,
                    bytes_total,
                    bt,
                    &mut speed_est,
                ));
            }
        }

        let mut first_err: Option<IdockError> = None;
        let mut kept_afc: Option<AfcClient> = None;
        while let Some(joined) = workers.join_next().await {
            match joined {
                Ok(Ok((client_opt, was_c))) => {
                    if was_c {
                        cancelled = true;
                    }
                    if kept_afc.is_none() {
                        kept_afc = client_opt;
                    }
                }
                Ok(Err(e)) => {
                    if first_err.is_none() {
                        first_err = Some(e);
                    }
                }
                Err(e) => {
                    if first_err.is_none() {
                        first_err = Some(IdockError::Other(format!("Export worker join: {e}")));
                    }
                }
            }
        }

        files_done = shared_files_done.load(Ordering::Relaxed);
        files_transferred = shared_files_tx.load(Ordering::Relaxed);
        bytes_done = shared_bytes_done.load(Ordering::Relaxed);
        bytes_transferred = shared_bytes_tx.load(Ordering::Relaxed);
        if let Some(err) = first_err {
            return Err(err);
        }
        if let Some(c) = kept_afc {
            sess.warm_afc = Some(c);
            return_warm_session(sess).await;
        }
    } else {
        let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
        for (item, safe_name, final_path) in to_download {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }
            let tmp_path = dest_dir.join(format!("{safe_name}.idockpart"));
            let res = fast_stream_afc_to_local(
                &mut afc,
                &item.remote_path,
                &tmp_path,
                item.size_bytes,
                chunk_size,
                pipe_depth,
                &cancel,
                |chunk_bytes| {
                    bytes_done = bytes_done.saturating_add(chunk_bytes);
                    bytes_transferred = bytes_transferred.saturating_add(chunk_bytes);
                    if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                        last_emit = Instant::now();
                        on_progress(make_progress_ewma(
                            TransferDirection::Download,
                            &item.name,
                            files_done,
                            files_total,
                            files_skipped,
                            bytes_done,
                            bytes_total,
                            bytes_transferred,
                            &mut speed_est,
                        ));
                    }
                },
            )
            .await;

            match res {
                Ok(true) => {
                    let _ = tokio::fs::remove_file(&final_path).await;
                    tokio::fs::rename(&tmp_path, &final_path)
                        .await
                        .map_err(IdockError::Io)?;
                    files_done += 1;
                    files_transferred += 1;
                }
                Ok(false) => {
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    cancelled = true;
                    break;
                }
                Err(e) => {
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return Err(e);
                }
            }
        }
        // `fast_stream_afc_to_local` closes the remote FD cleanly even on cancel, so keep warm session!
        sess.warm_afc = Some(afc);
        return_warm_session(sess).await;
    }
    let _ = &mut files_skipped;

    on_progress(make_progress_ewma(
        TransferDirection::Download,
        "",
        files_done,
        files_total,
        files_skipped,
        bytes_done,
        bytes_total,
        bytes_transferred,
        &mut speed_est,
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
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(IdockError::Io)?;
    let clean_remote = normalize_documents_path(remote_path);
    let file_name = clean_remote
        .rsplit('/')
        .next()
        .and_then(sanitize_remote_name)
        .unwrap_or_else(|| "file.bin".to_string());

    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let pipe_depth = sess.link.download_pipeline_depth();
    let mut afc = match sess.take_or_connect_house_arrest(bundle_id).await {
        Ok(a) => a,
        Err(_) => {
            sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await?;
            sess.take_or_connect_house_arrest(bundle_id).await?
        }
    };

    let final_path = dest_dir.join(&file_name);
    let tmp_path = dest_dir.join(format!("{file_name}.idockpart"));
    let started = Instant::now();
    let mut speed_est = SpeedEstimator::new(started);
    let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
    let mut bytes_done = 0u64;

    let res = fast_stream_afc_to_local(
        &mut afc,
        &clean_remote,
        &tmp_path,
        size_bytes,
        chunk_size,
        pipe_depth,
        &cancel,
        |chunk| {
            bytes_done = bytes_done.saturating_add(chunk);
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                on_progress(make_progress_ewma(
                    TransferDirection::Download,
                    &file_name,
                    0,
                    1,
                    0,
                    bytes_done,
                    size_bytes.max(bytes_done),
                    bytes_done,
                    &mut speed_est,
                ));
            }
        },
    )
    .await;

    let cancelled = match res {
        Ok(true) => {
            let _ = tokio::fs::remove_file(&final_path).await;
            tokio::fs::rename(&tmp_path, &final_path)
                .await
                .map_err(IdockError::Io)?;
            sess.return_house_arrest(bundle_id, afc);
            return_warm_session(sess).await;
            false
        }
        Ok(false) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            sess.return_house_arrest(bundle_id, afc);
            return_warm_session(sess).await;
            true
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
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

pub(super) struct SpeedEstimator {
    started: Instant,
    last_sample_at: Instant,
    last_bytes: u64,
    ewma_mbps: f32,
}

impl SpeedEstimator {
    pub(super) fn new(started: Instant) -> Self {
        Self {
            started,
            last_sample_at: started,
            last_bytes: 0,
            ewma_mbps: 0.0,
        }
    }

    pub(super) fn update(&mut self, bytes_transferred: u64) -> f32 {
        let now = Instant::now();
        let dt = now
            .saturating_duration_since(self.last_sample_at)
            .as_secs_f64();
        if dt >= 0.10 {
            let delta = bytes_transferred.saturating_sub(self.last_bytes);
            let inst = (delta as f64 / (1024.0 * 1024.0) / dt) as f32;
            self.ewma_mbps = if self.ewma_mbps <= 0.01 {
                inst
            } else {
                self.ewma_mbps * 0.65 + inst * 0.35
            };
            self.last_sample_at = now;
            self.last_bytes = bytes_transferred;
        }
        if self.ewma_mbps > 0.01 {
            self.ewma_mbps
        } else {
            let elapsed = self.started.elapsed().as_secs_f64().max(0.05);
            (bytes_transferred as f64 / (1024.0 * 1024.0) / elapsed) as f32
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn make_progress_ewma(
    direction: TransferDirection,
    current_file: &str,
    files_done: usize,
    files_total: usize,
    files_skipped: usize,
    bytes_done: u64,
    bytes_total: u64,
    bytes_transferred: u64,
    speed_est: &mut SpeedEstimator,
) -> TransferProgress {
    let speed_mbps = speed_est.update(bytes_transferred);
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
