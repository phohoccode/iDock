mod gpu;
pub mod hub;
pub mod icon;
mod input_dispatch;
mod ios_ui;
mod layout;
pub mod scheduler;
#[cfg(test)]
mod screenshot_gen;

use crate::gpu::GpuRenderer;
use crate::icon::create_winit_icon;
use crate::input_dispatch::{InputCommand, OrderedInputDispatcher};
use crate::layout::{ChassisHit, PhoneFrameLayout, PhoneOrientation};
use crate::scheduler::{FrameReadyNotifier, PresentModePolicy};
use chrono::Local;
use idock_core::config::RightClickAction;
use idock_core::{
    HardwareButton, IdockError, InputBackend, KeyAction, MediaId, Point, RenderOutcome, Result,
    ScreenSize, TelemetryTracker, VideoFrame, VietnameseInputMode,
};
use idock_input::DesktopClipboard;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId, WindowLevel};

pub use hub::{
    run_control_hub_app, HubBackendCallbacks, HubDeviceEntry, HubDoctorSummary, HubMirrorLaunch,
    HubMirrorRequest,
};

#[derive(Debug, Clone)]
pub struct MirrorWindowOptions {
    pub title: String,
    pub ios_logical_size: ScreenSize,
    pub right_click_action: RightClickAction,
    pub enable_clipboard_sync: bool,
    pub default_height: f64,
    pub always_on_top: bool,
    pub present_policy: PresentModePolicy,
}

impl Default for MirrorWindowOptions {
    fn default() -> Self {
        Self {
            title: "iDock Mirror".to_string(),
            ios_logical_size: ScreenSize::new(393, 852),
            right_click_action: RightClickAction::EdgeSwipeBack,
            enable_clipboard_sync: true,
            default_height: 840.0,
            always_on_top: false,
            present_policy: PresentModePolicy::LowLatencyMailbox,
        }
    }
}

/// Runs the standalone realistic frameless floating iPhone Pro GPU mirror window (used by CLI
/// `idock connect` and `idock demo`).
pub fn run_mirror_window(
    options: MirrorWindowOptions,
    frame_rx: watch::Receiver<Option<VideoFrame>>,
    shutdown_tx: watch::Sender<bool>,
    input: Arc<dyn InputBackend>,
    telemetry: TelemetryTracker,
    rt_handle: Handle,
) -> Result<()> {
    let event_loop = EventLoop::<()>::with_user_event()
        .build()
        .map_err(|e| IdockError::Window(e.to_string()))?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();
    let frame_notifier = FrameReadyNotifier::new();
    spawn_frame_wakeup(
        &rt_handle,
        frame_rx.clone(),
        shutdown_tx.subscribe(),
        frame_notifier.clone(),
        move || proxy.send_event(()).is_ok(),
    );

    let mut app = StandaloneMirrorApp {
        pending: Some(StandaloneMirrorPending {
            options,
            frame_rx,
            shutdown_tx,
            input,
            telemetry,
            rt_handle,
            frame_notifier,
        }),
        phone: None,
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| IdockError::Window(e.to_string()))?;

    if let Some(phone) = app.phone.take() {
        phone.shutdown();
    }
    Ok(())
}

pub(crate) fn spawn_frame_wakeup<F>(
    rt_handle: &Handle,
    mut wake_rx: watch::Receiver<Option<VideoFrame>>,
    mut wake_shutdown: watch::Receiver<bool>,
    notifier: FrameReadyNotifier,
    notify: F,
) where
    F: Fn() -> bool + Send + 'static,
{
    rt_handle.spawn(async move {
        loop {
            tokio::select! {
                res = wake_rx.changed() => {
                    if res.is_err() {
                        break;
                    }
                    // Coalesce burst wakes via lock-free pending bit (T05 / A02)
                    if notifier.mark_ready_and_should_wake() && !notify() {
                        break;
                    }
                }
                res = wake_shutdown.changed() => {
                    if res.is_err() || *wake_shutdown.borrow() {
                        break;
                    }
                }
            }
        }
    });
}

