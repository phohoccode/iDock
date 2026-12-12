mod clipboard;
mod hid_input;
mod offer;
mod rtp_loop;
mod rtp_session;
mod touch_worker;

pub use hid_input::CoreDeviceInputBackend;
pub use offer::{
    build_video_offer_for_mode, CoreDeviceNegotiatorMode, CoreDeviceNegotiatorPreference,
    NegotiatedStreamInfo, PIXEL_FORMAT_420F, PIXEL_FORMAT_420V, PIXEL_FORMAT_444F,
};
pub use rtp_session::{
    start_coredevice_mirror_over_tunnel, start_coredevice_mirror_over_tunnel_with_mode,
    start_coredevice_mirror_session, start_coredevice_mirror_session_with_mode,
    CoreDeviceMirrorSession,
};

use idock_core::{IdockError, Point, Result};
use std::time::Duration;
use tokio::sync::{watch, Mutex};

/// Bounded compressed HEVC queue budget (T03 / A02 / S02): max 16 complete AUs and 4 MiB total.
pub(super) const MAX_COMPRESSED_QUEUE_UNITS: usize = 16;
pub(super) const MAX_COMPRESSED_QUEUE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub(super) enum LiveTouchCmd {
    Down(Point),
    Move(Point),
    Up(Point),
}

pub(super) const HID_LOCK_TIMEOUT: Duration = Duration::from_millis(800);
pub(super) const HID_SINGLE_OP_TIMEOUT: Duration = Duration::from_millis(1200);
pub(super) const HID_STEP_OP_TIMEOUT: Duration = Duration::from_millis(700);
pub(super) const HID_MOD_LEFT_SHIFT: u64 = 0xE1;
pub(super) const HID_MOD_LEFT_GUI: u64 = 0xE3;
pub(super) const CLIPBOARD_RESTORE_IDLE_DELAY: Duration = Duration::from_millis(800);
pub(super) const CLIPBOARD_BACKUP_INLINE_THRESHOLD: i64 = 256 * 1024;
pub(super) const CLIPBOARD_BACKUP_TIMEOUT: Duration = Duration::from_millis(400);
pub(super) const UNICODE_PASTE_SETTLE_DELAY: Duration = Duration::from_millis(25);

pub(super) async fn run_hid_op<T, F>(
    stop_rx: &mut watch::Receiver<bool>,
    timeout: Duration,
    stage: &'static str,
    fut: F,
) -> Result<T>
where
    F: std::future::Future<Output = std::result::Result<T, idevice::IdeviceError>>,
{
    if *stop_rx.borrow() {
        return Err(IdockError::Input(format!(
            "CoreDevice HID {stage}: session closed"
        )));
    }
    tokio::select! {
        biased;
        changed = stop_rx.changed() => {
            if changed.is_err() || *stop_rx.borrow() {
                return Err(IdockError::Input(format!(
                    "CoreDevice HID {stage}: cancelled by transport switch"
                )));
            }
            // Spurious wake where value is still false -> shouldn't happen, fail fast
            Err(IdockError::Input(format!("CoreDevice HID {stage}: cancelled")))
        }
        res = tokio::time::timeout(timeout, fut) => {
            match res {
                Ok(Ok(v)) => Ok(v),
                Ok(Err(e)) => Err(IdockError::Input(format!("CoreDevice HID {stage}: {e}"))),
                Err(_) => Err(IdockError::Input(format!(
                    "CoreDevice HID {stage}: timed out after {}ms",
                    timeout.as_millis()
                ))),
            }
        }
    }
}

/// Acquires an async mutex with both timeout and teardown cancellation.
pub(super) async fn lock_hid<'a, T>(
    mutex: &'a Mutex<T>,
    stop_rx: &mut watch::Receiver<bool>,
    stage: &'static str,
) -> Result<tokio::sync::MutexGuard<'a, T>> {
    if *stop_rx.borrow() {
        return Err(IdockError::Input(format!(
            "CoreDevice HID {stage}: session closed"
        )));
    }
    tokio::select! {
        biased;
        changed = stop_rx.changed() => {
            if changed.is_err() || *stop_rx.borrow() {
                return Err(IdockError::Input(format!(
                    "CoreDevice HID {stage}: lock cancelled by transport switch"
                )));
            }
            Err(IdockError::Input(format!("CoreDevice HID {stage}: lock cancelled")))
        }
        res = tokio::time::timeout(HID_LOCK_TIMEOUT, mutex.lock()) => {
            res.map_err(|_| IdockError::Input(format!(
                "CoreDevice HID {stage}: lock timed out after {}ms",
                HID_LOCK_TIMEOUT.as_millis()
            )))
        }
    }
}

pub(super) async fn wait_until_stopped(stop_rx: &mut watch::Receiver<bool>) {
    loop {
        if *stop_rx.borrow_and_update() {
            return;
        }
        if stop_rx.changed().await.is_err() {
            return;
        }
    }
}
