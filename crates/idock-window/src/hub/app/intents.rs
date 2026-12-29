use super::ControlHubApp;
use crate::hub::dialogs::{open_folder_in_explorer, pick_files_dialog, pick_folder_dialog};
use crate::hub::model::{HubEvent, HubTab, UiIntent};
use crate::i18n::{
    fmt_audio_devices_found, fmt_default_dir_set, fmt_file_transport_mode, fmt_folder_created,
    fmt_rotated, fmt_saved_screenshot, strings,
};
use idock_core::{AudioControlState, DevicePlatform, HardwareButton, IdockConfig};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use winit::event_loop::ActiveEventLoop;

impl ControlHubApp {
    pub(super) fn apply_intents(&mut self, event_loop: &ActiveEventLoop, intents: Vec<UiIntent>) {
        for intent in intents {
            match intent {
                UiIntent::DragWindow => {
                    if let Some(hub) = &self.hub {
                        let _ = hub.window.drag_window();
                    }
                }
                UiIntent::MinimizeWindow => {
                    if let Some(hub) = &self.hub {
                        hub.window.set_minimized(true);
                    }
                }
                UiIntent::CloseApp => {
                    self.shutdown_all_phones();
                    event_loop.exit();
                    return;
                }
                UiIntent::RescanDevices => self.trigger_scan(),
                UiIntent::StartMirror(req) => self.trigger_mirror(req),
                UiIntent::StopMirror(session_id) => {
                    if self.close_session_by_id(session_id) {
                        let lang = self.config.language.resolve();
                        self.show_toast(false, strings(lang).toast_disconnected);
                    }
                }
                UiIntent::FocusSession(session_id) => {
                    self.active_session_id = Some(session_id);
                    if let Some(sess) = self.find_session_mut(session_id) {
                        sess.window.focus_window();
                    }
                    self.rebalance_window_budgets();
                }
                UiIntent::SelectActiveControlSession(session_id) => {
                    self.active_session_id = Some(session_id);
                    self.rebalance_window_budgets();
                }
                UiIntent::RetryWifiNow(session_id) => {
                    if let Some(sess) = self.find_session_mut(session_id) {
                        if let Some(notify) = &sess.retry_wifi_notify {
                            notify.notify_one();
                            let lang = self.config.language.resolve();
                            self.show_toast(false, strings(lang).toast_retrying_wifi);
                        }
                    }
                }
                UiIntent::DismissConnectError => {
                    self.connect_error = None;
                }
                UiIntent::OpenDoctorTab => {
                    self.connect_error = None;
                    self.tab = HubTab::Doctor;
                    self.sync_window_size();
                    if !self.doctor_running {
                        self.trigger_doctor();
                    }
                }
                UiIntent::MountDdi => self.trigger_mount_ddi(),
                UiIntent::WifiPair => self.trigger_wifi_pair(),
                UiIntent::AndroidEnableWifi(serial) => self.trigger_android_enable_wifi(serial),
                UiIntent::RevealDeveloperMode => self.trigger_reveal_dev_mode(),
                UiIntent::RunDoctor => self.trigger_doctor(),
                UiIntent::ApplyDoctorFix(action) => self.trigger_doctor_fix(action),
                UiIntent::PhoneButton { session_id, button } => {
                    let lang = self.config.language.resolve();
                    if let Some(sess) = self.find_session_mut(session_id) {
                        if button == HardwareButton::ToggleDisplayPower {
                            let on = sess.window.toggle_display_power();
                            let s = strings(lang);
                            self.show_toast(
                                false,
                                if on {
                                    s.toast_screen_on
                                } else {
                                    s.toast_screen_off
                                },
                            );
                        } else {
                            sess.window.press_hardware_button(button);
                        }
                    }
                }
                UiIntent::PhoneScreenshot(session_id) => {
                    let lang = self.config.language.resolve();
                    let saved = self
                        .find_session_mut(session_id)
                        .and_then(|sess| sess.window.save_screenshot());
                    if let Some(file) = saved {
                        self.show_toast(false, fmt_saved_screenshot(lang, &file));
                    } else {
                        self.show_toast(true, strings(lang).toast_no_frame_yet);
                    }
                }
                UiIntent::PhoneToggleTop(session_id) => {
                    let lang = self.config.language.resolve();
                    if let Some(sess) = self.find_session_mut(session_id) {
                        let on = sess.window.toggle_always_on_top();
                        let s = strings(lang);
                        self.show_toast(false, if on { s.toast_pin_on } else { s.toast_pin_off });
                    }
                }
                UiIntent::PhoneRotate(session_id) => {
                    let lang = self.config.language.resolve();
                    if let Some(sess) = self.find_session_mut(session_id) {
                        let orient = sess.window.rotate_next();
                        self.show_toast(false, fmt_rotated(lang, orient.label(lang)));
                    }
                }
                UiIntent::PhoneScale { session_id, delta } => {
                    if let Some(sess) = self.find_session_mut(session_id) {
                        sess.window.apply_phone_scale(delta);
                    }
                }
                UiIntent::SetSessionAudio { session_id, state } => {
                    let output_dev = self.config.audio_output_device.clone();
                    let auto_mute_ios = self.config.auto_mute_iphone_on_connect;
                    if let Some(sess) = self.find_session_mut(session_id) {
                        let mut next = state;
                        next.device_name = output_dev;
                        next.auto_mute_iphone_on_connect =
                            sess.platform == DevicePlatform::Ios && auto_mute_ios;
                        sess.audio_state = next.clone();
                        if let Some(ref ctrl) = sess.audio_ctrl {
                            ctrl.set_enabled(next.enabled);
                            ctrl.set_volume(next.volume);
                            ctrl.set_muted(next.muted);
                        }
                    }
                }
                UiIntent::ToggleMiniMode => {
                    self.mini_mode = !self.mini_mode;
                    self.sync_window_size();
                }
                UiIntent::RefreshAudioDevices => {
                    self.audio_devices = self.callbacks.list_audio_devices();
                    let lang = self.config.language.resolve();
                    self.show_toast(
                        false,
                        fmt_audio_devices_found(lang, self.audio_devices.len()),
                    );
                }
                UiIntent::SaveConfig => {
                    for sess in self.phones.values_mut() {
                        sess.audio_state.device_name = self.config.audio_output_device.clone();
                        if let Some(ref ctrl) = sess.audio_ctrl {
                            ctrl.set_device(self.config.audio_output_device.clone());
                            if sess.platform == DevicePlatform::Ios {
                                ctrl.set_auto_mute_iphone_on_connect(
                                    self.config.auto_mute_iphone_on_connect,
                                );
                            }
                        }
                    }
                    let lang = self.config.language.resolve();
                    match self.config.save() {
                        Ok(()) => self.show_toast(false, strings(lang).toast_settings_saved),
                        Err(e) => {
                            let loc = idock_core::localize_error_str(&format!("I/O error: {e}"));
                            self.show_toast(true, loc.toast_text_for(lang));
                        }
                    }
                }
                UiIntent::ResetConfig => {
                    self.config = IdockConfig::default();
                    for sess in self.phones.values_mut() {
                        sess.audio_state = AudioControlState::from_config(&self.config);
                        if let Some(ref ctrl) = sess.audio_ctrl {
                            ctrl.apply_config(&self.config);
                        }
                    }
                    let _ = self.config.save();
                    let lang = self.config.language.resolve();
                    self.show_toast(false, strings(lang).toast_defaults_restored);
                }
                UiIntent::SelectFileDevice(phys_id) => {
                    if self.files_state.selected_device_key.as_deref() != Some(phys_id.as_str()) {
                        self.cancel_thumb_worker();
                        self.files_state.selected_device_key = Some(phys_id);
                        self.files_state.overview = None;
                        self.files_state.preview = None;
                        self.files_state.selected_media.clear();
                        self.files_state.selected_app_bundle = None;
                        self.files_state.app_entries.clear();
                        self.files_state.app_dir_cache.clear();
                        self.files_state.thumb_textures.clear();
                        self.files_state.thumb_last_access.clear();
                        self.files_state.error = None;
                        self.trigger_file_overview();
                    }
                }
                UiIntent::RefreshFileBridge => self.trigger_file_overview(),
                UiIntent::SetFileBridgeTransport(mode) => {
                    self.cancel_thumb_worker();
                    self.config.file_bridge_transport = mode;
                    let _ = self.config.save();
                    self.files_state.app_dir_cache.clear();
                    self.files_state.preview = None;
                    let lang = self.config.language.resolve();
                    self.show_toast(false, fmt_file_transport_mode(lang, mode.label(lang)));
                    self.trigger_file_overview();
                }
                UiIntent::SetMediaViewMode(view_mode) => {
                    if view_mode != idock_core::MediaViewMode::Grid {
                        self.cancel_thumb_worker();
                    }
                    self.config.file_bridge_media_view = view_mode;
                    let _ = self.config.save();
                }
                UiIntent::PickExportFolder => {
                    let proxy = self.proxy.clone();
                    let title = strings(self.config.language.resolve()).dialog_pick_export_folder;
                    std::thread::spawn(move || {
                        if let Some(dir) = pick_folder_dialog(title) {
                            let _ = proxy.send_event(HubEvent::ExportFolderPicked(dir));
                        }
                    });
                }
                UiIntent::OpenExportFolder(dir) => open_folder_in_explorer(&dir),
                UiIntent::ExportSelectedMedia {
                    items,
                    skip_existing,
                } => self.trigger_export_media(items, skip_existing),
                UiIntent::SelectShareableApp(bundle_id) => {
                    let target_dir = if bundle_id.starts_with("android:") {
                        match bundle_id.as_str() {
                            "android:idock" => "/sdcard/Download/iDock".to_string(),
                            "android:download" => "/sdcard/Download".to_string(),
                            "android:documents" => "/sdcard/Documents".to_string(),
                            "android:dcim" => "/sdcard/DCIM".to_string(),
                            "android:sdcard" => "/sdcard".to_string(),
                            _ => "/sdcard/Download/iDock".to_string(),
                        }
                    } else {
                        let d = if self.config.file_bridge_default_app.as_deref()
                            == Some(bundle_id.as_str())
                        {
                            self.config
                                .file_bridge_default_dir
                                .clone()
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| "/Documents/iDock".to_string())
                        } else {
                            "/Documents/iDock".to_string()
                        };
                        self.config.file_bridge_default_app = Some(bundle_id.clone());
                        self.config.file_bridge_default_dir = Some(d.clone());
                        let _ = self.config.save();
                        d
                    };
                    self.files_state.show_host_app_picker = false;
                    self.trigger_list_app_dir(bundle_id, target_dir);
                }
                UiIntent::SetDefaultDropTarget { bundle_id, dir } => {
                    self.config.file_bridge_default_app = Some(bundle_id);
                    self.config.file_bridge_default_dir = Some(dir.clone());
                    let _ = self.config.save();
                    let short_dir = dir
                        .strip_prefix("/Documents")
                        .unwrap_or("")
                        .trim_start_matches('/');
                    let lang = self.config.language.resolve();
                    let msg = if short_dir.is_empty() {
                        strings(lang).toast_default_root_set.to_string()
                    } else {
                        fmt_default_dir_set(lang, short_dir)
                    };
                    self.show_toast(false, msg);
                }
                UiIntent::PreviewMedia(item) => self.trigger_preview_media(item),
                UiIntent::ClosePreview => {
                    self.files_state.preview = None;
                }
                UiIntent::OpenMediaExternal(item) => self.trigger_open_media_external(item),
                UiIntent::NavigateAppDir(dir) => {
                    if let Some(bundle) = self.files_state.selected_app_bundle.clone() {
                        self.trigger_list_app_dir(bundle, dir);
                    }
                }
                UiIntent::PickAndUploadFiles => {
                    let proxy = self.proxy.clone();
                    let title = strings(self.config.language.resolve()).dialog_pick_upload_files;
                    std::thread::spawn(move || {
                        let files = pick_files_dialog(title);
                        if !files.is_empty() {
                            let _ = proxy.send_event(HubEvent::UploadFilesPicked(files));
                        }
                    });
                }
                UiIntent::DownloadAppFile {
                    remote_path,
                    size_bytes,
                } => self.trigger_download_app_file(remote_path, size_bytes),
                UiIntent::CreateAppFolder(folder_name) => {
                    if let (Some(bundle_id), Some(target)) = (
                        self.files_state.selected_app_bundle.clone(),
                        self.resolve_file_bridge_target(),
                    ) {
                        let parent_dir = self.files_state.current_app_dir.clone();
                        let cb = Arc::clone(&self.callbacks);
                        let cfg = self.config.clone();
                        let lang = cfg.language.resolve();
                        let proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            let (ok, message) = match cb.create_app_folder(
                                &cfg,
                                target.platform,
                                Some(&target.transport_id),
                                &bundle_id,
                                &parent_dir,
                                &folder_name,
                            ) {
                                Ok(_) => (true, fmt_folder_created(lang, &folder_name)),
                                Err(e) => (false, e.to_string()),
                            };
                            let _ = proxy.send_event(HubEvent::AppMutationFinished { ok, message });
                        });
                    }
                }
                UiIntent::DeleteAppEntry {
                    remote_path,
                    is_dir,
                } => {
                    if let (Some(bundle_id), Some(target)) = (
                        self.files_state.selected_app_bundle.clone(),
                        self.resolve_file_bridge_target(),
                    ) {
                        let cb = Arc::clone(&self.callbacks);
                        let cfg = self.config.clone();
                        let lang = cfg.language.resolve();
                        let proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            let (ok, message) = match cb.delete_app_entry(
                                &cfg,
                                target.platform,
                                Some(&target.transport_id),
                                &bundle_id,
                                &remote_path,
                                is_dir,
                            ) {
                                Ok(()) => (true, strings(lang).toast_deleted_item.to_string()),
                                Err(e) => (false, e.to_string()),
                            };
                            let _ = proxy.send_event(HubEvent::AppMutationFinished { ok, message });
                        });
                    }
                }
                UiIntent::CancelTransfer => {
                    if let Some(ref cancel) = self.transfer_cancel {
                        cancel.store(true, Ordering::Relaxed);
                        let lang = self.config.language.resolve();
                        self.show_toast(false, strings(lang).toast_cancelling_transfer);
                    }
                }
                UiIntent::DismissTransferSummary => {
                    self.files_state.last_summary = None;
                }
            }
        }
        if let Some(hub) = &self.hub {
            hub.window.request_redraw();
        }
    }
}