struct PressState {
    win_start: (f64, f64),
    ios_start: Point,
    started_at: Instant,
    last_move_sent: Instant,
    ctrl_held: bool,
    live_touch_active: bool,
}

/// Reusable Floating Transparent iPhone Pro Window (shared by standalone CLI mirror and
/// multi-window iDock Control Hub GUI).
pub(crate) struct PhoneWindow {
    pub(crate) options: MirrorWindowOptions,
    layout: PhoneFrameLayout,
    frame_rx: watch::Receiver<Option<VideoFrame>>,
    frame_notifier: FrameReadyNotifier,
    shutdown_tx: watch::Sender<bool>,
    input: Arc<dyn InputBackend>,
    input_dispatcher: OrderedInputDispatcher,
    pub(crate) telemetry: TelemetryTracker,
    window: Arc<Window>,
    gpu: GpuRenderer,
    last_frame: Option<VideoFrame>,
    last_uploaded_id: Option<MediaId>,
    pending_present_id: Option<MediaId>,
    pending_present_ingress: Option<Instant>,
    last_title_update: Instant,
    cursor_pos: (f64, f64),
    modifiers: ModifiersState,
    left_press: Option<PressState>,
    pub(crate) always_on_top: bool,
    pub(crate) orientation: PhoneOrientation,
    last_frame_landscape: bool,
    frame_portrait_size: ScreenSize,
    long_edge_logical: f64,
    hover_close: f32,
    hover_button: f32,
    pressed_button: f32,
}

