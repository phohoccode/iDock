//! Strict-FIFO ordered HID input dispatcher with safe Move-only coalescing,
//! monotonic session-epoch barriers, and stuck-touch release on teardown (T04 / A02 / A14 / S05 / S18).

use idock_core::{
    is_hid_transcodable_text, ClipboardLoopGuard, HardwareButton, InputBackend, KeyAction, Point,
    SessionId, TelemetryTracker, VietnameseInputMode,
};
use idock_input::DesktopClipboard;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, watch};
use tracing::{info, warn};

const INPUT_RELEASE_TIMEOUT: Duration = Duration::from_millis(250);
const INPUT_SINGLE_CMD_TIMEOUT: Duration = Duration::from_millis(2000);
const INPUT_GESTURE_CMD_TIMEOUT: Duration = Duration::from_millis(5000);
const INPUT_HID_PASTE_TIMEOUT: Duration = Duration::from_millis(12_000);
const MAX_HID_PASTE_CHARS: usize = 300;
const TYPE_TEXT_IME_COALESCE_WINDOW: Duration = Duration::from_millis(6);
const CLIPBOARD_COPY_SETTLE_DELAY: Duration = Duration::from_millis(75);

#[derive(Debug, Clone)]
pub(crate) enum InputCommand {
    TouchDown(Point),
    TouchMove(Point),
    TouchUp(Point),
    Tap(Point),
    Drag {
        from: Point,
        to: Point,
        duration_ms: u64,
    },
    Pinch {
        center: Point,
        scale: f64,
        velocity: f64,
    },
    PinchStart {
        center: Point,
        radius: f64,
    },
    PinchUpdate {
        center: Point,
        radius: f64,
    },
    PinchEnd {
        center: Point,
        radius: f64,
    },
    RotateDevice,
    Scroll {
        center: Point,
        h_scroll: f32,
        v_scroll: f32,
    },
    SetDisplayPower(bool),
    TypeText(String),
    KeyAction(KeyAction),
    PressButton(HardwareButton),
    ClipboardCopyFromPhone,
    ClipboardCutFromPhone,
    ClipboardPasteToPhone(String),
}

fn merge_type_text(acc: &mut String, next: &str) {
    for ch in next.chars() {
        if ch == '\u{0008}' {
            if let Some(last) = acc.chars().last() {
                if !last.is_control() {
                    acc.pop();
                    continue;
                }
            }
        }
        acc.push(ch);
    }
}

fn should_wait_for_ime_burst(text: &str) -> bool {
    text.chars().any(|c| c == '\u{0008}' || !c.is_ascii())
}

#[derive(Debug, Clone)]
struct OrderedInputEnvelope {
    epoch: u64,
    enqueued_at: Instant,
    cmd: InputCommand,
}

/// Non-blocking UI-thread handle that submits all mouse, touch, drag, pinch, keyboard,
/// and hardware-button actions into a single strict-FIFO serial async worker (T04).
#[derive(Clone)]
pub(crate) struct OrderedInputDispatcher {
    tx: mpsc::UnboundedSender<OrderedInputEnvelope>,
    telemetry: TelemetryTracker,
}

impl OrderedInputDispatcher {
    pub(crate) fn spawn_for_session(
        rt_handle: &Handle,
        session_id: SessionId,
        input: Arc<dyn InputBackend>,
        telemetry: TelemetryTracker,
        shutdown_rx: watch::Receiver<bool>,
        clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let worker_tel = telemetry.clone();
        rt_handle.spawn(run_ordered_input_worker(
            session_id,
            rx,
            input,
            worker_tel,
            shutdown_rx,
            clipboard_guard,
        ));
        Self { tx, telemetry }
    }

    pub(crate) fn send(&self, cmd: InputCommand) {
        // Lock-free atomic epoch read (never acquire TelemetryTracker Mutex on 120-1000 Hz UI mouse moves!)
        let epoch = self.telemetry.session_epoch();
        let _ = self.tx.send(OrderedInputEnvelope {
            epoch,
            enqueued_at: Instant::now(),
            cmd,
        });
    }
}

