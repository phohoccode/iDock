use crate::MirrorWindowOptions;
use idock_core::{
    AudioControlState, ClipboardLoopGuard, ConnectionType, DevicePlatform, FileBridgeOverview,
    FileBridgeTransportMode, HardwareButton, IdockConfig, IdockError, InputBackend, MediaFilter,
    MediaItem, RemoteFileEntry, ResourceLease, Result, SessionId, TelemetryTracker,
    TransferProgress, TransferSummary, VideoFrame,
};
use idock_diagnostics::{DiagnosticReport, FixAction};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Enriched device card discovered over USB or Wi-Fi (iOS or Android).
#[derive(Debug, Clone)]
pub struct HubDeviceEntry {
    pub udid: String,
    pub platform: DevicePlatform,
    /// Canonical hardware identifier used to deduplicate USB and Wi-Fi transports for the same
    /// physical phone (iOS UDID, or Android `ro.serialno` / hardware serial).
    pub physical_id: String,
    /// Transport-specific endpoint identifier (e.g. ADB USB serial or `192.168.1.42:37219`).
    pub transport_id: String,
    pub device_id: Option<u32>,
    pub name: String,
    pub model: String,
    pub ios_version: String,
    pub battery_percent: Option<u8>,
    pub connection: ConnectionType,
    pub address: String,
    pub developer_mode: Option<bool>,
    pub ddi_mounted: bool,
    pub wifi_paired: bool,
    pub ready_zero_wda: bool,
    pub android_unauthorized: bool,
}

/// Deduplicated physical phone combining USB + Wi-Fi transports for the same physical device.
#[derive(Debug, Clone)]
pub(crate) struct MergedDevice {
    pub(crate) udid: String,
    pub(crate) platform: DevicePlatform,
    pub(crate) physical_id: String,
    pub(crate) usb_transport_id: Option<String>,
    pub(crate) wifi_transport_id: Option<String>,
    pub(crate) name: String,
    pub(crate) model: String,
    pub(crate) ios_version: String,
    pub(crate) battery_percent: Option<u8>,
    pub(crate) has_usb: bool,
    pub(crate) has_wifi: bool,
    pub(crate) wifi_ip: Option<String>,
    pub(crate) developer_mode: Option<bool>,
    pub(crate) ddi_mounted: bool,
    pub(crate) wifi_paired: bool,
    pub(crate) ready_zero_wda: bool,
    pub(crate) android_unauthorized: bool,
}

impl MergedDevice {
    pub(crate) fn os_subtitle(&self) -> String {
        match self.platform {
            DevicePlatform::Ios => format!("{} · iOS {}", self.model, self.ios_version),
            DevicePlatform::Android => format!("{} · Android {}", self.model, self.ios_version),
        }
    }

    pub(crate) fn preferred_transport_id(&self, pref_conn: ConnectionType) -> String {
        match pref_conn {
            ConnectionType::Usb => self
                .usb_transport_id
                .clone()
                .or_else(|| self.wifi_transport_id.clone())
                .unwrap_or_else(|| self.udid.clone()),
            ConnectionType::Wifi => self
                .wifi_transport_id
                .clone()
                .or_else(|| self.usb_transport_id.clone())
                .unwrap_or_else(|| self.udid.clone()),
            ConnectionType::Mock => self.udid.clone(),
        }
    }

