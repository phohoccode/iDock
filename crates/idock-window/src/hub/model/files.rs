use idock_core::{
    DevicePlatform, FileBridgeOverview, MediaFilter, MediaItem, RemoteFileEntry, TransferProgress,
    TransferSummary,
};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Active sub-view inside the `Tệp tin` (Native File & Media Bridge) tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FileBridgeSubTab {
    #[default]
    Media,
    Apps,
}

/// Active inline preview state for a clicked `/DCIM` photo or video.
pub(crate) struct MediaPreviewState {
    pub(crate) item: MediaItem,
    pub(crate) loading: bool,
    pub(crate) opening_external: bool,
    pub(crate) texture: Option<egui::TextureHandle>,
    pub(crate) pending_rgba: Option<(u32, u32, Vec<u8>)>,
    pub(crate) error: Option<String>,
}

/// Resolved target device for a Native File & Media Bridge operation (iOS or Android).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileBridgeTarget {
    pub(crate) platform: DevicePlatform,
    pub(crate) physical_id: String,
    pub(crate) transport_id: String,
    pub(crate) display_name: String,
    pub(crate) is_wifi: bool,
}

/// Persistent UI state for the `Tệp tin` tab.
#[derive(Default)]
pub(crate) struct FileBridgeUiState {
    pub(crate) sub_tab: FileBridgeSubTab,
    /// Explicitly chosen `physical_id` in the `Tệp tin` device switcher (`None` = auto-follow active device).
    pub(crate) selected_device_key: Option<String>,
    pub(crate) active_platform: DevicePlatform,
    pub(crate) active_device_name: String,
    pub(crate) loading: bool,
    pub(crate) error: Option<String>,
    /// Shared immutable snapshot — cloning the `Arc` per frame is O(1) (~2 ns) even with 5,000+ photos.
    pub(crate) overview: Option<Arc<FileBridgeOverview>>,
    pub(crate) media_filter: MediaFilter,
    /// Cached indices into `overview.media` matching `filtered_media_filter` (avoids re-filtering every frame).
    pub(crate) filtered_media_indices: Vec<usize>,
    pub(crate) filtered_media_filter: MediaFilter,
    /// In-memory snapshot of `export_dir` (`filename -> size_bytes`) so render never performs disk I/O.
    pub(crate) local_exported_files: HashMap<String, u64>,
    pub(crate) selected_media: HashSet<String>,
    /// Cached count of selected items inside `filtered_media_indices` (`O(1)` per frame even at 50k+ photos).
    pub(crate) selected_filtered_count: usize,
    pub(crate) selected_count_dirty: bool,
    pub(crate) preview: Option<MediaPreviewState>,
    pub(crate) selected_app_bundle: Option<String>,
    pub(crate) current_app_dir: String,
    pub(crate) app_entries: Vec<RemoteFileEntry>,
    /// In-memory cache of visited `(bundle_id, dir)` listings for instant app switching.
    pub(crate) app_dir_cache: HashMap<(String, String), Vec<RemoteFileEntry>>,
    pub(crate) app_loading: bool,
    pub(crate) show_host_app_picker: bool,
    pub(crate) show_new_folder_input: bool,
    pub(crate) new_folder_name: String,
    pub(crate) confirm_delete_path: Option<String>,
    pub(crate) transfer_progress: Option<TransferProgress>,
    pub(crate) last_summary: Option<TransferSummary>,
    pub(crate) drag_hovering: bool,
    // --- Lazy 4-column Grid Thumbnail Cache (true LRU in GPU RAM + 50 MB disk cache) ---
    pub(crate) thumb_textures: HashMap<String, Option<egui::TextureHandle>>,
    pub(crate) thumb_last_access: HashMap<String, u64>,
    pub(crate) thumb_access_clock: u64,
    pub(crate) thumb_pending_rgba: HashMap<String, Option<(u32, u32, Vec<u8>)>>,
    pub(crate) thumb_in_flight: HashSet<String>,
    pub(crate) thumb_wanted: Vec<String>,
    pub(crate) thumb_visible_range: (usize, usize),
    pub(crate) thumb_last_scroll_at: Option<Instant>,
    pub(crate) thumb_viewport_stale: bool,
    pub(crate) thumb_worker_busy: bool,
}

impl FileBridgeUiState {
    pub(crate) fn new() -> Self {
        Self {
            current_app_dir: "/Documents/iDock".to_string(),
            ..Default::default()
        }
    }

    pub(crate) fn set_overview(&mut self, ov: FileBridgeOverview) {
        self.overview = Some(Arc::new(ov));
        self.rebuild_filtered_media();
    }

    pub(crate) fn select_media_path(&mut self, remote_path: String) {
        if self.selected_media.insert(remote_path) {
            self.selected_count_dirty = true;
        }
    }

