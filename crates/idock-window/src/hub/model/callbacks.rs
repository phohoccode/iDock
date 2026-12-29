use super::devices::{HubDeviceEntry, HubDoctorSummary, HubMirrorLaunch, HubMirrorRequest};
use idock_core::{
    ClipboardLoopGuard, DevicePlatform, FileBridgeOverview, IdockConfig, IdockError, MediaItem,
    RemoteFileEntry, Result, TransferProgress, TransferSummary,
};
use idock_diagnostics::FixAction;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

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
