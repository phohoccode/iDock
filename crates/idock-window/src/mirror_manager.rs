//! Dedicated-thread native floating `PhoneWindow` manager for hybrid GUI shells (e.g. Tauri v2).
//!
//! Runs all floating `wgpu` + `winit` mirror windows on a dedicated OS thread
//! (`with_any_thread(true)` on Windows) inside the exact same Rust process as the Control Hub.
//! This guarantees:
//! 1. Zero WebView2 / IPC overhead on the 60/90/120 FPS NV12 video & <5 ms HID input hot paths.
//! 2. Complete Win32 message-loop isolation so Hub animations, scrolling, or spinners can NEVER
//!    stall `PhoneWindow` frame pacing.
//! 3. Direct in-memory sharing of `Arc<dyn InputBackend>`, `watch::Receiver<Option<VideoFrame>>`,
//!    `TelemetryTracker`, `MultiDeviceResourceBudget`, `ClipboardLoopGuard`, and `LiveAudioController`.

use crate::layout::PhoneOrientation;
use crate::phone_window::PhoneWindow;
use crate::scheduler::FrameReadyNotifier;
use crate::{spawn_frame_wakeup, wake_proxy, HubMirrorLaunch};
use idock_core::{
    HardwareButton, IdockError, Result, SessionId, VietnameseInputMode, MAX_CONCURRENT_SESSIONS,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tracing::{info, warn};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

/// Asynchronous notifications emitted from the dedicated mirror window thread back to the Hub shell.
#[derive(Debug, Clone)]
pub enum MirrorWindowNotification {
    SessionOpened {
        session_id: SessionId,
        always_on_top: bool,
        is_landscape: bool,
        display_power_on: bool,
    },
    SessionOpenFailed {
        session_id: SessionId,
        error: String,
    },
    SessionClosed {
        session_id: SessionId,
    },
    SessionFocused {
        session_id: SessionId,
    },
    SessionWindowState {
        session_id: SessionId,
        always_on_top: bool,
        is_landscape: bool,
        display_power_on: bool,
    },
    FilesHovering {
        hovering: bool,
    },
    FilesDropped {
        physical_id: String,
        paths: Vec<PathBuf>,
    },
}

enum MirrorManagerEvent {
    OpenSession {
        launch: Box<HubMirrorLaunch>,
        reply: Option<oneshot::Sender<Result<()>>>,
    },
    PhoneFrameReady(SessionId),
    CloseSession {
        session_id: SessionId,
        reply: Option<oneshot::Sender<bool>>,
    },
    CloseAll {
        reply: Option<oneshot::Sender<usize>>,
    },
    FocusSession(SessionId),
    PressButton {
        session_id: SessionId,
        button: HardwareButton,
    },
    ToggleDisplayPower {
        session_id: SessionId,
        reply: oneshot::Sender<Option<bool>>,
    },
    ToggleAlwaysOnTop {
        session_id: SessionId,
        reply: oneshot::Sender<Option<bool>>,
    },
    RotateNext {
        session_id: SessionId,
        reply: oneshot::Sender<Option<PhoneOrientation>>,
    },
    ApplyScale {
        session_id: SessionId,
        delta: f64,
    },
    SaveScreenshot {
        session_id: SessionId,
        reply: oneshot::Sender<Option<String>>,
    },
    SetTargetFpsBudget {
        session_id: SessionId,
        target_fps: u32,
    },
    SetVietnameseInputMode {
        session_id: SessionId,
        mode: VietnameseInputMode,
    },
    FlushDrops,
    Shutdown,
}

struct ManagedPhone {
    session_id: SessionId,
    physical_id: String,
    window: PhoneWindow,
    last_reported_landscape: bool,
}

type NotificationSink = Arc<dyn Fn(MirrorWindowNotification) + Send + Sync>;

/// Thread-safe, cloneable handle to control the dedicated native `PhoneWindow` thread.
#[derive(Clone)]
pub struct PhoneWindowManagerHandle {
    proxy: EventLoopProxy<MirrorManagerEvent>,
}

impl PhoneWindowManagerHandle {
    /// Spawns the dedicated `winit` mirror window thread and returns a handle once ready.
    pub fn spawn(rt_handle: Handle, on_notify: NotificationSink) -> Result<Self> {
        let (tx, rx) =
            std::sync::mpsc::sync_channel::<Result<EventLoopProxy<MirrorManagerEvent>>>(1);
        std::thread::Builder::new()
            .name("idock-mirror-loop".into())
            .spawn(move || {
                let mut builder = EventLoop::<MirrorManagerEvent>::with_user_event();
                #[cfg(target_os = "windows")]
                {
                    use winit::platform::windows::EventLoopBuilderExtWindows;
                    builder.with_any_thread(true);
                }
                let event_loop = match builder.build() {
                    Ok(el) => el,
                    Err(e) => {
                        let _ = tx.send(Err(IdockError::Window(format!(
                            "Failed creating dedicated mirror EventLoop: {e}"
                        ))));
                        return;
                    }
                };
                event_loop.set_control_flow(ControlFlow::Wait);
                let proxy = event_loop.create_proxy();
                if tx.send(Ok(proxy.clone())).is_err() {
                    return;
                }

                let mut app = MirrorManagerApp {
                    rt_handle,
                    proxy,
                    on_notify,
                    phones: HashMap::new(),
                    pending_drops: Vec::new(),
                    pending_drop_phys: None,
                    last_drop_at: None,
                };
                if let Err(e) = event_loop.run_app(&mut app) {
                    warn!("Dedicated mirror EventLoop exited with error: {e}");
                }
                app.shutdown_all();
            })
            .map_err(|e| IdockError::Window(format!("Failed spawning mirror thread: {e}")))?;

        let proxy = rx.recv().map_err(|_| {
            IdockError::Window("Mirror thread exited before initialization".into())
        })??;
        Ok(Self { proxy })
    }

    pub fn open_session(&self, launch: HubMirrorLaunch) -> Result<()> {
        self.proxy
            .send_event(MirrorManagerEvent::OpenSession {
                launch: Box::new(launch),
                reply: None,
            })
            .map_err(|_| IdockError::Window("Mirror window manager is closed".into()))
    }

    /// Opens a floating mirror window on the dedicated OS thread and awaits actual
    /// `PhoneWindow::create` completion (so failures roll back cleanly before UI updates).
    pub async fn open_session_and_wait(&self, launch: HubMirrorLaunch) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.proxy
            .send_event(MirrorManagerEvent::OpenSession {
                launch: Box::new(launch),
                reply: Some(tx),
            })
            .map_err(|_| IdockError::Window("Mirror window manager is closed".into()))?;
        rx.await
            .map_err(|_| IdockError::Window("Mirror window thread stopped during open".into()))?
    }

    pub fn close_session(&self, session_id: SessionId) {
        let _ = self.proxy.send_event(MirrorManagerEvent::CloseSession {
            session_id,
            reply: None,
        });
    }

    /// Closes a specific session and waits until its `PhoneWindow` (`wgpu::Surface` + `winit::Window`)
    /// is completely dropped and `shutdown_tx` has fired.
    pub async fn close_session_and_wait(&self, session_id: SessionId) -> bool {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::CloseSession {
                session_id,
                reply: Some(tx),
            })
            .is_err()
        {
            return false;
        }
        rx.await.unwrap_or(false)
    }

    pub fn close_all(&self) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::CloseAll { reply: None });
    }

    /// Closes every active mirror window and awaits full teardown completion, returning how many
    /// windows were closed. Used as a race-free barrier before switching devices.
    pub async fn close_all_and_wait(&self) -> usize {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::CloseAll { reply: Some(tx) })
            .is_err()
        {
            return 0;
        }
        rx.await.unwrap_or(0)
    }

    pub fn focus_session(&self, session_id: SessionId) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::FocusSession(session_id));
    }

    pub fn press_button(&self, session_id: SessionId, button: HardwareButton) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::PressButton { session_id, button });
    }

    pub async fn toggle_display_power(&self, session_id: SessionId) -> Option<bool> {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::ToggleDisplayPower {
                session_id,
                reply: tx,
            })
            .is_err()
        {
            return None;
        }
        rx.await.ok().flatten()
    }

    pub async fn toggle_always_on_top(&self, session_id: SessionId) -> Option<bool> {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::ToggleAlwaysOnTop {
                session_id,
                reply: tx,
            })
            .is_err()
        {
            return None;
        }
        rx.await.ok().flatten()
    }

    pub async fn rotate_next(&self, session_id: SessionId) -> Option<PhoneOrientation> {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::RotateNext {
                session_id,
                reply: tx,
            })
            .is_err()
        {
            return None;
        }
        rx.await.ok().flatten()
    }

    pub fn apply_scale(&self, session_id: SessionId, delta: f64) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::ApplyScale { session_id, delta });
    }

    pub async fn save_screenshot(&self, session_id: SessionId) -> Option<String> {
        let (tx, rx) = oneshot::channel();
        if self
            .proxy
            .send_event(MirrorManagerEvent::SaveScreenshot {
                session_id,
                reply: tx,
            })
            .is_err()
        {
            return None;
        }
        rx.await.ok().flatten()
    }

    pub fn set_target_fps_budget(&self, session_id: SessionId, target_fps: u32) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::SetTargetFpsBudget {
                session_id,
                target_fps,
            });
    }

    pub fn set_vietnamese_input_mode(&self, session_id: SessionId, mode: VietnameseInputMode) {
        let _ = self
            .proxy
            .send_event(MirrorManagerEvent::SetVietnameseInputMode { session_id, mode });
    }

    pub fn shutdown(&self) {
        let _ = self.proxy.send_event(MirrorManagerEvent::Shutdown);
    }
}