async fn run_ordered_input_worker(
    session_id: SessionId,
    mut rx: mpsc::UnboundedReceiver<OrderedInputEnvelope>,
    input: Arc<dyn InputBackend>,
    telemetry: TelemetryTracker,
    mut shutdown_rx: watch::Receiver<bool>,
    clipboard_guard: Option<ClipboardLoopGuard>,
) {
    let mut active_touch_down = false;
    let mut last_touch_pt = Point::new(0.0, 0.0);
    let mut last_seen_epoch = telemetry.session_epoch();
    let mut peeked: Option<OrderedInputEnvelope> = None;

    loop {
        let env = if let Some(next) = peeked.take() {
            next
        } else {
            tokio::select! {
                res = shutdown_rx.changed() => {
                    if res.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                    continue;
                }
                maybe = rx.recv() => {
                    match maybe {
                        Some(e) => e,
                        None => break,
                    }
                }
            }
        };

        if *shutdown_rx.borrow() {
            break;
        }

        let live_epoch = telemetry.session_epoch();
        if live_epoch > last_seen_epoch {
            if active_touch_down {
                let _ = tokio::time::timeout(INPUT_RELEASE_TIMEOUT, input.touch_up(last_touch_pt))
                    .await;
                active_touch_down = false;
            }
            last_seen_epoch = live_epoch;
        }

        // Generation barrier (T04 / S18): never replay stale queued input across a hot-swap/restart
        if env.epoch < live_epoch {
            continue;
        }

        telemetry.record_hid_queue_delay(env.enqueued_at.elapsed().as_secs_f32() * 1000.0);

        // Coalesce adjacent TouchMove events for the SAME epoch while strictly preserving
        // every following edge event (TouchUp, TouchDown, Tap, Drag, Keyboard, Button).
        let cmd = match env.cmd {
            InputCommand::TouchMove(mut latest_pt) => {
                while let Ok(next_env) = rx.try_recv() {
                    if next_env.epoch < live_epoch {
                        continue;
                    }
                    if next_env.epoch == env.epoch {
                        if let InputCommand::TouchMove(newer_pt) = next_env.cmd {
                            latest_pt = newer_pt;
                            continue;
                        }
                    }
                    peeked = Some(next_env);
                    break;
                }
                InputCommand::TouchMove(latest_pt)
            }
            InputCommand::PinchUpdate {
                mut center,
                mut radius,
            } => {
                while let Ok(next_env) = rx.try_recv() {
                    if next_env.epoch < live_epoch {
                        continue;
                    }
                    if next_env.epoch == env.epoch {
                        if let InputCommand::PinchUpdate {
                            center: nc,
                            radius: nr,
                        } = next_env.cmd
                        {
                            center = nc;
                            radius = nr;
                            continue;
                        }
                    }
                    peeked = Some(next_env);
                    break;
                }
                InputCommand::PinchUpdate { center, radius }
            }
            InputCommand::TypeText(mut acc) => {
                while let Ok(next_env) = rx.try_recv() {
                    if next_env.epoch < live_epoch {
                        continue;
                    }
                    if next_env.epoch == env.epoch {
                        if let InputCommand::TypeText(next_text) = next_env.cmd {
                            merge_type_text(&mut acc, &next_text);
                            continue;
                        }
                    }
                    peeked = Some(next_env);
                    break;
                }
                // UniKey / EVKey inject Backspace + replacement Unicode characters in a sub-ms
                // SendInput burst (e.g. `\b\bươ`). Coalesce that burst over a bounded 6ms window
                // so multi-char Vietnamese syllables paste in a single atomic Cmd+V, while pure
                // ASCII typing pays 0ms extra delay.
                if peeked.is_none() && should_wait_for_ime_burst(&acc) {
                    let deadline = tokio::time::Instant::now() + TYPE_TEXT_IME_COALESCE_WINDOW;
                    loop {
                        let sleep = tokio::time::sleep_until(deadline);
                        tokio::pin!(sleep);
                        tokio::select! {
                            biased;
                            res = shutdown_rx.changed() => {
                                if res.is_err() || *shutdown_rx.borrow() {
                                    break;
                                }
                            }
                            maybe = rx.recv() => {
                                match maybe {
                                    Some(next_env) => {
                                        if next_env.epoch < live_epoch {
                                            continue;
                                        }
                                        if next_env.epoch == env.epoch {
                                            if let InputCommand::TypeText(next_text) = next_env.cmd {
                                                merge_type_text(&mut acc, &next_text);
                                                continue;
                                            }
                                        }
                                        peeked = Some(next_env);
                                        break;
                                    }
                                    None => break,
                                }
                            }
                            _ = &mut sleep => break,
                        }
                    }
                }
                InputCommand::TypeText(acc)
            }
            other => other,
        };

        match cmd {
            InputCommand::TouchDown(pt) => {
                active_touch_down = true;
                last_touch_pt = pt;
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.touch_down(pt)).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => {
                        active_touch_down = false;
                        warn!("Input touch_down failed: {e}");
                    }
                    Err(_) => {
                        active_touch_down = false;
                        warn!(
                            "Input touch_down timed out after {}ms",
                            INPUT_SINGLE_CMD_TIMEOUT.as_millis()
                        );
                    }
                }
            }
            InputCommand::TouchMove(pt) => {
                last_touch_pt = pt;
                if tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.touch_move(pt))
                    .await
                    .is_err()
                {
                    active_touch_down = false;
                    warn!("Input touch_move timed out; clearing active touch state");
                }
            }
            InputCommand::TouchUp(pt) => {
                active_touch_down = false;
                last_touch_pt = pt;
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.touch_up(pt)).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input touch_up failed: {e}"),
                    Err(_) => warn!("Input touch_up timed out"),
                }
            }
            InputCommand::Tap(pt) => {
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.tap(pt)).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input tap failed: {e}"),
                    Err(_) => warn!("Input tap timed out"),
                }
            }
            InputCommand::Drag {
                from,
                to,
                duration_ms,
            } => {
                match tokio::time::timeout(
                    INPUT_GESTURE_CMD_TIMEOUT,
                    input.drag(from, to, duration_ms),
                )
                .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input drag failed: {e}"),
                    Err(_) => warn!("Input drag timed out"),
                }
            }
            InputCommand::Pinch {
                center,
                scale,
                velocity,
            } => {
                match tokio::time::timeout(
                    INPUT_GESTURE_CMD_TIMEOUT,
                    input.pinch(center, scale, velocity),
                )
                .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input pinch failed: {e}"),
                    Err(_) => warn!("Input pinch timed out"),
                }
            }
            InputCommand::PinchStart { center, radius } => {
                let _ = tokio::time::timeout(
                    INPUT_SINGLE_CMD_TIMEOUT,
                    input.pinch_start(center, radius),
                )
                .await;
            }
            InputCommand::PinchUpdate { center, radius } => {
                let _ = tokio::time::timeout(
                    INPUT_SINGLE_CMD_TIMEOUT,
                    input.pinch_update(center, radius),
                )
                .await;
            }
            InputCommand::PinchEnd { center, radius } => {
                let _ =
                    tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.pinch_end(center, radius))
                        .await;
            }
            InputCommand::RotateDevice => {
                let _ = tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.rotate_device()).await;
            }
            InputCommand::Scroll {
                center,
                h_scroll,
                v_scroll,
            } => {
                match tokio::time::timeout(
                    INPUT_SINGLE_CMD_TIMEOUT,
                    input.scroll(center, h_scroll, v_scroll),
                )
                .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input scroll failed: {e}"),
                    Err(_) => warn!("Input scroll timed out"),
                }
            }
            InputCommand::SetDisplayPower(on) => {
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.set_display_power(on))
                    .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input set_display_power({on}) failed: {e}"),
                    Err(_) => warn!("Input set_display_power({on}) timed out"),
                }
            }
            InputCommand::TypeText(text) => {
                if text.is_empty() {
                    continue;
                }
                match tokio::time::timeout(INPUT_GESTURE_CMD_TIMEOUT, input.type_text(&text)).await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input type_text failed: {e}"),
                    Err(_) => warn!("Input type_text timed out"),
                }
            }
            InputCommand::KeyAction(action) => {
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.send_key_action(action))
                    .await
                {
                    Ok(Ok(_)) => {}
                    Ok(Err(e)) => warn!("Input send_key_action({action:?}) failed: {e}"),
                    Err(_) => warn!("Input send_key_action({action:?}) timed out"),
                }
            }
            InputCommand::PressButton(button) => {
                match tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.press_button(button))
                    .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input press_button({button:?}) failed: {e}"),
                    Err(_) => warn!("Input press_button({button:?}) timed out"),
                }
            }
            InputCommand::ClipboardCopyFromPhone => {
                if input.supports_clipboard() {
                    let atomic_text = tokio::time::timeout(
                        INPUT_SINGLE_CMD_TIMEOUT,
                        input.copy_to_clipboard(false),
                    )
                    .await
                    .ok()
                    .and_then(|r| r.ok())
                    .flatten();
                    let fetched = if let Some(t) = atomic_text {
                        Some(t)
                    } else {
                        if matches!(
                            tokio::time::timeout(
                                INPUT_SINGLE_CMD_TIMEOUT,
                                input.send_key_action(KeyAction::Copy)
                            )
                            .await,
                            Ok(Ok(true))
                        ) {
                            tokio::time::sleep(CLIPBOARD_COPY_SETTLE_DELAY).await;
                        }
                        tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.get_clipboard())
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                    };
                    if let Some(text) = fetched {
                        if !text.is_empty() {
                            if let Some(ref guard) = clipboard_guard {
                                let _ = guard.accept_device_to_host(session_id, &text);
                            }
                            let _ = DesktopClipboard::set_text(&text);
                            info!(
                                "Synced clipboard {} -> PC ({} chars)",
                                session_id,
                                text.chars().count()
                            );
                        }
                    }
                }
            }
            InputCommand::ClipboardCutFromPhone => {
                if input.supports_clipboard() {
                    let atomic_text = tokio::time::timeout(
                        INPUT_SINGLE_CMD_TIMEOUT,
                        input.copy_to_clipboard(true),
                    )
                    .await
                    .ok()
                    .and_then(|r| r.ok())
                    .flatten();
                    let fetched = if let Some(t) = atomic_text {
                        Some(t)
                    } else {
                        let cut_sent = matches!(
                            tokio::time::timeout(
                                INPUT_SINGLE_CMD_TIMEOUT,
                                input.send_key_action(KeyAction::Cut)
                            )
                            .await,
                            Ok(Ok(true))
                        );
                        if cut_sent {
                            tokio::time::sleep(CLIPBOARD_COPY_SETTLE_DELAY).await;
                            tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.get_clipboard())
                                .await
                                .ok()
                                .and_then(|r| r.ok())
                        } else {
                            None
                        }
                    };
                    if let Some(text) = fetched {
                        if !text.is_empty() {
                            if let Some(ref guard) = clipboard_guard {
                                let _ = guard.accept_device_to_host(session_id, &text);
                            }
                            let _ = DesktopClipboard::set_text(&text);
                            info!(
                                "Synced cut selection {} -> PC ({} chars)",
                                session_id,
                                text.chars().count()
                            );
                        }
                    }
                } else {
                    let _ = tokio::time::timeout(
                        INPUT_SINGLE_CMD_TIMEOUT,
                        input.send_key_action(KeyAction::Cut),
                    )
                    .await;
                }
            }
            InputCommand::ClipboardPasteToPhone(text) => {
                if text.is_empty() {
                    continue;
                }
                if let Some(ref guard) = clipboard_guard {
                    guard.record_host_to_device(session_id, &text);
                }
                let char_count = text.chars().count();
                let mode = input.vietnamese_input_mode();
                let prefer_hid_transcode = !input.supports_unicode_text()
                    && mode != VietnameseInputMode::Pasteboard
                    && char_count <= MAX_HID_PASTE_CHARS
                    && is_hid_transcodable_text(&text);

                if prefer_hid_transcode {
                    let _ =
                        tokio::time::timeout(INPUT_HID_PASTE_TIMEOUT, input.type_text(&text)).await;
                    info!(
                        "Pasted clipboard PC -> iPhone via {:?} HID ({} chars, zero pasteboard prompt)",
                        mode, char_count
                    );
                    continue;
                }

                let mut pasted_via_shortcut = false;
                if input.supports_clipboard() {
                    if matches!(
                        tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.set_clipboard(&text))
                            .await,
                        Ok(Ok(()))
                    ) {
                        if matches!(
                            tokio::time::timeout(
                                INPUT_SINGLE_CMD_TIMEOUT,
                                input.send_key_action(KeyAction::Paste)
                            )
                            .await,
                            Ok(Ok(true))
                        ) {
                            pasted_via_shortcut = true;
                        }
                    }
                }
                if !pasted_via_shortcut {
                    let _ = tokio::time::timeout(INPUT_GESTURE_CMD_TIMEOUT, input.type_text(&text))
                        .await;
                }
                info!(
                    "Pasted clipboard PC -> iPhone ({} chars, via_cmd_v={})",
                    char_count, pasted_via_shortcut
                );
            }
        }
    }

    // Best-effort release on teardown so a touch never remains stuck pressed on the iPhone
    if active_touch_down {
        let _ = tokio::time::timeout(INPUT_RELEASE_TIMEOUT, input.touch_up(last_touch_pt)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idock_core::{Result, ScreenSize};
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingInput {
        events: Mutex<Vec<String>>,
        clipboard_enabled: bool,
        key_actions_enabled: bool,
        vn_mode: VietnameseInputMode,
    }

    impl RecordingInput {
        fn snapshot(&self) -> Vec<String> {
            self.events.lock().unwrap().clone()
        }
    }

    fn ready<'a, T: Send + 'a>(val: T) -> Pin<Box<dyn Future<Output = T> + Send + 'a>> {
        Box::pin(async move { val })
    }

    impl InputBackend for RecordingInput {
        fn backend_name(&self) -> &'static str {
            "RecordingTestInput"
        }
        fn connect<'life0, 'async_trait>(
            &'life0 self,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            ready(Ok(()))
        }
        fn health_check<'life0, 'async_trait>(
            &'life0 self,
        ) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            ready(Ok(true))
        }
        fn screen_size<'life0, 'async_trait>(
            &'life0 self,
        ) -> Pin<Box<dyn Future<Output = Result<ScreenSize>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            ready(Ok(ScreenSize::new(393, 852)))
        }
        fn supports_live_touch(&self) -> bool {
            true
        }
        fn supports_clipboard(&self) -> bool {
            self.clipboard_enabled
        }
        fn vietnamese_input_mode(&self) -> VietnameseInputMode {
            self.vn_mode
        }
        fn send_key_action<'life0, 'async_trait>(
            &'life0 self,
            action: KeyAction,
        ) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            if self.key_actions_enabled {
                self.events
                    .lock()
                    .unwrap()
                    .push(format!("key_action:{action:?}"));
                ready(Ok(true))
            } else {
                ready(Ok(false))
            }
        }
        fn tap<'life0, 'async_trait>(
            &'life0 self,
            pt: Point,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events
                .lock()
                .unwrap()
                .push(format!("tap:{},{}", pt.x as i32, pt.y as i32));
            ready(Ok(()))
        }
        fn touch_down<'life0, 'async_trait>(
            &'life0 self,
            pt: Point,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events
                .lock()
                .unwrap()
                .push(format!("down:{},{}", pt.x as i32, pt.y as i32));
            ready(Ok(()))
        }
        fn touch_move<'life0, 'async_trait>(
            &'life0 self,
            pt: Point,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events
                .lock()
                .unwrap()
                .push(format!("move:{},{}", pt.x as i32, pt.y as i32));
            ready(Ok(()))
        }
        fn touch_up<'life0, 'async_trait>(
            &'life0 self,
            pt: Point,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events
                .lock()
                .unwrap()
                .push(format!("up:{},{}", pt.x as i32, pt.y as i32));
            ready(Ok(()))
        }
        fn drag<'life0, 'async_trait>(
            &'life0 self,
            _from: Point,
            _to: Point,
            _duration_ms: u64,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events.lock().unwrap().push("drag".to_string());
            ready(Ok(()))
        }
        fn pinch<'life0, 'async_trait>(
            &'life0 self,
            _center: Point,
            _scale: f64,
            _velocity: f64,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events.lock().unwrap().push("pinch".to_string());
            ready(Ok(()))
        }
        fn type_text<'life0, 'life1, 'async_trait>(
            &'life0 self,
            text: &'life1 str,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            'life1: 'async_trait,
            Self: 'async_trait,
        {
            self.events.lock().unwrap().push(format!("text:{text}"));
            ready(Ok(()))
        }
        fn press_button<'life0, 'async_trait>(
            &'life0 self,
            btn: HardwareButton,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            self.events.lock().unwrap().push(format!("btn:{btn:?}"));
            ready(Ok(()))
        }
        fn get_clipboard<'life0, 'async_trait>(
            &'life0 self,
        ) -> Pin<Box<dyn Future<Output = Result<String>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            Self: 'async_trait,
        {
            ready(Ok(String::new()))
        }
        fn set_clipboard<'life0, 'life1, 'async_trait>(
            &'life0 self,
            text: &'life1 str,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            'life1: 'async_trait,
            Self: 'async_trait,
        {
            self.events.lock().unwrap().push(format!("set_clip:{text}"));
            ready(Ok(()))
        }
    }

    #[test]
    fn preserves_strict_edge_order_coalesces_adjacent_moves_and_blocks_stale_epochs() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let rec = Arc::new(RecordingInput::default());
            let tel = TelemetryTracker::new();
            tel.set_session_epoch(2);
            let (shutdown_tx, shutdown_rx) = watch::channel(false);
            let (tx, rx) = mpsc::unbounded_channel();

            // Pre-load queue before worker runs so coalescing + epoch filtering are 100% deterministic
            let now = Instant::now();
            // Stale epoch 1 event MUST be dropped
            tx.send(OrderedInputEnvelope {
                epoch: 1,
                enqueued_at: now,
                cmd: InputCommand::Tap(Point::new(1.0, 1.0)),
            })
            .unwrap();
            // Current epoch 2 gesture: Down -> 3x Move -> Up -> Button
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::TouchDown(Point::new(10.0, 20.0)),
            })
            .unwrap();
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::TouchMove(Point::new(11.0, 21.0)),
            })
            .unwrap();
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::TouchMove(Point::new(12.0, 22.0)),
            })
            .unwrap();
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::TouchMove(Point::new(15.0, 25.0)),
            })
            .unwrap();
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::TouchUp(Point::new(15.0, 25.0)),
            })
            .unwrap();
            tx.send(OrderedInputEnvelope {
                epoch: 2,
                enqueued_at: now,
                cmd: InputCommand::PressButton(HardwareButton::Home),
            })
            .unwrap();
            drop(tx);

            run_ordered_input_worker(
                SessionId::next(),
                rx,
                rec.clone(),
                tel.clone(),
                shutdown_rx,
                None,
            )
            .await;
            let _ = shutdown_tx.send(true);

            assert_eq!(
                rec.snapshot(),
                vec!["down:10,20", "move:15,25", "up:15,25", "btn:Home"]
            );
        });
    }

    #[test]
    fn releases_active_touch_on_shutdown_to_prevent_stuck_pressed_state() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let rec = Arc::new(RecordingInput::default());
            let tel = TelemetryTracker::new();
            tel.set_session_epoch(1);
            let (_shutdown_tx, shutdown_rx) = watch::channel(false);
            let (tx, rx) = mpsc::unbounded_channel();

            tx.send(OrderedInputEnvelope {
                epoch: 1,
                enqueued_at: Instant::now(),
                cmd: InputCommand::TouchDown(Point::new(42.0, 84.0)),
            })
            .unwrap();
            // Channel closes without TouchUp (simulating abrupt close/disconnect)
            drop(tx);

            run_ordered_input_worker(SessionId::next(), rx, rec.clone(), tel, shutdown_rx, None)
                .await;

            assert_eq!(rec.snapshot(), vec!["down:42,84", "up:42,84"]);
        });
    }

    #[test]
    fn coalesces_unikey_backspace_and_vietnamese_unicode_bursts_and_folds_local_backspaces() {
        let mut s = String::from("e");
        merge_type_text(&mut s, "\u{0008}");
        merge_type_text(&mut s, "ê");
        assert_eq!(s, "ê");

        let mut s2 = String::from("\n");
        merge_type_text(&mut s2, "\u{0008}");
        assert_eq!(s2, "\n\u{0008}");

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let rec = Arc::new(RecordingInput::default());
            let tel = TelemetryTracker::new();
            tel.set_session_epoch(1);
            let (_shutdown_tx, shutdown_rx) = watch::channel(false);
            let (tx, rx) = mpsc::unbounded_channel();

            let now = Instant::now();
            for chunk in ["\u{0008}", "\u{0008}", "ư", "ơ"] {
                tx.send(OrderedInputEnvelope {
                    epoch: 1,
                    enqueued_at: now,
                    cmd: InputCommand::TypeText(chunk.to_string()),
                })
                .unwrap();
            }
            drop(tx);

            run_ordered_input_worker(SessionId::next(), rx, rec.clone(), tel, shutdown_rx, None)
                .await;

            // All 4 UniKey events must coalesce into a single type_text call
            assert_eq!(rec.snapshot(), vec!["text:\u{0008}\u{0008}ươ"]);
        });
    }

    #[test]
    fn clipboard_paste_uses_pasteboard_and_cmd_v_when_supported_else_falls_back_to_type_text() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            // 1. VNI/Telex mode with short Vietnamese text -> uses type_text (zero dtpasteboardd prompt)
            let vni_rec = Arc::new(RecordingInput {
                events: Mutex::new(Vec::new()),
                clipboard_enabled: true,
                key_actions_enabled: true,
                vn_mode: VietnameseInputMode::Vni,
            });
            let tel = TelemetryTracker::new();
            tel.set_session_epoch(1);
            let (_stx0, srx0) = watch::channel(false);
            let (tx0, rx0) = mpsc::unbounded_channel();
            tx0.send(OrderedInputEnvelope {
                epoch: 1,
                enqueued_at: Instant::now(),
                cmd: InputCommand::ClipboardPasteToPhone("Xin chào Việt Nam".to_string()),
            })
            .unwrap();
            drop(tx0);
            run_ordered_input_worker(
                SessionId::next(),
                rx0,
                vni_rec.clone(),
                tel.clone(),
                srx0,
                None,
            )
            .await;
            assert_eq!(vni_rec.snapshot(), vec!["text:Xin chào Việt Nam"]);

            // 2. Emoji text (or Pasteboard mode) -> set_clipboard + Cmd+V
            let core_rec = Arc::new(RecordingInput {
                events: Mutex::new(Vec::new()),
                clipboard_enabled: true,
                key_actions_enabled: true,
                vn_mode: VietnameseInputMode::Vni,
            });
            let (_stx, srx) = watch::channel(false);
            let (tx, rx) = mpsc::unbounded_channel();
            tx.send(OrderedInputEnvelope {
                epoch: 1,
                enqueued_at: Instant::now(),
                cmd: InputCommand::ClipboardPasteToPhone("Xin chào 🎉".to_string()),
            })
            .unwrap();
            drop(tx);
            run_ordered_input_worker(
                SessionId::next(),
                rx,
                core_rec.clone(),
                tel.clone(),
                srx,
                None,
            )
            .await;
            assert_eq!(
                core_rec.snapshot(),
                vec!["set_clip:Xin chào 🎉", "key_action:Paste"]
            );

            // 3. WDA-like backend in Pasteboard mode: clipboard supported, key_actions=false -> falls back to type_text
            let wda_rec = Arc::new(RecordingInput {
                events: Mutex::new(Vec::new()),
                clipboard_enabled: true,
                key_actions_enabled: false,
                vn_mode: VietnameseInputMode::Pasteboard,
            });
            let (_stx2, srx2) = watch::channel(false);
            let (tx2, rx2) = mpsc::unbounded_channel();
            tx2.send(OrderedInputEnvelope {
                epoch: 1,
                enqueued_at: Instant::now(),
                cmd: InputCommand::ClipboardPasteToPhone("Xin chào".to_string()),
            })
            .unwrap();
            drop(tx2);
            run_ordered_input_worker(SessionId::next(), rx2, wda_rec.clone(), tel, srx2, None)
                .await;
            assert_eq!(
                wda_rec.snapshot(),
                vec!["set_clip:Xin chào", "text:Xin chào"]
            );
        });
    }
}
