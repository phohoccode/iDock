mod gpu;
pub mod hub;
pub mod icon;
mod ios_ui;
mod layout;
#[cfg(test)]
mod screenshot_gen;

use crate::gpu::GpuRenderer;
use crate::icon::create_winit_icon;
use crate::layout::{ChassisHit, PhoneFrameLayout, PhoneOrientation};
use chrono::Local;
use idock_core::config::RightClickAction;
use idock_core::{
    HardwareButton, IdockError, InputBackend, Point, Result, ScreenSize, TelemetryTracker,
    VideoFrame,
};
use idock_input::DesktopClipboard;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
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
    spawn_frame_wakeup(
        &rt_handle,
        frame_rx.clone(),
        shutdown_tx.subscribe(),
        move || proxy.send_event(()).is_ok(),
    );

    let mut app = StandaloneMirrorApp {
        pending: Some((options, frame_rx, shutdown_tx, input, telemetry, rt_handle)),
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
    notify: F,
) where
    F: Fn() -> bool + Send + 'static,
{
    rt_handle.spawn(async move {
        loop {
            tokio::select! {
                res = wake_rx.changed() => {
                    if res.is_err() || !notify() {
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
    shutdown_tx: watch::Sender<bool>,
    input: Arc<dyn InputBackend>,
    pub(crate) telemetry: TelemetryTracker,
    rt_handle: Handle,
    window: Arc<Window>,
    gpu: GpuRenderer,
    last_frame: Option<VideoFrame>,
    last_frame_seq: u64,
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
    pub(crate) fn create(
        event_loop: &ActiveEventLoop,
        options: MirrorWindowOptions,
        frame_rx: watch::Receiver<Option<VideoFrame>>,
        shutdown_tx: watch::Sender<bool>,
        input: Arc<dyn InputBackend>,
        telemetry: TelemetryTracker,
        rt_handle: Handle,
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
        let gpu = pollster::block_on(GpuRenderer::new(Arc::clone(&win)))?;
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
            shutdown_tx,
            input,
            telemetry,
            rt_handle,
            window: win,
            gpu,
            last_frame: None,
            last_frame_seq: 0,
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
        let input = Arc::clone(&self.input);
        self.rt_handle.spawn(async move {
            let _ = input.press_button(button).await;
        });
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
        let maybe_new = {
            let borrowed = self.frame_rx.borrow();
            borrowed.as_ref().and_then(|f| {
                if f.frame_seq != self.last_frame_seq {
                    Some(f.clone())
                } else {
                    None
                }
            })
        };

        if let Some(frame) = maybe_new {
            self.last_frame_seq = frame.frame_seq;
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
            self.gpu.upload_frame(&frame);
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
                        let input = Arc::clone(&self.input);
                        self.rt_handle.spawn(async move {
                            let _ = input.touch_move(ios_pt).await;
                        });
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
                                    let input = Arc::clone(&self.input);
                                    self.rt_handle.spawn(async move {
                                        if let Err(e) = input.touch_down(ios_pt).await {
                                            warn!("Input touch_down failed: {e}");
                                        }
                                    });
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
                        let input = Arc::clone(&self.input);

                        if press.live_touch_active {
                            self.rt_handle.spawn(async move {
                                if let Err(e) = input.touch_up(end_pt).await {
                                    warn!("Input touch_up failed: {e}");
                                }
                            });
                        } else if press.ctrl_held && dist >= 10.0 {
                            let scale = if dy < 0.0 {
                                (1.0 + (dist / 150.0)).min(2.5)
                            } else {
                                (1.0 - (dist / 220.0)).max(0.35)
                            };
                            self.rt_handle.spawn(async move {
                                if let Err(e) = input.pinch(press.ios_start, scale, 1.0).await {
                                    warn!("Input pinch failed: {e}");
                                }
                            });
                        } else if dist < 8.0 && elapsed_ms < 250 {
                            self.rt_handle.spawn(async move {
                                if let Err(e) = input.tap(press.ios_start).await {
                                    warn!("Input tap failed: {e}");
                                }
                            });
                        } else {
                            self.rt_handle.spawn(async move {
                                if let Err(e) = input
                                    .drag(press.ios_start, end_pt, elapsed_ms.clamp(60, 1200))
                                    .await
                                {
                                    warn!("Input drag failed: {e}");
                                }
                            });
                        }
                    }
                }
                (MouseButton::Right, ElementState::Pressed) => {
                    let input = Arc::clone(&self.input);
                    let h = self.options.ios_logical_size.height as f64;
                    match self.options.right_click_action {
                        RightClickAction::EdgeSwipeBack => {
                            self.rt_handle.spawn(async move {
                                let _ = input
                                    .drag(Point::new(4.0, h * 0.5), Point::new(180.0, h * 0.5), 140)
                                    .await;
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
                    let input = Arc::clone(&self.input);
                    if self.modifiers.control_key() {
                        let scale = if dy > 0.0 { 1.45 } else { 0.65 };
                        self.rt_handle.spawn(async move {
                            let _ = input.pinch(center, scale, 1.0).await;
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
                        self.rt_handle.spawn(async move {
                            let _ = input.drag(center, target, 120).await;
                        });
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let ctrl = self.modifiers.control_key();
                let shift = self.modifiers.shift_key();
                let input = Arc::clone(&self.input);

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
                        if c.eq_ignore_ascii_case("c") && input.supports_clipboard() {
                            self.rt_handle.spawn(async move {
                                if let Ok(text) = input.get_clipboard().await {
                                    if !text.is_empty() {
                                        let _ = DesktopClipboard::set_text(&text);
                                        info!(
                                            "Synced clipboard iPhone -> PC ({} chars)",
                                            text.len()
                                        );
                                    }
                                }
                            });
                            return false;
                        } else if c.eq_ignore_ascii_case("v") {
                            if let Ok(text) = DesktopClipboard::get_text() {
                                self.rt_handle.spawn(async move {
                                    if input.supports_clipboard() {
                                        let _ = input.set_clipboard(&text).await;
                                    }
                                    let _ = input.type_text(&text).await;
                                    info!("Pasted clipboard PC -> iPhone ({} chars)", text.len());
                                });
                            }
                            return false;
                        }
                    }
                }

                match &event.logical_key {
                    Key::Named(NamedKey::Backspace) => {
                        self.rt_handle.spawn(async move {
                            let _ = input.type_text("\u{0008}").await;
                        });
                    }
                    Key::Named(NamedKey::Enter) => {
                        self.rt_handle.spawn(async move {
                            let _ = input.type_text("\n").await;
                        });
                    }
                    Key::Named(NamedKey::Escape) => {
                        self.press_hardware_button(HardwareButton::Home);
                    }
                    Key::Named(NamedKey::F3) => {
                        self.press_hardware_button(HardwareButton::AppSwitcher);
                    }
                    _ => {
                        if !ctrl {
                            if let Some(text) = &event.text {
                                let s = text.to_string();
                                if !s.is_empty() && !s.chars().all(|c| c.is_control()) {
                                    self.rt_handle.spawn(async move {
                                        let _ = input.type_text(&s).await;
                                    });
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
                ) {
                    Ok(()) => {
                        self.telemetry
                            .record_present(present_t0.elapsed().as_secs_f32() * 1000.0);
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

struct StandaloneMirrorApp {
    pending: Option<(
        MirrorWindowOptions,
        watch::Receiver<Option<VideoFrame>>,
        watch::Sender<bool>,
        Arc<dyn InputBackend>,
        TelemetryTracker,
        Handle,
    )>,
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
        if let Some((options, frame_rx, shutdown_tx, input, telemetry, rt_handle)) =
            self.pending.take()
        {
            match PhoneWindow::create(
                event_loop,
                options,
                frame_rx,
                shutdown_tx,
                input,
                telemetry,
                rt_handle,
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