struct MirrorManagerApp {
    rt_handle: Handle,
    proxy: EventLoopProxy<MirrorManagerEvent>,
    on_notify: NotificationSink,
    phones: HashMap<WindowId, ManagedPhone>,
    pending_drops: Vec<PathBuf>,
    pending_drop_phys: Option<String>,
    last_drop_at: Option<Instant>,
}

impl MirrorManagerApp {
    fn find_by_session_mut(&mut self, session_id: SessionId) -> Option<&mut ManagedPhone> {
        self.phones
            .values_mut()
            .find(|p| p.session_id == session_id)
    }

    fn close_by_session(&mut self, session_id: SessionId) -> bool {
        let wid = self
            .phones
            .iter()
            .find(|(_, p)| p.session_id == session_id)
            .map(|(w, _)| *w);
        if let Some(w) = wid {
            if let Some(mut managed) = self.phones.remove(&w) {
                managed.window.shutdown();
                drop(managed);
                (self.on_notify)(MirrorWindowNotification::SessionClosed { session_id });
                return true;
            }
        }
        false
    }

    fn shutdown_all(&mut self) -> usize {
        let drained: Vec<_> = self.phones.drain().map(|(_, p)| p).collect();
        let count = drained.len();
        for mut p in drained {
            let sid = p.session_id;
            p.window.shutdown();
            drop(p);
            (self.on_notify)(MirrorWindowNotification::SessionClosed { session_id: sid });
        }
        count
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
        if let Some(physical_id) = self.pending_drop_phys.take() {
            (self.on_notify)(MirrorWindowNotification::FilesDropped { physical_id, paths });
        }
    }
}

