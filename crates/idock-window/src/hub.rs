use crate::icon::create_winit_icon;
use crate::ios_ui::{
    apply_ios_visuals, glass_card_full, ios_badge, ios_circle_icon_button, ios_control_tile,
    ios_hairline, ios_pill_button, ios_split_row, ios_switch, is_transient_backend,
    paint_dynamic_island_centered, paint_floating_tab_bar, paint_ios_battery,
    paint_ios_settings_icon, paint_iphone_hero_widget, IosIcon, IosPalette,
};
use crate::{spawn_frame_wakeup, wake_proxy, MirrorWindowOptions, PhoneWindow};
use egui::{
    Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Layout, Margin,
    RichText, Sense, Stroke, Vec2,
};
use idock_core::config::{RightClickAction, UiThemeMode};
use idock_core::{
    ConnectionType, HardwareButton, IdockConfig, IdockError, InputBackend, Result, SessionState,
    TelemetryTracker, VideoFrame,
};
use idock_diagnostics::{CheckStatus, DiagnosticReport, FixAction};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowAttributes, WindowId};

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

fn merge_devices_by_udid(raw: &[HubDeviceEntry]) -> Vec<MergedDevice> {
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
}

enum HubEvent {
    PhoneFrameReady,
    HubRepaint,
    DevicesLoaded(Vec<HubDeviceEntry>),
    MirrorStarted(std::result::Result<HubMirrorLaunch, String>),
    ActionFinished {
        ok: bool,
        message: String,
        rescan: bool,
    },
    DoctorFinished(HubDoctorSummary),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HubTab {
    Devices,
    Doctor,
    Settings,
}

#[derive(Debug, Clone)]
struct DynamicToast {
    is_error: bool,
    text: String,
    expires_at: Instant,
}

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
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| IdockError::Window(e.to_string()))?;

    if let Some(phone) = app.phone.take() {
        phone.shutdown();
    }
    Ok(())
}

struct HubGpuSurface {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
}

