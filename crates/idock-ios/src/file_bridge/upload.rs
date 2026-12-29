use super::apps::{join_documents_path, normalize_documents_path};
use super::cache::{acquire_warm_session, return_warm_session, PROGRESS_EMIT_INTERVAL};
use super::export::{make_progress_ewma, SpeedEstimator};
use crate::afc_fast::fast_stream_local_to_afc;
use idevice::services::afc::AfcClient;
use idock_core::{
    FileBridgeTransportMode, IdockError, Result, TransferDirection, TransferProgress,
    TransferSummary,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tracing::debug;

const MAX_PARALLEL_UPLOAD_WORKERS: usize = 2;

/// Uploads one or more local files (or folders, recursively) from Windows into an app's
/// `/Documents` directory on iPhone (`House Arrest`) using pipelined AFC writes and up to 2
/// parallel workers for multi-file batches on USB / Direct Wi-Fi.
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
    let local_owned: Vec<PathBuf> = local_paths.to_vec();
    let base_for_scan = base_remote.clone();
    let (dirs_to_create, upload_plan) = tokio::task::spawn_blocking(move || {
        let mut plan: Vec<(PathBuf, String, u64)> = Vec::new();
        let mut dirs: Vec<String> = Vec::new();
        for local in &local_owned {
            collect_upload_plan(local, &base_for_scan, &mut dirs, &mut plan)?;
        }
        Ok::<_, IdockError>((dirs, plan))
    })
    .await
    .map_err(|e| IdockError::Other(format!("Upload plan scan error: {e}")))??;

    if upload_plan.is_empty() {
        return Err(IdockError::Other(
            "Không có tệp hợp lệ nào để gửi sang iPhone.".into(),
        ));
    }

    let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, false).await?;
    let chunk_size = sess.link.chunk_bytes();
    let pipe_depth = sess.link.upload_pipeline_depth();
    let parallel_prov = sess.link.parallel_provider();
    let mut afc = match sess.take_or_connect_house_arrest(bundle_id).await {
        Ok(a) => a,
        Err(_) => {
            sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, true).await?;
            sess.take_or_connect_house_arrest(bundle_id).await?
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
    let started = Instant::now();
    let mut speed_est = SpeedEstimator::new(started);
    let mut files_done = 0usize;
    let mut bytes_done = 0u64;
    let mut cancelled = false;

    if let Some(prov) = parallel_prov.filter(|_| upload_plan.len() >= 2) {
        let worker_count = upload_plan.len().min(MAX_PARALLEL_UPLOAD_WORKERS);
        let work_queue = Arc::new(Mutex::new(std::collections::VecDeque::from(upload_plan)));
        let shared_bytes = Arc::new(AtomicU64::new(0));
        let shared_files = Arc::new(AtomicUsize::new(0));
        let shared_current = Arc::new(std::sync::Mutex::new(String::new()));
        let (prog_tx, mut prog_rx) = tokio::sync::mpsc::channel::<()>(16);

        let mut workers: JoinSet<Result<(Option<AfcClient>, bool)>> = JoinSet::new();
        let mut primary_afc = Some(afc);

        for w_idx in 0..worker_count {
            let q = Arc::clone(&work_queue);
            let prov_c = prov.clone();
            let bundle_c = bundle_id.to_string();
            let cancel_c = Arc::clone(&cancel);
            let b_done = Arc::clone(&shared_bytes);
            let f_done = Arc::clone(&shared_files);
            let cur_name = Arc::clone(&shared_current);
            let p_tx = prog_tx.clone();
            let mut local_afc = if w_idx == 0 { primary_afc.take() } else { None };

            workers.spawn(async move {
                let mut client = match local_afc.take() {
                    Some(c) => c,
                    None => match prov_c.connect_house_arrest(&bundle_c).await {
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
                    let Some((local_path, remote_path, _)) = next_item else {
                        break;
                    };
                    let file_label = local_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    if let Ok(mut guard) = cur_name.lock() {
                        *guard = file_label;
                    }
                    let b_cb = Arc::clone(&b_done);
                    let p_cb = p_tx.clone();
                    let completed = fast_stream_local_to_afc(
                        &mut client,
                        &local_path,
                        &remote_path,
                        chunk_size,
                        pipe_depth,
                        Arc::clone(&cancel_c),
                        move |n| {
                            b_cb.fetch_add(n, Ordering::Relaxed);
                            let _ = p_cb.try_send(());
                        },
                    )
                    .await?;
                    if !completed {
                        let _ = client.remove(&remote_path).await;
                        was_cancelled = true;
                        break;
                    }
                    f_done.fetch_add(1, Ordering::Relaxed);
                    let _ = p_tx.try_send(());
                }
                Ok((Some(client), was_cancelled))
            });
        }
        drop(prog_tx);

        let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
        while prog_rx.recv().await.is_some() {
            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                last_emit = Instant::now();
                let bd = shared_bytes.load(Ordering::Relaxed);
                let fd = shared_files.load(Ordering::Relaxed);
                let cur = shared_current.lock().map(|g| g.clone()).unwrap_or_default();
                on_progress(make_progress_ewma(
                    TransferDirection::Upload,
                    &cur,
                    fd,
                    files_total,
                    0,
                    bd,
                    bytes_total,
                    bd,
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
                        first_err = Some(IdockError::Other(format!("Upload worker join: {e}")));
                    }
                }
            }
        }

        files_done = shared_files.load(Ordering::Relaxed);
        bytes_done = shared_bytes.load(Ordering::Relaxed);
        if let Some(err) = first_err {
            return Err(err);
        }
        if let Some(c) = kept_afc {
            sess.return_house_arrest(bundle_id, c);
            return_warm_session(sess).await;
        }
    } else {
        let mut last_emit = Instant::now() - PROGRESS_EMIT_INTERVAL;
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

            let chunk_acc = Arc::new(AtomicU64::new(0));
            let file_completed = {
                let chunk_acc_cb = Arc::clone(&chunk_acc);
                let completed = fast_stream_local_to_afc(
                    &mut afc,
                    local_path,
                    remote_path,
                    chunk_size,
                    pipe_depth,
                    Arc::clone(&cancel),
                    move |chunk| {
                        chunk_acc_cb.fetch_add(chunk, Ordering::Relaxed);
                    },
                );
                // Drive progress polling concurrently with single-file upload via lightweight ticker
                tokio::pin!(completed);
                let mut prog_tick = tokio::time::interval(PROGRESS_EMIT_INTERVAL);
                prog_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    tokio::select! {
                        res = &mut completed => break res?,
                        _ = prog_tick.tick() => {
                            let cur_file_bytes = chunk_acc.load(Ordering::Relaxed);
                            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                                last_emit = Instant::now();
                                let total_now = bytes_done.saturating_add(cur_file_bytes);
                                on_progress(make_progress_ewma(
                                    TransferDirection::Upload,
                                    &file_label,
                                    files_done,
                                    files_total,
                                    0,
                                    total_now,
                                    bytes_total,
                                    total_now,
                                    &mut speed_est,
                                ));
                            }
                        }
                    }
                }
            };
            bytes_done = bytes_done.saturating_add(chunk_acc.load(Ordering::Relaxed));

            if !file_completed {
                let _ = afc.remove(remote_path).await;
                cancelled = true;
                break;
            }
            files_done += 1;
        }

        sess.return_house_arrest(bundle_id, afc);
        return_warm_session(sess).await;
    }

    on_progress(make_progress_ewma(
        TransferDirection::Upload,
        "",
        files_done,
        files_total,
        0,
        bytes_done,
        bytes_total,
        bytes_done,
        &mut speed_est,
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
