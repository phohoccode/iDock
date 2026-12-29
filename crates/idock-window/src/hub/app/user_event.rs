use super::{ActivePhoneSession, ControlHubApp};
use crate::hub::dialogs::open_file_with_default_app;
use crate::hub::model::{merge_devices_by_udid, FileBridgeSubTab, HubEvent, HubTab};
use crate::i18n::{fmt_downloaded_toast, fmt_upload_summary, strings};
use crate::ios_ui::is_transient_backend;
use crate::{spawn_frame_wakeup, wake_proxy, PhoneWindow};
use idock_core::{
    AudioControlState, DevicePlatform, SessionState, TransferDirection, MAX_CONCURRENT_SESSIONS,
};
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::time::Instant;
use tracing::info;
use winit::event_loop::ActiveEventLoop;

impl ControlHubApp {
    pub(super) fn handle_user_event(&mut self, event_loop: &ActiveEventLoop, event: HubEvent) {
        match event {
            HubEvent::PhoneFrameReady(session_id) => {
                if let Some(sess) = self.phones.values().find(|s| s.session_id == session_id) {
                    sess.window.request_redraw();
                }
            }
            HubEvent::HubRepaint => {
                // Auto-rescan device list once any session completes a settled transport switch
                // and surface recovery errors cleanly per session.
                let lang = self.config.language.resolve();
                let mut should_rescan = false;
                let mut toast_to_show: Option<(bool, String)> = None;
                for sess in self.phones.values_mut() {
                    let snap = sess.window.telemetry.snapshot();
                    let cur_backend = Some(snap.active_video_backend.clone());
                    if cur_backend != sess.last_live_backend {
                        let is_transient = cur_backend
                            .as_deref()
                            .map(is_transient_backend)
                            .unwrap_or(false);
                        sess.last_live_backend = cur_backend;
                        if !is_transient {
                            should_rescan = true;
                        }
                    }
                    match snap.state {
                        SessionState::Error | SessionState::Recovering => {
                            if let Some(err) = snap.last_error {
                                if sess.last_surfaced_error.as_deref() != Some(err.as_str()) {
                                    sess.last_surfaced_error = Some(err.clone());
                                    let loc = idock_core::localize_error_str(&err);
                                    toast_to_show = Some((true, loc.toast_text_for(lang)));
                                }
                            }
                        }
                        SessionState::Streaming => {
                            if sess.last_surfaced_error.take().is_some() {
                                toast_to_show =
                                    Some((false, strings(lang).toast_auto_reconnected.to_string()));
                            }
                        }
                        _ => {}
                    }
                }
                if should_rescan {
                    self.trigger_scan();
                }
                let showed_toast = toast_to_show.is_some();
                if let Some((is_err, msg)) = toast_to_show {
                    self.show_toast(is_err, msg);
                }

                // Flush any batched drag-and-drop file paths after 120ms settle window
                self.flush_pending_drops();

                // Auto-expire Dynamic Island toast cleanly
                let mut expired = false;
                if let Some(t) = &self.toast {
                    if Instant::now() >= t.expires_at {
                        expired = true;
                    }
                }
                if expired {
                    self.toast = None;
                }
                let next_island_key = self
                    .active_session_id
                    .and_then(|aid| self.phones.values().find(|s| s.session_id == aid))
                    .or_else(|| self.phones.values().next())
                    .map(|sess| {
                        let snap = sess.window.telemetry.snapshot();
                        let fps_disp = if snap.unique_presented_fps > 0.0 {
                            snap.unique_presented_fps
                        } else {
                            snap.fps
                        }
                        .round() as u32;
                        (
                            Some(sess.session_id),
                            fps_disp,
                            snap.active_video_backend.clone(),
                        )
                    });
                let island_changed = next_island_key != self.last_hub_island_key;
                self.last_hub_island_key = next_island_key;
                if let Some(hub) = &self.hub {
                    let minimized = hub.window.is_minimized().unwrap_or(false);
                    let high_priority_ui = expired
                        || showed_toast
                        || self.scanning
                        || self.busy_label.is_some()
                        || !self.connecting_keys.is_empty()
                        || self.doctor_running
                        || self.files_state.loading
                        || self.files_state.app_loading
                        || self.files_state.transfer_progress.is_some()
                        || self
                            .files_state
                            .preview
                            .as_ref()
                            .is_some_and(|p| p.loading || p.opening_external)
                        || !self.pending_drops.is_empty();
                    if !minimized && (high_priority_ui || island_changed) {
                        hub.window.request_redraw();
                    }
                }
            }
            HubEvent::HubAnimTick => {
                if let Some(hub) = &self.hub {
                    if !hub.window.is_minimized().unwrap_or(false) {
                        hub.window.request_redraw();
                    }
                }
            }
            HubEvent::DevicesLoaded(list) => {
                self.scanning = false;
                let prev_ready_ids: HashSet<String> = self
                    .merged_devices
                    .iter()
                    .filter(|d| !d.android_unauthorized)
                    .map(|d| d.physical_id.clone())
                    .collect();
                self.merged_devices = merge_devices_by_udid(&list);
                self.devices = list;

                // Keep the `Tệp tin` tab synchronized with device hot-plug / disconnect events
                // without interrupting active transfers or causing redundant rescans.
                if self.tab == HubTab::Files && self.files_state.transfer_progress.is_none() {
                    let selected_still_ready =
                        self.files_state.selected_device_key.as_deref().map(|key| {
                            self.merged_devices
                                .iter()
                                .any(|d| d.physical_id == key && !d.android_unauthorized)
                        });
                    if self.files_state.overview.is_some() && selected_still_ready == Some(false) {
                        let lost_name = if self.files_state.active_device_name.is_empty() {
                            "Thiết bị".to_string()
                        } else {
                            self.files_state.active_device_name.clone()
                        };
                        self.cancel_thumb_worker();
                        self.files_state.overview = None;
                        self.files_state.preview = None;
                        self.files_state.selected_media.clear();
                        self.files_state.app_entries.clear();
                        self.files_state.app_dir_cache.clear();
                        self.files_state.selected_device_key = None;
                        let lang = self.config.language.resolve();
                        self.files_state.error = Some(match lang {
                            idock_core::ResolvedLanguage::Vi => format!(
                                "Thiết bị {lost_name} đã ngắt kết nối. Kết nối lại USB/Wi-Fi hoặc chọn thiết bị khác rồi bấm Làm mới."
                            ),
                            idock_core::ResolvedLanguage::En => format!(
                                "Device {lost_name} disconnected. Reconnect USB/Wi-Fi or select another device and click Refresh."
                            ),
                        });
                    } else if self.files_state.overview.is_none() && !self.files_state.loading {
                        let new_device_arrived = self.merged_devices.iter().any(|d| {
                            !d.android_unauthorized && !prev_ready_ids.contains(&d.physical_id)
                        });
                        if new_device_arrived && self.resolve_file_bridge_target().is_some() {
                            self.trigger_file_overview();
                        }
                    }
                }

                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MirrorStarted {
                request_key,
                result,
            } => {
                self.connecting_keys.remove(&request_key);
                match result {
                    Ok(mut launch) => {
                        // Multi-device isolation guard: if Hub is closing or the exact same physical
                        // device already opened concurrently, shut down the duplicate launch cleanly.
                        if self.hub.is_none()
                            || (!launch.physical_id.is_empty()
                                && self
                                    .phones
                                    .values()
                                    .any(|s| s.physical_id == launch.physical_id))
                        {
                            let _ = launch.shutdown_tx.send_replace(true);
                            if let Some(existing) = self
                                .phones
                                .values()
                                .find(|s| s.physical_id == launch.physical_id)
                            {
                                let sid = existing.session_id;
                                existing.window.focus_window();
                                self.active_session_id = Some(sid);
                                self.rebalance_window_budgets();
                            }
                            return;
                        }
                        if MAX_CONCURRENT_SESSIONS <= 1 && !self.phones.is_empty() {
                            self.shutdown_all_phones();
                        }
                        let sid = launch.session_id;
                        let shutdown_on_err = launch.shutdown_tx.clone();
                        let proxy = self.proxy.clone();
                        let frame_notifier = crate::scheduler::FrameReadyNotifier::new();
                        spawn_frame_wakeup(
                            &self.rt_handle,
                            launch.frame_rx.clone(),
                            launch.shutdown_tx.subscribe(),
                            frame_notifier.clone(),
                            move || wake_proxy(&proxy, HubEvent::PhoneFrameReady(sid)),
                        );
                        launch.options.session_id = sid;
                        launch.options.udid = launch.udid.clone();
                        launch.options.platform = launch.platform;
                        launch.options.touch_space = launch.input.touch_coordinate_space();
                        launch.options.clipboard_guard = Some(self.clipboard_guard.clone());

                        let retry_notify = launch.retry_wifi_notify.clone();
                        let audio_ctrl = launch.audio_ctrl.clone();
                        let budget_tx = launch.budget_tx.take();
                        let audio_state = audio_ctrl
                            .as_ref()
                            .map(|c| c.snapshot())
                            .unwrap_or_else(|| AudioControlState::from_config(&self.config));
                        let req_fps = match launch.platform {
                            DevicePlatform::Android => {
                                self.config.android_target_fps.budget_request_fps()
                            }
                            DevicePlatform::Ios => self.config.target_fps,
                        };
                        let resource_lease = launch.resource_lease.take().unwrap_or_else(|| {
                            self.resource_budget.acquire(
                                sid,
                                launch.platform,
                                req_fps,
                                self.config.android_budget_bitrate_ceiling_mbps(),
                                true,
                            )
                        });
                        match PhoneWindow::create(
                            event_loop,
                            launch.options,
                            launch.frame_rx,
                            launch.shutdown_tx,
                            launch.input,
                            launch.telemetry,
                            self.rt_handle.clone(),
                            frame_notifier,
                        ) {
                            Ok(phone) => {
                                info!(
                                    "Floating {} window launched from Control Hub (session={}, active_total={})",
                                    launch.platform.label(),
                                    sid,
                                    self.phones.len() + 1
                                );
                                let is_airplay = phone.options.title.contains("AirPlay");
                                let win_id = phone.id();
                                let platform = launch.platform;
                                self.phones.insert(
                                    win_id,
                                    ActivePhoneSession {
                                        session_id: sid,
                                        udid: launch.udid,
                                        physical_id: launch.physical_id,
                                        platform,
                                        window: phone,
                                        retry_wifi_notify: retry_notify,
                                        audio_ctrl,
                                        budget_tx,
                                        audio_state,
                                        cached_snap: None,
                                        last_live_backend: None,
                                        last_surfaced_error: None,
                                        _resource_lease: resource_lease,
                                    },
                                );
                                self.hub_mirror_active.store(true, Ordering::Relaxed);
                                self.active_session_id = Some(sid);
                                self.rebalance_window_budgets();
                                self.connect_error = None;
                                let lang = self.config.language.resolve();
                                let s = strings(lang);
                                self.show_toast(
                                    false,
                                    if is_airplay {
                                        s.toast_waiting_airplay
                                    } else if platform == DevicePlatform::Android {
                                        s.toast_connected_android
                                    } else {
                                        s.toast_connected_iphone
                                    },
                                );
                                self.sync_window_size();
                            }
                            Err(e) => {
                                let _ = shutdown_on_err.send_replace(true);
                                let lang = self.config.language.resolve();
                                let loc = idock_core::localize_error(&e);
                                self.show_toast(true, loc.toast_text_for(lang));
                                self.connect_error = Some(loc);
                            }
                        }
                    }
                    Err(err) => {
                        let lang = self.config.language.resolve();
                        let loc = idock_core::localize_error_str(&err);
                        self.show_toast(true, loc.toast_text_for(lang));
                        self.connect_error = Some(loc);
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::ActionFinished {
                ok,
                message,
                rescan,
            } => {
                self.busy_label = None;
                if ok {
                    self.connect_error = None;
                    self.show_toast(false, message);
                } else {
                    let lang = self.config.language.resolve();
                    let loc = idock_core::localize_error_str(&message);
                    self.show_toast(true, loc.toast_text_for(lang));
                    self.connect_error = Some(loc);
                }
                if rescan {
                    self.trigger_scan();
                }
                if self.tab == HubTab::Doctor {
                    self.trigger_doctor();
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::DoctorFinished(summary) => {
                self.doctor_running = false;
                self.doctor = Some(summary);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::FileOverviewLoaded(res) => {
                self.files_state.loading = false;
                match res {
                    Ok(ov) => {
                        self.files_state.error = None;
                        let need_load_app = self.files_state.sub_tab == FileBridgeSubTab::Apps
                            || self.files_state.selected_app_bundle.is_some();
                        let initial_bundle = self
                            .files_state
                            .selected_app_bundle
                            .clone()
                            .filter(|b| ov.apps.iter().any(|a| &a.bundle_id == b))
                            .or_else(|| {
                                self.config
                                    .file_bridge_default_app
                                    .clone()
                                    .filter(|b| ov.apps.iter().any(|a| &a.bundle_id == b))
                            })
                            .or_else(|| ov.apps.first().map(|a| a.bundle_id.clone()));
                        self.files_state.set_overview(ov);
                        let export_dir = self.effective_export_dir();
                        self.files_state.refresh_local_export_cache(&export_dir);
                        if need_load_app {
                            if let Some(bundle) = initial_bundle {
                                let dir = self.files_state.current_app_dir.clone();
                                self.trigger_list_app_dir(bundle, dir);
                            }
                        }
                    }
                    Err(err) => {
                        let lang = self.config.language.resolve();
                        self.files_state.error = Some(err.clone());
                        self.show_toast(true, strings(lang).toast_files_load_failed);
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::AppDirLoaded {
                bundle_id,
                dir,
                result,
            } => {
                self.files_state.app_loading = false;
                if self.files_state.selected_app_bundle.as_deref() == Some(bundle_id.as_str())
                    && self.files_state.current_app_dir == dir
                {
                    match result {
                        Ok(entries) => {
                            self.files_state
                                .app_dir_cache
                                .insert((bundle_id, dir), entries.clone());
                            self.files_state.app_entries = entries;
                            self.files_state.error = None;
                        }
                        Err(err) => {
                            self.files_state.app_entries.clear();
                            self.files_state.error = Some(err);
                        }
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::TransferProgressUpdate(prog) => {
                self.files_state.transfer_progress = Some(prog);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::TransferFinished(res) => {
                self.files_state.transfer_progress = None;
                self.transfer_cancel = None;
                match res {
                    Ok(summary) => {
                        let lang = self.config.language.resolve();
                        let toast_msg = if summary.cancelled {
                            strings(lang).toast_transfer_cancelled.to_string()
                        } else {
                            match summary.direction {
                                TransferDirection::Download => {
                                    fmt_downloaded_toast(lang, summary.files_transferred)
                                }
                                TransferDirection::Upload => fmt_upload_summary(
                                    lang,
                                    summary.files_transferred,
                                    &summary.destination_label,
                                ),
                            }
                        };
                        let was_upload = summary.direction == TransferDirection::Upload;
                        self.files_state.last_summary = Some(summary);
                        self.show_toast(false, toast_msg);
                        if was_upload {
                            self.files_state.app_dir_cache.clear();
                            if let Some(bundle) = self.files_state.selected_app_bundle.clone() {
                                let dir = self.files_state.current_app_dir.clone();
                                self.trigger_list_app_dir(bundle, dir);
                            }
                        } else {
                            let export_dir = self.effective_export_dir();
                            self.files_state.refresh_local_export_cache(&export_dir);
                        }
                    }
                    Err(err) => {
                        self.files_state.error = Some(err.clone());
                        self.show_toast(true, err);
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::AppMutationFinished { ok, message } => {
                self.show_toast(!ok, message);
                if ok {
                    if let Some(bundle) = self.files_state.selected_app_bundle.clone() {
                        let dir = self.files_state.current_app_dir.clone();
                        self.files_state
                            .app_dir_cache
                            .remove(&(bundle.clone(), dir.clone()));
                        self.trigger_list_app_dir(bundle, dir);
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::ExportFolderPicked(dir) => {
                self.files_state.refresh_local_export_cache(&dir);
                self.config.file_bridge_export_dir = Some(dir.display().to_string());
                let _ = self.config.save();
                let lang = self.config.language.resolve();
                self.show_toast(false, strings(lang).toast_export_folder_changed);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::UploadFilesPicked(files) => {
                self.trigger_upload_files(files, true, None);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MediaPreviewLoaded {
                remote_path,
                result,
            } => {
                if let Some(ref mut prev) = self.files_state.preview {
                    if prev.item.remote_path == remote_path {
                        prev.loading = false;
                        match result {
                            Ok(rgba) => {
                                prev.pending_rgba = Some(rgba);
                                prev.error = None;
                            }
                            Err(err) => {
                                prev.error = Some(err);
                            }
                        }
                    }
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MediaThumbReady { remote_path, rgba } => {
                self.files_state.thumb_in_flight.remove(&remote_path);
                self.files_state
                    .thumb_pending_rgba
                    .insert(remote_path, rgba);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MediaThumbBatchFinished => {
                self.files_state.thumb_worker_busy = false;
                self.files_state.thumb_in_flight.clear();
                self.thumb_cancel = None;
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MediaTempReady(res) => {
                if let Some(ref mut prev) = self.files_state.preview {
                    prev.opening_external = false;
                }
                match res {
                    Ok(path) => open_file_with_default_app(&path),
                    Err(err) => self.show_toast(true, err),
                }
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
        }
    }
}
