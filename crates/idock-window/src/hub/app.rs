use crate::hub::dialogs::{
    decode_preview_rgba, open_file_with_default_app, open_folder_in_explorer, pick_files_dialog,
    pick_folder_dialog,
};
use crate::hub::model::{
    merge_devices_by_udid, thumbnail_batch_policy, DynamicToast, FileBridgeSubTab,
    FileBridgeTarget, FileBridgeTransportMismatch, FileBridgeUiState, HubBackendCallbacks,
    HubDeviceEntry, HubDoctorSummary, HubEvent, HubMirrorRequest, HubTab, LiveSessionSummary,
    MediaPreviewState, MergedDevice, UiIntent,
};
use crate::hub::surface::HubGpuSurface;
use crate::hub::thumb_cache::{decode_square_thumb_rgba, read_cached_thumb, write_cached_thumb};
use crate::hub::views::draw_ios_control_hub;
use crate::i18n::{
    fmt_action_failed, fmt_audio_devices_found, fmt_default_dir_set, fmt_downloaded_toast,
    fmt_file_transport_mode, fmt_fixing_action, fmt_folder_created, fmt_rotated,
    fmt_saved_screenshot, fmt_sending_files, fmt_upload_summary, strings,
};
use crate::ios_ui::{is_transient_backend, IosPalette};
use crate::{spawn_frame_wakeup, wake_proxy, PhoneWindow};
use idock_core::{
    default_file_bridge_export_dir, AudioControlState, ClipboardLoopGuard, DevicePlatform,
    HardwareButton, IdockConfig, IdockError, MediaItem, MultiDeviceResourceBudget, ResourceLease,
    Result, SessionId, SessionState, TransferDirection, MAX_CONCURRENT_SESSIONS,
};
use idock_diagnostics::FixAction;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

/// Launches the frameless rounded **iOS 26/27 Liquid Glass Control Hub** + on-demand floating
/// transparent iPhone Pro mirror window on a single native multi-window `winit` event loop.
pub fn run_control_hub_app(
    initial_config: IdockConfig,
    callbacks: Arc<dyn HubBackendCallbacks>,
    rt_handle: Handle,
) -> Result<()> {
    let event_loop = EventLoop::<HubEvent>::with_user_event()
        .build()
        .map_err(|e| IdockError::Window(e.to_string()))?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();

    // Adaptive Hub ticker: 16ms (~60 FPS) while idle with no mirror active, dropping to 33ms
    // (~30 Hz) during Hub animations while mirroring so PhoneWindow keeps full GPU/DWM priority,
    // and dropping instantly to 450ms idle housekeeping (0% GPU when nothing changed).
    let hub_anim_active = Arc::new(AtomicBool::new(false));
    let hub_mirror_active = Arc::new(AtomicBool::new(false));
    let hub_anim_notify = Arc::new(tokio::sync::Notify::new());
    let tick_proxy = proxy.clone();
    let tick_anim_active = Arc::clone(&hub_anim_active);
    let tick_mirror_active = Arc::clone(&hub_mirror_active);
    let tick_anim_notify = Arc::clone(&hub_anim_notify);
    rt_handle.spawn(async move {
        let mut last_housekeep = Instant::now();
        loop {
            if tick_anim_active.load(Ordering::Relaxed) {
                let anim_ms = if tick_mirror_active.load(Ordering::Relaxed) {
                    33
                } else {
                    16
                };
                tokio::time::sleep(Duration::from_millis(anim_ms)).await;
                if tick_proxy.send_event(HubEvent::HubAnimTick).is_err() {
                    break;
                }
                if last_housekeep.elapsed() >= Duration::from_millis(450) {
                    last_housekeep = Instant::now();
                    if tick_proxy.send_event(HubEvent::HubRepaint).is_err() {
                        break;
                    }
                }
            } else {
                tokio::select! {
                    _ = tick_anim_notify.notified() => {}
                    _ = tokio::time::sleep(Duration::from_millis(450)) => {
                        last_housekeep = Instant::now();
                        if tick_proxy.send_event(HubEvent::HubRepaint).is_err() {
                            break;
                        }
                    }
                }
            }
        }
    });

    let audio_devices = callbacks.list_audio_devices();

    let mut app = ControlHubApp {
        config: initial_config,
        callbacks,
        rt_handle,
        proxy,
        hub: None,
        phones: HashMap::new(),
        active_session_id: None,
        connecting_keys: HashSet::new(),
        resource_budget: MultiDeviceResourceBudget::new(),
        clipboard_guard: ClipboardLoopGuard::default(),
        tab: HubTab::Devices,
        mini_mode: false,
        devices: Vec::new(),
        merged_devices: Vec::new(),
        scanning: false,
        busy_label: None,
        toast: None,
        doctor: None,
        doctor_running: false,
        connect_error: None,
        audio_devices,
        files_state: FileBridgeUiState::new(),
        transfer_cancel: None,
        thumb_cancel: None,
        pending_drops: Vec::new(),
        last_drop_at: None,
        last_drop_from_phone_window: false,
        last_drop_target_phys: None,
        hub_anim_active,
        hub_mirror_active,
        hub_anim_notify,
        last_hub_island_key: None,
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| IdockError::Window(e.to_string()))?;

    app.shutdown_all_phones();
    Ok(())
}