impl PhoneWindow {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create(
        event_loop: &ActiveEventLoop,
        options: MirrorWindowOptions,
        frame_rx: watch::Receiver<Option<VideoFrame>>,
        shutdown_tx: watch::Sender<bool>,
        input: Arc<dyn InputBackend>,
        telemetry: TelemetryTracker,
        rt_handle: Handle,
        frame_notifier: FrameReadyNotifier,
    ) -> Result<Self> {
        let init_long = options.default_height.clamp(520.0, 1180.0);
        let orientation = PhoneOrientation::Portrait;
        let (init_w, init_h) = PhoneFrameLayout::window_size_for_orientation(
            options.ios_logical_size,
            init_long,
            orientation,
        );

        let mut attrs = WindowAttributes::default()
            .with_title(&options.title)
            .with_inner_size(LogicalSize::new(init_w, init_h))
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true)
            .with_window_level(if options.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            });
        if let Some(ic) = create_winit_icon() {
            attrs = attrs.with_window_icon(Some(ic));
        }

        let win = Arc::new(
            event_loop
                .create_window(attrs)
                .map_err(|e| IdockError::Window(format!("create phone window: {e}")))?,
        );
        // Enable OS-native IME (Windows Vietnamese Telex/VNI, CJK, etc.) alongside UniKey/EVKey.
        win.set_ime_allowed(true);
        let gpu = pollster::block_on(GpuRenderer::new(Arc::clone(&win), options.present_policy))?;
        telemetry.set_gpu_adapter(gpu.adapter_name());
        let refresh_hz = win
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .map(|mh| mh as f32 / 1000.0);
        telemetry.set_monitor_refresh_hz(refresh_hz);
        let input_dispatcher = OrderedInputDispatcher::spawn(
            &rt_handle,
            Arc::clone(&input),
            telemetry.clone(),
            shutdown_tx.subscribe(),
        );
        win.request_redraw();
        info!("Floating iPhone Pro chassis ready (drag bezel or Alt+drag to move, Ctrl+Shift+R rotate, Ctrl+ +/- resize, Ctrl+Shift+T always-on-top, Ctrl+Q close)");

        Ok(Self {
            always_on_top: options.always_on_top,
            orientation,
            last_frame_landscape: false,
            frame_portrait_size: ScreenSize::new(
                options
                    .ios_logical_size
                    .width
                    .min(options.ios_logical_size.height),
                options
                    .ios_logical_size
                    .width
                    .max(options.ios_logical_size.height),
            ),
            long_edge_logical: init_long,
            options,
            layout: PhoneFrameLayout::new(),
            frame_rx,
            frame_notifier,
            shutdown_tx,
            input,
            input_dispatcher,
            telemetry,
            window: win,
            gpu,
            last_frame: None,
            last_uploaded_id: None,
            pending_present_id: None,
            pending_present_ingress: None,
            last_title_update: Instant::now(),
            cursor_pos: (0.0, 0.0),
            modifiers: ModifiersState::empty(),
            left_press: None,
            hover_close: 0.0,
            hover_button: 0.0,
            pressed_button: 0.0,
        })
    }

    pub(crate) fn id(&self) -> WindowId {
        self.window.id()
    }

    pub(crate) fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub(crate) fn shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }

    pub(crate) fn press_hardware_button(&self, button: HardwareButton) {
        self.input_dispatcher
            .send(InputCommand::PressButton(button));
    }

    pub(crate) fn set_vietnamese_input_mode(&self, mode: VietnameseInputMode) {
        self.input.set_vietnamese_input_mode(mode);
    }

    pub(crate) fn toggle_always_on_top(&mut self) -> bool {
        self.always_on_top = !self.always_on_top;
        self.window.set_window_level(if self.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        });
        info!("Always-on-top: {}", self.always_on_top);
        self.always_on_top
    }

    pub(crate) fn set_orientation(&mut self, new_orient: PhoneOrientation) {
        if self.orientation == new_orient {
            return;
        }
        self.orientation = new_orient;
        let (w, h) = PhoneFrameLayout::window_size_for_orientation(
            self.frame_portrait_size,
            self.long_edge_logical,
            new_orient,
        );
        info!(
            "Phone orientation -> {} ({}x{})",
            new_orient.label_vi(),
            w,
            h
        );
        let _ = self.window.request_inner_size(LogicalSize::new(w, h));
        self.window.request_redraw();
    }

    pub(crate) fn rotate_next(&mut self) -> PhoneOrientation {
        let next = self.orientation.next_manual();
        self.set_orientation(next);
        next
    }

    pub(crate) fn apply_phone_scale(&mut self, delta_long: f64) {
        self.long_edge_logical = (self.long_edge_logical + delta_long).clamp(520.0, 1180.0);
        let (w, h) = PhoneFrameLayout::window_size_for_orientation(
            self.frame_portrait_size,
            self.long_edge_logical,
            self.orientation,
        );
        let _ = self.window.request_inner_size(LogicalSize::new(w, h));
    }

    pub(crate) fn save_screenshot(&self) -> Option<String> {
        let Some(frame) = &self.last_frame else {
            warn!("No frame available to save screenshot");
            return None;
        };
        let out_dir = idock_core::platform_paths::screenshots_dir();
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            warn!(
                "Failed to create screenshots directory {}: {e}",
                out_dir.display()
            );
            return None;
        }
        let out_path = out_dir.join(format!(
            "idock-screenshot-{}.png",
            Local::now().format("%Y%m%d-%H%M%S")
        ));
        let filename = out_path.display().to_string();
        let rgba_owned;
        let rgba_slice: &[u8] = match frame.format {
            idock_core::PixelFormat::Rgba8 => &frame.data,
            idock_core::PixelFormat::Nv12 => {
                rgba_owned = nv12_to_rgba8(&frame.data, frame.width, frame.height);
                &rgba_owned
            }
        };
        match image::save_buffer(
            &out_path,
            rgba_slice,
            frame.width,
            frame.height,
            image::ColorType::Rgba8,
        ) {
            Ok(()) => {
                info!("Saved screenshot to {filename}");
                Some(filename)
            }
            Err(e) => {
                warn!("Failed to save screenshot: {e}");
                None
            }
        }
    }

    fn window_to_ios(&self, wx: f64, wy: f64) -> Option<Point> {
        let sz = self.window.inner_size();
        self.layout.window_to_ios(
            wx,
            wy,
            sz.width,
            sz.height,
            self.options.ios_logical_size,
            self.orientation,
        )
    }

    fn window_to_ios_clamped(&self, wx: f64, wy: f64) -> Point {
        let sz = self.window.inner_size();
        self.layout.window_to_ios_clamped(
            wx,
            wy,
            sz.width,
            sz.height,
            self.options.ios_logical_size,
            self.orientation,
        )
    }

    fn hit_test(&self, wx: f64, wy: f64) -> ChassisHit {
        let sz = self.window.inner_size();
        self.layout
            .hit_test(wx, wy, sz.width, sz.height, self.orientation)
    }

    fn refresh_title(&mut self) {
        if self.last_title_update.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.last_title_update = Instant::now();
        let snap = self.telemetry.snapshot();
        self.window.set_title(&format!(
            "{} — {:.1} FPS | dec {:.1}ms | {}",
            self.options.title, snap.fps, snap.decode_ms, snap.active_video_backend
        ));
    }

    fn poll_latest_frame(&mut self) {
        // Clear pending wake bit BEFORE sampling the latest watch slot so concurrent
        // frame arrivals always re-arm a fresh wakeup (T05 zero-missed-wake invariant).
        self.frame_notifier.acknowledge_wake();
        let maybe_new = {
            let borrowed = self.frame_rx.borrow();
            borrowed.as_ref().and_then(|f| {
                let candidate_id = if f.meta.id.sequence != 0 {
                    f.meta.id
                } else {
                    MediaId::new(f.meta.id.epoch, f.frame_seq)
                };
                match self.last_uploaded_id {
                    // Reject stale epoch frames or already-uploaded frames (T01 / T02 / T05)
                    Some(prev) if candidate_id.epoch < prev.epoch => None,
                    Some(prev) if candidate_id == prev => None,
                    _ => Some((f.clone(), candidate_id)),
                }
            })
        };

        if let Some((frame, candidate_id)) = maybe_new {
            if let Some(prev) = self.last_uploaded_id {
                if candidate_id.epoch == prev.epoch && candidate_id.sequence > prev.sequence + 1 {
                    self.telemetry
                        .record_decoded_drop(candidate_id.sequence - prev.sequence - 1);
                }
            }
            self.last_uploaded_id = Some(candidate_id);
            let now = Instant::now();
            if let Some(decoded_at) = frame.meta.decoded_at {
                self.telemetry.record_queue_wait(
                    now.saturating_duration_since(decoded_at).as_secs_f32() * 1000.0,
                );
            }
            let frame_is_landscape = frame.width > frame.height;

            // Keep chassis aspect ratio locked 1:1 to exact cropped incoming video proportions
            // so AirPlay / CoreDevice frames fill the OLED cutout with zero stretching or margins.
            let short_px = frame.width.min(frame.height).max(2);
            let long_px = frame.width.max(frame.height).max(2);
            let cur_aspect = self.frame_portrait_size.width as f64
                / self.frame_portrait_size.height.max(1) as f64;
            let new_aspect = short_px as f64 / long_px as f64;
            let aspect_changed = (new_aspect - cur_aspect).abs() > 0.005;
            if aspect_changed {
                self.frame_portrait_size = ScreenSize::new(short_px, long_px);
            }

            let mut resized_for_orient = false;
            if frame_is_landscape != self.last_frame_landscape {
                self.last_frame_landscape = frame_is_landscape;
                if frame_is_landscape && !self.orientation.is_landscape() {
                    self.set_orientation(PhoneOrientation::LandscapeLeft);
                    resized_for_orient = true;
                } else if !frame_is_landscape && self.orientation.is_landscape() {
                    self.set_orientation(PhoneOrientation::Portrait);
                    resized_for_orient = true;
                }
            }
            if aspect_changed && !resized_for_orient {
                let (w, h) = PhoneFrameLayout::window_size_for_orientation(
                    self.frame_portrait_size,
                    self.long_edge_logical,
                    self.orientation,
                );
                info!(
                    "Auto-fitted floating iPhone chassis to video {}x{} -> window {}x{}",
                    frame.width, frame.height, w, h
                );
                let _ = self.window.request_inner_size(LogicalSize::new(w, h));
            }
            let upload_t0 = Instant::now();
            self.gpu.upload_frame(&frame);
            self.telemetry
                .record_gpu_upload(upload_t0.elapsed().as_secs_f32() * 1000.0);
            self.pending_present_id = Some(candidate_id);
            self.pending_present_ingress = frame.meta.ingress_at.or(frame.meta.decoded_at);
            self.last_frame = Some(frame);
        }
    }

    /// Handles a `WindowEvent` directed at this phone window.
    /// Returns `true` if the user requested closing this phone window.
    pub(crate) fn handle_event(&mut self, event: WindowEvent) -> bool {
        match event {
            WindowEvent::CloseRequested => {
                self.shutdown();
                return true;
            }
            WindowEvent::Resized(new_size) => {
                self.gpu.resize(new_size.width, new_size.height);
                self.window.request_redraw();
            }
            WindowEvent::Focused(false) => {
                // Release any active press when window loses focus so iPhone touch never sticks (T04)
                if let Some(press) = self.left_press.take() {
                    if press.live_touch_active {
                        let pt = self.window_to_ios_clamped(self.cursor_pos.0, self.cursor_pos.1);
                        self.input_dispatcher.send(InputCommand::TouchUp(pt));
                    }
                }
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x, position.y);

                let hit = self.hit_test(position.x, position.y);
                let new_hover_close = if hit == ChassisHit::CloseButton {
                    1.0
                } else {
                    0.0
                };
                let new_hover_button = match hit {
                    ChassisHit::VolumeUp => 1.0,
                    ChassisHit::VolumeDown => 2.0,
                    ChassisHit::PowerLock => 3.0,
                    ChassisHit::MuteSwitch => 4.0,
                    _ => 0.0,
                };
                let visual_changed = (new_hover_close - self.hover_close).abs() > 0.01
                    || (new_hover_button - self.hover_button).abs() > 0.01;
                self.hover_close = new_hover_close;
                self.hover_button = new_hover_button;

                let cursor = match hit {
                    ChassisHit::CloseButton
                    | ChassisHit::MuteSwitch
                    | ChassisHit::VolumeUp
                    | ChassisHit::VolumeDown
                    | ChassisHit::PowerLock => CursorIcon::Pointer,
                    ChassisHit::BezelDrag => CursorIcon::Grab,
                    _ => CursorIcon::Default,
                };
                self.window.set_cursor(cursor);
                if visual_changed {
                    self.window.request_redraw();
                }

                if let Some(press) = self.left_press.as_mut() {
                    if press.live_touch_active
                        && press.last_move_sent.elapsed() >= Duration::from_millis(8)
                    {
                        press.last_move_sent = Instant::now();
                        let pos = self.cursor_pos;
                        let ios_pt = self.window_to_ios_clamped(pos.0, pos.1);
                        self.input_dispatcher.send(InputCommand::TouchMove(ios_pt));
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    if self.modifiers.alt_key() {
                        let _ = self.window.drag_window();
                        return false;
                    }

                    match self.hit_test(self.cursor_pos.0, self.cursor_pos.1) {
                        ChassisHit::CloseButton => {
                            self.shutdown();
                            return true;
                        }
                        ChassisHit::MuteSwitch => {
                            self.pressed_button = 4.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::Mute);
                        }
                        ChassisHit::VolumeUp => {
                            self.pressed_button = 1.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::VolumeUp);
                        }
                        ChassisHit::VolumeDown => {
                            self.pressed_button = 2.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::VolumeDown);
                        }
                        ChassisHit::PowerLock => {
                            self.pressed_button = 3.0;
                            self.window.request_redraw();
                            self.press_hardware_button(HardwareButton::Lock);
                        }
                        ChassisHit::BezelDrag => {
                            let _ = self.window.drag_window();
                        }
                        ChassisHit::Screen(_, _) => {
                            if let Some(ios_pt) =
                                self.window_to_ios(self.cursor_pos.0, self.cursor_pos.1)
                            {
                                let ctrl_held = self.modifiers.control_key();
                                let live_touch_active =
                                    self.input.supports_live_touch() && !ctrl_held;

                                if live_touch_active {
                                    self.input_dispatcher.send(InputCommand::TouchDown(ios_pt));
                                }

                                self.left_press = Some(PressState {
                                    win_start: self.cursor_pos,
                                    ios_start: ios_pt,
                                    started_at: Instant::now(),
                                    last_move_sent: Instant::now(),
                                    ctrl_held,
                                    live_touch_active,
                                });
                            }
                        }
                        ChassisHit::Outside => {}
                    }
                }
                (MouseButton::Left, ElementState::Released) => {
                    if self.pressed_button != 0.0 {
                        self.pressed_button = 0.0;
                        self.window.request_redraw();
                    }
                    if let Some(press) = self.left_press.take() {
                        let end_pt =
                            self.window_to_ios_clamped(self.cursor_pos.0, self.cursor_pos.1);
                        let dx = self.cursor_pos.0 - press.win_start.0;
                        let dy = self.cursor_pos.1 - press.win_start.1;
                        let dist = (dx * dx + dy * dy).sqrt();
                        let elapsed_ms = press.started_at.elapsed().as_millis() as u64;
                        if press.live_touch_active {
                            self.input_dispatcher.send(InputCommand::TouchUp(end_pt));
                        } else if press.ctrl_held && dist >= 10.0 {
                            let scale = if dy < 0.0 {
                                (1.0 + (dist / 150.0)).min(2.5)
                            } else {
                                (1.0 - (dist / 220.0)).max(0.35)
                            };
                            self.input_dispatcher.send(InputCommand::Pinch {
                                center: press.ios_start,
                                scale,
                                velocity: 1.0,
                            });
                        } else if dist < 8.0 && elapsed_ms < 250 {
                            self.input_dispatcher
                                .send(InputCommand::Tap(press.ios_start));
                        } else {
                            self.input_dispatcher.send(InputCommand::Drag {
                                from: press.ios_start,
                                to: end_pt,
                                duration_ms: elapsed_ms.clamp(60, 1200),
                            });
                        }
                    }
                }
                (MouseButton::Right, ElementState::Pressed) => {
                    let h = self.options.ios_logical_size.height as f64;
                    match self.options.right_click_action {
                        RightClickAction::EdgeSwipeBack => {
                            self.input_dispatcher.send(InputCommand::Drag {
                                from: Point::new(4.0, h * 0.5),
                                to: Point::new(180.0, h * 0.5),
                                duration_ms: 140,
                            });
                        }
                        RightClickAction::Home => {
                            self.press_hardware_button(HardwareButton::Home);
                        }
                        RightClickAction::None => {}
                    }
                }
                (MouseButton::Middle, ElementState::Pressed) => {
                    self.press_hardware_button(HardwareButton::Home);
                }
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64 * 45.0, y as f64 * 75.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x, pos.y),
                };
                if let Some(center) = self.window_to_ios(self.cursor_pos.0, self.cursor_pos.1) {
                    if self.modifiers.control_key() {
                        let scale = if dy > 0.0 { 1.45 } else { 0.65 };
                        self.input_dispatcher.send(InputCommand::Pinch {
                            center,
                            scale,
                            velocity: 1.0,
                        });
                    } else {
                        let (ios_dx, ios_dy) = match self.orientation {
                            PhoneOrientation::Portrait => (dx, dy),
                            PhoneOrientation::LandscapeLeft => (-dy, dx),
                            PhoneOrientation::LandscapeRight => (dy, -dx),
                        };
                        let short_w = self
                            .options
                            .ios_logical_size
                            .width
                            .min(self.options.ios_logical_size.height)
                            as f64;
                        let long_h = self
                            .options
                            .ios_logical_size
                            .width
                            .max(self.options.ios_logical_size.height)
                            as f64;
                        let target = Point::new(
                            (center.x + ios_dx).clamp(5.0, short_w - 5.0),
                            (center.y + ios_dy).clamp(5.0, long_h - 5.0),
                        );
                        self.input_dispatcher.send(InputCommand::Drag {
                            from: center,
                            to: target,
                            duration_ms: 120,
                        });
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if !text.is_empty() && !text.chars().all(|c| c.is_control()) {
                    self.input_dispatcher.send(InputCommand::TypeText(text));
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let ctrl = self.modifiers.control_key();
                let shift = self.modifiers.shift_key();
                let alt = self.modifiers.alt_key();

                if ctrl && !shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("q") => {
                            self.shutdown();
                            return true;
                        }
                        Key::Character(c) if c == "=" || c == "+" => {
                            self.apply_phone_scale(70.0);
                            return false;
                        }
                        Key::Character(c) if c == "-" => {
                            self.apply_phone_scale(-70.0);
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("a") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::SelectAll));
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("x") => {
                            if self.options.enable_clipboard_sync {
                                self.input_dispatcher
                                    .send(InputCommand::ClipboardCutFromPhone);
                            } else {
                                self.input_dispatcher
                                    .send(InputCommand::KeyAction(KeyAction::Cut));
                            }
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("z") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Undo));
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("y") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Redo));
                            return false;
                        }
                        _ => {}
                    }
                }

                if ctrl && shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("r") => {
                            self.rotate_next();
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("t") => {
                            self.toggle_always_on_top();
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("h") => {
                            self.press_hardware_button(HardwareButton::Home);
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("a") => {
                            self.press_hardware_button(HardwareButton::AppSwitcher);
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("l") => {
                            self.press_hardware_button(HardwareButton::Lock);
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("s") => {
                            self.save_screenshot();
                            return false;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("z") => {
                            self.input_dispatcher
                                .send(InputCommand::KeyAction(KeyAction::Redo));
                            return false;
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            self.press_hardware_button(HardwareButton::VolumeUp);
                            return false;
                        }
                        Key::Named(NamedKey::ArrowDown) => {
                            self.press_hardware_button(HardwareButton::VolumeDown);
                            return false;
                        }
                        _ => {}
                    }
                }

                if ctrl && !shift && self.options.enable_clipboard_sync {
                    if let Key::Character(c) = &event.logical_key {
                        if c.eq_ignore_ascii_case("c") && self.input.supports_clipboard() {
                            self.input_dispatcher
                                .send(InputCommand::ClipboardCopyFromPhone);
                            return false;
                        } else if c.eq_ignore_ascii_case("v") {
                            if let Ok(text) = DesktopClipboard::get_text() {
                                self.input_dispatcher
                                    .send(InputCommand::ClipboardPasteToPhone(text));
                            }
                            return false;
                        }
                    }
                }

                match &event.logical_key {
                    Key::Named(NamedKey::Backspace) => {
                        self.input_dispatcher
                            .send(InputCommand::TypeText("\u{0008}".to_string()));
                    }
                    Key::Named(NamedKey::Enter) => {
                        self.input_dispatcher
                            .send(InputCommand::TypeText("\n".to_string()));
                    }
                    Key::Named(NamedKey::Tab) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::Tab));
                    }
                    Key::Named(NamedKey::Delete) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::Delete));
                    }
                    Key::Named(NamedKey::ArrowLeft) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::ArrowLeft));
                    }
                    Key::Named(NamedKey::ArrowRight) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::ArrowRight));
                    }
                    Key::Named(NamedKey::ArrowUp) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::ArrowUp));
                    }
                    Key::Named(NamedKey::ArrowDown) if !ctrl => {
                        self.input_dispatcher
                            .send(InputCommand::KeyAction(KeyAction::ArrowDown));
                    }
                    Key::Named(NamedKey::Escape) => {
                        self.press_hardware_button(HardwareButton::Home);
                    }
                    Key::Named(NamedKey::F3) => {
                        self.press_hardware_button(HardwareButton::AppSwitcher);
                    }
                    _ => {
                        if !ctrl && !alt {
                            if let Some(text) = &event.text {
                                let s = text.to_string();
                                if !s.is_empty() && !s.chars().all(|c| c.is_control()) {
                                    self.input_dispatcher.send(InputCommand::TypeText(s));
                                }
                            }
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.poll_latest_frame();
                self.refresh_title();

                let present_t0 = Instant::now();
                match self.gpu.render(
                    self.layout,
                    self.orientation,
                    self.hover_close,
                    self.hover_button,
                    self.pressed_button,
                    self.pending_present_id,
                    self.last_uploaded_id.is_some(),
                ) {
                    Ok(outcome) => {
                        let present_ms = present_t0.elapsed().as_secs_f32() * 1000.0;
                        if matches!(outcome, RenderOutcome::NewFrameSubmitted(_)) {
                            if let Some(ingress_at) = self.pending_present_ingress.take() {
                                self.telemetry
                                    .record_frame_age(ingress_at.elapsed().as_secs_f32() * 1000.0);
                            }
                            self.pending_present_id = None;
                        }
                        self.telemetry.record_render_outcome(outcome, present_ms);
                    }
                    Err(e) => {
                        warn!("GPU render warning: {e}");
                    }
                }
            }
            _ => {}
        }
        false
    }
}

