use async_trait::async_trait;
use idock_core::{
    HardwareButton, InputBackend, KeyAction, Point, Result, ScreenSize, VietnameseInputMode,
};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::watch;

const SWAP_INPUT_SINGLE_TIMEOUT: Duration = Duration::from_millis(1600);
const SWAP_INPUT_GESTURE_TIMEOUT: Duration = Duration::from_millis(4500);
const SWAP_TOUCH_RELEASE_TIMEOUT: Duration = Duration::from_millis(250);

struct ActiveBackendSlot {
    backend: Arc<dyn InputBackend>,
    generation: u64,
    recovering: bool,
    active_touch_gen: Option<(u64, Point)>,
    /// Set when `begin_recovery()` or `swap()` interrupted a live pressed gesture so trailing
    /// `TouchMove`/`TouchUp` events from the old gesture never leak onto the new backend.
    interrupted_gesture: bool,
}

/// Thread-safe hot-swappable `InputBackend` proxy so the open GPU mirror window can switch
/// seamlessly between USB CoreDevice HID and Wi-Fi CoreDevice HID without restarting,
/// while enforcing monotonic generation barriers, race-safe live-touch fast-path dispatch,
/// stuck-touch release on mid-gesture swaps, and instant cancellation of in-flight
/// requests when the underlying transport drops (Phase 2 / T02 / T04 / A14).
pub struct SwappableInputBackend {
    slot: RwLock<ActiveBackendSlot>,
    generation: AtomicU64,
    recovering: AtomicBool,
    vietnamese_mode: AtomicU8,
    gen_tx: watch::Sender<u64>,
}

impl SwappableInputBackend {
    pub fn new(initial: Arc<dyn InputBackend>) -> Self {
        let initial_mode = initial.vietnamese_input_mode().to_u8();
        let (gen_tx, _rx) = watch::channel(1u64);
        Self {
            slot: RwLock::new(ActiveBackendSlot {
                backend: initial,
                generation: 1,
                recovering: false,
                active_touch_gen: None,
                interrupted_gesture: false,
            }),
            generation: AtomicU64::new(1),
            recovering: AtomicBool::new(false),
            vietnamese_mode: AtomicU8::new(initial_mode),
            gen_tx,
        }
    }

