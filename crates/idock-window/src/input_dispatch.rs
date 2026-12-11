//! Strict-FIFO ordered HID input dispatcher with safe Move-only coalescing,
//! monotonic session-epoch barriers, and stuck-touch release on teardown (T04 / A02 / A14 / S05 / S18).

use idock_core::{HardwareButton, InputBackend, Point, TelemetryTracker};
use idock_input::DesktopClipboard;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, watch};
use tracing::{info, warn};

const INPUT_RELEASE_TIMEOUT: Duration = Duration::from_millis(250);
const INPUT_SINGLE_CMD_TIMEOUT: Duration = Duration::from_millis(2000);
const INPUT_GESTURE_CMD_TIMEOUT: Duration = Duration::from_millis(5000);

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
    TypeText(String),
    PressButton(HardwareButton),
    ClipboardCopyFromPhone,
    ClipboardPasteToPhone(String),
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
    pub(crate) fn spawn(
        rt_handle: &Handle,
        input: Arc<dyn InputBackend>,
        telemetry: TelemetryTracker,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let worker_tel = telemetry.clone();
        rt_handle.spawn(run_ordered_input_worker(rx, input, worker_tel, shutdown_rx));
        Self { tx, telemetry }
    }

    pub(crate) fn send(&self, cmd: InputCommand) {
        let epoch = self.telemetry.snapshot().session_epoch;
        let _ = self.tx.send(OrderedInputEnvelope {
            epoch,
            enqueued_at: Instant::now(),
            cmd,
        });
    }
}

async fn run_ordered_input_worker(
    mut rx: mpsc::UnboundedReceiver<OrderedInputEnvelope>,
    input: Arc<dyn InputBackend>,
    telemetry: TelemetryTracker,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut active_touch_down = false;
    let mut last_touch_pt = Point::new(0.0, 0.0);
    let mut last_seen_epoch = telemetry.snapshot().session_epoch;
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

        let live_epoch = telemetry.snapshot().session_epoch;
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
            InputCommand::TypeText(text) => {
                match tokio::time::timeout(INPUT_GESTURE_CMD_TIMEOUT, input.type_text(&text)).await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => warn!("Input type_text failed: {e}"),
                    Err(_) => warn!("Input type_text timed out"),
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
                    if let Ok(Ok(text)) =
                        tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.get_clipboard()).await
                    {
                        if !text.is_empty() {
                            let _ = DesktopClipboard::set_text(&text);
                            info!("Synced clipboard iPhone -> PC ({} chars)", text.len());
                        }
                    }
                }
            }
            InputCommand::ClipboardPasteToPhone(text) => {
                if input.supports_clipboard() {
                    let _ =
                        tokio::time::timeout(INPUT_SINGLE_CMD_TIMEOUT, input.set_clipboard(&text))
                            .await;
                }
                let _ =
                    tokio::time::timeout(INPUT_GESTURE_CMD_TIMEOUT, input.type_text(&text)).await;
                info!("Pasted clipboard PC -> iPhone ({} chars)", text.len());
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
            _text: &'life1 str,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'async_trait>>
        where
            'life0: 'async_trait,
            'life1: 'async_trait,
            Self: 'async_trait,
        {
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

            run_ordered_input_worker(rx, rec.clone(), tel.clone(), shutdown_rx).await;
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

            run_ordered_input_worker(rx, rec.clone(), tel, shutdown_rx).await;

            assert_eq!(rec.snapshot(), vec!["down:42,84", "up:42,84"]);
        });
    }
}
