//! Privacy-aware, bounded local disk cache for device card screen snapshots.
//!
//! Policy (Phase 6D):
//! - Disabled by default (`IdockConfig::remember_device_snapshot_on_disk == false`).
//! - All PNG encoding and disk I/O run on background threads (never on the UI/render hot path).
//! - Atomic file writes via `idock_core::platform_paths::atomic_write_file`.
//! - Strictly bounded (`<= 32` files and `<= 4 MiB` total) with oldest-first eviction.

use std::path::{Path, PathBuf};
use tracing::debug;

const MAX_CACHED_SNAPSHOT_FILES: usize = 32;
const MAX_CACHED_SNAPSHOT_TOTAL_BYTES: u64 = 4 * 1024 * 1024;

pub(crate) fn snapshot_cache_dir() -> PathBuf {
    idock_core::platform_paths::app_data_dir().join("device_snapshots")
}

/// Sanitizes a `PhysicalDeviceId` into a safe, deterministic filename stem.
pub(crate) fn sanitize_snapshot_key(physical_id: &str) -> String {
    let clean: String = physical_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(96)
        .collect();
    if clean.is_empty() {
        "device".to_string()
    } else {
        clean
    }
}

fn snapshot_path_in(dir: &Path, physical_id: &str) -> PathBuf {
    dir.join(format!("{}.png", sanitize_snapshot_key(physical_id)))
}

/// Encodes an RGBA8 thumbnail as PNG and persists it atomically, pruning oldest files if over budget.
pub(crate) fn save_snapshot_png_bounded(
    physical_id: &str,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> std::io::Result<PathBuf> {
    save_snapshot_png_in(&snapshot_cache_dir(), physical_id, width, height, rgba)
}

fn save_snapshot_png_in(
    dir: &Path,
    physical_id: &str,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> std::io::Result<PathBuf> {
    if width == 0 || height == 0 || rgba.len() < (width as usize * height as usize * 4) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid thumbnail RGBA dimensions",
        ));
    }
    let mut png_bytes = Vec::with_capacity(16 * 1024);
    {
        use image::ImageEncoder;
        let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
        encoder
            .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
            .map_err(std::io::Error::other)?;
    }
    let path = snapshot_path_in(dir, physical_id);
    idock_core::platform_paths::atomic_write_file(&path, &png_bytes)?;
    prune_snapshot_dir(
        dir,
        MAX_CACHED_SNAPSHOT_FILES,
        MAX_CACHED_SNAPSHOT_TOTAL_BYTES,
    );
    Ok(path)
}

/// Reads and decodes a cached PNG snapshot from disk into `(width, height, rgba8)`.
pub(crate) fn load_cached_snapshot_rgba(physical_id: &str) -> Option<(u32, u32, Vec<u8>)> {
    load_cached_snapshot_in(&snapshot_cache_dir(), physical_id)
}

fn load_cached_snapshot_in(dir: &Path, physical_id: &str) -> Option<(u32, u32, Vec<u8>)> {
    let path = snapshot_path_in(dir, physical_id);
    let bytes = std::fs::read(&path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h, img.into_raw()))
}

/// Removes all persisted device snapshot PNG files from local disk.
pub(crate) fn clear_all_cached_snapshots() -> usize {
    clear_snapshot_dir(&snapshot_cache_dir())
}

fn clear_snapshot_dir(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0usize;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("png") {
            if std::fs::remove_file(&p).is_ok() {
                removed += 1;
            }
        }
    }
    debug!(
        "Cleared {removed} cached device snapshot(s) from {}",
        dir.display()
    );
    removed
}

fn prune_snapshot_dir(dir: &Path, max_files: usize, max_bytes: u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut total_bytes: u64 = 0;
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            let len = meta.len();
            let modified = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            total_bytes = total_bytes.saturating_add(len);
            files.push((p, len, modified));
        }
    }
    if files.len() <= max_files && total_bytes <= max_bytes {
        return;
    }
    files.sort_by_key(|(_, _, mtime)| *mtime);
    let mut count = files.len();
    for (p, len, _) in files {
        if count <= max_files && total_bytes <= max_bytes {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            count = count.saturating_sub(1);
            total_bytes = total_bytes.saturating_sub(len);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_keys_round_trips_atomic_png_and_prunes_cache() {
        assert_eq!(sanitize_snapshot_key("../bad:id/1"), "___bad_id_1");

        let dir = std::env::temp_dir().join(format!(
            "idock_snap_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let rgba = vec![120u8; 8 * 12 * 4];
        let saved = save_snapshot_png_in(&dir, "MZ4D8TSGCQ6LKFLR", 8, 12, &rgba).unwrap();
        assert!(saved.is_file());

        let (w, h, loaded) = load_cached_snapshot_in(&dir, "MZ4D8TSGCQ6LKFLR").unwrap();
        assert_eq!((w, h), (8, 12));
        assert_eq!(loaded.len(), 8 * 12 * 4);

        let _ = save_snapshot_png_in(&dir, "DEV2", 8, 12, &rgba).unwrap();
        let _ = save_snapshot_png_in(&dir, "DEV3", 8, 12, &rgba).unwrap();
        prune_snapshot_dir(&dir, 2, MAX_CACHED_SNAPSHOT_TOTAL_BYTES);
        let remaining = std::fs::read_dir(&dir).unwrap().count();
        assert!(remaining <= 2);

        let cleared = clear_snapshot_dir(&dir);
        assert_eq!(cleared, remaining);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