    #[allow(dead_code)]
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    /// Marks the transport as currently switching/recovering and bumps the cancellation
    /// generation so any in-flight HID call blocked on the dead transport aborts immediately.
    /// If a live touch was pressed on the outgoing backend, triggers an asynchronous
    /// best-effort `touch_up` release so the device never gets stuck pressed.
    pub fn begin_recovery(&self) -> u64 {
        let mut stale_release: Option<(Arc<dyn InputBackend>, Point)> = None;
        let next_gen = {
            let mut guard = self
                .slot
                .write()
                .expect("SwappableInputBackend lock poisoned");
            guard.recovering = true;
            let next = guard.generation.saturating_add(1);
            guard.generation = next;
            if let Some((_, pt)) = guard.active_touch_gen.take() {
                guard.interrupted_gesture = true;
                stale_release = Some((Arc::clone(&guard.backend), pt));
            }
            self.recovering.store(true, Ordering::Release);
            self.generation.store(next, Ordering::Release);
            next
        };
        let _ = self.gen_tx.send(next_gen);
        if let Some((old_backend, pt)) = stale_release {
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.spawn(async move {
                    let _ =
                        tokio::time::timeout(SWAP_TOUCH_RELEASE_TIMEOUT, old_backend.touch_up(pt))
                            .await;
                });
            }
        }
        next_gen
    }

    pub fn swap(&self, next: Arc<dyn InputBackend>) -> u64 {
        let mode = VietnameseInputMode::from_u8(self.vietnamese_mode.load(Ordering::Acquire));
        next.set_vietnamese_input_mode(mode);
        let mut stale_release: Option<(Arc<dyn InputBackend>, Point)> = None;
        let next_gen = {
            let mut guard = self
                .slot
                .write()
                .expect("SwappableInputBackend lock poisoned");
            if let Some((_, pt)) = guard.active_touch_gen.take() {
                guard.interrupted_gesture = true;
                stale_release = Some((Arc::clone(&guard.backend), pt));
            }
            guard.backend = next;
            guard.recovering = false;
            let next_g = guard.generation.saturating_add(1);
            guard.generation = next_g;
            self.recovering.store(false, Ordering::Release);
            self.generation.store(next_g, Ordering::Release);
            next_g
        };
        let _ = self.gen_tx.send(next_gen);
        if let Some((old_backend, pt)) = stale_release {
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.spawn(async move {
                    let _ =
                        tokio::time::timeout(SWAP_TOUCH_RELEASE_TIMEOUT, old_backend.touch_up(pt))
                            .await;
                });
            }
        }
        next_gen
    }

    fn current(&self) -> Arc<dyn InputBackend> {
        self.slot
            .read()
            .expect("SwappableInputBackend lock poisoned")
            .backend
            .clone()
    }

    /// Executes an HID call on the currently active backend, racing against both transport
    /// recovery/swap cancellation (`gen_tx`) and a hard upper timeout.
    async fn run_guarded<T, F, Fut>(
        &self,
        stage: &'static str,
        timeout: Duration,
        op: F,
    ) -> Result<T>
    where
        F: FnOnce(Arc<dyn InputBackend>) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        if self.recovering.load(Ordering::Acquire) {
            return Err(idock_core::IdockError::Input(format!(
                "HID {stage} skipped while switching USB/Wi-Fi transport"
            )));
        }
        let mut gen_rx = self.gen_tx.subscribe();
        let start_gen = *gen_rx.borrow();
        let backend = self.current();

        tokio::select! {
            biased;
            changed = gen_rx.changed() => {
                if changed.is_err() || *gen_rx.borrow() != start_gen {
                    return Err(idock_core::IdockError::Input(format!(
                        "HID {stage} cancelled by transport hot-swap"
                    )));
                }
                Err(idock_core::IdockError::Input(format!("HID {stage} cancelled")))
            }
            res = tokio::time::timeout(timeout, op(backend)) => {
                match res {
                    Ok(inner) => inner,
                    Err(_) => Err(idock_core::IdockError::Input(format!(
                        "HID {stage} timed out after {}ms",
                        timeout.as_millis()
                    ))),
                }
            }
        }
    }
}