impl ApplicationHandler<MirrorManagerEvent> for MirrorManagerApp {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: MirrorManagerEvent) {
        match event {
            MirrorManagerEvent::OpenSession { launch, reply } => {
                // Enforce single-active-session invariant inside the dedicated render loop so
                // two `wgpu` swapchains never contend on the same OS thread.
                if MAX_CONCURRENT_SESSIONS <= 1 && !self.phones.is_empty() {
                    let closed = self.shutdown_all();
                    info!(
                        closed,
                        "Enforced MAX_CONCURRENT_SESSIONS=1 before opening new mirror window"
                    );
                }
                let mut launch = *launch;
                let sid = launch.session_id;
                let phys = launch.physical_id.clone();
                let shutdown_on_err = launch.shutdown_tx.clone();
                let proxy = self.proxy.clone();
                let frame_notifier = FrameReadyNotifier::new();
                spawn_frame_wakeup(
                    &self.rt_handle,
                    launch.frame_rx.clone(),
                    launch.shutdown_tx.subscribe(),
                    frame_notifier.clone(),
                    move || wake_proxy(&proxy, MirrorManagerEvent::PhoneFrameReady(sid)),
                );
                launch.options.session_id = sid;
                launch.options.udid = launch.udid.clone();
                launch.options.platform = launch.platform;
                launch.options.touch_space = launch.input.touch_coordinate_space();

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
                        let win_id = phone.id();
                        let always_on_top = phone.always_on_top;
                        let is_landscape = phone.orientation.is_landscape();
                        let display_power_on = phone.display_power_on;
                        info!(
                            "Dedicated mirror thread opened {} window (session={}, total={})",
                            launch.platform.label(),
                            sid,
                            self.phones.len() + 1
                        );
                        self.phones.insert(
                            win_id,
                            ManagedPhone {
                                session_id: sid,
                                physical_id: phys,
                                window: phone,
                                last_reported_landscape: is_landscape,
                            },
                        );
                        if let Some(tx) = reply {
                            let _ = tx.send(Ok(()));
                        }
                        (self.on_notify)(MirrorWindowNotification::SessionOpened {
                            session_id: sid,
                            always_on_top,
                            is_landscape,
                            display_power_on,
                        });
                    }
                    Err(e) => {
                        let _ = shutdown_on_err.send_replace(true);
                        warn!("Dedicated mirror thread failed creating PhoneWindow: {e}");
                        let err_msg = e.to_string();
                        if let Some(tx) = reply {
                            let _ = tx.send(Err(e));
                        }
                        (self.on_notify)(MirrorWindowNotification::SessionOpenFailed {
                            session_id: sid,
                            error: err_msg,
                        });
                    }
                }
            }
            MirrorManagerEvent::PhoneFrameReady(session_id) => {
                let state_update = if let Some(managed) = self.find_by_session_mut(session_id) {
                    // Present immediately on UserEvent instead of deferring to low-priority
                    // Windows WM_PAINT so 250-1000 Hz WM_MOUSEMOVE drags never starve frames.
                    managed.window.present_frame(false);
                    let cur_land = managed.window.orientation.is_landscape();
                    if cur_land != managed.last_reported_landscape {
                        managed.last_reported_landscape = cur_land;
                        Some((
                            managed.window.always_on_top,
                            cur_land,
                            managed.window.display_power_on,
                        ))
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some((always_on_top, is_landscape, display_power_on)) = state_update {
                    (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                        session_id,
                        always_on_top,
                        is_landscape,
                        display_power_on,
                    });
                }
            }
            MirrorManagerEvent::CloseSession { session_id, reply } => {
                let closed = self.close_by_session(session_id);
                if let Some(tx) = reply {
                    let _ = tx.send(closed);
                }
            }
            MirrorManagerEvent::CloseAll { reply } => {
                let closed = self.shutdown_all();
                if let Some(tx) = reply {
                    let _ = tx.send(closed);
                }
            }
            MirrorManagerEvent::FocusSession(session_id) => {
                if let Some(managed) = self.find_by_session_mut(session_id) {
                    managed.window.focus_window();
                }
            }
            MirrorManagerEvent::PressButton { session_id, button } => {
                if let Some(managed) = self.find_by_session_mut(session_id) {
                    managed.window.press_hardware_button(button);
                    if button == HardwareButton::ToggleDisplayPower {
                        let sid = managed.session_id;
                        let aot = managed.window.always_on_top;
                        let land = managed.window.orientation.is_landscape();
                        let pwr = managed.window.display_power_on;
                        (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                            session_id: sid,
                            always_on_top: aot,
                            is_landscape: land,
                            display_power_on: pwr,
                        });
                    }
                }
            }
            MirrorManagerEvent::ToggleDisplayPower { session_id, reply } => {
                let res = self.find_by_session_mut(session_id).map(|m| {
                    let on = m.window.toggle_display_power();
                    (
                        on,
                        m.window.always_on_top,
                        m.window.orientation.is_landscape(),
                    )
                });
                if let Some((on, aot, land)) = res {
                    (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                        session_id,
                        always_on_top: aot,
                        is_landscape: land,
                        display_power_on: on,
                    });
                }
                let _ = reply.send(res.map(|(on, _, _)| on));
            }
            MirrorManagerEvent::ToggleAlwaysOnTop { session_id, reply } => {
                let res = self.find_by_session_mut(session_id).map(|m| {
                    let on = m.window.toggle_always_on_top();
                    (
                        on,
                        m.window.orientation.is_landscape(),
                        m.window.display_power_on,
                    )
                });
                if let Some((on, land, pwr)) = res {
                    (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                        session_id,
                        always_on_top: on,
                        is_landscape: land,
                        display_power_on: pwr,
                    });
                }
                let _ = reply.send(res.map(|(on, _, _)| on));
            }
            MirrorManagerEvent::RotateNext { session_id, reply } => {
                let res = self.find_by_session_mut(session_id).map(|m| {
                    let orient = m.window.rotate_next();
                    m.last_reported_landscape = orient.is_landscape();
                    (orient, m.window.always_on_top, m.window.display_power_on)
                });
                if let Some((orient, aot, pwr)) = res {
                    (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                        session_id,
                        always_on_top: aot,
                        is_landscape: orient.is_landscape(),
                        display_power_on: pwr,
                    });
                }
                let _ = reply.send(res.map(|(orient, _, _)| orient));
            }
            MirrorManagerEvent::ApplyScale { session_id, delta } => {
                if let Some(managed) = self.find_by_session_mut(session_id) {
                    managed.window.apply_phone_scale(delta);
                }
            }
            MirrorManagerEvent::SaveScreenshot { session_id, reply } => {
                let saved = self
                    .find_by_session_mut(session_id)
                    .and_then(|m| m.window.save_screenshot());
                let _ = reply.send(saved);
            }
            MirrorManagerEvent::SetTargetFpsBudget {
                session_id,
                target_fps,
            } => {
                if let Some(managed) = self.find_by_session_mut(session_id) {
                    managed.window.set_target_fps_budget(target_fps);
                }
            }
            MirrorManagerEvent::SetVietnameseInputMode { session_id, mode } => {
                if let Some(managed) = self.find_by_session_mut(session_id) {
                    managed.window.set_vietnamese_input_mode(mode);
                }
            }
            MirrorManagerEvent::FlushDrops => {
                self.flush_pending_drops();
            }
            MirrorManagerEvent::Shutdown => {
                self.shutdown_all();
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(managed) = self.phones.get_mut(&window_id) else {
            return;
        };
        let sid = managed.session_id;
        let phys = managed.physical_id.clone();

        match &event {
            WindowEvent::HoveredFile(_) => {
                (self.on_notify)(MirrorWindowNotification::FilesHovering { hovering: true });
                return;
            }
            WindowEvent::HoveredFileCancelled => {
                (self.on_notify)(MirrorWindowNotification::FilesHovering { hovering: false });
                return;
            }
            WindowEvent::DroppedFile(path) => {
                (self.on_notify)(MirrorWindowNotification::FilesHovering { hovering: false });
                self.pending_drops.push(path.clone());
                self.pending_drop_phys = Some(phys);
                self.last_drop_at = Some(Instant::now());
                let flush_proxy = self.proxy.clone();
                self.rt_handle.spawn(async move {
                    tokio::time::sleep(Duration::from_millis(140)).await;
                    let _ = flush_proxy.send_event(MirrorManagerEvent::FlushDrops);
                });
                return;
            }
            _ => {}
        }

        let outcome = managed.window.handle_event(event);
        let cur_land = managed.window.orientation.is_landscape();
        let land_changed = cur_land != managed.last_reported_landscape;
        if land_changed {
            managed.last_reported_landscape = cur_land;
        }
        let state_snapshot = if land_changed {
            Some((
                managed.window.always_on_top,
                cur_land,
                managed.window.display_power_on,
            ))
        } else {
            None
        };

        if outcome.closed {
            if let Some(mut removed) = self.phones.remove(&window_id) {
                removed.window.shutdown();
            }
            (self.on_notify)(MirrorWindowNotification::SessionClosed { session_id: sid });
        } else {
            if let Some((always_on_top, is_landscape, display_power_on)) = state_snapshot {
                (self.on_notify)(MirrorWindowNotification::SessionWindowState {
                    session_id: sid,
                    always_on_top,
                    is_landscape,
                    display_power_on,
                });
            }
            if outcome.focused {
                (self.on_notify)(MirrorWindowNotification::SessionFocused { session_id: sid });
            }
        }
    }
}
