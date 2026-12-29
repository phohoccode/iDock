use super::cache::{acquire_warm_session, return_warm_session};
use crate::afc_fast::{fast_stream_afc_to_local, read_afc_file_bounded_fast};
use idevice::services::afc::AfcClient;
use idock_core::{
    is_already_exported_locally, sanitize_remote_name, FileBridgeTransportMode, IdockError,
    MediaItem, Result,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use tracing::warn;

const THUMB_VARIANTS: [&str; 5] = ["5005.JPG", "5003.JPG", "5001.JPG", "5005.jpg", "5003.jpg"];
static PREFERRED_THUMB_VARIANT: AtomicUsize = AtomicUsize::new(0);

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

    // Fast path: try the last winning thumbnail variant FIRST (1 RTT instead of 5 failed opens!)
    let pref_idx = PREFERRED_THUMB_VARIANT.load(Ordering::Relaxed) % THUMB_VARIANTS.len();
    for offset in 0..THUMB_VARIANTS.len() {
        let idx = (pref_idx + offset) % THUMB_VARIANTS.len();
        let variant = THUMB_VARIANTS[idx];
        let candidate = format!("{thumb_dir}/{variant}");
        match read_afc_file_bounded(afc, &candidate, MAX_GRID_THUMB_BYTES).await {
            Ok(bytes) if !bytes.is_empty() => {
                if offset != 0 {
                    PREFERRED_THUMB_VARIANT.store(idx, Ordering::Relaxed);
                }
                return Ok(Some(bytes));
            }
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
    let pipe_depth = sess.link.download_pipeline_depth();
    let mut afc = match sess.warm_afc.take() {
        Some(existing) => existing,
        None => sess.link.connect_afc().await?,
    };
    let cancel = AtomicBool::new(false);
    let res = fast_stream_afc_to_local(
        &mut afc,
        &item.remote_path,
        &tmp_path,
        item.size_bytes,
        chunk_size,
        pipe_depth,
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
    read_afc_file_bounded_fast(afc, remote_path, max_bytes).await
}
