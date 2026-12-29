//! Low-latency `InputBackend` over the `scrcpy-server v3.2` control socket.
//!
//! Safety invariants:
//! - Atomic video dimensions (`AtomicU64` packing `(w << 32) | h`) updated whenever a decoded
//!   video frame rotates, avoiding touch-vs-orientation race conditions.
//! - Swappable underlying control sender so Phase 3 auto-reconnect seamlessly rebinds without
//!   closing the `PhoneWindow`.
//! - Vietnamese Unicode typing uses `SET_CLIPBOARD(paste=true)` with `ClipboardLoopGuard` so
//!   diacritics work 100% accurately across Gboard / Samsung / Laban Key without clipboard echo.

use crate::scrcpy_proto::{
    encode_back_or_screen_on, encode_expand_notification_panel, encode_get_clipboard,
    encode_inject_keycode, encode_inject_scroll_event, encode_inject_text,
    encode_inject_touch_event, encode_rotate_device, encode_set_clipboard,
    encode_set_display_power, ACTION_DOWN, ACTION_MOVE, ACTION_UP, AKEYCODE_A, AKEYCODE_APP_SWITCH,
    AKEYCODE_C, AKEYCODE_DEL, AKEYCODE_DPAD_DOWN, AKEYCODE_DPAD_LEFT, AKEYCODE_DPAD_RIGHT,
    AKEYCODE_DPAD_UP, AKEYCODE_ENTER, AKEYCODE_FORWARD_DEL, AKEYCODE_HOME, AKEYCODE_MOVE_END,
    AKEYCODE_MOVE_HOME, AKEYCODE_PAGE_DOWN, AKEYCODE_PAGE_UP, AKEYCODE_POWER, AKEYCODE_TAB,
    AKEYCODE_V, AKEYCODE_VOLUME_DOWN, AKEYCODE_VOLUME_MUTE, AKEYCODE_VOLUME_UP, AKEYCODE_X,
    AKEYCODE_Z, AMETA_CTRL_LEFT_ON, AMETA_CTRL_ON, AMETA_SHIFT_LEFT_ON, AMETA_SHIFT_ON,
    COPY_KEY_COPY, COPY_KEY_CUT, COPY_KEY_NONE,
};
use async_trait::async_trait;
use idock_core::{
    ClipboardLoopGuard, HardwareButton, IdockError, InputBackend, KeyAction, Point, Result,
    ScreenSize, SessionId, TouchCoordinateSpace,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::{mpsc, Notify};

const PRIMARY_POINTER_ID: i64 = 1;
const PINCH_POINTER_A: i64 = 101;
const PINCH_POINTER_B: i64 = 102;

#[inline]
fn pack_size(sz: ScreenSize) -> u64 {
    ((sz.width.max(1) as u64) << 32) | (sz.height.max(1) as u64)
}

#[inline]
fn unpack_size(packed: u64) -> (u16, u16) {
    let w = ((packed >> 32) as u32).clamp(1, u16::MAX as u32) as u16;
    let h = ((packed & 0xFFFF_FFFF) as u32).clamp(1, u16::MAX as u32) as u16;
    (w, h)
}

/// Pluggable Android `scrcpy-server v3.2` input backend supporting swappable control transport,
/// atomic video-size synchronization, 2-finger pinch, native scroll, Vietnamese Unicode input,
/// and loop-guarded 2-way clipboard sync.
pub struct AndroidScrcpyInputBackend {
    session_id: SessionId,
    ctrl_tx: RwLock<Option<mpsc::Sender<Vec<u8>>>>,
    video_size_packed: AtomicU64,
    clip_seq: AtomicU64,
    last_device_clipboard: Arc<Mutex<String>>,
    clipboard_notify: Arc<Notify>,
    clipboard_guard: Option<ClipboardLoopGuard>,
    active_primary_touch: Mutex<Option<Point>>,
    active_pinch: Mutex<Option<(Point, f64)>>,
    connected: AtomicBool,
}

impl AndroidScrcpyInputBackend {
    pub fn new(
        session_id: SessionId,
        initial_size: ScreenSize,
        ctrl_tx: mpsc::Sender<Vec<u8>>,
        last_device_clipboard: Arc<Mutex<String>>,
        clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Self {
        Self::new_with_notify(
            session_id,
            initial_size,
            ctrl_tx,
            last_device_clipboard,
            Arc::new(Notify::new()),
            clipboard_guard,
        )
    }

    pub fn new_with_notify(
        session_id: SessionId,
        initial_size: ScreenSize,
        ctrl_tx: mpsc::Sender<Vec<u8>>,
        last_device_clipboard: Arc<Mutex<String>>,
        clipboard_notify: Arc<Notify>,
        clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Self {
        Self {
            session_id,
            ctrl_tx: RwLock::new(Some(ctrl_tx)),
            video_size_packed: AtomicU64::new(pack_size(initial_size)),
            clip_seq: AtomicU64::new(1),
            last_device_clipboard,
            clipboard_notify,
            clipboard_guard,
            active_primary_touch: Mutex::new(None),
            active_pinch: Mutex::new(None),
            connected: AtomicBool::new(true),
        }
    }

    /// Atomically replaces the control channel writer after an Android auto-reconnect or FPS reconfigure.
    pub fn swap_control_sender(&self, next_tx: mpsc::Sender<Vec<u8>>, next_size: ScreenSize) {
        self.video_size_packed
            .store(pack_size(next_size), Ordering::Release);
        if let Ok(mut pt) = self.active_primary_touch.lock() {
            *pt = None;
        }
        if let Ok(mut pinch) = self.active_pinch.lock() {
            *pinch = None;
        }
        if let Ok(mut guard) = self.ctrl_tx.write() {
            *guard = Some(next_tx);
        }
        self.connected.store(true, Ordering::Release);
    }

    /// Releases any currently pressed primary touch or live 2-finger pinch (`ACTION_UP`) on the
    /// dying control socket (bounded 40ms timeout) and immediately detaches the sender so no stuck
    /// touch or stale input leaks across an encoder reconfigure or reconnect.
    pub async fn release_active_touch_and_detach(&self) {
        let pending_pt = self
            .active_primary_touch
            .lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(pt) = pending_pt {
            let (x, y, w, h) = self.clamp_pt(pt);
            let pkt =
                encode_inject_touch_event(ACTION_UP, PRIMARY_POINTER_ID, x, y, w, h, 0.0, 0, 0)
                    .to_vec();
            let _ = tokio::time::timeout(Duration::from_millis(40), self.send_raw(pkt)).await;
        }
        let pending_pinch = self.active_pinch.lock().ok().and_then(|mut g| g.take());
        if let Some((center, radius)) = pending_pinch {
            let (a, b) = self.pinch_pair(center, radius);
            let pkt_a = encode_inject_touch_event(
                ACTION_UP,
                PINCH_POINTER_A,
                a.0,
                a.1,
                a.2,
                a.3,
                0.0,
                0,
                0,
            )
            .to_vec();
            let pkt_b = encode_inject_touch_event(
                ACTION_UP,
                PINCH_POINTER_B,
                b.0,
                b.1,
                b.2,
                b.3,
                0.0,
                0,
                0,
            )
            .to_vec();
            let _ = tokio::time::timeout(Duration::from_millis(40), self.send_raw(pkt_a)).await;
            let _ = tokio::time::timeout(Duration::from_millis(40), self.send_raw(pkt_b)).await;
        }
        self.mark_disconnected();
    }

    /// Marks the control link temporarily detached while reconnecting.
    pub fn mark_disconnected(&self) {
        self.connected.store(false, Ordering::Release);
        if let Ok(mut pt) = self.active_primary_touch.lock() {
            *pt = None;
        }
        if let Ok(mut pinch) = self.active_pinch.lock() {
            *pinch = None;
        }
        if let Ok(mut guard) = self.ctrl_tx.write() {
            *guard = None;
        }
    }

    fn pinch_pair(
        &self,
        center: Point,
        radius: f64,
    ) -> ((i32, i32, u16, u16), (i32, i32, u16, u16)) {
        let (w, h) = self.current_u16_dims();
        let max_r = (w.min(h) as f64) * 0.46;
        let r = radius.clamp(16.0, max_r.max(24.0));
        let a = self.clamp_pt(Point::new(center.x - r, center.y - r * 0.35));
        let b = self.clamp_pt(Point::new(center.x + r, center.y + r * 0.35));
        (a, b)
    }

    async fn send_raw(&self, packet: Vec<u8>) -> Result<()> {
        let tx = self
            .ctrl_tx
            .read()
            .ok()
            .and_then(|g| g.clone())
            .ok_or_else(|| IdockError::Input("Android control channel disconnected".into()))?;
        tx.send(packet)
            .await
            .map_err(|_| IdockError::Input("Android control channel closed".into()))
    }

    fn current_u16_dims(&self) -> (u16, u16) {
        unpack_size(self.video_size_packed.load(Ordering::Acquire))
    }

    fn clamp_pt(&self, pt: Point) -> (i32, i32, u16, u16) {
        let (w, h) = self.current_u16_dims();
        let x = (pt.x.round() as i32).clamp(0, (w as i32).saturating_sub(1));
        let y = (pt.y.round() as i32).clamp(0, (h as i32).saturating_sub(1));
        (x, y, w, h)
    }

    async fn send_key_tap(&self, keycode: i32, meta_state: i32) -> Result<()> {
        self.send_raw(encode_inject_keycode(ACTION_DOWN, keycode, 0, meta_state).to_vec())
            .await?;
        self.send_raw(encode_inject_keycode(ACTION_UP, keycode, 0, meta_state).to_vec())
            .await
    }
}

#[async_trait]
impl InputBackend for AndroidScrcpyInputBackend {
    fn backend_name(&self) -> &'static str {
        "Android scrcpy v3.2 Control"
    }

    async fn connect(&self) -> Result<()> {
        Ok(())
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(self.connected.load(Ordering::Acquire))
    }

    async fn screen_size(&self) -> Result<ScreenSize> {
        let (w, h) = self.current_u16_dims();
        Ok(ScreenSize::new(w as u32, h as u32))
    }

    fn supports_live_touch(&self) -> bool {
        true
    }

    fn supports_clipboard(&self) -> bool {
        true
    }

    fn supports_unicode_text(&self) -> bool {
        true
    }

    fn touch_coordinate_space(&self) -> TouchCoordinateSpace {
        TouchCoordinateSpace::OrientedScreen
    }

    fn update_video_dimensions(&self, size: ScreenSize) {
        self.video_size_packed
            .store(pack_size(size), Ordering::Release);
    }

    fn supports_native_scroll(&self) -> bool {
        true
    }

    async fn scroll(&self, center: Point, h_scroll: f32, v_scroll: f32) -> Result<()> {
        let (x, y, w, h) = self.clamp_pt(center);
        self.send_raw(encode_inject_scroll_event(x, y, w, h, h_scroll, v_scroll, 0).to_vec())
            .await
    }

    async fn set_display_power(&self, on: bool) -> Result<()> {
        self.send_raw(encode_set_display_power(on).to_vec()).await
    }

    async fn rotate_device(&self) -> Result<bool> {
        self.send_raw(encode_rotate_device().to_vec()).await?;
        Ok(true)
    }

    async fn pinch_start(&self, center: Point, radius: f64) -> Result<bool> {
        let (a, b) = self.pinch_pair(center, radius);
        if let Ok(mut p) = self.active_pinch.lock() {
            *p = Some((center, radius));
        }
        self.send_raw(
            encode_inject_touch_event(ACTION_DOWN, PINCH_POINTER_A, a.0, a.1, a.2, a.3, 1.0, 0, 0)
                .to_vec(),
        )
        .await?;
        self.send_raw(
            encode_inject_touch_event(ACTION_DOWN, PINCH_POINTER_B, b.0, b.1, b.2, b.3, 1.0, 0, 0)
                .to_vec(),
        )
        .await?;
        Ok(true)
    }

    async fn pinch_update(&self, center: Point, radius: f64) -> Result<bool> {
        let (a, b) = self.pinch_pair(center, radius);
        if let Ok(mut p) = self.active_pinch.lock() {
            *p = Some((center, radius));
        }
        self.send_raw(
            encode_inject_touch_event(ACTION_MOVE, PINCH_POINTER_A, a.0, a.1, a.2, a.3, 1.0, 0, 0)
                .to_vec(),
        )
        .await?;
        self.send_raw(
            encode_inject_touch_event(ACTION_MOVE, PINCH_POINTER_B, b.0, b.1, b.2, b.3, 1.0, 0, 0)
                .to_vec(),
        )
        .await?;
        Ok(true)
    }

    async fn pinch_end(&self, center: Point, radius: f64) -> Result<bool> {
        let (a, b) = self.pinch_pair(center, radius);
        if let Ok(mut p) = self.active_pinch.lock() {
            *p = None;
        }
        self.send_raw(
            encode_inject_touch_event(ACTION_UP, PINCH_POINTER_A, a.0, a.1, a.2, a.3, 0.0, 0, 0)
                .to_vec(),
        )
        .await?;
        self.send_raw(
            encode_inject_touch_event(ACTION_UP, PINCH_POINTER_B, b.0, b.1, b.2, b.3, 0.0, 0, 0)
                .to_vec(),
        )
        .await?;
        Ok(true)
    }

    async fn copy_to_clipboard(&self, cut: bool) -> Result<Option<String>> {
        let notified = self.clipboard_notify.notified();
        let copy_key = if cut { COPY_KEY_CUT } else { COPY_KEY_COPY };
        self.send_raw(encode_get_clipboard(copy_key).to_vec())
            .await?;
        let _ = tokio::time::timeout(Duration::from_millis(220), notified).await;
        let text = self
            .last_device_clipboard
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        Ok(Some(text))
    }

    async fn touch_down(&self, point: Point) -> Result<()> {
        let (x, y, w, h) = self.clamp_pt(point);
        if let Ok(mut active) = self.active_primary_touch.lock() {
            *active = Some(point);
        }
        let res = self
            .send_raw(
                encode_inject_touch_event(ACTION_DOWN, PRIMARY_POINTER_ID, x, y, w, h, 1.0, 0, 0)
                    .to_vec(),
            )
            .await;
        if res.is_err() {
            if let Ok(mut active) = self.active_primary_touch.lock() {
                *active = None;
            }
        }
        res
    }

    async fn touch_move(&self, point: Point) -> Result<()> {
        let (x, y, w, h) = self.clamp_pt(point);
        if let Ok(mut active) = self.active_primary_touch.lock() {
            if active.is_some() {
                *active = Some(point);
            }
        }
        self.send_raw(
            encode_inject_touch_event(ACTION_MOVE, PRIMARY_POINTER_ID, x, y, w, h, 1.0, 0, 0)
                .to_vec(),
        )
        .await
    }

    async fn touch_up(&self, point: Point) -> Result<()> {
        let (x, y, w, h) = self.clamp_pt(point);
        if let Ok(mut active) = self.active_primary_touch.lock() {
            *active = None;
        }
        self.send_raw(
            encode_inject_touch_event(ACTION_UP, PRIMARY_POINTER_ID, x, y, w, h, 0.0, 0, 0)
                .to_vec(),
        )
        .await
    }

    async fn tap(&self, point: Point) -> Result<()> {
        self.touch_down(point).await?;
        tokio::time::sleep(Duration::from_millis(12)).await;
        self.touch_up(point).await
    }

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()> {
        let steps = ((duration_ms / 16).clamp(3, 24)) as usize;
        let step_delay = Duration::from_millis((duration_ms / steps as u64).max(4));
        self.touch_down(from).await?;
        for i in 1..steps {
            let t = i as f64 / steps as f64;
            let pt = Point::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
            tokio::time::sleep(step_delay).await;
            self.touch_move(pt).await?;
        }
        tokio::time::sleep(step_delay).await;
        self.touch_up(to).await
    }

    async fn pinch(&self, center: Point, scale: f64, _velocity: f64) -> Result<()> {
        let (w, h) = self.current_u16_dims();
        let base_r = (w.min(h) as f64) * 0.14;
        let end_r = (base_r * scale.clamp(0.35, 2.5)).clamp(24.0, (w.min(h) as f64) * 0.44);
        let steps = 8usize;

        let make_pair = |r: f64| {
            let a = self.clamp_pt(Point::new(center.x - r, center.y - r * 0.35));
            let b = self.clamp_pt(Point::new(center.x + r, center.y + r * 0.35));
            (a, b)
        };

        let (a0, b0) = make_pair(base_r);
        self.send_raw(
            encode_inject_touch_event(
                ACTION_DOWN,
                PINCH_POINTER_A,
                a0.0,
                a0.1,
                a0.2,
                a0.3,
                1.0,
                0,
                0,
            )
            .to_vec(),
        )
        .await?;
        self.send_raw(
            encode_inject_touch_event(
                ACTION_DOWN,
                PINCH_POINTER_B,
                b0.0,
                b0.1,
                b0.2,
                b0.3,
                1.0,
                0,
                0,
            )
            .to_vec(),
        )
        .await?;

        for i in 1..=steps {
            tokio::time::sleep(Duration::from_millis(12)).await;
            let t = i as f64 / steps as f64;
            let r = base_r + (end_r - base_r) * t;
            let (a, b) = make_pair(r);
            self.send_raw(
                encode_inject_touch_event(
                    ACTION_MOVE,
                    PINCH_POINTER_A,
                    a.0,
                    a.1,
                    a.2,
                    a.3,
                    1.0,
                    0,
                    0,
                )
                .to_vec(),
            )
            .await?;
            self.send_raw(
                encode_inject_touch_event(
                    ACTION_MOVE,
                    PINCH_POINTER_B,
                    b.0,
                    b.1,
                    b.2,
                    b.3,
                    1.0,
                    0,
                    0,
                )
                .to_vec(),
            )
            .await?;
        }

        let (af, bf) = make_pair(end_r);
        self.send_raw(
            encode_inject_touch_event(
                ACTION_UP,
                PINCH_POINTER_A,
                af.0,
                af.1,
                af.2,
                af.3,
                0.0,
                0,
                0,
            )
            .to_vec(),
        )
        .await?;
        self.send_raw(
            encode_inject_touch_event(
                ACTION_UP,
                PINCH_POINTER_B,
                bf.0,
                bf.1,
                bf.2,
                bf.3,
                0.0,
                0,
                0,
            )
            .to_vec(),
        )
        .await
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        // Handle control chars (`\b`, `\n`) as exact Android key events while batching
        // printable segments cleanly (ASCII -> INJECT_TEXT; Vietnamese/Unicode -> SET_CLIPBOARD+paste).
        let mut segment = String::new();
        let mut had_pending_del = false;
        let flush_segment = |seg: &mut String| -> Option<String> {
            if seg.is_empty() {
                None
            } else {
                Some(std::mem::take(seg))
            }
        };

        for ch in text.chars() {
            if ch == '\u{0008}' {
                if let Some(s) = flush_segment(&mut segment) {
                    self.send_printable_segment(&s, had_pending_del).await?;
                }
                self.send_key_tap(AKEYCODE_DEL, 0).await?;
                had_pending_del = true;
            } else if ch == '\n' || ch == '\r' {
                if let Some(s) = flush_segment(&mut segment) {
                    self.send_printable_segment(&s, had_pending_del).await?;
                }
                self.send_key_tap(AKEYCODE_ENTER, 0).await?;
                had_pending_del = false;
            } else if !ch.is_control() {
                segment.push(ch);
            }
        }
        if let Some(s) = flush_segment(&mut segment) {
            self.send_printable_segment(&s, had_pending_del).await?;
        }
        Ok(())
    }

    async fn send_key_action(&self, action: KeyAction) -> Result<bool> {
        let ctrl = AMETA_CTRL_ON | AMETA_CTRL_LEFT_ON;
        let shift = AMETA_SHIFT_ON | AMETA_SHIFT_LEFT_ON;
        let (keycode, meta) = match action {
            KeyAction::ArrowLeft => (AKEYCODE_DPAD_LEFT, 0),
            KeyAction::ArrowRight => (AKEYCODE_DPAD_RIGHT, 0),
            KeyAction::ArrowUp => (AKEYCODE_DPAD_UP, 0),
            KeyAction::ArrowDown => (AKEYCODE_DPAD_DOWN, 0),
            KeyAction::SelectLeft => (AKEYCODE_DPAD_LEFT, shift),
            KeyAction::SelectRight => (AKEYCODE_DPAD_RIGHT, shift),
            KeyAction::SelectUp => (AKEYCODE_DPAD_UP, shift),
            KeyAction::SelectDown => (AKEYCODE_DPAD_DOWN, shift),
            KeyAction::Home => (AKEYCODE_MOVE_HOME, 0),
            KeyAction::End => (AKEYCODE_MOVE_END, 0),
            KeyAction::PageUp => (AKEYCODE_PAGE_UP, 0),
            KeyAction::PageDown => (AKEYCODE_PAGE_DOWN, 0),
            KeyAction::Delete => (AKEYCODE_FORWARD_DEL, 0),
            KeyAction::Tab => (AKEYCODE_TAB, 0),
            KeyAction::SelectAll => (AKEYCODE_A, ctrl),
            KeyAction::Copy => (AKEYCODE_C, ctrl),
            KeyAction::Paste => (AKEYCODE_V, ctrl),
            KeyAction::Cut => (AKEYCODE_X, ctrl),
            KeyAction::Undo => (AKEYCODE_Z, ctrl),
            KeyAction::Redo => (AKEYCODE_Z, ctrl | AMETA_SHIFT_ON),
        };
        self.send_key_tap(keycode, meta).await?;
        Ok(true)
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()> {
        match button {
            HardwareButton::Back => {
                // `BACK_OR_SCREEN_ON` wakes screen if off, otherwise sends Android BACK cleanly!
                self.send_raw(encode_back_or_screen_on(ACTION_DOWN).to_vec())
                    .await?;
                self.send_raw(encode_back_or_screen_on(ACTION_UP).to_vec())
                    .await
            }
            HardwareButton::Home => self.send_key_tap(AKEYCODE_HOME, 0).await,
            HardwareButton::AppSwitcher => self.send_key_tap(AKEYCODE_APP_SWITCH, 0).await,
            HardwareButton::VolumeUp => self.send_key_tap(AKEYCODE_VOLUME_UP, 0).await,
            HardwareButton::VolumeDown => self.send_key_tap(AKEYCODE_VOLUME_DOWN, 0).await,
            HardwareButton::Mute => self.send_key_tap(AKEYCODE_VOLUME_MUTE, 0).await,
            HardwareButton::Lock => self.send_key_tap(AKEYCODE_POWER, 0).await,
            HardwareButton::ToggleDisplayPower => self.set_display_power(false).await,
            HardwareButton::ExpandNotifications => {
                self.send_raw(encode_expand_notification_panel().to_vec())
                    .await
            }
        }
    }

    async fn get_clipboard(&self) -> Result<String> {
        let notified = self.clipboard_notify.notified();
        let _ = self
            .send_raw(encode_get_clipboard(COPY_KEY_NONE).to_vec())
            .await;
        let _ = tokio::time::timeout(Duration::from_millis(120), notified).await;
        Ok(self
            .last_device_clipboard
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default())
    }

    async fn set_clipboard(&self, text: &str) -> Result<()> {
        if let Some(ref guard) = self.clipboard_guard {
            guard.record_host_to_device(self.session_id, text);
        }
        let seq = self.clip_seq.fetch_add(1, Ordering::Relaxed);
        self.send_raw(encode_set_clipboard(seq, false, text)).await
    }
}

impl AndroidScrcpyInputBackend {
    async fn send_printable_segment(&self, text: &str, preceded_by_del: bool) -> Result<()> {
        let is_simple_ascii = text.len() <= 64 && text.bytes().all(|b| (0x20..=0x7E).contains(&b));
        if is_simple_ascii {
            self.send_raw(encode_inject_text(text)).await
        } else {
            // Brief 8ms settle when UniKey/EVKey sends `\b` + Vietnamese accented replacement so
            // Android's InputMethodManager finishes deleting the base char before clipboard paste.
            if preceded_by_del {
                tokio::time::sleep(Duration::from_millis(8)).await;
            }
            // Unicode / Vietnamese diacritics: atomic `SET_CLIPBOARD(paste=true)` works across
            // every Android IME without losing tone marks or triggering layout mismatches.
            if let Some(ref guard) = self.clipboard_guard {
                guard.record_host_to_device(self.session_id, text);
            }
            let seq = self.clip_seq.fetch_add(1, Ordering::Relaxed);
            self.send_raw(encode_set_clipboard(seq, true, text)).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scrcpy_proto::{
        CTRL_TYPE_BACK_OR_SCREEN_ON, CTRL_TYPE_INJECT_TEXT, CTRL_TYPE_INJECT_TOUCH_EVENT,
        CTRL_TYPE_SET_CLIPBOARD, CTRL_TYPE_SET_DISPLAY_POWER,
    };

    #[tokio::test]
    async fn android_input_updates_video_dims_atomically_and_routes_vietnamese_unicode_cleanly() {
        let (tx, mut rx) = mpsc::channel(32);
        let guard = ClipboardLoopGuard::default();
        let sid = SessionId::next();
        let backend = AndroidScrcpyInputBackend::new(
            sid,
            ScreenSize::new(1080, 2400),
            tx,
            Arc::new(Mutex::new(String::new())),
            Some(guard.clone()),
        );

        assert_eq!(
            backend.touch_coordinate_space(),
            TouchCoordinateSpace::OrientedScreen
        );
        assert!(backend.supports_live_touch());
        assert!(backend.supports_native_scroll());

        // Rotate to landscape 2400x1080 and inject touch -> wire packet MUST carry 2400x1080
        backend.update_video_dimensions(ScreenSize::new(2400, 1080));
        backend.touch_down(Point::new(1800.0, 500.0)).await.unwrap();
        let pkt = rx.recv().await.unwrap();
        assert_eq!(pkt[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
        assert_eq!(u16::from_be_bytes([pkt[18], pkt[19]]), 2400);
        assert_eq!(u16::from_be_bytes([pkt[20], pkt[21]]), 1080);

        // Pure ASCII uses INJECT_TEXT
        backend.type_text("hello").await.unwrap();
        let pkt_ascii = rx.recv().await.unwrap();
        assert_eq!(pkt_ascii[0], CTRL_TYPE_INJECT_TEXT);

        // Vietnamese Unicode uses SET_CLIPBOARD(paste=true) and arms ClipboardLoopGuard!
        backend.type_text("Tiếng Việt").await.unwrap();
        let pkt_vi = rx.recv().await.unwrap();
        assert_eq!(pkt_vi[0], CTRL_TYPE_SET_CLIPBOARD);
        assert_eq!(pkt_vi[9], 1); // paste=true
        assert!(!guard.accept_device_to_host(sid, "Tiếng Việt"));

        // Back button uses BACK_OR_SCREEN_ON down+up
        backend.press_button(HardwareButton::Back).await.unwrap();
        let b_dn = rx.recv().await.unwrap();
        let b_up = rx.recv().await.unwrap();
        assert_eq!(b_dn, [CTRL_TYPE_BACK_OR_SCREEN_ON, ACTION_DOWN]);
        assert_eq!(b_up, [CTRL_TYPE_BACK_OR_SCREEN_ON, ACTION_UP]);

        // Screen Off
        backend.set_display_power(false).await.unwrap();
        let pwr = rx.recv().await.unwrap();
        assert_eq!(pwr, [CTRL_TYPE_SET_DISPLAY_POWER, 0]);
    }

    #[tokio::test]
    async fn release_active_touch_and_detach_prevents_stuck_touch_across_reconfigure() {
        let sid = SessionId::next();
        let (tx, mut rx) = mpsc::channel(16);
        let backend = AndroidScrcpyInputBackend::new(
            sid,
            ScreenSize::new(1080, 2400),
            tx,
            Arc::new(Mutex::new(String::new())),
            None,
        );

        backend.touch_down(Point::new(500.0, 1200.0)).await.unwrap();
        backend.touch_move(Point::new(540.0, 1100.0)).await.unwrap();
        let _dn = rx.recv().await.unwrap();
        let _mv = rx.recv().await.unwrap();

        // Trigger reconfigure teardown mid-drag -> MUST emit ACTION_UP at last move point & detach!
        backend.release_active_touch_and_detach().await;
        let up = rx.recv().await.expect("must emit synthetic ACTION_UP");
        assert_eq!(up[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
        assert_eq!(up[1], ACTION_UP);
        assert_eq!(i32::from_be_bytes(up[10..14].try_into().unwrap()), 540);
        assert_eq!(i32::from_be_bytes(up[14..18].try_into().unwrap()), 1100);
        assert!(!backend.health_check().await.unwrap());
        assert!(
            backend.touch_move(Point::new(600.0, 1000.0)).await.is_err(),
            "detached backend must reject stale moves until new generation swaps sender"
        );
    }

    #[tokio::test]
    async fn live_pinch_rotate_device_and_expand_notifications_emit_exact_wire_packets() {
        let sid = SessionId::next();
        let (tx, mut rx) = mpsc::channel(32);
        let backend = AndroidScrcpyInputBackend::new(
            sid,
            ScreenSize::new(1080, 2400),
            tx,
            Arc::new(Mutex::new(String::new())),
            None,
        );

        assert!(backend.rotate_device().await.unwrap());
        assert_eq!(
            rx.recv().await.unwrap(),
            vec![crate::scrcpy_proto::CTRL_TYPE_ROTATE_DEVICE]
        );

        backend
            .press_button(HardwareButton::ExpandNotifications)
            .await
            .unwrap();
        assert_eq!(
            rx.recv().await.unwrap(),
            vec![crate::scrcpy_proto::CTRL_TYPE_EXPAND_NOTIFICATION_PANEL]
        );

        assert!(backend
            .pinch_start(Point::new(540.0, 1200.0), 150.0)
            .await
            .unwrap());
        let p1 = rx.recv().await.unwrap();
        let p2 = rx.recv().await.unwrap();
        assert_eq!(p1[1], ACTION_DOWN);
        assert_eq!(p2[1], ACTION_DOWN);

        assert!(backend
            .pinch_update(Point::new(540.0, 1200.0), 260.0)
            .await
            .unwrap());
        let m1 = rx.recv().await.unwrap();
        let m2 = rx.recv().await.unwrap();
        assert_eq!(m1[1], ACTION_MOVE);
        assert_eq!(m2[1], ACTION_MOVE);

        assert!(backend
            .pinch_end(Point::new(540.0, 1200.0), 260.0)
            .await
            .unwrap());
        let u1 = rx.recv().await.unwrap();
        let u2 = rx.recv().await.unwrap();
        assert_eq!(u1[1], ACTION_UP);
        assert_eq!(u2[1], ACTION_UP);
    }
}