    /// Resolves `(transport_id, is_wifi)` for the `Tệp tin` tab while strictly honoring explicit
    /// `USB` and `Wi-Fi` transport choices (`Auto` prefers USB then falls back to Wi-Fi).
    pub(crate) fn file_bridge_transport_id(
        &self,
        mode: FileBridgeTransportMode,
    ) -> std::result::Result<(String, bool), FileBridgeTransportMismatch> {
        match mode {
            FileBridgeTransportMode::Usb => {
                if !self.has_usb {
                    return Err(FileBridgeTransportMismatch::NeedUsb);
                }
                let id = if self.platform == DevicePlatform::Android {
                    self.usb_transport_id
                        .clone()
                        .ok_or(FileBridgeTransportMismatch::NeedUsb)?
                } else {
                    self.udid.clone()
                };
                Ok((id, false))
            }
            FileBridgeTransportMode::Wifi => {
                if self.platform == DevicePlatform::Android {
                    if !self.has_wifi {
                        return Err(FileBridgeTransportMismatch::NeedWifi);
                    }
                    let id = self
                        .wifi_transport_id
                        .clone()
                        .ok_or(FileBridgeTransportMismatch::NeedWifi)?;
                    Ok((id, true))
                } else {
                    // iOS backend validates saved Wi-Fi pairing / usbmuxd network reachability.
                    Ok((self.udid.clone(), true))
                }
            }
            FileBridgeTransportMode::Auto => {
                if self.has_usb {
                    let id = if self.platform == DevicePlatform::Android {
                        self.usb_transport_id
                            .clone()
                            .unwrap_or_else(|| self.udid.clone())
                    } else {
                        self.udid.clone()
                    };
                    Ok((id, false))
                } else if self.has_wifi {
                    let id = if self.platform == DevicePlatform::Android {
                        self.wifi_transport_id
                            .clone()
                            .unwrap_or_else(|| self.udid.clone())
                    } else {
                        self.udid.clone()
                    };
                    Ok((id, true))
                } else {
                    Ok((self.udid.clone(), false))
                }
            }
        }
    }
}

/// Reason why a device cannot serve File Bridge under an explicit `USB` or `Wi-Fi` selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileBridgeTransportMismatch {
    NeedUsb,
    NeedWifi,
}

/// Adaptive gallery thumbnail batching policy: keeps full 16-item speed over USB, while
/// gently throttling Wi-Fi (especially during active screen mirroring) to preserve video smoothness.
pub(crate) fn thumbnail_batch_policy(is_wifi: bool, mirror_active: bool) -> (usize, Duration) {
    if !is_wifi {
        (16, Duration::from_millis(100))
    } else if mirror_active {
        (3, Duration::from_millis(240))
    } else {
        (6, Duration::from_millis(160))
    }
}

pub(super) fn merge_devices_by_udid(raw: &[HubDeviceEntry]) -> Vec<MergedDevice> {
    let mut map: BTreeMap<(u8, String), MergedDevice> = BTreeMap::new();
    for d in raw {
        let canonical = if d.physical_id.trim().is_empty() {
            d.udid.clone()
        } else {
            d.physical_id.clone()
        };
        let plat_ord = match d.platform {
            DevicePlatform::Ios => 0u8,
            DevicePlatform::Android => 1u8,
        };
        let key = (plat_ord, canonical.clone());
        let transport = if d.transport_id.trim().is_empty() {
            d.udid.clone()
        } else {
            d.transport_id.clone()
        };
        let entry = map.entry(key).or_insert_with(|| MergedDevice {
            udid: d.udid.clone(),
            platform: d.platform,
            physical_id: canonical,
            usb_transport_id: None,
            wifi_transport_id: None,
            name: d.name.clone(),
            model: d.model.clone(),
            ios_version: d.ios_version.clone(),
            battery_percent: d.battery_percent,
            has_usb: false,
            has_wifi: false,
            wifi_ip: None,
            developer_mode: d.developer_mode,
            ddi_mounted: d.ddi_mounted,
            wifi_paired: d.wifi_paired,
            ready_zero_wda: d.ready_zero_wda,
            android_unauthorized: d.android_unauthorized,
        });
        match d.connection {
            ConnectionType::Usb => {
                entry.has_usb = true;
                entry.usb_transport_id = Some(transport);
                entry.udid = d.udid.clone();
                entry.name = d.name.clone();
                entry.model = d.model.clone();
                entry.ios_version = d.ios_version.clone();
                if d.battery_percent.is_some() {
                    entry.battery_percent = d.battery_percent;
                }
                if d.developer_mode.is_some() {
                    entry.developer_mode = d.developer_mode;
                }
                entry.ddi_mounted = entry.ddi_mounted || d.ddi_mounted;
                entry.android_unauthorized = d.android_unauthorized;
            }
            ConnectionType::Wifi => {
                entry.has_wifi = true;
                entry.wifi_transport_id = Some(transport);
                entry.wifi_ip = Some(d.address.clone());
                if entry.battery_percent.is_none() && d.battery_percent.is_some() {
                    entry.battery_percent = d.battery_percent;
                }
            }
            ConnectionType::Mock => {}
        }
        entry.wifi_paired = entry.wifi_paired || d.wifi_paired;
        entry.ready_zero_wda = entry.ready_zero_wda || d.ready_zero_wda;
    }
    map.into_values().collect()
}

