use super::CliHubCallbacks;
use idock_android::{
    create_android_folder, delete_android_entry, download_android_file,
    download_android_media_to_temp, export_android_dcim_media, fetch_android_media_preview_bytes,
    fetch_android_media_thumbnails_batch, list_android_documents,
    load_android_file_bridge_overview, upload_files_to_android,
};
use idock_core::{
    DevicePlatform, FileBridgeOverview, IdockConfig, IdockError, MediaItem, RemoteFileEntry,
    Result, TransferProgress, TransferSummary,
};
use idock_ios::{
    create_app_folder, delete_app_entry, download_app_file, download_media_to_temp,
    export_dcim_media, fetch_media_preview_bytes, fetch_media_thumbnails_batch,
    invalidate_file_bridge_cache, list_app_documents, load_file_bridge_overview,
    upload_files_to_app,
};
use std::sync::Arc;

impl CliHubCallbacks {
    pub(super) fn invalidate_file_bridge_cache_impl(&self) {
        self.rt_handle.block_on(invalidate_file_bridge_cache());
    }

    pub(super) fn load_file_bridge_overview_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
    ) -> Result<FileBridgeOverview> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(load_android_file_bridge_overview(config, serial));
        }
        self.rt_handle.block_on(load_file_bridge_overview(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
        ))
    }

    pub(super) fn list_app_documents_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        rel_dir: &str,
    ) -> Result<Vec<RemoteFileEntry>> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(list_android_documents(config, serial, bundle_id, rel_dir));
        }
        self.rt_handle.block_on(list_app_documents(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            rel_dir,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn export_dcim_media_impl(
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
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(export_android_dcim_media(
                config,
                serial,
                &items,
                &dest_dir,
                skip_existing,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(export_dcim_media(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &items,
            &dest_dir,
            skip_existing,
            cancel,
            move |p| on_progress(p),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn download_app_file_impl(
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
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(download_android_file(
                config,
                serial,
                &bundle_id,
                &remote_path,
                size_bytes,
                &dest_dir,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(download_app_file(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &bundle_id,
            &remote_path,
            size_bytes,
            &dest_dir,
            cancel,
            move |p| on_progress(p),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn upload_files_to_app_impl(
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
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(upload_files_to_android(
                config,
                serial,
                &bundle_id,
                &app_display_name,
                &remote_dir,
                &local_paths,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(upload_files_to_app(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &bundle_id,
            &app_display_name,
            &remote_dir,
            &local_paths,
            cancel,
            move |p| on_progress(p),
        ))
    }

    pub(super) fn create_app_folder_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        parent_dir: &str,
        folder_name: &str,
    ) -> Result<String> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(create_android_folder(
                config,
                serial,
                bundle_id,
                parent_dir,
                folder_name,
            ));
        }
        self.rt_handle.block_on(create_app_folder(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            parent_dir,
            folder_name,
        ))
    }

    pub(super) fn delete_app_entry_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        remote_path: &str,
        is_dir: bool,
    ) -> Result<()> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(delete_android_entry(
                config,
                serial,
                bundle_id,
                remote_path,
                is_dir,
            ));
        }
        self.rt_handle.block_on(delete_app_entry(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            remote_path,
            is_dir,
        ))
    }

    pub(super) fn fetch_media_preview_bytes_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_path: &str,
    ) -> Result<Vec<u8>> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(fetch_android_media_preview_bytes(
                config,
                serial,
                remote_path,
            ));
        }
        self.rt_handle.block_on(fetch_media_preview_bytes(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            remote_path,
        ))
    }

    pub(super) fn fetch_media_thumbnails_batch_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_paths: Vec<String>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync>,
    ) -> Result<()> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(fetch_android_media_thumbnails_batch(
                    config,
                    serial,
                    &remote_paths,
                    cancel,
                    move |path, bytes| on_thumb(path, bytes),
                ));
        }
        self.rt_handle.block_on(fetch_media_thumbnails_batch(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &remote_paths,
            cancel,
            move |path, bytes| on_thumb(path, bytes),
        ))
    }

    pub(super) fn download_media_to_temp_impl(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        item: &MediaItem,
    ) -> Result<std::path::PathBuf> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(download_android_media_to_temp(config, serial, item));
        }
        self.rt_handle.block_on(download_media_to_temp(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            item,
        ))
    }
}
