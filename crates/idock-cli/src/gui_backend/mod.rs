mod discovery;
mod files;
mod mirror;
mod setup;

use idock_core::{
    ClipboardLoopGuard, DevicePlatform, FileBridgeOverview, IdockConfig, MediaItem,
    RemoteFileEntry, Result, TransferProgress, TransferSummary,
};
use idock_diagnostics::{CapabilityRegistry, FixAction};
use idock_video::{is_any_audio_decoder_available, list_audio_output_devices};
use idock_window::{
    HubBackendCallbacks, HubDeviceEntry, HubDoctorSummary, HubMirrorLaunch, HubMirrorRequest,
};
use std::sync::Arc;

pub struct CliHubCallbacks {
    pub(super) rt_handle: tokio::runtime::Handle,
    pub(super) registry: Arc<CapabilityRegistry>,
}

impl CliHubCallbacks {
    pub fn new(rt_handle: tokio::runtime::Handle) -> Self {
        Self {
            rt_handle,
            registry: Arc::new(CapabilityRegistry::default()),
        }
    }
}

impl HubBackendCallbacks for CliHubCallbacks {
    fn scan_devices(&self, config: &IdockConfig) -> Vec<HubDeviceEntry> {
        self.scan_devices_impl(config)
    }

    fn start_mirror(&self, req: HubMirrorRequest, config: &IdockConfig) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_active_count(req, config, 1)
    }

    fn start_mirror_with_active_count(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        active_sessions: usize,
    ) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_context(req, config, active_sessions, None)
    }

    fn start_mirror_with_context(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        active_sessions: usize,
        clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_context_impl(req, config, active_sessions, clipboard_guard)
    }

    fn mount_ddi(&self, config: &IdockConfig) -> Result<String> {
        self.mount_ddi_impl(config)
    }

    fn wifi_pair(&self, config: &IdockConfig) -> Result<String> {
        self.wifi_pair_impl(config)
    }

    fn reveal_developer_mode(&self, config: &IdockConfig) -> Result<String> {
        self.reveal_developer_mode_impl(config)
    }

    fn android_enable_wifi(&self, serial: &str, config: &IdockConfig) -> Result<String> {
        self.android_enable_wifi_impl(serial, config)
    }

    fn run_doctor(&self, config: &IdockConfig) -> HubDoctorSummary {
        self.run_doctor_impl(config)
    }

    fn apply_doctor_fix(&self, action: &FixAction) -> Result<String> {
        self.apply_doctor_fix_impl(action)
    }

    fn list_audio_devices(&self) -> Vec<String> {
        list_audio_output_devices()
    }

    fn ffmpeg_available(&self) -> bool {
        is_any_audio_decoder_available()
    }

    fn invalidate_file_bridge_cache(&self) {
        self.invalidate_file_bridge_cache_impl();
    }

    fn load_file_bridge_overview(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
    ) -> Result<FileBridgeOverview> {
        self.load_file_bridge_overview_impl(config, platform, udid)
    }

    fn list_app_documents(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        rel_dir: &str,
    ) -> Result<Vec<RemoteFileEntry>> {
        self.list_app_documents_impl(config, platform, udid, bundle_id, rel_dir)
    }

    fn export_dcim_media(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        items: Vec<MediaItem>,
        dest_dir: std::path::PathBuf,
        skip_existing: bool,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        self.export_dcim_media_impl(
            config,
            platform,
            udid,
            items,
            dest_dir,
            skip_existing,
            cancel,
            on_progress,
        )
    }

    fn download_app_file(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: String,
        remote_path: String,
        size_bytes: u64,
        dest_dir: std::path::PathBuf,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        self.download_app_file_impl(
            config,
            platform,
            udid,
            bundle_id,
            remote_path,
            size_bytes,
            dest_dir,
            cancel,
            on_progress,
        )
    }

    fn upload_files_to_app(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: String,
        app_display_name: String,
        remote_dir: String,
        local_paths: Vec<std::path::PathBuf>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        self.upload_files_to_app_impl(
            config,
            platform,
            udid,
            bundle_id,
            app_display_name,
            remote_dir,
            local_paths,
            cancel,
            on_progress,
        )
    }

    fn create_app_folder(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        parent_dir: &str,
        folder_name: &str,
    ) -> Result<String> {
        self.create_app_folder_impl(config, platform, udid, bundle_id, parent_dir, folder_name)
    }

    fn delete_app_entry(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        remote_path: &str,
        is_dir: bool,
    ) -> Result<()> {
        self.delete_app_entry_impl(config, platform, udid, bundle_id, remote_path, is_dir)
    }

    fn fetch_media_preview_bytes(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_path: &str,
    ) -> Result<Vec<u8>> {
        self.fetch_media_preview_bytes_impl(config, platform, udid, remote_path)
    }

    fn fetch_media_thumbnails_batch(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_paths: Vec<String>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync>,
    ) -> Result<()> {
        self.fetch_media_thumbnails_batch_impl(
            config,
            platform,
            udid,
            remote_paths,
            cancel,
            on_thumb,
        )
    }

    fn download_media_to_temp(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        item: &MediaItem,
    ) -> Result<std::path::PathBuf> {
        self.download_media_to_temp_impl(config, platform, udid, item)
    }
}
