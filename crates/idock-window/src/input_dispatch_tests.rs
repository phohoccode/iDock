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

        run_ordered_input_worker(SessionId::next(), rx, rec.clone(), tel, shutdown_rx, None).await;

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

        run_ordered_input_worker(SessionId::next(), rx, rec.clone(), tel, shutdown_rx, None).await;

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
        run_ordered_input_worker(SessionId::next(), rx2, wda_rec.clone(), tel, srx2, None).await;
        assert_eq!(
            wda_rec.snapshot(),
            vec!["set_clip:Xin chào", "text:Xin chào"]
        );
    });
}
