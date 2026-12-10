mod gpu;
mod layout;

use crate::gpu::GpuRenderer;
use crate::layout::{ChassisHit, PhoneFrameLayout};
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
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Window, WindowAttributes, WindowId, WindowLevel};

pub struct MirrorWindowOptions {
    pub title: String,
    pub ios_logical_size: ScreenSize,
    pub right_click_action: RightClickAction,
    pub enable_clipboard_sync: bool,
}

impl Default for MirrorWindowOptions {
    fn default() -> Self {
        Self {
            title: "iDock Mirror".to_string(),
            ios_logical_size: ScreenSize::new(393, 852),
            right_click_action: RightClickAction::EdgeSwipeBack,
            enable_clipboard_sync: true,
        }
    }
}

/// Runs the realistic frameless floating iPhone Pro GPU mirror window on the current thread.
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

    // Push-driven redraw wakeup: wake the window the instant a new decoded video frame arrives
    // instead of spinning the CPU/GPU at 1000Hz in `ControlFlow::Poll`.
    let proxy = event_loop.create_proxy();
    let mut wake_rx = frame_rx.clone();
    let mut wake_shutdown = shutdown_tx.subscribe();
    rt_handle.spawn(async move {
        loop {
            tokio::select! {
                res = wake_rx.changed() => {
                    if res.is_err() {
                        break;
                    }
                    if proxy.send_event(()).is_err() {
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

    let mut app = MirrorApp {
        options,
        layout: PhoneFrameLayout::new(),
        frame_rx,
        shutdown_tx,
        input,
        telemetry,
        rt_handle,
        window: None,
        gpu: None,
        last_frame: None,
        last_frame_seq: 0,
        last_title_update: Instant::now(),
        cursor_pos: (0.0, 0.0),
        modifiers: ModifiersState::empty(),
        left_press: None,
        always_on_top: false,
        window_height_logical: 860.0,
        hover_close: 0.0,
        hover_button: 0.0,
        pressed_button: 0.0,
    };

    event_loop
        .run_app(&mut app)
        .map_err(|e| IdockError::Window(e.to_string()))?;

    let _ = app.shutdown_tx.send(true);
    Ok(())
}

struct PressState {
    win_start: (f64, f64),
    ios_start: Point,
    started_at: Instant,
    last_move_sent: Instant,
    ctrl_held: bool,
    live_touch_active: bool,
}

struct MirrorApp {
    options: MirrorWindowOptions,
    layout: PhoneFrameLayout,
    frame_rx: watch::Receiver<Option<VideoFrame>>,
    shutdown_tx: watch::Sender<bool>,
    input: Arc<dyn InputBackend>,
    telemetry: TelemetryTracker,
    rt_handle: Handle,
    window: Option<Arc<Window>>,
    gpu: Option<GpuRenderer>,
    last_frame: Option<VideoFrame>,
    last_frame_seq: u64,
    last_title_update: Instant,
    cursor_pos: (f64, f64),
    modifiers: ModifiersState,
    left_press: Option<PressState>,
    always_on_top: bool,
    window_height_logical: f64,
    hover_close: f32,
    hover_button: f32,
    pressed_button: f32,
}

impl MirrorApp {
    fn window_to_ios(&self, wx: f64, wy: f64) -> Option<Point> {
        let win = self.window.as_ref()?;
        let sz = win.inner_size();
        self.layout
            .window_to_ios(wx, wy, sz.width, sz.height, self.options.ios_logical_size)
    }

    fn window_to_ios_clamped(&self, wx: f64, wy: f64) -> Option<Point> {
        let win = self.window.as_ref()?;
        let sz = win.inner_size();
        Some(self.layout.window_to_ios_clamped(
            wx,
            wy,
            sz.width,
            sz.height,
            self.options.ios_logical_size,
        ))
    }

    fn hit_test(&self, wx: f64, wy: f64) -> ChassisHit {
        let Some(win) = &self.window else {
            return ChassisHit::Outside;
        };
        let sz = win.inner_size();
        self.layout.hit_test(wx, wy, sz.width, sz.height)
    }

    fn apply_phone_scale(&mut self, delta_height: f64) {
        self.window_height_logical = (self.window_height_logical + delta_height).clamp(520.0, 1180.0);
        if let Some(win) = &self.window {
            let aspect = PhoneFrameLayout::ideal_window_aspect(
                self.options.ios_logical_size.width,
                self.options.ios_logical_size.height,
            );
            let w = (self.window_height_logical * aspect).round();
            let _ = win.request_inner_size(LogicalSize::new(w, self.window_height_logical));
        }
    }

    fn save_screenshot(&self) {
        let Some(frame) = &self.last_frame else {
            warn!("No frame available to save screenshot");
            return;
        };
        let filename = format!(
            "idock-screenshot-{}.png",
            Local::now().format("%Y%m%d-%H%M%S")
        );
        let rgba_owned;
        let rgba_slice: &[u8] = match frame.format {
            idock_core::PixelFormat::Rgba8 => &frame.data,
            idock_core::PixelFormat::Nv12 => {
                rgba_owned = nv12_to_rgba8(&frame.data, frame.width, frame.height);
                &rgba_owned
            }
        };
        match image::save_buffer(
            &filename,
            rgba_slice,
            frame.width,
            frame.height,
            image::ColorType::Rgba8,
        ) {
            Ok(()) => info!("Saved screenshot to {filename}"),
            Err(e) => warn!("Failed to save screenshot: {e}"),
        }
    }

    fn refresh_title(&mut self) {
        if self.last_title_update.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.last_title_update = Instant::now();
        if let Some(win) = &self.window {
            let snap = self.telemetry.snapshot();
            win.set_title(&format!(
                "{} — {:.1} FPS | dec {:.1}ms | {}",
                self.options.title, snap.fps, snap.decode_ms, snap.active_video_backend
            ));
        }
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
            if let Some(gpu) = &mut self.gpu {
                gpu.upload_frame(&frame);
            }
            self.last_frame = Some(frame);
        }
    }
}

impl ApplicationHandler<()> for MirrorApp {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: ()) {
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let aspect = PhoneFrameLayout::ideal_window_aspect(
            self.options.ios_logical_size.width,
            self.options.ios_logical_size.height,
        );
        let init_h = self.window_height_logical;
        let init_w = (init_h * aspect).round();

        let attrs = WindowAttributes::default()
            .with_title(&self.options.title)
            .with_inner_size(LogicalSize::new(init_w, init_h))
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(true);

        match event_loop.create_window(attrs) {
            Ok(win) => {
                let win = Arc::new(win);
                match pollster::block_on(GpuRenderer::new(Arc::clone(&win))) {
                    Ok(gpu) => {
                        info!("Floating iPhone Pro chassis ready (drag bezel or Alt+drag to move, Ctrl+ +/- to resize, Ctrl+Shift+T always-on-top, Ctrl+Q to close)");
                        win.request_redraw();
                        self.gpu = Some(gpu);
                        self.window = Some(win);
                    }
                    Err(e) => {
                        warn!("Failed initializing GPU renderer: {e}");
                        event_loop.exit();
                    }
                }
            }
            Err(e) => {
                warn!("Failed creating native window: {e}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                let _ = self.shutdown_tx.send(true);
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(new_size.width, new_size.height);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.modifiers = mods.state();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x, position.y);

                // Update hover highlights & cursor icon for chassis buttons / bezel
                let hit = self.hit_test(position.x, position.y);
                let new_hover_close = if hit == ChassisHit::CloseButton { 1.0 } else { 0.0 };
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
                if let Some(win) = &self.window {
                    let cursor = match hit {
                        ChassisHit::CloseButton
                        | ChassisHit::MuteSwitch
                        | ChassisHit::VolumeUp
                        | ChassisHit::VolumeDown
                        | ChassisHit::PowerLock => CursorIcon::Pointer,
                        ChassisHit::BezelDrag => CursorIcon::Grab,
                        _ => CursorIcon::Default,
                    };
                    win.set_cursor(cursor);
                    if visual_changed {
                        win.request_redraw();
                    }
                }

                if let Some(press) = self.left_press.as_mut() {
                    if press.live_touch_active
                        && press.last_move_sent.elapsed() >= Duration::from_millis(8)
                    {
                        press.last_move_sent = Instant::now();
                        let pos = self.cursor_pos;
                        if let Some(ios_pt) = self.window_to_ios_clamped(pos.0, pos.1) {
                            let input = Arc::clone(&self.input);
                            self.rt_handle.spawn(async move {
                                let _ = input.touch_move(ios_pt).await;
                            });
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => {
                    // Alt + Left Drag anywhere moves the floating iPhone window smoothly
                    if self.modifiers.alt_key() {
                        if let Some(win) = &self.window {
                            let _ = win.drag_window();
                        }
                        return;
                    }

                    match self.hit_test(self.cursor_pos.0, self.cursor_pos.1) {
                        ChassisHit::CloseButton => {
                            let _ = self.shutdown_tx.send(true);
                            event_loop.exit();
                        }
                        ChassisHit::MuteSwitch => {
                            self.pressed_button = 4.0;
                            if let Some(win) = &self.window {
                                win.request_redraw();
                            }
                            let input = Arc::clone(&self.input);
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::Mute).await;
                            });
                        }
                        ChassisHit::VolumeUp => {
                            self.pressed_button = 1.0;
                            if let Some(win) = &self.window {
                                win.request_redraw();
                            }
                            let input = Arc::clone(&self.input);
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::VolumeUp).await;
                            });
                        }
                        ChassisHit::VolumeDown => {
                            self.pressed_button = 2.0;
                            if let Some(win) = &self.window {
                                win.request_redraw();
                            }
                            let input = Arc::clone(&self.input);
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::VolumeDown).await;
                            });
                        }
                        ChassisHit::PowerLock => {
                            self.pressed_button = 3.0;
                            if let Some(win) = &self.window {
                                win.request_redraw();
                            }
                            let input = Arc::clone(&self.input);
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::Lock).await;
                            });
                        }
                        ChassisHit::BezelDrag => {
                            if let Some(win) = &self.window {
                                let _ = win.drag_window();
                            }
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
                        if let Some(win) = &self.window {
                            win.request_redraw();
                        }
                    }
                    if let Some(press) = self.left_press.take() {
                        let end_pt = self
                            .window_to_ios_clamped(self.cursor_pos.0, self.cursor_pos.1)
                            .unwrap_or(press.ios_start);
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
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::Home).await;
                            });
                        }
                        RightClickAction::None => {}
                    }
                }
                (MouseButton::Middle, ElementState::Pressed) => {
                    let input = Arc::clone(&self.input);
                    self.rt_handle.spawn(async move {
                        let _ = input.press_button(HardwareButton::Home).await;
                    });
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
                        let target = Point::new(
                            (center.x + dx)
                                .clamp(5.0, self.options.ios_logical_size.width as f64 - 5.0),
                            (center.y + dy)
                                .clamp(5.0, self.options.ios_logical_size.height as f64 - 5.0),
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

                // Window management shortcuts (Ctrl+Q close, Ctrl+ +/- resize, Ctrl+Shift+T always-on-top)
                if ctrl && !shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("q") => {
                            let _ = self.shutdown_tx.send(true);
                            event_loop.exit();
                            return;
                        }
                        Key::Character(c) if c == "=" || c == "+" => {
                            self.apply_phone_scale(70.0);
                            return;
                        }
                        Key::Character(c) if c == "-" => {
                            self.apply_phone_scale(-70.0);
                            return;
                        }
                        _ => {}
                    }
                }

                // Desktop iOS Shortcuts
                if ctrl && shift {
                    match &event.logical_key {
                        Key::Character(c) if c.eq_ignore_ascii_case("t") => {
                            self.always_on_top = !self.always_on_top;
                            if let Some(win) = &self.window {
                                win.set_window_level(if self.always_on_top {
                                    WindowLevel::AlwaysOnTop
                                } else {
                                    WindowLevel::Normal
                                });
                                info!("Always-on-top: {}", self.always_on_top);
                            }
                            return;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("h") => {
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::Home).await;
                            });
                            return;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("a") => {
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::AppSwitcher).await;
                            });
                            return;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("l") => {
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::Lock).await;
                            });
                            return;
                        }
                        Key::Character(c) if c.eq_ignore_ascii_case("s") => {
                            self.save_screenshot();
                            return;
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::VolumeUp).await;
                            });
                            return;
                        }
                        Key::Named(NamedKey::ArrowDown) => {
                            self.rt_handle.spawn(async move {
                                let _ = input.press_button(HardwareButton::VolumeDown).await;
                            });
                            return;
                        }
                        _ => {}
                    }
                }

                // Clipboard Sync (Ctrl+C pulls iPhone -> PC; Ctrl+V pushes PC -> iPhone & types)
                if ctrl && !shift && self.options.enable_clipboard_sync {
                    if let Key::Character(c) = &event.logical_key {
                        if c.eq_ignore_ascii_case("c") {
                            self.rt_handle.spawn(async move {
                                if let Ok(text) = input.get_clipboard().await {
                                    let _ = DesktopClipboard::set_text(&text);
                                    info!("Synced clipboard iPhone -> PC ({} chars)", text.len());
                                }
                            });
                            return;
                        } else if c.eq_ignore_ascii_case("v") {
                            if let Ok(text) = DesktopClipboard::get_text() {
                                self.rt_handle.spawn(async move {
                                    let _ = input.set_clipboard(&text).await;
                                    let _ = input.type_text(&text).await;
                                    info!("Pasted clipboard PC -> iPhone ({} chars)", text.len());
                                });
                            }
                            return;
                        }
                    }
                }

                // Special navigation keys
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
                        self.rt_handle.spawn(async move {
                            let _ = input.press_button(HardwareButton::Home).await;
                        });
                    }
                    Key::Named(NamedKey::F3) => {
                        self.rt_handle.spawn(async move {
                            let _ = input.press_button(HardwareButton::AppSwitcher).await;
                        });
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

                if let Some(gpu) = &mut self.gpu {
                    if let Err(e) = gpu.render(
                        self.layout,
                        self.hover_close,
                        self.hover_button,
                        self.pressed_button,
                    ) {
                        warn!("GPU render warning: {e}");
                    }
                }
            }
            _ => {}
        }
    }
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
