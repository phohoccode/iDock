use crate::hub::model::{
    merge_devices_by_udid, DynamicToast, HubBackendCallbacks, HubDeviceEntry, HubDoctorSummary,
    HubEvent, HubMirrorRequest, HubTab, UiIntent,
};
use crate::hub::surface::HubGpuSurface;
use crate::hub::views::draw_ios_control_hub;
use crate::ios_ui::{is_transient_backend, IosPalette};
use crate::{spawn_frame_wakeup, wake_proxy, PhoneWindow};
use idock_core::{IdockConfig, IdockError, Result, SessionState};
use idock_diagnostics::FixAction;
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

    // 450ms ticker to refresh Dynamic Island live FPS, spinner animations, and toast expiry
    let tick_proxy = proxy.clone();
    rt_handle.spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(450));
        loop {
            tick.tick().await;
            if tick_proxy.send_event(HubEvent::HubRepaint).is_err() {
                break;
            }
        }
    });

    let audio_devices = callbacks.list_audio_devices();
    let ffmpeg_available = callbacks.ffmpeg_available();

    let mut app = ControlHubApp {
        config: initial_config,
        callbacks,
        rt_handle,
        proxy,
        hub: None,
        phone: None,
        tab: HubTab::Devices,
        mini_mode: false,
        devices: Vec::new(),
        scanning: false,
        busy_label: None,
        toast: None,
        doctor: None,
        doctor_running: false,
        last_live_backend: None,
        last_surfaced_error: None,
        connect_error: None,
        retry_wifi_notify: None,
        audio_ctrl: None,
        audio_devices,
        ffmpeg_available,
        hub_tick_counter: 0,
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| IdockError::Window(e.to_string()))?;

    if let Some(phone) = app.phone.take() {
        phone.shutdown();
    }
    Ok(())
}

struct ControlHubApp {
    config: IdockConfig,
    callbacks: Arc<dyn HubBackendCallbacks>,
    rt_handle: Handle,
    proxy: EventLoopProxy<HubEvent>,
    hub: Option<HubGpuSurface>,
    phone: Option<PhoneWindow>,
    tab: HubTab,
    mini_mode: bool,
    devices: Vec<HubDeviceEntry>,
    scanning: bool,
    busy_label: Option<String>,
    toast: Option<DynamicToast>,
    doctor: Option<HubDoctorSummary>,
    doctor_running: bool,
    last_live_backend: Option<String>,
    last_surfaced_error: Option<String>,
    connect_error: Option<idock_core::LocalizedError>,
    retry_wifi_notify: Option<Arc<tokio::sync::Notify>>,
    audio_ctrl: Option<idock_core::LiveAudioController>,
    audio_devices: Vec<String>,
    ffmpeg_available: bool,
    hub_tick_counter: u64,
}

impl ControlHubApp {
    fn sync_window_size(&self) {
        let Some(hub) = &self.hub else { return };
        let target = if self.mini_mode {
            LogicalSize::new(446.0, 146.0)
        } else {
            match self.tab {
                HubTab::Devices if self.phone.is_some() => LogicalSize::new(456.0, 742.0),
                HubTab::Devices => LogicalSize::new(456.0, 566.0),
                HubTab::Doctor => LogicalSize::new(456.0, 640.0),
                HubTab::Settings => LogicalSize::new(456.0, 680.0),
            }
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

    fn trigger_mirror(&mut self, req: HubMirrorRequest) {
        if self.busy_label.is_some() {
            return;
        }
        if let Some(old) = self.phone.take() {
            old.shutdown();
        }
        self.busy_label = Some("Đang kết nối iPhone...".to_string());
        self.toast = None;
        self.connect_error = None;
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let res = cb.start_mirror(req, &cfg).map_err(|e| e.to_string());
            let _ = proxy.send_event(HubEvent::MirrorStarted(res));
        });
    }