    pub(crate) fn deselect_media_path(&mut self, remote_path: &str) {
        if self.selected_media.remove(remote_path) {
            self.selected_count_dirty = true;
        }
    }

    pub(crate) fn toggle_select_all_filtered(&mut self, all_media: &[MediaItem], select_all: bool) {
        if select_all {
            for &i in &self.filtered_media_indices {
                if let Some(m) = all_media.get(i) {
                    self.selected_media.insert(m.remote_path.clone());
                }
            }
            self.selected_filtered_count = self.filtered_media_indices.len();
        } else {
            for &i in &self.filtered_media_indices {
                if let Some(m) = all_media.get(i) {
                    self.selected_media.remove(&m.remote_path);
                }
            }
            self.selected_filtered_count = 0;
        }
        self.selected_count_dirty = false;
    }

    pub(crate) fn ensure_selected_filtered_count(&mut self, all_media: &[MediaItem]) -> usize {
        if !self.selected_count_dirty {
            return self.selected_filtered_count;
        }
        self.selected_filtered_count = if self.selected_media.is_empty() {
            0
        } else {
            self.filtered_media_indices
                .iter()
                .filter(|&&i| {
                    all_media
                        .get(i)
                        .map(|m| self.selected_media.contains(&m.remote_path))
                        .unwrap_or(false)
                })
                .count()
        };
        self.selected_count_dirty = false;
        self.selected_filtered_count
    }

    pub(crate) fn touch_thumb_lru(&mut self, remote_path: &str) {
        self.thumb_access_clock = self.thumb_access_clock.wrapping_add(1);
        if let Some(slot) = self.thumb_last_access.get_mut(remote_path) {
            *slot = self.thumb_access_clock;
        }
    }

    pub(crate) fn upload_pending_thumbs(&mut self, ctx: &egui::Context) {
        const MAX_GPU_THUMB_TEXTURES: usize = 180;
        if self.thumb_pending_rgba.is_empty() {
            return;
        }
        let pending = std::mem::take(&mut self.thumb_pending_rgba);
        for (remote_path, rgba_opt) in pending {
            let tex_opt = rgba_opt.map(|(w, h, rgba)| {
                let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                ctx.load_texture(
                    format!("idock_thumb_{remote_path}"),
                    img,
                    egui::TextureOptions::LINEAR,
                )
            });
            self.thumb_access_clock = self.thumb_access_clock.wrapping_add(1);
            self.thumb_last_access
                .insert(remote_path.clone(), self.thumb_access_clock);
            self.thumb_textures.insert(remote_path, tex_opt);
        }
        if self.thumb_textures.len() > MAX_GPU_THUMB_TEXTURES {
            let excess = self.thumb_textures.len() - MAX_GPU_THUMB_TEXTURES;
            let mut entries: Vec<(String, u64)> = self
                .thumb_textures
                .keys()
                .map(|k| {
                    let ts = self.thumb_last_access.get(k).copied().unwrap_or(0);
                    (k.clone(), ts)
                })
                .collect();
            entries.sort_by_key(|(_, ts)| *ts);
            for (oldest_key, _) in entries.into_iter().take(excess) {
                self.thumb_textures.remove(&oldest_key);
                self.thumb_last_access.remove(&oldest_key);
            }
        }
    }

    pub(crate) fn clear_thumb_session_state(&mut self) {
        self.thumb_in_flight.clear();
        self.thumb_wanted.clear();
        self.thumb_viewport_stale = false;
        self.thumb_worker_busy = false;
    }

    pub(crate) fn rebuild_filtered_media(&mut self) {
        self.filtered_media_filter = self.media_filter;
        self.filtered_media_indices.clear();
        let Some(ref ov) = self.overview else {
            self.selected_filtered_count = 0;
            self.selected_count_dirty = false;
            return;
        };
        for (idx, item) in ov.media.iter().enumerate() {
            let matches = match self.media_filter {
                MediaFilter::All => true,
                MediaFilter::Photos => item.kind == idock_core::MediaKind::Photo,
                MediaFilter::Videos => item.kind == idock_core::MediaKind::Video,
            };
            if matches {
                self.filtered_media_indices.push(idx);
            }
        }
        self.selected_count_dirty = true;
    }

    pub(crate) fn refresh_local_export_cache(&mut self, dir: &Path) {
        self.local_exported_files.clear();
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    if let Some(name) = entry.file_name().to_str() {
                        self.local_exported_files
                            .insert(name.to_string(), meta.len());
                    }
                }
            }
        }
    }

    pub(crate) fn selected_app_name(&self) -> Option<String> {
        let bundle = self.selected_app_bundle.as_deref()?;
        self.overview
            .as_ref()?
            .apps
            .iter()
            .find(|a| a.bundle_id == bundle)
            .map(|a| a.display_name.clone())
    }
}