/// Snapshot of one currently open floating mirror session passed to Hub views.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct LiveSessionSummary {
    pub(crate) session_id: SessionId,
    pub(crate) physical_id: String,
    pub(crate) udid: String,
    pub(crate) platform: DevicePlatform,
    pub(crate) title: String,
    pub(crate) fps: f32,
    pub(crate) decode_ms: f32,
    pub(crate) bitrate_kbps: u32,
    pub(crate) backend: String,
    pub(crate) always_on_top: bool,
    pub(crate) is_landscape: bool,
    pub(crate) display_power_on: bool,
    pub(crate) audio_enabled: bool,
    pub(crate) audio_muted: bool,
    pub(crate) audio_volume: f32,
    pub(crate) has_audio_ctrl: bool,
    pub(crate) can_retry_wifi: bool,
    pub(crate) recovery_note: Option<String>,
    pub(crate) snap: idock_core::TelemetrySnapshot,
}

#[derive(Debug, Clone)]
pub enum HubMirrorRequest {
    AutoBest,
    Device {
        udid: String,
        platform: DevicePlatform,
        physical_id: String,
        transport_id: Option<String>,
        connection: ConnectionType,
        ip: Option<String>,
    },
    AirPlayViewOnly,
}

pub struct HubMirrorLaunch {
    pub session_id: SessionId,
    pub udid: String,
    pub physical_id: String,
    pub platform: DevicePlatform,
    pub options: MirrorWindowOptions,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub input: Arc<dyn InputBackend>,
    pub telemetry: TelemetryTracker,
    pub retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    pub audio_ctrl: Option<idock_core::LiveAudioController>,
    pub budget_tx: Option<watch::Sender<idock_core::SessionBudgetAllocation>>,
    pub resource_lease: Option<ResourceLease>,
}

#[derive(Debug, Clone)]
pub struct HubDoctorSummary {
    pub report: DiagnosticReport,
}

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

