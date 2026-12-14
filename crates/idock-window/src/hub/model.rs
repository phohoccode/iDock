use crate::MirrorWindowOptions;
use idock_core::{
    ConnectionType, FileBridgeOverview, HardwareButton, IdockConfig, IdockError, InputBackend,
    MediaFilter, MediaItem, RemoteFileEntry, Result, TelemetryTracker, TransferProgress,
    TransferSummary, VideoFrame,
};
use idock_diagnostics::{DiagnosticReport, FixAction};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::watch;

/// Enriched device card discovered over USB or Wi-Fi.
#[derive(Debug, Clone)]
pub struct HubDeviceEntry {
    pub udid: String,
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
}

/// Deduplicated Hero iPhone combining USB + Wi-Fi links for the same physical UDID.
#[derive(Debug, Clone)]
pub(crate) struct MergedDevice {
    pub(crate) udid: String,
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
}

pub(super) fn merge_devices_by_udid(raw: &[HubDeviceEntry]) -> Vec<MergedDevice> {
    let mut map: BTreeMap<String, MergedDevice> = BTreeMap::new();
    for d in raw {
        let entry = map.entry(d.udid.clone()).or_insert_with(|| MergedDevice {
            udid: d.udid.clone(),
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
        });
        match d.connection {
            ConnectionType::Usb => {
                entry.has_usb = true;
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
            }
            ConnectionType::Wifi => {
                entry.has_wifi = true;
                entry.wifi_ip = Some(d.address.clone());
            }
            ConnectionType::Mock => {}
        }
        entry.wifi_paired = entry.wifi_paired || d.wifi_paired;
        entry.ready_zero_wda = entry.ready_zero_wda || d.ready_zero_wda;
    }
    map.into_values().collect()
}

#[derive(Debug, Clone)]
pub enum HubMirrorRequest {
    AutoBest,
    Device {
        udid: String,
        connection: ConnectionType,
        ip: Option<String>,
    },
    AirPlayViewOnly,
}

pub struct HubMirrorLaunch {
    pub options: MirrorWindowOptions,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub input: Arc<dyn InputBackend>,
    pub telemetry: TelemetryTracker,
    pub retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    pub audio_ctrl: Option<idock_core::LiveAudioController>,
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

/// Persistent UI state for the `Tệp tin` tab.
#[derive(Default)]
pub(crate) struct FileBridgeUiState {
    pub(crate) sub_tab: FileBridgeSubTab,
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
    pub(crate) preview: Option<MediaPreviewState>,
    pub(crate) selected_app_bundle: Option<String>,
    pub(crate) current_app_dir: String,
    pub(crate) app_entries: Vec<RemoteFileEntry>,
    /// In-memory cache of visited `(bundle_id, dir)` listings for instant app switching.
    pub(crate) app_dir_cache: HashMap<(String, String), Vec<RemoteFileEntry>>,
    pub(crate) app_loading: bool,
    pub(crate) show_new_folder_input: bool,
    pub(crate) new_folder_name: String,
    pub(crate) confirm_delete_path: Option<String>,
    pub(crate) transfer_progress: Option<TransferProgress>,
    pub(crate) last_summary: Option<TransferSummary>,
    pub(crate) drag_hovering: bool,
}

impl FileBridgeUiState {
    pub(crate) fn new() -> Self {
        Self {
            current_app_dir: "/Documents".to_string(),
            ..Default::default()
        }
    }

    pub(crate) fn set_overview(&mut self, ov: FileBridgeOverview) {
        self.overview = Some(Arc::new(ov));
        self.rebuild_filtered_media();
    }

    pub(crate) fn rebuild_filtered_media(&mut self) {
        self.filtered_media_filter = self.media_filter;
        self.filtered_media_indices.clear();
        let Some(ref ov) = self.overview else { return };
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
    fn mount_ddi(&self, config: &IdockConfig) -> Result<String>;
    fn wifi_pair(&self, config: &IdockConfig) -> Result<String>;
    fn reveal_developer_mode(&self, config: &IdockConfig) -> Result<String>;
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
        _config: &IdockConfig,
        _udid: Option<&str>,
    ) -> Result<FileBridgeOverview> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    fn list_app_documents(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _bundle_id: &str,
        _rel_dir: &str,
    ) -> Result<Vec<RemoteFileEntry>> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn export_dcim_media(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _items: Vec<MediaItem>,
        _dest_dir: PathBuf,
        _skip_existing: bool,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn download_app_file(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _bundle_id: String,
        _remote_path: String,
        _size_bytes: u64,
        _dest_dir: PathBuf,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn upload_files_to_app(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _bundle_id: String,
        _app_display_name: String,
        _remote_dir: String,
        _local_paths: Vec<PathBuf>,
        _cancel: Arc<AtomicBool>,
        _on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    fn create_app_folder(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _bundle_id: &str,
        _parent_dir: &str,
        _folder_name: &str,
    ) -> Result<String> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    fn delete_app_entry(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _bundle_id: &str,
        _remote_path: &str,
        _is_dir: bool,
    ) -> Result<()> {
        Err(IdockError::Other(
            "Tính năng truyền tệp chưa được bật trong bản build này.".into(),
        ))
    }

    fn fetch_media_preview_bytes(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _remote_path: &str,
    ) -> Result<Vec<u8>> {
        Err(IdockError::Other(
            "Tính năng xem trước chưa được bật trong bản build này.".into(),
        ))
    }

    fn download_media_to_temp(
        &self,
        _config: &IdockConfig,
        _udid: Option<&str>,
        _item: &MediaItem,
    ) -> Result<PathBuf> {
        Err(IdockError::Other(
            "Tính năng mở tệp ngoài chưa được bật trong bản build này.".into(),
        ))
    }
}

pub(super) enum HubEvent {
    PhoneFrameReady,
    HubRepaint,
    HubAnimTick,
    DevicesLoaded(Vec<HubDeviceEntry>),
    MirrorStarted(std::result::Result<HubMirrorLaunch, String>),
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
    StopMirror,
    RetryWifiNow,
    DismissConnectError,
    OpenDoctorTab,
    MountDdi,
    WifiPair,
    RevealDeveloperMode,
    RunDoctor,
    ApplyDoctorFix(FixAction),
    PhoneButton(HardwareButton),
    PhoneScreenshot,
    PhoneToggleTop,
    PhoneRotate,
    PhoneScale(f64),
    ToggleMiniMode,
    RefreshAudioDevices,
    SaveConfig,
    ResetConfig,
    // --- Native File & Media Bridge ---
    RefreshFileBridge,
    SetFileBridgeTransport(idock_core::FileBridgeTransportMode),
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
