mod file_bridge;
mod intents;
mod thumbs;
mod user_event;
mod window_event;
use crate::hub::model::{
    DynamicToast, FileBridgeUiState, HubBackendCallbacks, HubDeviceEntry, HubDoctorSummary,
    HubEvent, HubMirrorRequest, HubTab, MergedDevice,
};
use crate::hub::surface::HubGpuSurface;
use crate::i18n::{fmt_action_failed, fmt_fixing_action, strings};
use crate::PhoneWindow;
use idock_core::{
    AudioControlState, ClipboardLoopGuard, DevicePlatform, IdockConfig, IdockError,
    MultiDeviceResourceBudget, ResourceLease, Result, SessionId, MAX_CONCURRENT_SESSIONS,
};
use idock_diagnostics::FixAction;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use winit::dpi::LogicalSize;
use winit::event_loop::{ControlFlow, EventLoop, EventLoopProxy};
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
}
