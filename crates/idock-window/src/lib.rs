mod gpu;
pub mod hub;
pub mod i18n;
pub mod icon;
mod input_dispatch;
mod ios_ui;
mod layout;
pub mod mirror_manager;
mod phone_window;
pub mod scheduler;
#[cfg(test)]
mod screenshot_gen;

use crate::phone_window::{PhoneWindow, StandaloneMirrorApp, StandaloneMirrorPending};
use crate::scheduler::{FrameReadyNotifier, PresentModePolicy};
use idock_core::config::RightClickAction;
use idock_core::{
    AvSyncTracker, ClipboardLoopGuard, DevicePlatform, IdockError, InputBackend, Result,
    ScreenSize, SessionId, StreamingProfile, TelemetryTracker, TouchCoordinateSpace, VideoFrame,
};
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio::sync::watch;
use winit::event_loop::{ControlFlow, EventLoop, EventLoopProxy};

pub use hub::{
    merge_devices_by_udid, open_file_with_default_app, open_folder_in_explorer, pick_files_dialog,
    pick_folder_dialog, read_cached_thumb, run_control_hub_app, thumbnail_batch_policy,
    write_cached_thumb, FileBridgeTransportMismatch, HubBackendCallbacks, HubDeviceEntry,
    HubDoctorSummary, HubMirrorLaunch, HubMirrorRequest, MergedDevice,
};
pub use layout::PhoneOrientation;
pub use mirror_manager::{MirrorWindowNotification, PhoneWindowManagerHandle};

#[derive(Debug, Clone)]
pub struct MirrorWindowOptions {
    pub session_id: SessionId,
    pub udid: String,
    pub platform: DevicePlatform,
    pub is_wifi: bool,
    pub touch_space: TouchCoordinateSpace,
    pub title: String,
    pub ios_logical_size: ScreenSize,
    pub right_click_action: RightClickAction,
    pub enable_clipboard_sync: bool,
    pub clipboard_guard: Option<ClipboardLoopGuard>,
    pub default_height: f64,
    pub always_on_top: bool,
    pub initial_display_power_on: bool,
    pub present_policy: PresentModePolicy,
    pub streaming_profile: StreamingProfile,
    pub av_sync: Option<AvSyncTracker>,
}

impl Default for MirrorWindowOptions {
    fn default() -> Self {
        Self {
            session_id: SessionId::next(),
            udid: String::new(),
            platform: DevicePlatform::Ios,
            is_wifi: false,
            touch_space: TouchCoordinateSpace::FixedPortraitSensor,
            title: "iDock Mirror".to_string(),
            ios_logical_size: ScreenSize::new(393, 852),
            right_click_action: RightClickAction::EdgeSwipeBack,
            enable_clipboard_sync: true,
            clipboard_guard: None,
            default_height: 840.0,
            always_on_top: false,
            initial_display_power_on: true,
            present_policy: PresentModePolicy::LowLatencyMailbox,
            streaming_profile: StreamingProfile::Balanced,
            av_sync: None,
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

    if let Some(mut phone) = app.phone.take() {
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

pub(crate) fn wake_proxy<T: 'static>(proxy: &EventLoopProxy<T>, event: T) -> bool {
    proxy.send_event(event).is_ok()
}
