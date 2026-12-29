use super::ControlHubApp;
use crate::hub::dialogs::decode_preview_rgba;
use crate::hub::model::{
    FileBridgeSubTab, FileBridgeTarget, FileBridgeTransportMismatch, HubEvent, HubTab,
    MediaPreviewState, MergedDevice,
};
use crate::i18n::{fmt_sending_files, strings};
use idock_core::{default_file_bridge_export_dir, DevicePlatform, MediaItem, TransferDirection};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

impl ControlHubApp {
    pub(super) fn resolve_file_bridge_target(&self) -> Option<FileBridgeTarget> {
        self.resolve_file_bridge_target_for(self.files_state.selected_device_key.as_deref())
    }

    pub(super) fn choose_file_bridge_device(
        &self,
        explicit_phys: Option<&str>,
    ) -> Option<&MergedDevice> {
        let active_phys = self
            .active_session_id
            .and_then(|aid| self.phones.values().find(|s| s.session_id == aid))
            .map(|s| s.physical_id.as_str());

        explicit_phys
            .and_then(|k| {
                self.merged_devices
                    .iter()
                    .find(|d| d.physical_id == k && !d.android_unauthorized)
            })
            .or_else(|| {
                active_phys.and_then(|k| {
                    self.merged_devices
                        .iter()
                        .find(|d| d.physical_id == k && !d.android_unauthorized)
                })
            })
            .or_else(|| self.merged_devices.iter().find(|d| !d.android_unauthorized))
            .or_else(|| self.merged_devices.first())
    }

    pub(super) fn resolve_file_bridge_target_for(
        &self,
        explicit_phys: Option<&str>,
    ) -> Option<FileBridgeTarget> {
        let chosen = self.choose_file_bridge_device(explicit_phys)?;
        let (transport_id, is_wifi) = chosen
            .file_bridge_transport_id(self.config.file_bridge_transport)
            .ok()?;
        Some(FileBridgeTarget {
            platform: chosen.platform,
            physical_id: chosen.physical_id.clone(),
            transport_id,
            display_name: chosen.name.clone(),
            is_wifi,
        })
    }