#[async_trait]
impl InputBackend for SwappableInputBackend {
    fn backend_name(&self) -> &'static str {
        "CoreDevice HID 120Hz [Auto USB/Wi-Fi]"
    }

    async fn connect(&self) -> Result<()> {
        self.run_guarded("connect", SWAP_INPUT_SINGLE_TIMEOUT, |b| async move {
            b.connect().await
        })
        .await
    }

    async fn health_check(&self) -> Result<bool> {
        if self.recovering.load(Ordering::Acquire) {
            return Ok(false);
        }
        self.run_guarded("health_check", SWAP_INPUT_SINGLE_TIMEOUT, |b| async move {
            b.health_check().await
        })
        .await
    }

    async fn screen_size(&self) -> Result<ScreenSize> {
        self.current().screen_size().await
    }

    async fn tap(&self, point: Point) -> Result<()> {
        self.run_guarded("tap", SWAP_INPUT_SINGLE_TIMEOUT, move |b| async move {
            b.tap(point).await
        })
        .await
    }

    fn supports_live_touch(&self) -> bool {
        self.current().supports_live_touch()
    }

    fn supports_clipboard(&self) -> bool {
        self.current().supports_clipboard()
    }

    fn supports_unicode_text(&self) -> bool {
        self.current().supports_unicode_text()
    }

    fn vietnamese_input_mode(&self) -> VietnameseInputMode {
        VietnameseInputMode::from_u8(self.vietnamese_mode.load(Ordering::Acquire))
    }

    fn set_vietnamese_input_mode(&self, mode: VietnameseInputMode) {
        self.vietnamese_mode.store(mode.to_u8(), Ordering::Release);
        self.current().set_vietnamese_input_mode(mode);
    }

    async fn touch_down(&self, point: Point) -> Result<()> {
        let (backend, live_fast, start_gen) = {
            let mut guard = self
                .slot
                .write()
                .expect("SwappableInputBackend lock poisoned");
            if guard.recovering {
                return Err(idock_core::IdockError::Input(
                    "HID touch_down skipped while switching USB/Wi-Fi transport".into(),
                ));
            }
            let gen = guard.generation;
            guard.active_touch_gen = Some((gen, point));
            guard.interrupted_gesture = false;
            let live = guard.backend.supports_live_touch();
            (Arc::clone(&guard.backend), live, gen)
        };
        if live_fast {
            // Fast path for non-blocking live-touch queues (CoreDeviceInputBackend): avoids
            // watch::subscribe + select! + timeout overhead on every pointer event while still
            // enforcing generation ownership atomically under `slot`.
            let res = backend.touch_down(point).await;
            if res.is_err() {
                if let Ok(mut guard) = self.slot.write() {
                    if guard.generation == start_gen {
                        guard.active_touch_gen = None;
                    }
                }
            } else if self.generation.load(Ordering::Acquire) != start_gen {
                // A hot-swap raced between slot release and `backend.touch_down().await`:
                // send an immediate release on the outgoing backend so it can never stay pressed.
                let _ =
                    tokio::time::timeout(SWAP_TOUCH_RELEASE_TIMEOUT, backend.touch_up(point)).await;
            }
            return res;
        }
        self.run_guarded(
            "touch_down",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.touch_down(point).await },
        )
        .await
    }

    async fn touch_move(&self, point: Point) -> Result<()> {
        let (backend, live_fast) = {
            let mut guard = self
                .slot
                .write()
                .expect("SwappableInputBackend lock poisoned");
            if guard.recovering {
                return Err(idock_core::IdockError::Input(
                    "HID touch_move skipped while switching USB/Wi-Fi transport".into(),
                ));
            }
            let cur_gen = guard.generation;
            if guard.interrupted_gesture {
                // Mid-gesture hot-swap interrupted this drag; ignore trailing moves until next Down.
                return Ok(());
            }
            match guard.active_touch_gen {
                Some((touch_gen, _)) if touch_gen == cur_gen => {
                    guard.active_touch_gen = Some((cur_gen, point));
                }
                Some(_) => {
                    // Hot-swap occurred mid-gesture: never inject an orphan TouchMove onto a
                    // newly swapped backend that never received the matching TouchDown.
                    return Ok(());
                }
                None => {}
            }
            let live = guard.backend.supports_live_touch();
            (Arc::clone(&guard.backend), live)
        };
        if live_fast {
            return backend.touch_move(point).await;
        }
        self.run_guarded(
            "touch_move",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.touch_move(point).await },
        )
        .await
    }

    async fn touch_up(&self, point: Point) -> Result<()> {
        let (backend, live_fast, should_deliver) = {
            let mut guard = self
                .slot
                .write()
                .expect("SwappableInputBackend lock poisoned");
            let cur_gen = guard.generation;
            let prev = guard.active_touch_gen.take();
            let was_interrupted = guard.interrupted_gesture;
            guard.interrupted_gesture = false;
            let deliver = match prev {
                Some((touch_gen, _)) => touch_gen == cur_gen && !guard.recovering,
                None => !was_interrupted && !guard.recovering,
            };
            let live = guard.backend.supports_live_touch();
            (Arc::clone(&guard.backend), live, deliver)
        };
        if !should_deliver {
            // Outgoing backend already received best-effort release in begin_recovery()/swap().
            return Ok(());
        }
        if live_fast {
            return tokio::time::timeout(SWAP_TOUCH_RELEASE_TIMEOUT, backend.touch_up(point))
                .await
                .unwrap_or_else(|_| {
                    Err(idock_core::IdockError::Input(
                        "HID touch_up timed out on fast path".into(),
                    ))
                });
        }
        self.run_guarded("touch_up", SWAP_INPUT_SINGLE_TIMEOUT, move |b| async move {
            b.touch_up(point).await
        })
        .await
    }

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()> {
        self.run_guarded("drag", SWAP_INPUT_GESTURE_TIMEOUT, move |b| async move {
            b.drag(from, to, duration_ms).await
        })
        .await
    }

    async fn pinch(&self, center: Point, scale: f64, velocity: f64) -> Result<()> {
        self.run_guarded("pinch", SWAP_INPUT_GESTURE_TIMEOUT, move |b| async move {
            b.pinch(center, scale, velocity).await
        })
        .await
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        let owned = text.to_string();
        self.run_guarded(
            "type_text",
            SWAP_INPUT_GESTURE_TIMEOUT,
            move |b| async move { b.type_text(&owned).await },
        )
        .await
    }

    async fn send_key_action(&self, action: KeyAction) -> Result<bool> {
        self.run_guarded(
            "send_key_action",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.send_key_action(action).await },
        )
        .await
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()> {
        self.run_guarded(
            "press_button",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.press_button(button).await },
        )
        .await
    }

    async fn get_clipboard(&self) -> Result<String> {
        self.run_guarded("get_clipboard", SWAP_INPUT_SINGLE_TIMEOUT, |b| async move {
            b.get_clipboard().await
        })
        .await
    }

    async fn set_clipboard(&self, text: &str) -> Result<()> {
        let owned = text.to_string();
        self.run_guarded(
            "set_clipboard",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.set_clipboard(&owned).await },
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idock_core::TelemetryTracker;
    use idock_input::MockInputBackend;
    use std::sync::Mutex;

    struct HangingDeadUsbBackend;

    #[async_trait]
    impl InputBackend for HangingDeadUsbBackend {
        fn backend_name(&self) -> &'static str {
            "HangingDeadUsbTest"
        }
        async fn connect(&self) -> Result<()> {
            std::future::pending().await
        }
        async fn health_check(&self) -> Result<bool> {
            std::future::pending().await
        }
        async fn screen_size(&self) -> Result<ScreenSize> {
            Ok(ScreenSize::new(393, 852))
        }
        async fn tap(&self, _point: Point) -> Result<()> {
            std::future::pending().await
        }
        async fn drag(&self, _from: Point, _to: Point, _duration_ms: u64) -> Result<()> {
            std::future::pending().await
        }
        async fn pinch(&self, _center: Point, _scale: f64, _velocity: f64) -> Result<()> {
            std::future::pending().await
        }
        async fn type_text(&self, _text: &str) -> Result<()> {
            std::future::pending().await
        }
        async fn press_button(&self, _button: HardwareButton) -> Result<()> {
            std::future::pending().await
        }
        async fn get_clipboard(&self) -> Result<String> {
            std::future::pending().await
        }
        async fn set_clipboard(&self, _text: &str) -> Result<()> {
            std::future::pending().await
        }
    }

    #[test]
    fn swappable_input_backend_bumps_monotonic_generation_on_swap() {
        let tel = TelemetryTracker::new();
        let touch = Arc::new(Mutex::new(None));
        let b1: Arc<dyn InputBackend> = Arc::new(MockInputBackend::new(
            ScreenSize::new(393, 852),
            Arc::clone(&touch),
            tel.clone(),
        ));
        let b2: Arc<dyn InputBackend> =
            Arc::new(MockInputBackend::new(ScreenSize::new(393, 852), touch, tel));
        let swappable = SwappableInputBackend::new(b1);
        assert_eq!(swappable.generation(), 1);
        let gen2 = swappable.swap(b2);
        assert_eq!(gen2, 2);
        assert_eq!(swappable.generation(), 2);
    }

    #[tokio::test]
    async fn usb_unplug_cancels_hanging_hid_call_and_recovers_all_inputs_on_wifi() {
        let tel = TelemetryTracker::new();
        let touch = Arc::new(Mutex::new(None));
        let dead_usb: Arc<dyn InputBackend> = Arc::new(HangingDeadUsbBackend);
        let live_wifi: Arc<dyn InputBackend> =
            Arc::new(MockInputBackend::new(ScreenSize::new(393, 852), touch, tel));
        let swappable = Arc::new(SwappableInputBackend::new(dead_usb));

        // 1. Start a tap() that blocks indefinitely on the dead USB socket
        let s1 = Arc::clone(&swappable);
        let inflight = tokio::spawn(async move { s1.tap(Point::new(100.0, 200.0)).await });
        tokio::time::sleep(Duration::from_millis(25)).await;

        // 2. USB unplug triggers begin_recovery() -> in-flight tap must abort immediately
        let t0 = std::time::Instant::now();
        swappable.begin_recovery();
        let aborted = tokio::time::timeout(Duration::from_millis(250), inflight)
            .await
            .expect("in-flight dead-USB HID call must cancel on begin_recovery")
            .unwrap();
        assert!(aborted.is_err());
        assert!(t0.elapsed() < Duration::from_millis(200));

        // 3. During recovery, calls fail fast instead of blocking
        assert!(swappable.press_button(HardwareButton::Home).await.is_err());

        // 4. After Wi-Fi reconnect swaps backend, tap/drag/pinch/type_text/press_button all work!
        swappable.swap(live_wifi);
        swappable.tap(Point::new(120.0, 300.0)).await.unwrap();
        swappable
            .drag(Point::new(50.0, 400.0), Point::new(250.0, 400.0), 80)
            .await
            .unwrap();
        swappable
            .pinch(Point::new(196.0, 426.0), 1.5, 1.0)
            .await
            .unwrap();
        swappable.type_text("hello").await.unwrap();
        swappable.press_button(HardwareButton::Home).await.unwrap();
        swappable.press_button(HardwareButton::Lock).await.unwrap();
    }

    #[derive(Default)]
    struct RecordingLiveBackend {
        events: Mutex<Vec<String>>,
    }

    impl RecordingLiveBackend {
        fn events(&self) -> Vec<String> {
            self.events.lock().unwrap().clone()
        }
    }

    #[async_trait]
    impl InputBackend for RecordingLiveBackend {
        fn backend_name(&self) -> &'static str {
            "RecordingLiveTest"
        }
        fn supports_live_touch(&self) -> bool {
            true
        }
        async fn connect(&self) -> Result<()> {
            Ok(())
        }
        async fn health_check(&self) -> Result<bool> {
            Ok(true)
        }
        async fn screen_size(&self) -> Result<ScreenSize> {
            Ok(ScreenSize::new(393, 852))
        }
        async fn tap(&self, _point: Point) -> Result<()> {
            Ok(())
        }
        async fn touch_down(&self, point: Point) -> Result<()> {
            self.events
                .lock()
                .unwrap()
                .push(format!("down:{},{}", point.x as i32, point.y as i32));
            Ok(())
        }
        async fn touch_move(&self, point: Point) -> Result<()> {
            self.events
                .lock()
                .unwrap()
                .push(format!("move:{},{}", point.x as i32, point.y as i32));
            Ok(())
        }
        async fn touch_up(&self, point: Point) -> Result<()> {
            self.events
                .lock()
                .unwrap()
                .push(format!("up:{},{}", point.x as i32, point.y as i32));
            Ok(())
        }
        async fn drag(&self, _from: Point, _to: Point, _duration_ms: u64) -> Result<()> {
            Ok(())
        }
        async fn pinch(&self, _center: Point, _scale: f64, _velocity: f64) -> Result<()> {
            Ok(())
        }
        async fn type_text(&self, _text: &str) -> Result<()> {
            Ok(())
        }
        async fn press_button(&self, _button: HardwareButton) -> Result<()> {
            Ok(())
        }
        async fn get_clipboard(&self) -> Result<String> {
            Ok(String::new())
        }
        async fn set_clipboard(&self, _text: &str) -> Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn mid_gesture_hotswap_releases_old_backend_and_prevents_orphan_moves_or_stuck_touch() {
        let old_b = Arc::new(RecordingLiveBackend::default());
        let new_b = Arc::new(RecordingLiveBackend::default());
        let swappable = Arc::new(SwappableInputBackend::new(old_b.clone()));

        // Start a gesture on old_b
        swappable
            .touch_down(Point::new(100.0, 200.0))
            .await
            .unwrap();
        swappable
            .touch_move(Point::new(110.0, 210.0))
            .await
            .unwrap();

        // Hot-swap occurs MID-GESTURE (before TouchUp!)
        swappable.begin_recovery();
        // Moves during recovery fail fast
        assert!(swappable
            .touch_move(Point::new(120.0, 220.0))
            .await
            .is_err());
        swappable.swap(new_b.clone());

        // Let the spawned best-effort release on old_b execute
        tokio::time::sleep(Duration::from_millis(20)).await;

        // Trailing TouchUp from the interrupted gesture must NOT inject an orphan Up onto new_b,
        // and old_b must have received its automatic release at the last known position (110, 210)!
        swappable.touch_up(Point::new(130.0, 230.0)).await.unwrap();
        assert_eq!(
            old_b.events(),
            vec!["down:100,200", "move:110,210", "up:110,210"],
            "old backend must be released automatically on mid-gesture hot-swap"
        );

        // Next complete gesture on new_b works normally (Down -> Move -> Up)
        swappable.touch_down(Point::new(50.0, 60.0)).await.unwrap();
        swappable.touch_move(Point::new(55.0, 65.0)).await.unwrap();
        swappable.touch_up(Point::new(60.0, 70.0)).await.unwrap();
        assert_eq!(new_b.events(), vec!["down:50,60", "move:55,65", "up:60,70"]);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn concurrent_live_touch_and_hotswap_stress_never_leaves_stuck_touch() {
        let initial = Arc::new(RecordingLiveBackend::default());
        let swappable = Arc::new(SwappableInputBackend::new(initial.clone()));
        let backends = Arc::new(Mutex::new(vec![initial]));

        let s_touch = Arc::clone(&swappable);
        let touch_task = tokio::spawn(async move {
            for i in 0..200u32 {
                let x = (50 + (i % 200)) as f64;
                let y = (100 + (i % 300)) as f64;
                let _ = s_touch.touch_down(Point::new(x, y)).await;
                for step in 1..=4 {
                    let _ = s_touch
                        .touch_move(Point::new(x + step as f64 * 3.0, y + step as f64 * 2.0))
                        .await;
                    if step == 2 {
                        tokio::task::yield_now().await;
                    }
                }
                let _ = s_touch.touch_up(Point::new(x + 12.0, y + 8.0)).await;
            }
        });

        let s_swap = Arc::clone(&swappable);
        let b_swap = Arc::clone(&backends);
        let swap_task = tokio::spawn(async move {
            for _ in 0..40 {
                s_swap.begin_recovery();
                tokio::task::yield_now().await;
                let next = Arc::new(RecordingLiveBackend::default());
                b_swap.lock().unwrap().push(Arc::clone(&next));
                s_swap.swap(next);
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        });

        touch_task.await.unwrap();
        swap_task.await.unwrap();
        // Wait briefly for any spawned best-effort releases to finish.
        tokio::time::sleep(Duration::from_millis(50)).await;

        let all = backends.lock().unwrap();
        let mut total_downs = 0usize;
        for (idx, b) in all.iter().enumerate() {
            let evs = b.events();
            let mut pressed = false;
            for ev in &evs {
                if ev.starts_with("down:") {
                    pressed = true;
                    total_downs += 1;
                } else if ev.starts_with("up:") {
                    pressed = false;
                }
            }
            assert!(
                !pressed,
                "backend #{idx} was left stuck pressed after concurrent hot-swap stress: {evs:?}"
            );
        }
        assert!(
            total_downs > 0,
            "stress test must exercise real touch gestures across swaps"
        );
    }
}