    fn trigger_mount_ddi(&mut self) {
        if self.busy_label.is_some() {
            return;
        }
        self.busy_label = Some("Đang mount Developer Disk Image...".to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.mount_ddi(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (false, format!("Mount DDI lỗi: {e}")),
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
        self.busy_label = Some("Bấm Tin cậy trên iPhone...".to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.wifi_pair(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (false, format!("Ghép Wi-Fi lỗi: {e}")),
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
        self.busy_label = Some("Đang mở mục Developer Mode trên iPhone...".to_string());
        let cb = Arc::clone(&self.callbacks);
        let cfg = self.config.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.reveal_developer_mode(&cfg) {
                Ok(msg) => (true, msg),
                Err(e) => (false, format!("Không mở được mục Developer Mode: {e}")),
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
        self.busy_label = Some(format!("Đang sửa: {}...", action.description));
        let cb = Arc::clone(&self.callbacks);
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let (ok, message) = match cb.apply_doctor_fix(&action) {
                Ok(msg) => (true, msg),
                Err(e) => (false, format!("Sửa lỗi thất bại: {e}")),
            };
            let _ = proxy.send_event(HubEvent::ActionFinished {
                ok,
                message,
                rescan: false,
            });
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
                    if let Some(phone) = self.phone.take() {
                        phone.shutdown();
                    }
                    event_loop.exit();
                    return;
                }
                UiIntent::RescanDevices => self.trigger_scan(),
                UiIntent::StartMirror(req) => self.trigger_mirror(req),
                UiIntent::StopMirror => {
                    if let Some(phone) = self.phone.take() {
                        phone.shutdown();
                        self.retry_wifi_notify = None;
                        self.audio_ctrl = None;
                        self.show_toast(false, "Đã ngắt kết nối iPhone");
                        self.sync_window_size();
                    }
                }
                UiIntent::RetryWifiNow => {
                    if let Some(notify) = &self.retry_wifi_notify {
                        notify.notify_one();
                        self.show_toast(false, "Đang thử kết nối Wi-Fi ngay...");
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
                UiIntent::RevealDeveloperMode => self.trigger_reveal_dev_mode(),
                UiIntent::RunDoctor => self.trigger_doctor(),
                UiIntent::ApplyDoctorFix(action) => self.trigger_doctor_fix(action),
                UiIntent::PhoneButton(btn) => {
                    if let Some(phone) = &self.phone {
                        phone.press_hardware_button(btn);
                    }
                }
                UiIntent::PhoneScreenshot => {
                    if let Some(phone) = &self.phone {
                        if let Some(file) = phone.save_screenshot() {
                            self.show_toast(false, format!("Đã lưu: {file}"));
                        } else {
                            self.show_toast(true, "Chưa có khung hình");
                        }
                    }
                }
                UiIntent::PhoneToggleTop => {
                    if let Some(phone) = &mut self.phone {
                        let on = phone.toggle_always_on_top();
                        self.show_toast(
                            false,
                            if on {
                                "Đã bật Ghim nổi"
                            } else {
                                "Đã tắt Ghim nổi"
                            },
                        );
                    }
                }
                UiIntent::PhoneRotate => {
                    if let Some(phone) = &mut self.phone {
                        let orient = phone.rotate_next();
                        self.show_toast(false, format!("Đã xoay: {}", orient.label_vi()));
                    }
                }
                UiIntent::PhoneScale(delta) => {
                    if let Some(phone) = &mut self.phone {
                        phone.apply_phone_scale(delta);
                    }
                }
                UiIntent::ToggleMiniMode => {
                    self.mini_mode = !self.mini_mode;
                    self.sync_window_size();
                }
                UiIntent::RefreshAudioDevices => {
                    self.audio_devices = self.callbacks.list_audio_devices();
                    self.ffmpeg_available = self.callbacks.ffmpeg_available();
                    self.show_toast(
                        false,
                        format!(
                            "Tìm thấy {} thiết bị phát âm thanh",
                            self.audio_devices.len()
                        ),
                    );
                }
                UiIntent::SaveConfig => {
                    if let Some(ref ctrl) = self.audio_ctrl {
                        ctrl.apply_config(&self.config);
                    }
                    match self.config.save() {
                        Ok(()) => self.show_toast(false, "Đã lưu cài đặt"),
                        Err(e) => {
                            let loc = idock_core::localize_error_str(&format!("I/O error: {e}"));
                            self.show_toast(true, loc.toast_text());
                        }
                    }
                }
                UiIntent::ResetConfig => {
                    self.config = IdockConfig::default();
                    if let Some(ref ctrl) = self.audio_ctrl {
                        ctrl.apply_config(&self.config);
                    }
                    let _ = self.config.save();
                    self.show_toast(false, "Đã đặt lại mặc định");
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
            HubEvent::PhoneFrameReady => {
                if let Some(phone) = &self.phone {
                    phone.request_redraw();
                }
            }
            HubEvent::HubRepaint => {
                // Auto-rescan device list once a settled transport switch completes (e.g. USB <-> Wi-Fi).
                // Skip scanning during transient Reconnecting/Switching states so Control Hub does not
                // open a competing mDNS ServiceDaemon on UDP 5353 while hotswap is discovering Wi-Fi.
                let phone_snap = self.phone.as_ref().map(|p| p.telemetry.snapshot());
                let cur_backend = phone_snap.as_ref().map(|s| s.active_video_backend.clone());
                if cur_backend != self.last_live_backend {
                    let is_transient = cur_backend
                        .as_deref()
                        .map(is_transient_backend)
                        .unwrap_or(false);
                    self.last_live_backend = cur_backend;
                    if !is_transient {
                        self.trigger_scan();
                    }
                }

                // Surface hotswap / decoder recovery errors in the Dynamic Island toast so signal loss is never silent
                match phone_snap {
                    Some(snap) => match snap.state {
                        SessionState::Error | SessionState::Recovering => {
                            if let Some(err) = snap.last_error {
                                if self.last_surfaced_error.as_deref() != Some(err.as_str()) {
                                    self.last_surfaced_error = Some(err.clone());
                                    let loc = idock_core::localize_error_str(&err);
                                    self.show_toast(true, loc.toast_text());
                                }
                            }
                        }
                        SessionState::Streaming => {
                            if self.last_surfaced_error.take().is_some() {
                                self.show_toast(false, "Đã tự động kết nối lại iPhone");
                            }
                        }
                        _ => {}
                    },
                    None => {
                        self.last_surfaced_error = None;
                    }
                }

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
                self.hub_tick_counter = self.hub_tick_counter.wrapping_add(1);
                if let Some(hub) = &self.hub {
                    // Skip Hub redraws completely while minimized so hidden UI never steals GPU/CPU
                    // cycles from the floating PhoneWindow; when steady streaming with no spinner or
                    // toast transition, refresh Dynamic Island at ~900ms cadence instead of 450ms.
                    let minimized = hub.window.is_minimized().unwrap_or(false);
                    let high_priority_ui = expired
                        || self.scanning
                        || self.busy_label.is_some()
                        || self.doctor_running;
                    let periodic_phone_refresh =
                        self.phone.is_some() && self.hub_tick_counter.is_multiple_of(2);
                    if !minimized && (high_priority_ui || periodic_phone_refresh) {
                        hub.window.request_redraw();
                    }
                }
            }
            HubEvent::DevicesLoaded(list) => {
                self.scanning = false;
                self.devices = list;
                if let Some(hub) = &self.hub {
                    hub.window.request_redraw();
                }
            }
            HubEvent::MirrorStarted(res) => {
                self.busy_label = None;
                match res {
                    Ok(launch) => {
                        let proxy = self.proxy.clone();
                        let frame_notifier = crate::scheduler::FrameReadyNotifier::new();
                        spawn_frame_wakeup(
                            &self.rt_handle,
                            launch.frame_rx.clone(),
                            launch.shutdown_tx.subscribe(),
                            frame_notifier.clone(),
                            move || wake_proxy(&proxy, HubEvent::PhoneFrameReady),
                        );
                        let retry_notify = launch.retry_wifi_notify.clone();
                        let audio_ctrl = launch.audio_ctrl.clone();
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
                                info!("Floating iPhone Pro launched from Control Hub");
                                let is_airplay = phone.options.title.contains("AirPlay");
                                self.phone = Some(phone);
                                self.connect_error = None;
                                self.retry_wifi_notify = retry_notify;
                                self.audio_ctrl = audio_ctrl;
                                self.show_toast(
                                    false,
                                    if is_airplay {
                                        "Đang chờ AirPlay — Chọn 'iDock Desktop' trên iPhone"
                                    } else {
                                        "Đã kết nối iPhone Pro 60fps"
                                    },
                                );
                                self.sync_window_size();
                            }
                            Err(e) => {
                                let loc = idock_core::localize_error(&e);
                                self.show_toast(true, loc.toast_text());
                                self.connect_error = Some(loc);
                            }
                        }
                    }
                    Err(err) => {
                        let loc = idock_core::localize_error_str(&err);
                        self.show_toast(true, loc.toast_text());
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
                    let loc = idock_core::localize_error_str(&message);
                    self.show_toast(true, loc.toast_text());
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
        if let Some(phone) = &mut self.phone {
            if phone.id() == window_id {
                if phone.handle_event(event) {
                    self.phone = None;
                    self.retry_wifi_notify = None;
                    self.audio_ctrl = None;
                    if self.mini_mode {
                        self.mini_mode = false;
                    }
                    self.sync_window_size();
                    if let Some(hub) = &self.hub {
                        hub.window.request_redraw();
                    }
                }
                return;
            }
        }

        let Some(hub) = &mut self.hub else { return };
        if hub.window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                if let Some(phone) = self.phone.take() {
                    phone.shutdown();
                }
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(new_size) => {
                hub.resize(new_size.width, new_size.height);
                return;
            }
            WindowEvent::RedrawRequested => {
                let mut intents = Vec::new();
                let phone_live_snap = self.phone.as_ref().map(|p| p.telemetry.snapshot());
                let phone_live =
                    self.phone
                        .as_ref()
                        .zip(phone_live_snap.as_ref())
                        .map(|(p, snap)| {
                            (
                                p.options.title.clone(),
                                if snap.unique_presented_fps > 0.0 {
                                    snap.unique_presented_fps
                                } else {
                                    snap.fps
                                },
                                snap.decode_ms,
                                snap.bitrate_kbps,
                                snap.active_video_backend.clone(),
                                p.always_on_top,
                                p.orientation.is_landscape(),
                            )
                        });
                let recovery_note = phone_live_snap.as_ref().and_then(|snap| {
                    if is_transient_backend(&snap.active_video_backend)
                        || snap.state == SessionState::Recovering
                        || snap.state == SessionState::Error
                    {
                        snap.last_error
                            .as_deref()
                            .map(|e| idock_core::localize_error_str(e).cli_text())
                    } else {
                        None
                    }
                });
                let can_retry_wifi = self.retry_wifi_notify.is_some();
                let connect_error = self.connect_error.clone();
                let merged = merge_devices_by_udid(&self.devices);
                let scanning = self.scanning;
                let busy_label = self.busy_label.clone();
                let toast = self
                    .toast
                    .as_ref()
                    .filter(|t| Instant::now() < t.expires_at)
                    .map(|t| (t.is_error, t.text.clone()));
                let doctor = self.doctor.clone();
                let doctor_running = self.doctor_running;
                let mut tab = self.tab;
                let mini_mode = self.mini_mode;
                let mut config = self.config.clone();
                let audio_devices = self.audio_devices.clone();
                let ffmpeg_available = self.ffmpeg_available;

                hub.ensure_theme(config.ui_theme);
                hub.render(|ctx| {
                    let pal = IosPalette::for_mode(config.ui_theme);
                    draw_ios_control_hub(
                        ctx,
                        pal,
                        &mut tab,
                        mini_mode,
                        &merged,
                        scanning,
                        busy_label.as_deref(),
                        toast.as_ref().map(|(e, s)| (*e, s.as_str())),
                        phone_live.as_ref(),
                        phone_live_snap.as_ref(),
                        recovery_note.as_deref(),
                        connect_error.as_ref(),
                        can_retry_wifi,
                        doctor.as_ref(),
                        doctor_running,
                        &audio_devices,
                        ffmpeg_available,
                        &mut config,
                        &mut intents,
                    );
                });

                let prev_tab = self.tab;
                let audio_changed = config.enable_audio != self.config.enable_audio
                    || (config.audio_volume - self.config.audio_volume).abs() > 0.001
                    || config.audio_muted != self.config.audio_muted
                    || config.audio_output_device != self.config.audio_output_device
                    || config.auto_mute_iphone_on_connect
                        != self.config.auto_mute_iphone_on_connect;
                let vn_mode_changed =
                    config.vietnamese_input_mode != self.config.vietnamese_input_mode;
                self.tab = tab;
                self.config = config;
                if audio_changed {
                    if let Some(ref ctrl) = self.audio_ctrl {
                        ctrl.apply_config(&self.config);
                    }
                }
                if vn_mode_changed {
                    if let Some(ref phone) = self.phone {
                        phone.set_vietnamese_input_mode(self.config.vietnamese_input_mode);
                    }
                }
                if self.tab != prev_tab {
                    self.sync_window_size();
                }
                if !intents.is_empty() {
                    self.apply_intents(event_loop, intents);
                }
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