/// Fully isolated state owned by one active floating mirror session (iPhone or Android).
struct ActivePhoneSession {
    session_id: SessionId,
    udid: String,
    physical_id: String,
    platform: DevicePlatform,
    window: PhoneWindow,
    retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    audio_ctrl: Option<idock_core::LiveAudioController>,
    budget_tx: Option<tokio::sync::watch::Sender<idock_core::SessionBudgetAllocation>>,
    audio_state: AudioControlState,
    cached_snap: Option<(Instant, idock_core::TelemetrySnapshot)>,
    last_live_backend: Option<String>,
    last_surfaced_error: Option<String>,
    _resource_lease: ResourceLease,
}

impl ActivePhoneSession {
    fn shutdown(mut self) {
        self.window.shutdown();
        // `_resource_lease` drops here, immediately rebalancing MultiDeviceResourceBudget!
    }
}

struct ControlHubApp {
    config: IdockConfig,
    callbacks: Arc<dyn HubBackendCallbacks>,
    rt_handle: Handle,
    proxy: EventLoopProxy<HubEvent>,
    hub: Option<HubGpuSurface>,
    phones: HashMap<WindowId, ActivePhoneSession>,
    active_session_id: Option<SessionId>,
    connecting_keys: HashSet<String>,
    resource_budget: MultiDeviceResourceBudget,
    clipboard_guard: ClipboardLoopGuard,
    tab: HubTab,
    mini_mode: bool,
    devices: Vec<HubDeviceEntry>,
    merged_devices: Vec<MergedDevice>,
    scanning: bool,
    busy_label: Option<String>,
    toast: Option<DynamicToast>,
    doctor: Option<HubDoctorSummary>,
    doctor_running: bool,
    connect_error: Option<idock_core::LocalizedError>,
    audio_devices: Vec<String>,
    files_state: FileBridgeUiState,
    transfer_cancel: Option<Arc<AtomicBool>>,
    thumb_cancel: Option<Arc<AtomicBool>>,
    pending_drops: Vec<PathBuf>,
    last_drop_at: Option<Instant>,
    last_drop_from_phone_window: bool,
    last_drop_target_phys: Option<String>,
    hub_anim_active: Arc<AtomicBool>,
    hub_mirror_active: Arc<AtomicBool>,
    hub_anim_notify: Arc<tokio::sync::Notify>,
    last_hub_island_key: Option<(Option<SessionId>, u32, String)>,
}

impl ControlHubApp {
    fn sync_window_size(&self) {
        let Some(hub) = &self.hub else { return };
        // Keep ONE unified 520x620 size across all 4 tabs so switching tabs NEVER triggers
        // GPU swapchain recreation (0ms instant switch); only resize when toggling Mini Bar!
        let target = if self.mini_mode {
            LogicalSize::new(446.0, 146.0)
        } else {
            LogicalSize::new(540.0, 700.0)
        };
        let _ = hub.window.request_inner_size(target);
    }

    fn show_toast(&mut self, is_error: bool, text: impl Into<String>) {
        self.toast = Some(DynamicToast {
            is_error,
            text: text.into(),
            expires_at: Instant::now() + Duration::from_secs(4),
        });
    }