struct StandaloneMirrorPending {
    options: MirrorWindowOptions,
    frame_rx: watch::Receiver<Option<VideoFrame>>,
    shutdown_tx: watch::Sender<bool>,
    input: Arc<dyn InputBackend>,
    telemetry: TelemetryTracker,
    rt_handle: Handle,
    frame_notifier: FrameReadyNotifier,
}

struct StandaloneMirrorApp {
    pending: Option<StandaloneMirrorPending>,
    phone: Option<PhoneWindow>,
}

impl ApplicationHandler<()> for StandaloneMirrorApp {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: ()) {
        if let Some(phone) = &self.phone {
            phone.request_redraw();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.phone.is_some() {
            return;
        }
        if let Some(p) = self.pending.take() {
            match PhoneWindow::create(
                event_loop,
                p.options,
                p.frame_rx,
                p.shutdown_tx,
                p.input,
                p.telemetry,
                p.rt_handle,
                p.frame_notifier,
            ) {
                Ok(phone) => self.phone = Some(phone),
                Err(e) => {
                    warn!("Failed creating floating iPhone window: {e}");
                    event_loop.exit();
                }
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
            if phone.id() == window_id && phone.handle_event(event) {
                event_loop.exit();
            }
        }
    }
}

pub(crate) fn wake_proxy<T: 'static>(proxy: &EventLoopProxy<T>, event: T) -> bool {
    proxy.send_event(event).is_ok()
}

fn nv12_to_rgba8(nv12: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let y_len = w * h;
    let mut out = vec![255u8; w * h * 4];
    if nv12.len() < y_len + (w * (h / 2)) {
        return out;
    }
    let uv_plane = &nv12[y_len..];
    for y in 0..h {
        let uv_row = (y / 2) * w;
        for x in 0..w {
            let y_val = nv12[y * w + x] as f32 / 255.0;
            let uv_idx = uv_row + (x & !1);
            let u = uv_plane[uv_idx] as f32 / 255.0 - 0.5;
            let v = uv_plane[uv_idx + 1] as f32 / 255.0 - 0.5;
            let r = (y_val + 1.5748 * v).clamp(0.0, 1.0);
            let g = (y_val - 0.187324 * u - 0.468124 * v).clamp(0.0, 1.0);
            let b = (y_val + 1.8556 * u).clamp(0.0, 1.0);
            let dst = (y * w + x) * 4;
            out[dst] = (r * 255.0).round() as u8;
            out[dst + 1] = (g * 255.0).round() as u8;
            out[dst + 2] = (b * 255.0).round() as u8;
            out[dst + 3] = 255;
        }
    }
    out
}