/// Backend hooks implemented by `idock-cli` so `idock-window` stays decoupled from iOS/video crates.
pub trait HubBackendCallbacks: Send + Sync + 'static {
    fn scan_devices(&self, config: &IdockConfig) -> Vec<HubDeviceEntry>;
    fn start_mirror(&self, req: HubMirrorRequest, config: &IdockConfig) -> Result<HubMirrorLaunch>;
    fn start_mirror_with_active_count(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        _active_sessions: usize,
    ) -> Result<HubMirrorLaunch> {
        self.start_mirror(req, config)
    }
    fn start_mirror_with_context(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        active_sessions: usize,
        _clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_active_count(req, config, active_sessions)
    }
    fn mount_ddi(&self, config: &IdockConfig) -> Result<String>;
    fn wifi_pair(&self, config: &IdockConfig) -> Result<String>;
    fn reveal_developer_mode(&self, config: &IdockConfig) -> Result<String>;
    fn android_enable_wifi(&self, _serial: &str, _config: &IdockConfig) -> Result<String> {
        Err(IdockError::Other(
            "Android Wi-Fi setup backend is not attached.".into(),
        ))
    }
    fn run_doctor(&self, config: &IdockConfig) -> HubDoctorSummary;
    fn apply_doctor_fix(&self, action: &FixAction) -> Result<String>;
    fn list_audio_devices(&self) -> Vec<String> {
        Vec::new()
    }
    fn ffmpeg_available(&self) -> bool {
        false
    }

    // --- Native File & Media Bridge ---
    fn invalidate_file_bridge_cache(&self) {}

    fn load_file_bridge_overview(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
    ) -> Result<FileBridgeOverview> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    fn list_app_documents(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _bundle_id: &str,
        _rel_dir: &str,
    ) -> Result<Vec<RemoteFileEntry>> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn export_dcim_media(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _items: Vec<MediaItem>,
        _dest_dir: PathBuf,
        _skip_existing: bool,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn download_app_file(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _bundle_id: String,
        _remote_path: String,
        _size_bytes: u64,
        _dest_dir: PathBuf,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn upload_files_to_app(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _bundle_id: String,
        _app_display_name: String,
        _remote_dir: String,
        _local_paths: Vec<PathBuf>,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    fn create_app_folder(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _bundle_id: &str,
        _parent_dir: &str,
        _folder_name: &str,
    ) -> Result<String> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    fn delete_app_entry(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _bundle_id: &str,
        _remote_path: &str,
        _is_dir: bool,
    ) -> Result<()> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_file_bridge_disabled
                .into(),
        ))
    }

    fn fetch_media_preview_bytes(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _remote_path: &str,
    ) -> Result<Vec<u8>> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_preview_disabled
                .into(),
        ))
    }

    fn fetch_media_thumbnails_batch(
        &self,
        _config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _remote_paths: Vec<String>,
        _cancel: Arc<AtomicBool>,
        _on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync>,
    ) -> Result<()> {
        Ok(())
    }

    fn download_media_to_temp(
        &self,
        config: &IdockConfig,
        _platform: DevicePlatform,
        _udid: Option<&str>,
        _item: &MediaItem,
    ) -> Result<PathBuf> {
        Err(IdockError::Other(
            crate::i18n::strings(config.language.resolve())
                .error_open_external_disabled
                .into(),
        ))
    }
}