    fn trigger_scan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let list = cb.scan_devices(&cfg);
            let _ = proxy.send_event(HubEvent::DevicesLoaded(list));
        });
    }

    fn shutdown_all_phones(&mut self) {
        let sessions: Vec<_> = self.phones.drain().map(|(_, s)| s).collect();
        for s in sessions {
            self.clipboard_guard.remove_session(s.session_id);
            s.shutdown();
        }
        self.active_session_id = None;
        self.hub_mirror_active.store(false, Ordering::Relaxed);
    }

    fn close_session_by_window(&mut self, window_id: WindowId) -> bool {
        let Some(sess) = self.phones.remove(&window_id) else {
            return false;
        };
        let closed_id = sess.session_id;
        self.clipboard_guard.remove_session(closed_id);
        sess.shutdown();
        self.hub_mirror_active
            .store(!self.phones.is_empty(), Ordering::Relaxed);
        if self.active_session_id == Some(closed_id) {
            self.active_session_id = self.phones.values().next().map(|s| s.session_id);
        }
        self.rebalance_window_budgets();
        if self.phones.is_empty() && self.mini_mode {
            self.mini_mode = false;
            self.sync_window_size();
        }
        true
    }

    fn close_session_by_id(&mut self, session_id: SessionId) -> bool {
        let win_id = self
            .phones
            .iter()
            .find(|(_, s)| s.session_id == session_id)
            .map(|(wid, _)| *wid);
        if let Some(wid) = win_id {
            self.close_session_by_window(wid)
        } else {
            false
        }
    }

    fn find_session_mut(&mut self, session_id: SessionId) -> Option<&mut ActivePhoneSession> {
        self.phones
            .values_mut()
            .find(|s| s.session_id == session_id)
    }

    fn rebalance_window_budgets(&mut self) {
        if let Some(active_id) = self.active_session_id {
            self.resource_budget.set_focused(active_id);
        }
        for sess in self.phones.values_mut() {
            let alloc = self.resource_budget.allocation_for(sess.session_id);
            sess.window.set_target_fps_budget(alloc.target_fps);
            if let Some(ref btx) = sess.budget_tx {
                let _ = btx.send_if_modified(|cur| {
                    if *cur != alloc {
                        *cur = alloc;
                        true
                    } else {
                        false
                    }
                });
            }
        }
    }

    fn trigger_mirror(&mut self, req: HubMirrorRequest) {
        let request_key = match &req {
            HubMirrorRequest::Device {
                physical_id, udid, ..
            } => {
                if !physical_id.is_empty() {
                    physical_id.clone()
                } else {
                    udid.clone()
                }
            }
            HubMirrorRequest::AirPlayViewOnly => "__airplay__".to_string(),
            HubMirrorRequest::AutoBest => "__auto__".to_string(),
        };

        // If this physical device is already open, simply focus its existing floating window!
        if let Some(existing) = self
            .phones
            .values()
            .find(|s| s.physical_id == request_key || s.udid == request_key)
        {
            let sid = existing.session_id;
            existing.window.focus_window();
            self.active_session_id = Some(sid);
            self.rebalance_window_budgets();
            return;
        }

        // Global single-transition lock: prevent concurrent connect/switch races
        if !self.connecting_keys.is_empty() {
            return;
        }
        let had_active = !self.phones.is_empty();
        if MAX_CONCURRENT_SESSIONS <= 1 && had_active {
            self.shutdown_all_phones();
        }
        self.connecting_keys.insert(request_key.clone());
        self.toast = None;
        self.connect_error = None;
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        let active_sessions_after_launch = if MAX_CONCURRENT_SESSIONS <= 1 {
            1
        } else {
            self.phones.len().saturating_add(1)
        };
        let clip_guard = Some(self.clipboard_guard.clone());
        std::thread::spawn(move || {
            if MAX_CONCURRENT_SESSIONS <= 1 && had_active {
                // Allow WASAPI audio, AirPlay ports, scrcpy-server, and CoreDevice tunnel
                // to settle cleanly before opening the replacement device.
                std::thread::sleep(Duration::from_millis(180));
            }
            let res = cb
                .start_mirror_with_context(req, &cfg, active_sessions_after_launch, clip_guard)
                .map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::MirrorStarted {
                request_key,
                result: res,
            });
        });
    }

    fn trigger_android_enable_wifi(&mut self, serial: String) {
        if self.busy_label.is_some() {
            return;
        }
        let lang = self.config.language.resolve();
        self.busy_label = Some(strings(lang).busy_connecting_device.to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.android_enable_wifi(&serial, &cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (
                    false,
                    fmt_action_failed(
                        lang,
                        "Bật Wi-Fi Android lỗi",
                        "Android Wi-Fi setup failed",
                        &e.to_string(),
                    ),
                ),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: true,
            });
        });
    }

    fn trigger_mount_ddi(&mut self) {
        if self.busy_label.is_some() {
            return;
        }
        let lang = self.config.language.resolve();
        self.busy_label = Some(strings(lang).busy_activating_iphone.to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.mount_ddi(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (
                    false,
                    fmt_action_failed(
                        lang,
                        "Không thể kích hoạt kết nối",
                        "Could not enable connection",
                        &e.to_string(),
                    ),
                ),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: true,
            });
        });
    }

    fn trigger_wifi_pair(&mut self) {
        if self.busy_label.is_some() {
            return;
        }
        let lang = self.config.language.resolve();
        self.busy_label = Some(strings(lang).busy_trust_iphone.to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.wifi_pair(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (
                    false,
                    fmt_action_failed(
                        lang,
                        "Ghép Wi-Fi lỗi",
                        "Wi-Fi pairing failed",
                        &e.to_string(),
                    ),
                ),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: true,
            });
        });
    }

    fn trigger_reveal_dev_mode(&mut self) {
        if self.busy_label.is_some() {
            return;
        }
        let lang = self.config.language.resolve();
        self.busy_label = Some(strings(lang).busy_revealing_dev_mode.to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.reveal_developer_mode(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (
                    false,
                    fmt_action_failed(
                        lang,
                        "Không hiện được Chế độ nhà phát triển",
                        "Could not reveal Developer Mode",
                        &e.to_string(),
                    ),
                ),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: true,
            });
        });
    }

    fn trigger_doctor(&mut self) {
        if self.doctor_running {
            return;
        }
        self.doctor_running = true;
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let summary = cb.run_doctor(&cfg);
            let _ = proxy.send_event(HubEvent::DoctorFinished(summary));
        });
    }

    fn trigger_doctor_fix(&mut self, action: FixAction) {
        if self.busy_label.is_some() {
            return;
        }
        let lang = self.config.language.resolve();
        self.busy_label = Some(fmt_fixing_action(lang, &action.description));
        let cb = Arc::clone(&self.callbacks);
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.apply_doctor_fix(&action) {
                Ok(msg) => (true, msg),
                Err(e) => (
                    false,
                    fmt_action_failed(lang, "Sửa lỗi thất bại", "Fix failed", &e.to_string()),
                ),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: false,
            });
        });
    }

    fn resolve_file_bridge_target(&self) -> Option<FileBridgeTarget> {
        self.resolve_file_bridge_target_for(self.files_state.selected_device_key.as_deref())
    }

    fn choose_file_bridge_device(&self, explicit_phys: Option<&str>) -> Option<&MergedDevice> {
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

    fn resolve_file_bridge_target_for(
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

    fn effective_export_dir(&self) -> PathBuf {
        self.config
            .file_bridge_export_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_file_bridge_export_dir)
    }

    fn cancel_thumb_worker(&mut self) {
        if let Some(cancel) = self.thumb_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.files_state.clear_thumb_session_state();
    }

    fn maybe_spawn_thumb_batch(&mut self) {
        // If the user scrolled completely past the currently downloading batch, cancel the stale
        // off-screen batch immediately so newly visible tiles never wait behind off-screen ones!
        if self.files_state.thumb_viewport_stale && self.files_state.thumb_worker_busy {
            self.files_state.thumb_viewport_stale = false;
            if let Some(cancel) = self.thumb_cancel.take() {
                cancel.store(true, Ordering::Relaxed);
            }
            self.files_state.thumb_in_flight.clear();
            self.files_state.thumb_worker_busy = false;
        }

        if self.tab != HubTab::Files
            || self.files_state.sub_tab != FileBridgeSubTab::Media
            || self.config.file_bridge_media_view != idock_core::MediaViewMode::Grid
            || self.files_state.loading
            || self.files_state.transfer_progress.is_some()
            || self.files_state.thumb_worker_busy
            || self.files_state.thumb_wanted.is_empty()
        {
            return;
        }

        let target = self.resolve_file_bridge_target();
        let is_wifi = target.as_ref().map(|t| t.is_wifi).unwrap_or(false)
            || self
                .files_state
                .overview
                .as_ref()
                .map(|ov| ov.storage.transport == idock_core::FileBridgeTransport::Wifi)
                .unwrap_or(false);
        let mirror_active = !self.phones.is_empty();
        let (batch_limit, scroll_debounce) = thumbnail_batch_policy(is_wifi, mirror_active);

        // Adaptive scroll-settle debounce: avoids firing network requests for rows the user
        // flicked past when scrubbing through large galleries, and yields gently over Wi-Fi.
        if let Some(last_scroll) = self.files_state.thumb_last_scroll_at {
            if last_scroll.elapsed() < scroll_debounce {
                return;
            }
        }

        let batch: Vec<String> = self
            .files_state
            .thumb_wanted
            .drain(..)
            .filter(|p| {
                !self.files_state.thumb_textures.contains_key(p)
                    && !self.files_state.thumb_in_flight.contains(p)
            })
            .take(batch_limit)
            .collect();
        if batch.is_empty() {
            return;
        }
        for p in &batch {
            self.files_state.thumb_in_flight.insert(p.clone());
        }
        self.files_state.thumb_worker_busy = true;
        let cancel = Arc::new(AtomicBool::new(false));
        self.thumb_cancel = Some(Arc::clone(&cancel));

        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let (platform, udid, cache_dev_key) = match target {
            Some(t) => (t.platform, Some(t.transport_id), t.physical_id),
            None => (DevicePlatform::Ios, None, "default".to_string()),
        };
        let proxy = self.proxy.clone();

        std::thread::spawn(move || {
            // 1. Instant 0ms hits from the bounded 50 MB local disk cache (zero device RPCs!)
            let mut misses = Vec::new();
            for path in batch {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(cached_bytes) = read_cached_thumb(&cache_dev_key, &path) {
                    let rgba = decode_square_thumb_rgba(&cached_bytes, 200);
                    let _ = proxy.send_event(HubEvent::MediaThumbReady {
                        remote_path: path,
                        rgba,
                    });
                } else {
                    misses.push(path);
                }
            }

            // 2. Fetch remaining visible misses in a single warm batch; offload disk cache
            // writes, pruning, and CPU JPEG decode/resize to a dedicated parallel decode worker
            // so the download loop runs at full network speed without blocking per tile!
            if !misses.is_empty() && !cancel.load(Ordering::Relaxed) {
                let (dec_tx, dec_rx) =
                    std::sync::mpsc::sync_channel::<(String, Option<Vec<u8>>)>(16);
                let emit_proxy = proxy.clone();
                let emit_key = cache_dev_key.clone();
                let dec_cancel = Arc::clone(&cancel);
                let dec_worker = std::thread::Builder::new()
                    .name("idock-thumb-decode".into())
                    .spawn(move || {
                        while let Ok((remote_path, bytes_opt)) = dec_rx.recv() {
                            if dec_cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            let rgba = bytes_opt.and_then(|bytes| {
                                write_cached_thumb(&emit_key, &remote_path, &bytes);
                                decode_square_thumb_rgba(&bytes, 200)
                            });
                            let _ = emit_proxy
                                .send_event(HubEvent::MediaThumbReady { remote_path, rgba });
                        }
                    })
                    .ok();

                let on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync> =
                    Arc::new(move |remote_path, bytes_opt| {
                        let _ = dec_tx.send((remote_path, bytes_opt));
                    });
                let _ = cb.fetch_media_thumbnails_batch(
                    &cfg,
                    platform,
                    udid.as_deref(),
                    misses,
                    Arc::clone(&cancel),
                    on_thumb,
                );
                // `on_thumb` dropped here -> closes `dec_tx` so decode worker drains and exits cleanly
                if let Some(h) = dec_worker {
                    let _ = h.join();
                }
            }

            if !cancel.load(Ordering::Relaxed) {
                let _ = proxy.send_event(HubEvent::MediaThumbBatchFinished);
            }
        });
    }

    fn trigger_file_overview(&mut self) {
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

    fn trigger_list_app_dir(&mut self, bundle_id: String, dir: String) {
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

    fn trigger_export_media(&mut self, items: Vec<MediaItem>, skip_existing: bool) {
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

    fn trigger_download_app_file(&mut self, remote_path: String, size_bytes: u64) {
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

    fn trigger_upload_files(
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

    fn flush_pending_drops(&mut self) {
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

    fn trigger_preview_media(&mut self, item: MediaItem) {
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

    fn trigger_open_media_external(&mut self, item: MediaItem) {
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

    fn apply_intents(&mut self, event_loop: &ActiveEventLoop, intents: Vec<UiIntent>) {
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

impl ApplicationHandler<HubEvent> for ControlHubApp {
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HubEvent) {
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

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.hub.is_some() {
            return;
        }
        match HubGpuSurface::create(event_loop, self.config.ui_theme) {
            Ok(hub) => {
                self.hub = Some(hub);
                self.trigger_scan();
            }
            Err(e) => {
                warn!("Failed creating iDock Control Hub window: {e}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some(sess) = self.phones.get_mut(&window_id) {
            let sess_id = sess.session_id;
            let sess_phys = sess.physical_id.clone();
            // Support AirDrop-style drag-and-drop directly onto floating iPhone AND Android windows
            match &event {
                WindowEvent::HoveredFile(_) => {
                    self.files_state.drag_hovering = true;
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                WindowEvent::HoveredFileCancelled => {
                    self.files_state.drag_hovering = false;
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                WindowEvent::DroppedFile(path) => {
                    self.files_state.drag_hovering = false;
                    self.pending_drops.push(path.clone());
                    self.last_drop_at = Some(Instant::now());
                    self.last_drop_from_phone_window = true;
                    self.last_drop_target_phys = Some(sess_phys);
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                    return;
                }
                _ => {}
            }
            let outcome = sess.window.handle_event(event);
            if outcome.closed {
                self.close_session_by_window(window_id);
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            } else if outcome.focused && self.active_session_id != Some(sess_id) {
                self.active_session_id = Some(sess_id);
                self.rebalance_window_budgets();
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            return;
        }

        let Some(hub) = &mut self.hub else { return };
        if hub.window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                self.shutdown_all_phones();
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(new_size) => {
                hub.resize(new_size.width, new_size.height);
                return;
            }
            WindowEvent::HoveredFile(_) => {
                self.files_state.drag_hovering = true;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::HoveredFileCancelled => {
                self.files_state.drag_hovering = false;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::DroppedFile(path) => {
                self.files_state.drag_hovering = false;
                self.pending_drops.push(path);
                self.last_drop_at = Some(Instant::now());
                self.last_drop_from_phone_window = false;
                self.last_drop_target_phys = None;
                hub.window.request_redraw();
                return;
            }
            WindowEvent::RedrawRequested => {
                let mut intents = Vec::new();
                // Throttle full telemetry snapshots to <= 4 Hz per session so 60 Hz Hub animations
                // never contend on TelemetryTracker Mutexes even with 8 concurrent devices.
                let mut live_sessions: Vec<LiveSessionSummary> =
                    Vec::with_capacity(self.phones.len());
                for sess in self.phones.values_mut() {
                    let stale = sess
                        .cached_snap
                        .as_ref()
                        .map(|(t, _)| t.elapsed() >= Duration::from_millis(250))
                        .unwrap_or(true);
                    let snap = if stale {
                        let fresh = sess.window.telemetry.snapshot();
                        sess.cached_snap = Some((Instant::now(), fresh.clone()));
                        fresh
                    } else {
                        sess.cached_snap
                            .as_ref()
                            .map(|(_, s)| s.clone())
                            .unwrap_or_else(|| sess.window.telemetry.snapshot())
                    };
                    let recovery_note = if is_transient_backend(&snap.active_video_backend)
                        || snap.state == SessionState::Recovering
                        || snap.state == SessionState::Error
                    {
                        snap.last_error
                            .as_deref()
                            .map(|e| idock_core::localize_error_str(e).message_vi)
                    } else {
                        None
                    };
                    live_sessions.push(LiveSessionSummary {
                        session_id: sess.session_id,
                        physical_id: sess.physical_id.clone(),
                        udid: sess.udid.clone(),
                        platform: sess.platform,
                        title: sess.window.options.title.clone(),
                        fps: if snap.unique_presented_fps > 0.0 {
                            snap.unique_presented_fps
                        } else {
                            snap.fps
                        },
                        decode_ms: snap.decode_ms,
                        bitrate_kbps: snap.bitrate_kbps,
                        backend: snap.active_video_backend.clone(),
                        always_on_top: sess.window.always_on_top,
                        is_landscape: sess.window.orientation.is_landscape(),
                        display_power_on: sess.window.display_power_on,
                        audio_enabled: sess.audio_state.enabled,
                        audio_muted: sess.audio_state.muted,
                        audio_volume: sess.audio_state.volume,
                        has_audio_ctrl: sess.audio_ctrl.is_some(),
                        can_retry_wifi: sess.retry_wifi_notify.is_some(),
                        recovery_note,
                        snap,
                    });
                }
                live_sessions.sort_by_key(|s| s.session_id);

                let connect_error = self.connect_error.as_ref();
                let merged = &self.merged_devices;
                let connecting_keys = &self.connecting_keys;
                let scanning = self.scanning;
                let busy_label = self.busy_label.as_deref();
                let toast = self
                    .toast
                    .as_ref()
                    .filter(|t| Instant::now() < t.expires_at)
                    .map(|t| (t.is_error, t.text.as_str()));
                let active_session_id = self.active_session_id;
                let doctor = self.doctor.as_ref();
                let doctor_running = self.doctor_running;
                let mut tab = self.tab;
                let mini_mode = self.mini_mode;
                let mut config = self.config.clone();
                let audio_devices = &self.audio_devices;

                let files_state = &mut self.files_state;
                hub.ensure_theme(config.ui_theme);
                let repaint_after = hub.render(|ctx| {
                    let pal = IosPalette::for_mode(config.ui_theme);
                    draw_ios_control_hub(
                        ctx,
                        pal,
                        &mut tab,
                        mini_mode,
                        merged,
                        connecting_keys,
                        scanning,
                        busy_label,
                        toast,
                        &live_sessions,
                        active_session_id,
                        connect_error,
                        doctor,
                        doctor_running,
                        files_state,
                        audio_devices,
                        &mut config,
                        &mut intents,
                    );
                });

                // Drive animation pacing ONLY while egui actively requests fast repaints
                if repaint_after <= Duration::from_millis(25) {
                    if !self.hub_anim_active.swap(true, Ordering::Relaxed) {
                        self.hub_anim_notify.notify_one();
                    }
                } else {
                    self.hub_anim_active.store(false, Ordering::Relaxed);
                }

                let output_dev_changed =
                    config.audio_output_device != self.config.audio_output_device;
                let auto_mute_changed =
                    config.auto_mute_iphone_on_connect != self.config.auto_mute_iphone_on_connect;
                let vn_mode_changed =
                    config.vietnamese_input_mode != self.config.vietnamese_input_mode;
                self.tab = tab;
                self.config = config;
                if output_dev_changed || auto_mute_changed {
                    for sess in self.phones.values_mut() {
                        if let Some(ref ctrl) = sess.audio_ctrl {
                            if output_dev_changed {
                                ctrl.set_device(self.config.audio_output_device.clone());
                            }
                            if auto_mute_changed && sess.platform == DevicePlatform::Ios {
                                ctrl.set_auto_mute_iphone_on_connect(
                                    self.config.auto_mute_iphone_on_connect,
                                );
                            }
                        }
                    }
                }
                if vn_mode_changed {
                    for sess in self.phones.values() {
                        if sess.platform == DevicePlatform::Ios {
                            sess.window
                                .set_vietnamese_input_mode(self.config.vietnamese_input_mode);
                        }
                    }
                }
                if !intents.is_empty() {
                    self.apply_intents(event_loop, intents);
                }
                self.maybe_spawn_thumb_batch();
                return;
            }
            other => {
                let resp = hub.egui_state.on_window_event(hub.window.as_ref(), &other);
                if resp.repaint {
                    hub.window.request_redraw();
                }
            }
        }
    }
}