impl HubGpuSurface {
    fn create(event_loop: &ActiveEventLoop, theme: UiThemeMode) -> Result<Self> {
        let mut attrs = WindowAttributes::default()
            .with_title("iDock")
            .with_inner_size(LogicalSize::new(456.0, 566.0))
            .with_min_inner_size(LogicalSize::new(420.0, 142.0))
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true);
        if let Some(ic) = create_winit_icon() {
            attrs = attrs.with_window_icon(Some(ic));
        }

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .map_err(|e| IdockError::Window(format!("create hub window: {e}")))?,
        );
        let size = window.inner_size();

        // Prefer Vulkan first on Windows so frameless transparent rounded corners composite
        // cleanly via DWM (identical to the floating iPhone Pro window).
        #[cfg(target_os = "windows")]
        let backend_attempts: &[wgpu::Backends] = &[wgpu::Backends::VULKAN, wgpu::Backends::DX12];
        #[cfg(not(target_os = "windows"))]
        let backend_attempts: &[wgpu::Backends] = &[wgpu::Backends::all()];

        let mut selected = None;
        let mut last_gpu_err: Option<String> = None;
        for &backends in backend_attempts {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends,
                flags: wgpu::InstanceFlags::empty(),
                ..Default::default()
            });
            let Ok(surface) = instance.create_surface(Arc::clone(&window)) else {
                last_gpu_err = Some(format!("create_surface failed on {backends:?}"));
                continue;
            };
            let Some(adapter) =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                }))
            else {
                last_gpu_err = Some(format!("no adapter on {backends:?}"));
                continue;
            };
            let caps = surface.get_capabilities(&adapter);
            if caps.formats.is_empty() || caps.alpha_modes.is_empty() {
                last_gpu_err = Some(format!("empty surface capabilities on {backends:?}"));
                continue;
            }
            match pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default(), None),
            ) {
                Ok((device, queue)) => {
                    selected = Some((surface, adapter, device, queue, caps));
                    break;
                }
                Err(e) => {
                    warn!("Hub request_device failed on {backends:?}: {e}; trying next backend");
                    last_gpu_err = Some(format!("request_device on {backends:?}: {e}"));
                }
            }
        }
        let (surface, _adapter, device, queue, caps) = selected.ok_or_else(|| {
            IdockError::Window(format!(
                "No GPU adapter/device available for Control Hub ({})",
                last_gpu_err.unwrap_or_else(|| "all backends failed".into())
            ))
        })?;
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let alpha_mode = if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied)
        {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PostMultiplied)
        {
            wgpu::CompositeAlphaMode::PostMultiplied
        } else {
            caps.alpha_modes[0]
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &config);

        let egui_ctx = egui::Context::default();
        configure_vietnamese_fonts(&egui_ctx);
        apply_ios_visuals(&egui_ctx, IosPalette::for_mode(theme));

        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

        window.request_redraw();
        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            egui_ctx,
            egui_state,
            egui_renderer,
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.window.request_redraw();
    }

    fn render<F>(&mut self, build_ui: F)
    where
        F: FnMut(&egui::Context),
    {
        let raw_input = self.egui_state.take_egui_input(self.window.as_ref());
        let full_output = self.egui_ctx.run(raw_input, build_ui);
        self.egui_state
            .handle_platform_output(self.window.as_ref(), full_output.platform_output);

        let tris = self
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }

        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: full_output.pixels_per_point,
        };

        let output = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(e) => {
                warn!("Hub surface error: {e}");
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("idock_hub_encoder"),
            });

        self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &tris,
            &screen_desc,
        );

        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("idock_hub_rpass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let mut rpass = rpass.forget_lifetime();
            self.egui_renderer.render(&mut rpass, &tris, &screen_desc);
        }

        self.queue.submit(Some(encoder.finish()));
        output.present();

        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
    }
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
                if let Some(hub) = &self.hub {
                    if expired
                        || self.phone.is_some()
                        || self.scanning
                        || self.busy_label.is_some()
                        || self.doctor_running
                    {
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

                hub.render(|ctx| {
                    let pal = IosPalette::for_mode(config.ui_theme);
                    apply_ios_visuals(ctx, pal);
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
                    || config.audio_output_device != self.config.audio_output_device;
                self.tab = tab;
                self.config = config;
                if audio_changed {
                    if let Some(ref ctrl) = self.audio_ctrl {
                        ctrl.apply_config(&self.config);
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_ios_control_hub(
    ctx: &egui::Context,
    pal: IosPalette,
    tab: &mut HubTab,
    mini_mode: bool,
    devices: &[MergedDevice],
    scanning: bool,
    busy_label: Option<&str>,
    toast: Option<(bool, &str)>,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    live_snap: Option<&idock_core::TelemetrySnapshot>,
    recovery_note: Option<&str>,
    connect_error: Option<&idock_core::LocalizedError>,
    can_retry_wifi: bool,
    doctor: Option<&HubDoctorSummary>,
    doctor_running: bool,
    audio_devices: &[String],
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    // Outer transparent frame -> paints the 28px rounded Apple Liquid Glass window shell
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin::same(5)),
        )
        .show(ctx, |ui| {
            Frame::new()
                .fill(pal.shell_bg)
                .stroke(Stroke::new(1.0_f32, pal.shell_border))
                .corner_radius(CornerRadius::same(28))
                .inner_margin(Margin::symmetric(18, 14))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());

                    // 1. Frameless Apple Top Bar (Left Refresh + Mathematically Centered Dynamic Island + Right Window Circles)
                    let bar_h = 32.0;
                    let (bar_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), bar_h),
                        Sense::hover(),
                    );

                    // Left: Refresh circle (or spacer in mini mode)
                    if !mini_mode {
                        let left_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(bar_rect.left(), bar_rect.center().y - 14.0),
                            Vec2::splat(28.0),
                        );
                        ui.scope_builder(egui::UiBuilder::new().max_rect(left_rect), |ui| {
                            if scanning {
                                ui.centered_and_justified(|ui| {
                                    ui.add(egui::Spinner::new().size(16.0).color(pal.accent));
                                });
                            } else if ios_circle_icon_button(
                                ui,
                                IosIcon::Refresh,
                                28.0,
                                pal,
                                false,
                                "Làm mới danh sách thiết bị",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RescanDevices);
                            }
                        });
                    }

                    // Right: 3 circular glass window controls flush-right
                    let right_w = 26.0 * 3.0 + 6.0 * 2.0;
                    let right_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(bar_rect.right() - right_w, bar_rect.center().y - 13.0),
                        Vec2::new(right_w, 26.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if ios_circle_icon_button(
                                ui,
                                if mini_mode {
                                    IosIcon::Expand
                                } else {
                                    IosIcon::Collapse
                                },
                                26.0,
                                pal,
                                false,
                                if mini_mode {
                                    "Mở rộng Control Hub"
                                } else {
                                    "Thu gọn thành thanh Mini"
                                },
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::ToggleMiniMode);
                            }
                            if ios_circle_icon_button(
                                ui,
                                IosIcon::Minimize,
                                26.0,
                                pal,
                                false,
                                "Thu nhỏ xuống Taskbar",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::MinimizeWindow);
                            }
                            if ios_circle_icon_button(
                                ui,
                                IosIcon::Close,
                                26.0,
                                pal,
                                true,
                                "Đóng iDock",
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::CloseApp);
                            }
                        });
                    });

                    // Center: Dynamic Island mathematically dead-centered on bar_rect.center()
                    let island_live =
                        phone_live.map(|(_, fps, _, _, backend, _, _)| (*fps, backend.as_str()));
                    paint_dynamic_island_centered(
                        ui.painter(),
                        bar_rect.center(),
                        busy_label,
                        toast,
                        island_live,
                        pal,
                        ctx.input(|i| i.time),
                    );

                    // Smooth window drag across the top header & Dynamic Island
                    let drag_zone = egui::Rect::from_min_max(
                        egui::Pos2::new(bar_rect.left() + 34.0, bar_rect.top() - 4.0),
                        egui::Pos2::new(bar_rect.right() - right_w - 6.0, bar_rect.bottom() + 4.0),
                    );
                    let drag_resp = ui.interact(drag_zone, ui.id().with("hub_drag"), Sense::drag());
                    if drag_resp.drag_started() {
                        intents.push(UiIntent::DragWindow);
                    }

                    ui.add_space(12.0);

                    if mini_mode {
                        draw_ios_mini_bar(ui, pal, phone_live, intents);
                        return;
                    }

                    // 2. Scrollable Body (reserving enough clean room for Floating Tab Bar + Author Footer)
                    let tab_bar_reserve = 86.0;
                    let body_h = (ui.available_height() - tab_bar_reserve).max(120.0);
                    ui.allocate_ui(Vec2::new(ui.available_width(), body_h), |ui| {
                        egui::ScrollArea::vertical()
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                            )
                            .auto_shrink([false, false])
                            .show(ui, |ui| match *tab {
                                HubTab::Devices => draw_ios_devices_tab(
                                    ui,
                                    pal,
                                    devices,
                                    busy_label.is_some(),
                                    phone_live,
                                    live_snap,
                                    recovery_note,
                                    connect_error,
                                    can_retry_wifi,
                                    ffmpeg_available,
                                    config,
                                    intents,
                                ),
                                HubTab::Doctor => draw_ios_doctor_tab(
                                    ui,
                                    pal,
                                    doctor,
                                    doctor_running,
                                    busy_label.is_some(),
                                    intents,
                                ),
                                HubTab::Settings => draw_ios_settings_tab(
                                    ui,
                                    pal,
                                    audio_devices,
                                    ffmpeg_available,
                                    config,
                                    intents,
                                ),
                            });
                    });

                    // 3. Bottom iOS Floating Liquid Glass Pill Tab Bar + Subtle Author Footer
                    ui.add_space(6.0);
                    let items = [
                        (HubTab::Devices, IosIcon::Phone, "Thiết bị"),
                        (HubTab::Doctor, IosIcon::ShieldCheck, "Chẩn đoán"),
                        (HubTab::Settings, IosIcon::Sliders, "Cài đặt"),
                    ];
                    if paint_floating_tab_bar(ui, tab, &items, pal)
                        && *tab == HubTab::Doctor
                        && doctor.is_none()
                        && !doctor_running
                    {
                        intents.push(UiIntent::RunDoctor);
                    }
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        let resp = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(concat!(
                                        "iDock v",
                                        env!("CARGO_PKG_VERSION"),
                                        " · by phohoccode"
                                    ))
                                    .size(11.0)
                                    .color(pal.text_tertiary),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_text("Mở https://github.com/phohoccode/iDock");
                        if resp.clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(
                                "https://github.com/phohoccode/iDock",
                            ));
                        }
                    });
                });
        });
}