    pub(super) fn effective_export_dir(&self) -> PathBuf {
        self.config
            .file_bridge_export_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_file_bridge_export_dir)
    }

    pub(super) fn trigger_file_overview(&mut self) {
        if self.files_state.loading {
            return;
        }
        self.cancel_thumb_worker();
        let lang = self.config.language.resolve();
        let Some(chosen) = self
            .choose_file_bridge_device(self.files_state.selected_device_key.as_deref())
            .cloned()
        else {
            self.files_state.loading = false;
            self.files_state.overview = None;
            self.files_state.error = Some(
                lang.pick(
                    "Chưa phát hiện thiết bị iPhone hoặc Android nào. Hãy kết nối cáp USB hoặc Wi-Fi rồi bấm Làm mới.",
                    "No iPhone or Android device detected. Connect via USB or Wi-Fi and click Refresh.",
                )
                .to_string(),
            );
            return;
        };
        let (transport_id, is_wifi) = match chosen
            .file_bridge_transport_id(self.config.file_bridge_transport)
        {
            Ok(v) => v,
            Err(FileBridgeTransportMismatch::NeedUsb) => {
                self.files_state.loading = false;
                self.files_state.overview = None;
                self.files_state.selected_device_key = Some(chosen.physical_id.clone());
                self.files_state.active_platform = chosen.platform;
                self.files_state.active_device_name = chosen.name.clone();
                self.files_state.error = Some(match lang {
                    idock_core::ResolvedLanguage::Vi => format!(
                        "Thiết bị {} hiện chỉ có kết nối Wi-Fi. Hãy cắm cáp USB hoặc chuyển chế độ sang Tự động / Wi-Fi.",
                        chosen.name
                    ),
                    idock_core::ResolvedLanguage::En => format!(
                        "Device {} is currently connected over Wi-Fi only. Plug in a USB cable or switch mode to Auto / Wi-Fi.",
                        chosen.name
                    ),
                });
                return;
            }
            Err(FileBridgeTransportMismatch::NeedWifi) => {
                self.files_state.loading = false;
                self.files_state.overview = None;
                self.files_state.selected_device_key = Some(chosen.physical_id.clone());
                self.files_state.active_platform = chosen.platform;
                self.files_state.active_device_name = chosen.name.clone();
                self.files_state.error = Some(match lang {
                    idock_core::ResolvedLanguage::Vi => format!(
                        "Thiết bị {} hiện chỉ có kết nối USB. Hãy bật Wi-Fi / Wireless Debugging hoặc chuyển chế độ sang Tự động / USB.",
                        chosen.name
                    ),
                    idock_core::ResolvedLanguage::En => format!(
                        "Device {} is currently connected over USB only. Enable Wi-Fi / Wireless Debugging or switch mode to Auto / USB.",
                        chosen.name
                    ),
                });
                return;
            }
        };
        let target = FileBridgeTarget {
            platform: chosen.platform,
            physical_id: chosen.physical_id,
            transport_id,
            display_name: chosen.name,
            is_wifi,
        };
        let _ = target.is_wifi;
        let platform_changed = self.files_state.active_platform != target.platform;
        self.files_state.selected_device_key = Some(target.physical_id.clone());
        self.files_state.active_platform = target.platform;
        self.files_state.active_device_name = target.display_name.clone();
        if platform_changed {
            self.files_state.selected_app_bundle = None;
            self.files_state.current_app_dir = if target.platform == DevicePlatform::Android {
                "/sdcard/Download/iDock".to_string()
            } else {
                "/Documents/iDock".to_string()
            };
        }
        self.files_state.loading = true;
        self.files_state.error = None;
        self.files_state.app_dir_cache.clear();
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            cb.invalidate_file_bridge_cache();
            let res = cb
                .load_file_bridge_overview(&cfg, target.platform, Some(&target.transport_id))
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::FileOverviewLoaded(res));
        });
    }

    pub(super) fn trigger_list_app_dir(&mut self, bundle_id: String, dir: String) {
        self.files_state.selected_app_bundle = Some(bundle_id.clone());
        self.files_state.current_app_dir = dir.clone();
        self.files_state.confirm_delete_path = None;
        if let Some(cached) = self
            .files_state
            .app_dir_cache
            .get(&(bundle_id.clone(), dir.clone()))
            .cloned()
        {
            self.files_state.app_entries = cached;
            self.files_state.app_loading = false;
            self.files_state.error = None;
            return;
        }
        let Some(target) = self.resolve_file_bridge_target() else {
            return;
        };
        self.files_state.app_loading = true;
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let result = cb
                .list_app_documents(
                    &cfg,
                    target.platform,
                    Some(&target.transport_id),
                    &bundle_id,
                    &dir,
                )
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::AppDirLoaded {
                bundle_id,
                dir,
                result,
            });
        });
    }

    pub(super) fn trigger_export_media(&mut self, items: Vec<MediaItem>, skip_existing: bool) {
        if self.files_state.transfer_progress.is_some() || items.is_empty() {
            return;
        }
        let Some(target) = self.resolve_file_bridge_target() else {
            return;
        };
        self.cancel_thumb_worker();
        let cancel = Arc::new(AtomicBool::new(false));
        self.transfer_cancel = Some(Arc::clone(&cancel));
        self.files_state.last_summary = None;
        self.files_state.error = None;
        let total = items.len();
        let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
        self.files_state.transfer_progress = Some(idock_core::TransferProgress {
            direction: TransferDirection::Download,
            current_file: items.first().map(|i| i.name.clone()).unwrap_or_default(),
            files_done: 0,
            files_total: total,
            files_skipped: 0,
            bytes_done: 0,
            bytes_total: total_bytes,
            speed_mbps: 0.0,
        });

        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let dest = self.effective_export_dir();
        let proxy = self.proxy.clone();
        let progress_proxy = self.proxy.clone();
        let on_progress: Arc<dyn Fn(idock_core::TransferProgress) + Send + Sync> =
            Arc::new(move |p| {
                let _ = progress_proxy.send_event(HubEvent::TransferProgressUpdate(p));
            });

        std::thread::spawn(move || {
            let res = cb
                .export_dcim_media(
                    &cfg,
                    target.platform,
                    Some(&target.transport_id),
                    items,
                    dest,
                    skip_existing,
                    cancel,
                    on_progress,
                )
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::TransferFinished(res));
        });
    }

    pub(super) fn trigger_download_app_file(&mut self, remote_path: String, size_bytes: u64) {
        if self.files_state.transfer_progress.is_some() {
            return;
        }
        self.cancel_thumb_worker();
        let Some(bundle_id) = self.files_state.selected_app_bundle.clone() else {
            return;
        };
        let Some(target) = self.resolve_file_bridge_target() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.transfer_cancel = Some(Arc::clone(&cancel));
        self.files_state.last_summary = None;
        self.files_state.error = None;
        let file_name = remote_path
            .rsplit('/')
            .next()
            .unwrap_or(&remote_path)
            .to_string();
        self.files_state.transfer_progress = Some(idock_core::TransferProgress {
            direction: TransferDirection::Download,
            current_file: file_name,
            files_done: 0,
            files_total: 1,
            files_skipped: 0,
            bytes_done: 0,
            bytes_total: size_bytes,
            speed_mbps: 0.0,
        });

        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let dest = self.effective_export_dir();
        let proxy = self.proxy.clone();
        let progress_proxy = self.proxy.clone();
        let on_progress: Arc<dyn Fn(idock_core::TransferProgress) + Send + Sync> =
            Arc::new(move |p| {
                let _ = progress_proxy.send_event(HubEvent::TransferProgressUpdate(p));
            });

        std::thread::spawn(move || {
            let res = cb
                .download_app_file(
                    &cfg,
                    target.platform,
                    Some(&target.transport_id),
                    bundle_id,
                    remote_path,
                    size_bytes,
                    dest,
                    cancel,
                    on_progress,
                )
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::TransferFinished(res));
        });
    }

    pub(super) fn trigger_upload_files(
        &mut self,
        local_paths: Vec<PathBuf>,
        use_active_app_dir: bool,
        override_phys: Option<String>,
    ) {
        if self.files_state.transfer_progress.is_some() || local_paths.is_empty() {
            return;
        }
        let Some(target) = self.resolve_file_bridge_target_for(
            override_phys
                .as_deref()
                .or(self.files_state.selected_device_key.as_deref()),
        ) else {
            return;
        };
        self.cancel_thumb_worker();
        let cancel = Arc::new(AtomicBool::new(false));
        self.transfer_cancel = Some(Arc::clone(&cancel));
        self.files_state.last_summary = None;
        self.files_state.error = None;
        let total = local_paths.len();
        self.files_state.transfer_progress = Some(idock_core::TransferProgress {
            direction: TransferDirection::Upload,
            current_file: local_paths
                .first()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string(),
            files_done: 0,
            files_total: total,
            files_skipped: 0,
            bytes_done: 0,
            bytes_total: 0,
            speed_mbps: 0.0,
        });
        let lang = self.config.language.resolve();
        self.show_toast(false, fmt_sending_files(lang, total));

        // Determine target folder according to platform (iOS `/Documents/iDock` vs Android `/sdcard/Download/iDock`)
        let saved_default_dir = if target.platform == DevicePlatform::Android {
            "/sdcard/Download/iDock".to_string()
        } else {
            self.config
                .file_bridge_default_dir
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "/Documents/iDock".to_string())
        };
        let explicit_target = if target.platform == DevicePlatform::Android {
            if use_active_app_dir && self.files_state.active_platform == DevicePlatform::Android {
                let b = self
                    .files_state
                    .selected_app_bundle
                    .clone()
                    .unwrap_or_else(|| "android:idock".to_string());
                let name = self
                    .files_state
                    .selected_app_name()
                    .unwrap_or_else(|| "iDock".to_string());
                Some((b, name, self.files_state.current_app_dir.clone()))
            } else {
                Some((
                    "android:idock".to_string(),
                    "iDock".to_string(),
                    "/sdcard/Download/iDock".to_string(),
                ))
            }
        } else if use_active_app_dir && self.files_state.active_platform == DevicePlatform::Ios {
            self.files_state.selected_app_bundle.clone().map(|b| {
                let name = self
                    .files_state
                    .selected_app_name()
                    .unwrap_or_else(|| b.clone());
                (b, name, self.files_state.current_app_dir.clone())
            })
        } else if self.files_state.active_platform == DevicePlatform::Ios {
            self.files_state.overview.as_ref().and_then(|ov| {
                let chosen = self
                    .config
                    .file_bridge_default_app
                    .as_deref()
                    .and_then(|saved| ov.apps.iter().find(|a| a.bundle_id == saved))
                    .or_else(|| ov.apps.first());
                chosen.map(|a| {
                    (
                        a.bundle_id.clone(),
                        a.display_name.clone(),
                        saved_default_dir.clone(),
                    )
                })
            })
        } else {
            None
        };

        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        let progress_proxy = self.proxy.clone();
        let on_progress: Arc<dyn Fn(idock_core::TransferProgress) + Send + Sync> =
            Arc::new(move |p| {
                let _ = progress_proxy.send_event(HubEvent::TransferProgressUpdate(p));
            });

        std::thread::spawn(move || {
            let resolved = if let Some(t) = explicit_target {
                Ok(t)
            } else {
                match cb.load_file_bridge_overview(
                    &cfg,
                    target.platform,
                    Some(&target.transport_id),
                ) {
                    Ok(ov) => {
                        let app = cfg
                            .file_bridge_default_app
                            .as_deref()
                            .and_then(|saved| ov.apps.iter().find(|a| a.bundle_id == saved))
                            .or_else(|| ov.apps.first())
                            .cloned();
                        match app {
                            Some(a) => Ok((a.bundle_id, a.display_name, saved_default_dir)),
                            None => Err(strings(lang).toast_no_shareable_app_drop.to_string()),
                        }
                    }
                    Err(e) => Err(e.to_string()),
                }
            };

            let res = match resolved {
                Ok((bundle_id, app_name, remote_dir)) => cb
                    .upload_files_to_app(
                        &cfg,
                        target.platform,
                        Some(&target.transport_id),
                        bundle_id,
                        app_name,
                        remote_dir,
                        local_paths,
                        cancel,
                        on_progress,
                    )
                    .map_err(|e| e.to_string()),
                Err(msg) => Err(msg),
            };
            let _ = proxy.send_event(HubEvent::TransferFinished(res));
        });
    }

    pub(super) fn flush_pending_drops(&mut self) {
        if self.pending_drops.is_empty() {
            return;
        }
        let ready = self
            .last_drop_at
            .map(|t| t.elapsed() >= Duration::from_millis(120))
            .unwrap_or(true);
        if !ready {
            return;
        }
        let paths = std::mem::take(&mut self.pending_drops);
        self.last_drop_at = None;
        let drop_phys = self.last_drop_target_phys.take();
        self.files_state.drag_hovering = false;
        let use_active_dir = !self.last_drop_from_phone_window
            && self.tab == HubTab::Files
            && self.files_state.sub_tab == FileBridgeSubTab::Apps;
        self.trigger_upload_files(paths, use_active_dir, drop_phys);
    }

    pub(super) fn trigger_preview_media(&mut self, item: MediaItem) {
        let Some(target) = self.resolve_file_bridge_target() else {
            return;
        };
        self.cancel_thumb_worker();
        let remote_path = item.remote_path.clone();
        self.files_state.preview = Some(MediaPreviewState {
            item,
            loading: true,
            opening_external: false,
            texture: None,
            pending_rgba: None,
            error: None,
        });
        let lang = self.config.language.resolve();
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let result = match cb.fetch_media_preview_bytes(
                &cfg,
                target.platform,
                Some(&target.transport_id),
                &remote_path,
            ) {
                Ok(bytes) => decode_preview_rgba(&bytes, 440)
                    .ok_or_else(|| strings(lang).toast_preview_decode_failed.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let _ = proxy.send_event(HubEvent::MediaPreviewLoaded {
                remote_path,
                result,
            });
        });
    }

    pub(super) fn trigger_open_media_external(&mut self, item: MediaItem) {
        let Some(target) = self.resolve_file_bridge_target() else {
            return;
        };
        self.cancel_thumb_worker();
        if let Some(ref mut prev) = self.files_state.preview {
            prev.opening_external = true;
        }
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let res = cb
                .download_media_to_temp(&cfg, target.platform, Some(&target.transport_id), &item)
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::MediaTempReady(res));
        });
    }
}