pub(super) enum HubEvent {
    PhoneFrameReady(SessionId),
    HubRepaint,
    HubAnimTick,
    DevicesLoaded(Vec<HubDeviceEntry>),
    MirrorStarted {
        request_key: String,
        result: std::result::Result<HubMirrorLaunch, String>,
    },
    ActionFinished {
        ok: bool,
        message: String,
        rescan: bool,
    },
    DoctorFinished(HubDoctorSummary),
    FileOverviewLoaded(std::result::Result<FileBridgeOverview, String>),
    AppDirLoaded {
        bundle_id: String,
        dir: String,
        result: std::result::Result<Vec<RemoteFileEntry>, String>,
    },
    TransferProgressUpdate(TransferProgress),
    TransferFinished(std::result::Result<TransferSummary, String>),
    AppMutationFinished {
        ok: bool,
        message: String,
    },
    ExportFolderPicked(PathBuf),
    UploadFilesPicked(Vec<PathBuf>),
    MediaPreviewLoaded {
        remote_path: String,
        result: std::result::Result<(u32, u32, Vec<u8>), String>,
    },
    MediaThumbReady {
        remote_path: String,
        rgba: Option<(u32, u32, Vec<u8>)>,
    },
    MediaThumbBatchFinished,
    MediaTempReady(std::result::Result<PathBuf, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HubTab {
    Devices,
    Files,
    Doctor,
    Settings,
}

#[derive(Debug, Clone)]
pub(super) struct DynamicToast {
    pub(super) is_error: bool,
    pub(super) text: String,
    pub(super) expires_at: Instant,
}

pub(crate) enum UiIntent {
    DragWindow,
    MinimizeWindow,
    CloseApp,
    RescanDevices,
    StartMirror(HubMirrorRequest),
    StopMirror(SessionId),
    FocusSession(SessionId),
    SelectActiveControlSession(SessionId),
    RetryWifiNow(SessionId),
    DismissConnectError,
    OpenDoctorTab,
    MountDdi,
    WifiPair,
    AndroidEnableWifi(String),
    RevealDeveloperMode,
    RunDoctor,
    ApplyDoctorFix(FixAction),
    PhoneButton {
        session_id: SessionId,
        button: HardwareButton,
    },
    PhoneScreenshot(SessionId),
    PhoneToggleTop(SessionId),
    PhoneRotate(SessionId),
    PhoneScale {
        session_id: SessionId,
        delta: f64,
    },
    SetSessionAudio {
        session_id: SessionId,
        state: AudioControlState,
    },
    ToggleMiniMode,
    RefreshAudioDevices,
    SaveConfig,
    ResetConfig,
    // --- Native File & Media Bridge ---
    SelectFileDevice(String),
    RefreshFileBridge,
    SetFileBridgeTransport(idock_core::FileBridgeTransportMode),
    SetMediaViewMode(idock_core::MediaViewMode),
    PickExportFolder,
    OpenExportFolder(PathBuf),
    ExportSelectedMedia {
        items: Vec<MediaItem>,
        skip_existing: bool,
    },
    SelectShareableApp(String),
    SetDefaultDropTarget {
        bundle_id: String,
        dir: String,
    },
    PreviewMedia(MediaItem),
    ClosePreview,
    OpenMediaExternal(MediaItem),
    NavigateAppDir(String),
    PickAndUploadFiles,
    DownloadAppFile {
        remote_path: String,
        size_bytes: u64,
    },
    CreateAppFolder(String),
    DeleteAppEntry {
        remote_path: String,
        is_dir: bool,
    },
    CancelTransfer,
    DismissTransferSummary,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_android_usb_and_wifi_by_physical_id_while_keeping_multiple_phones_separate() {
        let entries = vec![
            HubDeviceEntry {
                udid: "00008120-IPHONE1".into(),
                platform: DevicePlatform::Ios,
                physical_id: "00008120-IPHONE1".into(),
                transport_id: "00008120-IPHONE1".into(),
                device_id: Some(1),
                name: "iPhone 15 Pro".into(),
                model: "iPhone 15 Pro".into(),
                ios_version: "18.3".into(),
                battery_percent: Some(88),
                connection: ConnectionType::Usb,
                address: "127.0.0.1 (USB)".into(),
                developer_mode: Some(true),
                ddi_mounted: true,
                wifi_paired: true,
                ready_zero_wda: true,
                android_unauthorized: false,
            },
            HubDeviceEntry {
                udid: "R58M123456A".into(),
                platform: DevicePlatform::Android,
                physical_id: "R58M123456A".into(),
                transport_id: "R58M123456A".into(),
                device_id: None,
                name: "Pixel 9 Pro".into(),
                model: "Pixel 9 Pro".into(),
                ios_version: "15".into(),
                battery_percent: Some(74),
                connection: ConnectionType::Usb,
                address: "ADB USB".into(),
                developer_mode: Some(true),
                ddi_mounted: true,
                wifi_paired: false,
                ready_zero_wda: true,
                android_unauthorized: false,
            },
            // Same physical Android phone simultaneously connected over Wireless Debugging!
            HubDeviceEntry {
                udid: "192.168.1.42:37219".into(),
                platform: DevicePlatform::Android,
                physical_id: "R58M123456A".into(),
                transport_id: "192.168.1.42:37219".into(),
                device_id: None,
                name: "Pixel 9 Pro".into(),
                model: "Pixel 9 Pro".into(),
                ios_version: "15".into(),
                battery_percent: Some(74),
                connection: ConnectionType::Wifi,
                address: "192.168.1.42:37219".into(),
                developer_mode: Some(true),
                ddi_mounted: true,
                wifi_paired: true,
                ready_zero_wda: true,
                android_unauthorized: false,
            },
            // Second distinct Android phone
            HubDeviceEntry {
                udid: "RFCW999999B".into(),
                platform: DevicePlatform::Android,
                physical_id: "RFCW999999B".into(),
                transport_id: "RFCW999999B".into(),
                device_id: None,
                name: "Galaxy S24".into(),
                model: "SM-S921B".into(),
                ios_version: "14".into(),
                battery_percent: Some(55),
                connection: ConnectionType::Usb,
                address: "ADB USB".into(),
                developer_mode: Some(true),
                ddi_mounted: true,
                wifi_paired: false,
                ready_zero_wda: true,
                android_unauthorized: false,
            },
        ];

        let merged = merge_devices_by_udid(&entries);
        assert_eq!(merged.len(), 3, "Expected 1 iPhone + 2 distinct Androids");

        let pixel = merged
            .iter()
            .find(|d| d.physical_id == "R58M123456A")
            .unwrap();
        assert_eq!(pixel.platform, DevicePlatform::Android);
        assert!(pixel.has_usb && pixel.has_wifi);
        assert_eq!(pixel.usb_transport_id.as_deref(), Some("R58M123456A"));
        assert_eq!(
            pixel.wifi_transport_id.as_deref(),
            Some("192.168.1.42:37219")
        );
        assert_eq!(pixel.os_subtitle(), "Pixel 9 Pro · Android 15");

        // Strict transport selection on dual USB+Wi-Fi Android
        assert_eq!(
            pixel.file_bridge_transport_id(FileBridgeTransportMode::Auto),
            Ok(("R58M123456A".into(), false))
        );
        assert_eq!(
            pixel.file_bridge_transport_id(FileBridgeTransportMode::Usb),
            Ok(("R58M123456A".into(), false))
        );
        assert_eq!(
            pixel.file_bridge_transport_id(FileBridgeTransportMode::Wifi),
            Ok(("192.168.1.42:37219".into(), true))
        );

        // USB-only Android must reject explicit Wi-Fi mode instead of silently using USB
        let galaxy = merged
            .iter()
            .find(|d| d.physical_id == "RFCW999999B")
            .unwrap();
        assert_eq!(
            galaxy.file_bridge_transport_id(FileBridgeTransportMode::Wifi),
            Err(FileBridgeTransportMismatch::NeedWifi)
        );
        assert_eq!(
            galaxy.file_bridge_transport_id(FileBridgeTransportMode::Auto),
            Ok(("RFCW999999B".into(), false))
        );

        // Wi-Fi-only Android must reject explicit USB mode instead of silently using Wi-Fi
        let wifi_only_android = merge_devices_by_udid(&[HubDeviceEntry {
            udid: "192.168.2.194:34005".into(),
            platform: DevicePlatform::Android,
            physical_id: "MZ4D8TSGCQ6LKFLR".into(),
            transport_id: "192.168.2.194:34005".into(),
            device_id: None,
            name: "OPPO CPH2251".into(),
            model: "CPH2251".into(),
            ios_version: "13".into(),
            battery_percent: Some(90),
            connection: ConnectionType::Wifi,
            address: "192.168.2.194:34005".into(),
            developer_mode: Some(true),
            ddi_mounted: true,
            wifi_paired: true,
            ready_zero_wda: true,
            android_unauthorized: false,
        }]);
        assert_eq!(
            wifi_only_android[0].file_bridge_transport_id(FileBridgeTransportMode::Usb),
            Err(FileBridgeTransportMismatch::NeedUsb)
        );
        assert_eq!(
            wifi_only_android[0].file_bridge_transport_id(FileBridgeTransportMode::Auto),
            Ok(("192.168.2.194:34005".into(), true))
        );

        // Wi-Fi thumbnail throttling policy
        assert_eq!(
            thumbnail_batch_policy(false, false),
            (16, Duration::from_millis(100))
        );
        assert_eq!(
            thumbnail_batch_policy(false, true),
            (16, Duration::from_millis(100))
        );
        assert_eq!(
            thumbnail_batch_policy(true, false),
            (6, Duration::from_millis(160))
        );
        assert_eq!(
            thumbnail_batch_policy(true, true),
            (3, Duration::from_millis(240))
        );
    }
}