fn draw_ios_mini_bar(
    ui: &mut egui::Ui,
    pal: IosPalette,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    intents: &mut Vec<UiIntent>,
) {
    if let Some((_, _fps, _dec, _kbps, _backend, on_top, is_land)) = phone_live {
        let gap = 6.0;
        let tile_w = ((ui.available_width() - gap * 6.0) / 7.0).max(48.0);
        let tile_h = 62.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if ios_control_tile(ui, tile_w, tile_h, IosIcon::Home, "Home", false, false, pal)
                .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Home));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::AppSwitcher,
                "Đa nhiệm",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::AppSwitcher));
            }
            if ios_control_tile(ui, tile_w, tile_h, IosIcon::Lock, "Khóa", false, false, pal)
                .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Lock));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Rotate,
                "Xoay",
                *is_land,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneRotate);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Camera,
                "Chụp",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScreenshot);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Pin,
                "Ghim",
                *on_top,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneToggleTop);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Disconnect,
                "Ngắt",
                false,
                true,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::StopMirror);
            }
        });
    } else {
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Chưa kết nối iPhone")
                        .color(pal.text_secondary)
                        .size(13.5),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_pill_button(ui, "Kết nối", pal.accent, Color32::WHITE, 88.0, 32.0)
                        .clicked()
                    {
                        intents.push(UiIntent::StartMirror(HubMirrorRequest::AutoBest));
                    }
                });
            });
        });
    }
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn draw_ios_devices_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    devices: &[MergedDevice],
    is_busy: bool,
    phone_live: Option<&(String, f32, f32, u32, String, bool, bool)>,
    live_snap: Option<&idock_core::TelemetrySnapshot>,
    recovery_note: Option<&str>,
    connect_error: Option<&idock_core::LocalizedError>,
    can_retry_wifi: bool,
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    // 1. Hero Device Card(s) — cleanly merged by UDID (no duplicate Phở USB + Wi-Fi cards!)
    if devices.is_empty() {
        glass_card_full(ui, pal, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                paint_iphone_hero_widget(ui, Vec2::new(46.0, 84.0), false);
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Chưa tìm thấy iPhone")
                        .size(16.5)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("Cắm cáp USB hoặc dùng chung Wi-Fi để kết nối tự động")
                        .size(12.5)
                        .color(pal.text_secondary),
                );
                ui.add_space(10.0);
                let airplay_live = phone_live
                    .map(|(_, _, _, _, backend, _, _)| backend.contains("AirPlay"))
                    .unwrap_or(false);
                if airplay_live {
                    if ios_pill_button(
                        ui,
                        "Đang mở AirPlay · Ngắt",
                        Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 46),
                        pal.red,
                        186.0,
                        34.0,
                    )
                    .clicked()
                    {
                        intents.push(UiIntent::StopMirror);
                    }
                } else if ios_pill_button(
                    ui,
                    "Chỉ xem (AirPlay)",
                    pal.accent,
                    Color32::WHITE,
                    168.0,
                    34.0,
                )
                .on_hover_text("Chiếu màn hình qua AirPlay — KHÔNG cần bật Chế độ nhà phát triển")
                .clicked()
                {
                    intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                }
                ui.add_space(4.0);
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new("HƯỚNG DẪN LẦN ĐẦU")
                .size(11.5)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.add_space(6.0);
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new("Chỉ xem màn hình (không cần Chế độ nhà phát triển):")
                    .size(12.6)
                    .strong()
                    .color(pal.green),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new("Bấm Chỉ xem (AirPlay) ở trên → mở Trung tâm điều khiển trên iPhone → Phản chiếu màn hình → chọn iDock Desktop.")
                    .size(12.2)
                    .color(pal.text_secondary),
            );
            ios_hairline(ui, pal, 0.0);
            ui.label(
                RichText::new("Điều khiển bằng chuột & bàn phím (chỉ lúc này mới cần bật Chế độ nhà phát triển):")
                    .size(12.6)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("1. Cài Apple Devices (Microsoft Store), cắm cáp USB & bấm Tin cậy trên iPhone.")
                    .size(12.2)
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("2. Bật Chế độ nhà phát triển (1 lần duy nhất): Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển → Bật rồi khởi động lại iPhone.")
                    .size(12.2)
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Mẹo khi iPhone bị ẩn mục này: Apple ẩn mặc định trên máy mới — cắm cáp USB rồi bấm Hiện mục bị ẩn ở bên dưới (không cần cài Xcode).")
                    .size(12.0)
                    .color(pal.amber),
            );
        });
        ui.add_space(12.0);
    } else {
        for dev in devices {
            let is_live = phone_live.is_some();
            let live_backend = phone_live
                .map(|(_, _, _, _, backend, _, _)| backend.as_str())
                .unwrap_or("");
            let live_transient = is_transient_backend(live_backend);
            let live_is_usb = is_live && !live_transient && live_backend.contains("USB");
            let live_is_wifi = is_live && !live_transient && live_backend.contains("Wi-Fi");
            let live_is_airplay = is_live && !live_transient && live_backend.contains("AirPlay");

            // Compact 2-row iOS Hero Device Card (~58px content height, live-synced transport badge)
            let full_w = ui.available_width();
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0_f32, pal.card_border))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_min_width((full_w - 28.0).max(100.0));
                    let card_w = ui.available_width();
                    let hero_w = 34.0;
                    let card_h = 58.0;
                    let right_w = 84.0;
                    let gap = 11.0;
                    let mid_w = (card_w - hero_w - right_w - gap * 2.0).max(120.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;

                        // Left: Compact Titanium iPhone Pro thumbnail
                        paint_iphone_hero_widget(ui, Vec2::new(hero_w, card_h), is_live);

                        // Middle: Clean 2-row layout (Row 1: Name + Battery + Live Transport Badge; Row 2: Model · iOS · Hot-Swap)
                        ui.allocate_ui(Vec2::new(mid_w, card_h), |ui| {
                            ui.set_min_width(mid_w);
                            ui.vertical(|ui| {
                                ui.add_space(5.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(
                                        RichText::new(&dev.name)
                                            .size(16.8)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    if let Some(bat) = dev.battery_percent {
                                        paint_ios_battery(ui, bat, pal);
                                    }
                                    // Live-synced active transport badge (always matches Dynamic Island & active stream!)
                                    if is_live {
                                        if live_is_usb {
                                            ios_badge(ui, Some(IosIcon::Usb), "USB", pal.accent);
                                        } else if live_is_wifi {
                                            ios_badge(ui, Some(IosIcon::Wifi), "Wi-Fi", pal.green);
                                        } else if live_is_airplay {
                                            ios_badge(
                                                ui,
                                                Some(IosIcon::AirPlay),
                                                "AirPlay",
                                                pal.accent,
                                            );
                                        }
                                    } else {
                                        if dev.has_usb {
                                            ios_badge(ui, Some(IosIcon::Usb), "USB", pal.accent);
                                        }
                                        if dev.has_wifi {
                                            ios_badge(ui, Some(IosIcon::Wifi), "Wi-Fi", pal.green);
                                        }
                                    }
                                });
                                ui.add_space(4.0);
                                let subtitle = if (dev.has_usb && dev.has_wifi)
                                    || (live_is_usb && dev.wifi_paired)
                                    || (live_is_wifi && dev.has_usb)
                                {
                                    format!("{} · iOS {} · Hot-Swap", dev.model, dev.ios_version)
                                } else {
                                    format!("{} · iOS {}", dev.model, dev.ios_version)
                                };
                                ui.label(
                                    RichText::new(subtitle).size(12.2).color(pal.text_secondary),
                                );
                            });
                        });

                        // Right: Compact vertically centered Connect / Disconnect CTA
                        ui.allocate_ui(Vec2::new(right_w, card_h), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_enabled_ui(!is_busy, |ui| {
                                    if is_live {
                                        ui.add_space(13.0);
                                        if ios_pill_button(
                                            ui,
                                            "Ngắt",
                                            Color32::from_rgba_unmultiplied(
                                                pal.red.r(),
                                                pal.red.g(),
                                                pal.red.b(),
                                                46,
                                            ),
                                            pal.red,
                                            right_w,
                                            32.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StopMirror);
                                        }
                                    } else if dev.has_usb && dev.has_wifi {
                                        ui.add_space(2.0);
                                        if ios_pill_button(
                                            ui,
                                            "Kết nối",
                                            pal.accent,
                                            Color32::WHITE,
                                            right_w,
                                            28.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: ConnectionType::Usb,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                        ui.add_space(4.0);
                                        if ios_pill_button(
                                            ui,
                                            "Qua Wi-Fi",
                                            pal.tile_bg,
                                            pal.text_secondary,
                                            right_w,
                                            22.0,
                                        )
                                        .clicked()
                                        {
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: ConnectionType::Wifi,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                    } else {
                                        ui.add_space(13.0);
                                        if ios_pill_button(
                                            ui,
                                            "Kết nối",
                                            pal.accent,
                                            Color32::WHITE,
                                            right_w,
                                            32.0,
                                        )
                                        .clicked()
                                        {
                                            let pref_conn = if dev.has_usb {
                                                ConnectionType::Usb
                                            } else {
                                                ConnectionType::Wifi
                                            };
                                            intents.push(UiIntent::StartMirror(
                                                HubMirrorRequest::Device {
                                                    udid: dev.udid.clone(),
                                                    connection: pref_conn,
                                                    ip: dev.wifi_ip.clone(),
                                                },
                                            ));
                                        }
                                    }
                                });
                            });
                        });
                    });
                });
            ui.add_space(10.0);

            // Contextual Vietnamese guide when Developer Mode is OFF on the connected iPhone
            if dev.developer_mode == Some(false) {
                glass_card_full(ui, pal, |ui| {
                    ios_split_row(
                        ui,
                        116.0,
                        14.0,
                        |ui| {
                            ui.label(
                                RichText::new("Cần bật Chế độ nhà phát triển để điều khiển từ PC")
                                    .size(13.3)
                                    .strong()
                                    .color(pal.amber),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new("Nếu chỉ muốn xem màn hình, dùng Chỉ xem (AirPlay) bên dưới mà không cần bật. Để điều khiển chuột/phím: bấm Hiện trên iPhone (nếu mục này đang bị Apple ẩn), rồi vào Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển → Bật.")
                                    .size(11.9)
                                    .color(pal.text_secondary),
                            );
                        },
                        |ui| {
                            ui.add_space(6.0);
                            ui.add_enabled_ui(!is_busy, |ui| {
                                if ios_pill_button(
                                    ui,
                                    "Hiện trên iPhone",
                                    pal.accent,
                                    Color32::WHITE,
                                    114.0,
                                    30.0,
                                )
                                .clicked()
                                {
                                    intents.push(UiIntent::RevealDeveloperMode);
                                }
                            });
                        },
                    );
                });
                ui.add_space(12.0);
            }
        }
    }

    // 2. iOS Control Center Grid (4x2 glass squircle tiles with crisp vector icons when live)
    if let Some((_, fps, dec_ms, kbps, backend, on_top, is_land)) = phone_live {
        let is_recovering = is_transient_backend(backend);
        if is_recovering || recovery_note.is_some() {
            glass_card_full(ui, pal, |ui| {
                ios_split_row(
                    ui,
                    122.0,
                    10.0,
                    |ui| {
                        ui.label(RichText::new(backend).size(13.0).strong().color(pal.amber));
                        if let Some(note) = recovery_note {
                            ui.add_space(2.0);
                            ui.label(RichText::new(note).size(11.6).color(pal.text_secondary));
                        }
                    },
                    |ui| {
                        if can_retry_wifi {
                            if ios_pill_button(
                                ui,
                                "Thử lại Wi-Fi",
                                pal.accent,
                                Color32::WHITE,
                                118.0,
                                30.0,
                            )
                            .clicked()
                            {
                                intents.push(UiIntent::RetryWifiNow);
                            }
                        }
                    },
                );
            });
            ui.add_space(10.0);
        }

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("TRUNG TÂM ĐIỀU KHIỂN")
                    .size(11.5)
                    .strong()
                    .color(pal.text_tertiary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let stats_text = if is_recovering {
                    backend.clone()
                } else {
                    format!("{backend} · {fps:.1} fps · {dec_ms:.1} ms · {kbps} kbps")
                };
                ui.label(
                    RichText::new(stats_text)
                        .size(11.5)
                        .color(pal.text_secondary),
                );
            });
        });
        ui.add_space(6.0);

        let gap = 8.0;
        let tile_w = ((ui.available_width() - gap * 3.0) / 4.0).max(74.0);
        let tile_h = 60.0;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if ios_control_tile(ui, tile_w, tile_h, IosIcon::Home, "Home", false, false, pal)
                .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Home));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::AppSwitcher,
                "Đa nhiệm",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::AppSwitcher));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Lock,
                "Khóa máy",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneButton(HardwareButton::Lock));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Camera,
                "Chụp ảnh",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScreenshot);
            }
        });
        ui.add_space(gap);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Pin,
                "Ghim nổi",
                *on_top,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneToggleTop);
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::ZoomOut,
                "Thu nhỏ",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScale(-65.0));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::ZoomIn,
                "Phóng to",
                false,
                false,
                pal,
            )
            .clicked()
            {
                intents.push(UiIntent::PhoneScale(65.0));
            }
            if ios_control_tile(
                ui,
                tile_w,
                tile_h,
                IosIcon::Rotate,
                "Xoay 90°",
                *is_land,
                false,
                pal,
            )
            .on_hover_text("Xoay khung iPhone 90° (Ctrl+Shift+R)")
            .clicked()
            {
                intents.push(UiIntent::PhoneRotate);
            }
        });
        ui.add_space(8.0);

        // Live Native System Audio bar (Phase 3: Toggle + Mute + Volume)
        glass_card_full(ui, pal, |ui| {
            ui.horizontal(|ui| {
                let status_lbl = if !config.enable_audio {
                    "Âm thanh: Tắt"
                } else if !ffmpeg_available {
                    "Âm thanh: Thiếu FFmpeg"
                } else if config.audio_muted {
                    "Âm thanh: Đã tắt tiếng"
                } else {
                    "Âm thanh iPhone"
                };
                ui.label(RichText::new(status_lbl).size(12.2).strong().color(
                    if config.enable_audio && !ffmpeg_available {
                        pal.amber
                    } else {
                        pal.text_primary
                    },
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                        intents.push(UiIntent::SaveConfig);
                    }
                    if config.enable_audio {
                        let mute_bg = if config.audio_muted {
                            pal.red.linear_multiply(0.22)
                        } else {
                            pal.tile_bg
                        };
                        let mute_fg = if config.audio_muted {
                            pal.red
                        } else {
                            pal.text_secondary
                        };
                        if ios_pill_button(
                            ui,
                            if config.audio_muted {
                                "Bật tiếng"
                            } else {
                                "Tắt tiếng"
                            },
                            mute_bg,
                            mute_fg,
                            72.0,
                            24.0,
                        )
                        .clicked()
                        {
                            config.audio_muted = !config.audio_muted;
                            intents.push(UiIntent::SaveConfig);
                        }
                    }
                });
            });
            if config.enable_audio && ffmpeg_available {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let mut pct = (config.audio_volume * 100.0).round() as u32;
                    let slider = egui::Slider::new(&mut pct, 0..=100)
                        .show_value(false)
                        .trailing_fill(true);
                    let resp = ui.add_sized(Vec2::new(ui.available_width() - 44.0, 18.0), slider);
                    if resp.changed() {
                        config.audio_volume = (pct as f32 / 100.0).clamp(0.0, 1.0);
                        if config.audio_volume > 0.0 && config.audio_muted {
                            config.audio_muted = false;
                        }
                    }
                    if resp.drag_stopped() {
                        intents.push(UiIntent::SaveConfig);
                    }
                    ui.label(
                        RichText::new(format!("{pct}%"))
                            .size(11.8)
                            .strong()
                            .color(pal.accent),
                    );
                });
            }
        });
        ui.add_space(8.0);

        // Compact live performance diagnostics bar (T01 / T08 / T13 — honest host metrics + optical '—')
        if !is_recovering {
            if let Some(snap) = live_snap {
                let pressure =
                    idock_core::classify_instant_pressure(idock_core::RollingPressureSignals {
                        decode_p95_ms: snap.decode_p95_ms,
                        queue_wait_p95_ms: snap.queue_wait_p95_ms,
                        frame_age_p95_ms: snap.frame_age_p95_ms,
                        compressed_drops_delta: 0,
                        decoded_drops_delta: 0,
                        fps: snap.fps,
                    });
                let pressure_color = match pressure {
                    idock_core::PressureClass::Healthy => pal.green,
                    idock_core::PressureClass::Elevated => pal.amber,
                    idock_core::PressureClass::High | idock_core::PressureClass::Critical => {
                        pal.red
                    }
                };
                let clock_lbl = match snap.timestamp_provenance {
                    idock_core::TimestampProvenance::SourceTicks { clock_hz }
                        if clock_hz >= 1_000_000 =>
                    {
                        format!("Source {}MHz", clock_hz / 1_000_000)
                    }
                    idock_core::TimestampProvenance::SourceTicks { clock_hz }
                        if clock_hz >= 1_000 =>
                    {
                        format!("RTP {}kHz", clock_hz / 1_000)
                    }
                    idock_core::TimestampProvenance::SourceTicks { .. } => {
                        "Source Clock".to_string()
                    }
                    idock_core::TimestampProvenance::HostMonotonic => "Host Clock".to_string(),
                    idock_core::TimestampProvenance::Synthetic => "Synthetic".to_string(),
                    idock_core::TimestampProvenance::Unavailable => "—".to_string(),
                };
                let shown_fps = if snap.unique_presented_fps > 0.0 {
                    snap.unique_presented_fps
                } else {
                    snap.fps
                };
                let mon_lbl = match snap.monitor_refresh_hz {
                    Some(hz) if hz > 0.0 => format!(" · Màn {hz:.0}Hz"),
                    _ => String::new(),
                };
                let src_lbl = if snap.source_fps > 0.0 {
                    format!(" · Nguồn {:.1} fps", snap.source_fps)
                } else {
                    String::new()
                };
                let low1_lbl = if snap.fps_1pct_low > 0.0 {
                    format!(" (1% Low {:.0})", snap.fps_1pct_low)
                } else {
                    String::new()
                };
                let transfer_lbl = if snap.pipeline_transfer_mode.is_empty() {
                    snap.acceleration_mode.as_str()
                } else {
                    snap.pipeline_transfer_mode.as_str()
                };
                let audio_lbl = if snap.audio_backend.is_empty() || snap.audio_backend == "disabled"
                {
                    if snap.audio_rtp_packets > 0 {
                        format!(
                            "RTP PT={} ({} gói)",
                            snap.audio_rtp_payload_type
                                .map(|pt| pt.to_string())
                                .unwrap_or_else(|| "?".to_string()),
                            snap.audio_rtp_packets
                        )
                    } else {
                        "Tắt".to_string()
                    }
                } else {
                    format!(
                        "{} ({}Hz/{}ch · {})",
                        snap.audio_backend,
                        snap.audio_sample_rate_hz,
                        snap.audio_channels,
                        snap.av_sync_state
                    )
                };
                glass_card_full(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("HIỆU NĂNG TRỰC TIẾP")
                                .size(10.8)
                                .strong()
                                .color(pal.text_tertiary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} · Phía PC{}",
                                    pressure.label_vi(),
                                    mon_lbl
                                ))
                                .size(10.8)
                                .strong()
                                .color(pressure_color),
                            );
                        });
                    });
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!(
                            "Hiển thị {:.1} fps{}{} · Giải mã P95 {:.1} ms · Upload {:.1} ms",
                            shown_fps, low1_lbl, src_lbl, snap.decode_p95_ms, snap.gpu_upload_ms,
                        ))
                        .size(11.3)
                        .color(pal.text_secondary),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Pipeline: {} · Độ tuổi {:.1} ms · Rớt C/D: {}/{} · Reconfig: {}",
                            transfer_lbl,
                            snap.frame_age_ms,
                            snap.compressed_drops,
                            snap.decoded_drops,
                            snap.surface_reconfigures,
                        ))
                        .size(10.8)
                        .color(pal.text_tertiary),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Đồng hồ: {} · Âm thanh: {} · Quang học E2E: —",
                            clock_lbl, audio_lbl,
                        ))
                        .size(10.5)
                        .color(pal.text_tertiary),
                    );
                });
            }
        }
        ui.add_space(12.0);
    }

    // Inline readable Vietnamese error card with error code + 1-click quick action
    if phone_live.is_none() {
        if let Some(loc_err) = connect_error {
            glass_card_full(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(loc_err.short_title)
                            .size(13.2)
                            .strong()
                            .color(pal.red),
                    );
                    ios_badge(ui, None, loc_err.code, pal.red);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ios_pill_button(ui, "Đóng", pal.tile_bg, pal.text_secondary, 54.0, 22.0)
                            .clicked()
                        {
                            intents.push(UiIntent::DismissConnectError);
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&loc_err.message_vi)
                        .size(11.9)
                        .color(pal.text_secondary),
                );
                if let Some(btn_label) = loc_err.action.button_label_vi() {
                    ui.add_space(8.0);
                    let btn_w =
                        ((btn_label.chars().count() as f32) * 7.6 + 24.0).clamp(112.0, 196.0);
                    ui.horizontal(|ui| {
                        if ios_pill_button(ui, btn_label, pal.accent, Color32::WHITE, btn_w, 28.0)
                            .clicked()
                        {
                            intents.push(UiIntent::DismissConnectError);
                            match loc_err.action {
                                idock_core::ErrorAction::OpenAirPlay => {
                                    intents.push(UiIntent::StartMirror(
                                        HubMirrorRequest::AirPlayViewOnly,
                                    ));
                                }
                                idock_core::ErrorAction::OpenDoctor => {
                                    intents.push(UiIntent::OpenDoctorTab);
                                }
                                idock_core::ErrorAction::RevealDeveloperMode => {
                                    intents.push(UiIntent::RevealDeveloperMode);
                                }
                                idock_core::ErrorAction::MountDdi => {
                                    intents.push(UiIntent::MountDdi);
                                }
                                idock_core::ErrorAction::WifiPair => {
                                    intents.push(UiIntent::WifiPair);
                                }
                                idock_core::ErrorAction::RescanDevices => {
                                    intents.push(UiIntent::RescanDevices);
                                }
                                idock_core::ErrorAction::None => {}
                            }
                        }
                    });
                }
            });
            ui.add_space(10.0);
        }
    }

    // 3. iOS Grouped Inset Settings Card (Dev Mode / DDI / Wi-Fi Pair / Demo)
    ui.label(
        RichText::new("THIẾT LẬP NHANH")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    let primary = devices.first();
    let is_airplay_live = phone_live
        .map(|(_, _, _, _, backend, _, _)| {
            !is_transient_backend(backend) && backend.contains("AirPlay")
        })
        .unwrap_or(false);
    let is_wifi_live = phone_live
        .map(|(_, _, _, _, backend, _, _)| {
            !is_transient_backend(backend) && backend.contains("Wi-Fi")
        })
        .unwrap_or(false);
    let dev_mode_state = primary.and_then(|d| d.developer_mode);
    let is_ddi_mounted = primary.map(|d| d.ddi_mounted).unwrap_or(false);
    let is_wifi_paired = primary.map(|d| d.wifi_paired).unwrap_or(false);

    glass_card_full(ui, pal, |ui| {
        ui.add_enabled_ui(!is_busy, |ui| {
            // Row 1: Developer Mode status + 1-click Reveal when hidden/off
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::DeveloperMode,
                                Color32::from_rgb(94, 92, 230),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Chế độ nhà phát triển")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = match dev_mode_state {
                                Some(true) => "Đã bật — sẵn sàng điều khiển chuột & bàn phím từ PC",
                                _ => "Chỉ cần bật để điều khiển từ PC · Bị ẩn? Cắm USB bấm nút bên phải",
                            };
                            ui.label(RichText::new(sub).size(11.6).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    match dev_mode_state {
                        Some(true) => {
                            ios_badge(ui, None, "Đã bật", pal.green);
                        }
                        _ => {
                            if ios_pill_button(
                                ui,
                                "Hiện mục bị ẩn",
                                pal.tile_bg,
                                pal.accent,
                                112.0,
                                28.0,
                            )
                            .on_hover_text("Gửi tín hiệu AMFI qua USB để hiện mục Chế độ nhà phát triển bị Apple ẩn trong Cài đặt iPhone (không cần Xcode)")
                            .clicked()
                            {
                                intents.push(UiIntent::RevealDeveloperMode);
                            }
                        }
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 2: AirPlay View-Only (No Developer Mode required)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::AirPlay,
                                Color32::from_rgb(10, 132, 255),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Chỉ xem màn hình (AirPlay)")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let (sub, sub_col) = if is_airplay_live {
                                (
                                    "Đang mở — chọn iDock Desktop trong Phản chiếu màn hình trên iPhone",
                                    pal.green,
                                )
                            } else {
                                (
                                    "Không cần bật Chế độ nhà phát triển · Chọn iDock Desktop trên iPhone",
                                    pal.text_secondary,
                                )
                            };
                            ui.label(RichText::new(sub).size(11.6).color(sub_col));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    if is_airplay_live {
                        if ios_pill_button(
                            ui,
                            "Đang mở · Ngắt",
                            Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 44),
                            pal.red,
                            112.0,
                            28.0,
                        )
                        .clicked()
                        {
                            intents.push(UiIntent::StopMirror);
                        }
                    } else if ios_pill_button(ui, "Mở AirPlay", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::StartMirror(HubMirrorRequest::AirPlayViewOnly));
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 3: DDI Mount (synced badge when already mounted)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::DiskImage,
                                Color32::from_rgb(255, 159, 10),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Developer Disk Image")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = if is_ddi_mounted {
                                "Đã mount — sẵn sàng Zero-WDA 60fps"
                            } else {
                                "Cần mount 1 lần sau khi khởi động lại iPhone"
                            };
                            ui.label(RichText::new(sub).size(11.8).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    if is_ddi_mounted {
                        ios_badge(ui, None, "Đã mount", pal.green);
                    } else if ios_pill_button(ui, "Mount DDI", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::MountDdi);
                    }
                },
            );
            ios_hairline(ui, pal, 38.0);

            // Row 4: Wireless Pairing (synced live/paired badge vs action button)
            ios_split_row(
                ui,
                114.0,
                14.0,
                |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            paint_ios_settings_icon(
                                ui,
                                IosIcon::Wifi,
                                Color32::from_rgb(48, 209, 88),
                            );
                        });
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Ghép đôi Wi-Fi không dây")
                                    .size(13.8)
                                    .color(pal.text_primary),
                            );
                            let sub = if is_wifi_live {
                                "Đang kết nối & điều khiển trực tiếp qua Wi-Fi 60fps"
                            } else if is_wifi_paired {
                                "Đã ghép đôi — rút cáp tự chuyển sang Wi-Fi 60fps"
                            } else {
                                "Cắm cáp USB 1 lần để mở khóa Auto Hot-Swap"
                            };
                            ui.label(RichText::new(sub).size(11.8).color(pal.text_secondary));
                        });
                    });
                },
                |ui| {
                    ui.add_space(4.0);
                    if is_wifi_live {
                        ios_badge(ui, Some(IosIcon::Wifi), "Đang kết nối", pal.green);
                    } else if is_wifi_paired {
                        ios_badge(ui, Some(IosIcon::Wifi), "Đã ghép đôi", pal.green);
                    } else if ios_pill_button(ui, "Ghép đôi", pal.tile_bg, pal.text_primary, 112.0, 28.0)
                        .clicked()
                    {
                        intents.push(UiIntent::WifiPair);
                    }
                },
            );
        });
    });
}

fn draw_ios_doctor_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    doctor: Option<&HubDoctorSummary>,
    doctor_running: bool,
    is_busy: bool,
    intents: &mut Vec<UiIntent>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("CHẨN ĐOÁN 8 TẦNG")
                .size(11.5)
                .strong()
                .color(pal.text_tertiary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if doctor_running {
                ui.add(egui::Spinner::new().size(15.0).color(pal.accent));
            } else if ios_pill_button(ui, "Quét lại", pal.accent, Color32::WHITE, 78.0, 28.0)
                .clicked()
            {
                intents.push(UiIntent::RunDoctor);
            }
        });
    });
    ui.add_space(8.0);

    let Some(doc) = doctor else {
        glass_card_full(ui, pal, |ui| {
            ui.label(
                RichText::new("Bấm \"Quét lại\" để kiểm tra Apple Devices, usbmuxd, Pairing, Developer Mode, DDI, Firewall, LAN và GPU/WMF.")
                    .color(pal.text_secondary)
                    .size(13.0),
            );
        });
        return;
    };

    glass_card_full(ui, pal, |ui| {
        let total = doc.report.checks.len();
        for (idx, check) in doc.report.checks.iter().enumerate() {
            let (lbl, col) = match check.status {
                CheckStatus::Pass => ("OK", pal.green),
                CheckStatus::Warn => ("CHÚ Ý", pal.amber),
                CheckStatus::Fail => ("LỖI", pal.red),
                CheckStatus::Skipped => ("BỎ QUA", pal.text_tertiary),
            };
            let fix_opt = check
                .fix_action
                .as_ref()
                .filter(|_| check.status != CheckStatus::Pass && !is_busy);

            if let Some(action) = fix_opt {
                ios_split_row(
                    ui,
                    82.0,
                    14.0,
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            ios_badge(ui, None, lbl, col);
                            ui.label(
                                RichText::new(&check.title)
                                    .strong()
                                    .size(13.3)
                                    .color(pal.text_primary),
                            );
                        });
                    },
                    |ui| {
                        if ios_pill_button(ui, "Sửa ngay", pal.accent, Color32::WHITE, 80.0, 26.0)
                            .clicked()
                        {
                            intents.push(UiIntent::ApplyDoctorFix(action.clone()));
                        }
                    },
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    ios_badge(ui, None, lbl, col);
                    ui.label(
                        RichText::new(&check.title)
                            .strong()
                            .size(13.3)
                            .color(pal.text_primary),
                    );
                });
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(&check.summary)
                    .size(12.2)
                    .color(pal.text_secondary),
            );
            if let Some(rem) = &check.remediation {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("Gợi ý: {rem}"))
                        .size(11.6)
                        .color(pal.text_tertiary),
                );
            }
            if idx + 1 < total {
                ios_hairline(ui, pal, 0.0);
            }
        }
    });
}

fn draw_ios_settings_tab(
    ui: &mut egui::Ui,
    pal: IosPalette,
    audio_devices: &[String],
    ffmpeg_available: bool,
    config: &mut IdockConfig,
    intents: &mut Vec<UiIntent>,
) {
    ui.label(
        RichText::new("ÂM THANH HỆ THỐNG (IPHONE → PC)")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Phát âm thanh iPhone ra loa PC")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_audio, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });
        ui.add_space(3.0);
        if ffmpeg_available {
            ui.label(
                RichText::new(
                    "CoreDevice AAC-ELD (PT 101, 48 kHz stereo) · FFmpeg ngoài + WASAPI sẵn sàng",
                )
                .size(11.1)
                .color(pal.green),
            );
        } else {
            ui.label(
                RichText::new("Chưa tìm thấy ffmpeg.exe — cài nhanh: winget install Gyan.FFmpeg (video & điều khiển vẫn hoạt động bình thường)")
                    .size(11.1)
                    .color(pal.amber),
            );
        }

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Âm lượng đầu ra")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mute_bg = if config.audio_muted {
                    pal.red.linear_multiply(0.22)
                } else {
                    pal.tile_bg
                };
                let mute_fg = if config.audio_muted {
                    pal.red
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(
                    ui,
                    if config.audio_muted {
                        "Đang tắt tiếng"
                    } else {
                        "Tắt tiếng"
                    },
                    mute_bg,
                    mute_fg,
                    92.0,
                    24.0,
                )
                .clicked()
                {
                    config.audio_muted = !config.audio_muted;
                    intents.push(UiIntent::SaveConfig);
                }
                ui.label(
                    RichText::new(format!("{}%", (config.audio_volume * 100.0).round() as u32))
                        .size(12.6)
                        .color(pal.accent)
                        .strong(),
                );
            });
        });
        ui.add_space(4.0);
        let mut vol_pct = (config.audio_volume * 100.0).round() as u32;
        let vol_resp = ui.add_sized(
            Vec2::new(ui.available_width(), 20.0),
            egui::Slider::new(&mut vol_pct, 0..=100)
                .show_value(false)
                .trailing_fill(true),
        );
        if vol_resp.changed() {
            config.audio_volume = (vol_pct as f32 / 100.0).clamp(0.0, 1.0);
            if config.audio_volume > 0.0 && config.audio_muted {
                config.audio_muted = false;
            }
        }
        if vol_resp.drag_stopped() {
            intents.push(UiIntent::SaveConfig);
        }

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Thiết bị phát Windows (WASAPI)")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_pill_button(ui, "Làm mới", pal.tile_bg, pal.text_secondary, 66.0, 24.0)
                    .clicked()
                {
                    intents.push(UiIntent::RefreshAudioDevices);
                }
            });
        });
        ui.add_space(6.0);
        let current_dev_label = config
            .audio_output_device
            .as_deref()
            .unwrap_or("Mặc định hệ thống");
        egui::ComboBox::from_id_salt("idock_audio_output_device")
            .width(ui.available_width())
            .selected_text(current_dev_label)
            .show_ui(ui, |ui| {
                let is_def = config.audio_output_device.is_none();
                if ui.selectable_label(is_def, "Mặc định hệ thống").clicked() {
                    config.audio_output_device = None;
                    intents.push(UiIntent::SaveConfig);
                }
                for dev in audio_devices {
                    let selected = config.audio_output_device.as_deref() == Some(dev.as_str());
                    if ui.selectable_label(selected, dev).clicked() {
                        config.audio_output_device = Some(dev.clone());
                        intents.push(UiIntent::SaveConfig);
                    }
                }
            });
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("GIAO DIỆN & HIỂN THỊ")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        // Theme segmented pill (iOS Dark Liquid Glass / iOS Light)
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Giao diện")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let light_bg = if config.ui_theme == UiThemeMode::Light {
                    pal.accent
                } else {
                    pal.tile_bg
                };
                let light_fg = if config.ui_theme == UiThemeMode::Light {
                    Color32::WHITE
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(ui, "Sáng", light_bg, light_fg, 66.0, 26.0).clicked() {
                    config.ui_theme = UiThemeMode::Light;
                    intents.push(UiIntent::SaveConfig);
                }

                let dark_bg = if config.ui_theme == UiThemeMode::Dark {
                    pal.accent
                } else {
                    pal.tile_bg
                };
                let dark_fg = if config.ui_theme == UiThemeMode::Dark {
                    Color32::WHITE
                } else {
                    pal.text_secondary
                };
                if ios_pill_button(ui, "Tối", dark_bg, dark_fg, 66.0, 26.0).clicked() {
                    config.ui_theme = UiThemeMode::Dark;
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Always on top iOS Switch
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Ghim iPhone luôn nổi trên cùng")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.default_always_on_top, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Clipboard sync iOS Switch
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Đồng bộ Clipboard Ctrl+C / V")
                    .size(13.8)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_switch(ui, &mut config.enable_clipboard_sync, pal).changed() {
                    intents.push(UiIntent::SaveConfig);
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        // Default iPhone Height Slider
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Chiều cao khung iPhone mặc định")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} px", config.default_phone_height as u32))
                        .size(12.8)
                        .color(pal.accent)
                        .strong(),
                );
            });
        });
        ui.add_space(4.0);
        if ui
            .add(
                egui::Slider::new(&mut config.default_phone_height, 560.0..=1100.0)
                    .step_by(10.0)
                    .show_value(false),
            )
            .drag_stopped()
        {
            intents.push(UiIntent::SaveConfig);
        }
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("ĐIỀU KHIỂN & HIỆU NĂNG")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.label(
            RichText::new("Hành động khi bấm Chuột phải")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (val, lbl) in [
                (RightClickAction::EdgeSwipeBack, "Quay lại"),
                (RightClickAction::Home, "Home"),
                (RightClickAction::None, "Tắt"),
            ] {
                let active = config.right_click_action == val;
                if ios_pill_button(
                    ui,
                    lbl,
                    if active { pal.accent } else { pal.tile_bg },
                    if active {
                        Color32::WHITE
                    } else {
                        pal.text_secondary
                    },
                    82.0,
                    28.0,
                )
                .clicked()
                {
                    config.right_click_action = val;
                    intents.push(UiIntent::SaveConfig);
                }
            }
        });

        ios_hairline(ui, pal, 0.0);

        ui.label(
            RichText::new("Chế độ luồng (Streaming Profile)")
                .size(13.5)
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for prof in [
                idock_core::StreamingProfile::Auto,
                idock_core::StreamingProfile::LowLatency,
                idock_core::StreamingProfile::Balanced,
                idock_core::StreamingProfile::HighQuality,
            ] {
                let active = config.streaming_profile == prof;
                if ios_pill_button(
                    ui,
                    prof.label_vi(),
                    if active { pal.accent } else { pal.tile_bg },
                    if active {
                        Color32::WHITE
                    } else {
                        pal.text_secondary
                    },
                    84.0,
                    26.0,
                )
                .clicked()
                {
                    config.streaming_profile = prof;
                    intents.push(UiIntent::SaveConfig);
                }
            }
        });
        ui.add_space(4.0);
        let plan = idock_core::resolve_effective_profile(
            config.streaming_profile,
            config.target_fps,
            idock_core::SessionMode::CoreDeviceWifi,
        );
        let note = plan.constraint_reason.unwrap_or_else(|| {
            format!(
                "Giới hạn đã xác minh: {} FPS · Pacing: {}",
                plan.effective_max_fps,
                if plan.prefer_mailbox_present {
                    "Mailbox (Độ trễ thấp)"
                } else {
                    "FIFO (Mượt chống xé hình)"
                }
            )
        });
        ui.label(RichText::new(note).size(11.1).color(pal.text_tertiary));

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Tốc độ khung hình")
                    .size(13.5)
                    .color(pal.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (fps, lbl) in [(30u32, "30 FPS"), (60u32, "60 FPS")] {
                    let active = config.target_fps == fps;
                    if ios_pill_button(
                        ui,
                        lbl,
                        if active { pal.accent } else { pal.tile_bg },
                        if active {
                            Color32::WHITE
                        } else {
                            pal.text_secondary
                        },
                        70.0,
                        26.0,
                    )
                    .clicked()
                    {
                        config.target_fps = fps;
                        intents.push(UiIntent::SaveConfig);
                    }
                }
            });
        });

        ios_hairline(ui, pal, 0.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Khôi phục cấu hình gốc")
                    .size(13.2)
                    .color(pal.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ios_pill_button(ui, "Đặt lại", pal.tile_bg, pal.red, 76.0, 26.0).clicked() {
                    intents.push(UiIntent::ResetConfig);
                }
            });
        });
    });

    ui.add_space(14.0);
    ui.label(
        RichText::new("GIỚI THIỆU")
            .size(11.5)
            .strong()
            .color(pal.text_tertiary),
    );
    ui.add_space(6.0);

    glass_card_full(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ứng dụng").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(concat!("iDock v", env!("CARGO_PKG_VERSION")))
                        .size(13.0)
                        .color(pal.text_secondary),
                );
            });
        });
        ios_hairline(ui, pal, 0.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tác giả").size(13.5).color(pal.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let resp = ui
                    .add(
                        egui::Label::new(
                            RichText::new("phohoccode")
                                .size(13.4)
                                .strong()
                                .color(pal.accent),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text("Mở GitHub của phohoccode");
                if resp.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/phohoccode/iDock",
                    ));
                }
            });
        });
        ios_hairline(ui, pal, 0.0);
        ios_split_row(
            ui,
            82.0,
            14.0,
            |ui| {
                ui.label(
                    RichText::new("Mã nguồn mở")
                        .size(13.5)
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new("github.com/phohoccode/iDock · MIT / Apache-2.0")
                        .size(11.6)
                        .color(pal.text_secondary),
                );
            },
            |ui| {
                ui.add_space(4.0);
                if ios_pill_button(ui, "GitHub", pal.tile_bg, pal.accent, 78.0, 26.0).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/phohoccode/iDock",
                    ));
                }
            },
        );
    });
}

/// Loads native Windows Segoe UI font (for Vietnamese glyphs) AND the bundled official
/// Lucide Icons v1.89 TTF font into a dedicated `"lucide"` FontFamily.
pub(crate) fn configure_vietnamese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Register official Lucide Icons font family (always embedded — zero external files)
    fonts.font_data.insert(
        "lucide_icons".to_owned(),
        Arc::new(FontData::from_static(lucide_icons::LUCIDE_FONT_BYTES)),
    );
    fonts
        .families
        .entry(FontFamily::Name("lucide".into()))
        .or_default()
        .insert(0, "lucide_icons".to_owned());

    let fonts_dir = idock_core::platform_paths::system_fonts_dir();
    let candidates = [
        fonts_dir.join("segoeui.ttf"),
        fonts_dir.join("arial.ttf"),
        fonts_dir.join("tahoma.ttf"),
        fonts_dir.join("DejaVuSans.ttf"),
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(&path) {
            fonts.font_data.insert(
                "vietnamese_ui".to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "vietnamese_ui".to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push("vietnamese_ui".to_owned());
            info!(
                "Loaded native Vietnamese UI font from {} + bundled Lucide Icons TTF",
                path.display()
            );
            break;
        }
    }
    ctx.set_fonts(fonts);
}
