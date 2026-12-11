use crate::session_recovery::{
    classify_pump_error, select_matching_usb_device, PumpExit, RecoveryBudget, SessionFault,
};
use async_trait::async_trait;
use idock_core::{
    ConnectionType, HardwareButton, InputBackend, KeyAction, LiveAudioController, Point, Result,
    ScreenSize, SessionState, StreamingProfile, TelemetryTracker, VideoFrame, VideoSource,
    VietnameseInputMode,
};
use idock_ios::{
    inspect_usb_device, is_wifi_pairing_revoked_error, list_saved_wireless_meta,
    probe_cached_wireless_endpoint, start_coredevice_mirror_session,
    start_wireless_coredevice_mirror_session, wake_ios_remote_pairing_over_usb,
    CoreDeviceMirrorSession, UsbmuxdClient,
};
use idock_video::{
    is_any_audio_decoder_available, spawn_coredevice_audio_engine, CoreDeviceHevcVideoSource,
};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::{oneshot, watch, Notify};
use tracing::{info, warn};

const SWAP_INPUT_SINGLE_TIMEOUT: Duration = Duration::from_millis(1600);
const SWAP_INPUT_GESTURE_TIMEOUT: Duration = Duration::from_millis(4500);

// CoreDevice `audioSystemOutput` is pre-fader with respect to iOS media volume:
// lowering iPhone speaker volume via 16 HID VolumeDown notches silences the physical speaker
// while Windows PC audio continues playing at full level. NEVER send HID Mute (0x0C/0xE2),
// which silences BOTH the iPhone speaker and the PC CoreDevice audio stream.
const IPHONE_AUTO_SILENCE_INITIAL_DELAY: Duration = Duration::from_millis(350);
const IPHONE_AUTO_SILENCE_STEP_GAP: Duration = Duration::from_millis(15);
const IPHONE_SILENCE_VOL_DOWN_STEPS: usize = 16;
const IPHONE_RESTORE_VOL_UP_STEPS: usize = 6;

/// Thread-safe hot-swappable `InputBackend` proxy so the open GPU mirror window can switch
/// seamlessly between USB CoreDevice HID and Wi-Fi CoreDevice HID without restarting,
/// while enforcing monotonic generation barriers and instant cancellation of in-flight
/// requests when the underlying transport drops (Phase 2 / T02 / T04 / A14).
pub struct SwappableInputBackend {
    inner: RwLock<Arc<dyn InputBackend>>,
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
            inner: RwLock::new(initial),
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
    pub fn begin_recovery(&self) -> u64 {
        self.recovering.store(true, Ordering::Release);
        let next_gen = self
            .generation
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1);
        let _ = self.gen_tx.send(next_gen);
        next_gen
    }

    pub fn swap(&self, next: Arc<dyn InputBackend>) -> u64 {
        let mode = VietnameseInputMode::from_u8(self.vietnamese_mode.load(Ordering::Acquire));
        next.set_vietnamese_input_mode(mode);
        if let Ok(mut guard) = self.inner.write() {
            *guard = next;
        }
        self.recovering.store(false, Ordering::Release);
        let next_gen = self
            .generation
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1);
        let _ = self.gen_tx.send(next_gen);
        next_gen
    }

    fn current(&self) -> Arc<dyn InputBackend> {
        self.inner
            .read()
            .expect("SwappableInputBackend lock poisoned")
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
        self.vietnamese_mode
            .store(mode.to_u8(), Ordering::Release);
        self.current().set_vietnamese_input_mode(mode);
    }

    async fn touch_down(&self, point: Point) -> Result<()> {
        self.run_guarded(
            "touch_down",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.touch_down(point).await },
        )
        .await
    }

    async fn touch_move(&self, point: Point) -> Result<()> {
        self.run_guarded(
            "touch_move",
            SWAP_INPUT_SINGLE_TIMEOUT,
            move |b| async move { b.touch_move(point).await },
        )
        .await
    }

    async fn touch_up(&self, point: Point) -> Result<()> {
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

#[derive(Debug, Clone)]
pub enum ActiveTransport {
    Usb { udid: String },
    Wifi { udid: String },
}

struct RunningPump {
    session_stop_tx: watch::Sender<bool>,
    decoder_stop_tx: watch::Sender<bool>,
    ended_rx: oneshot::Receiver<PumpExit>,
    ended: bool,
}

impl RunningPump {
    #[allow(clippy::too_many_arguments)]
    fn spawn(
        session: CoreDeviceMirrorSession,
        frame_tx: watch::Sender<Option<VideoFrame>>,
        seq_counter: Arc<AtomicU64>,
        audio_ctrl: LiveAudioController,
        streaming_profile: StreamingProfile,
        telemetry: TelemetryTracker,
        generation: u64,
    ) -> Self {
        let session_stop_tx = session.stop_tx;
        let (decoder_stop_tx, decoder_stop_rx) = watch::channel(false);
        let (ended_tx, ended_rx) = oneshot::channel();

        let source: Box<dyn VideoSource> = Box::new(
            CoreDeviceHevcVideoSource::new(session.hevc_rx, telemetry.clone())
                .with_queued_bytes(session.hevc_queued_bytes)
                .with_seq_counter(seq_counter)
                .with_session_epoch(generation),
        );
        telemetry.set_session_epoch(generation);

        // Spawn generation-scoped Production CoreDevice Native Audio Engine (Phase 3)
        // when `audio_rx` has not already been consumed by an explicit CLI `--poc-audio` hook.
        if let Some(audio_rx) = session.audio_rx {
            let _audio_handle = spawn_coredevice_audio_engine(
                audio_rx,
                decoder_stop_rx.clone(),
                audio_ctrl,
                session.av_sync,
                generation,
                streaming_profile,
                telemetry.clone(),
            );
        }

        tokio::spawn(async move {
            let exit = match source.run(frame_tx, decoder_stop_rx).await {
                Ok(()) => PumpExit::Stopped,
                Err(e) => {
                    let detail = e.to_string();
                    let class = classify_pump_error(&detail);
                    warn!(
                        "CoreDevice HEVC decoder pump exited (gen={}, class={:?}): {}",
                        generation, class, detail
                    );
                    PumpExit::Fault(SessionFault {
                        class,
                        stage: "decoder_pump".to_string(),
                        generation,
                        detail,
                    })
                }
            };
            let _ = ended_tx.send(exit);
        });

        Self {
            session_stop_tx,
            decoder_stop_tx,
            ended_rx,
            ended: false,
        }
    }

    async fn stop_cleanly(self, wait_limit: Duration) {
        let _ = self.session_stop_tx.send(true);
        let _ = self.decoder_stop_tx.send(true);
        if !self.ended && !wait_limit.is_zero() {
            // Wait briefly for DisplayService stop_media_stream() & decoder teardown
            let _ = tokio::time::timeout(wait_limit, self.ended_rx).await;
        }
    }
}

/// Spawns the Seamless USB <-> Wi-Fi Hot-Swap supervisor task for a live CoreDevice window.
///
/// Behavior:
/// - **USB -> Wi-Fi**: If the USB cable is unplugged (or USB session drops), immediately switches
///   the active video + 120Hz HID input channels to Wi-Fi Zero-WDA without closing the window.
/// - **Wi-Fi -> USB**: If running on Wi-Fi and the USB cable is newly plugged in, cleanly hands
///   off video + HID to USB Zero-WDA for lowest latency and highest bitrate.
#[allow(clippy::too_many_arguments)]
pub fn spawn_hotswap_supervisor(
    rt_handle: &tokio::runtime::Handle,
    usbmuxd_addr: String,
    initial_transport: ActiveTransport,
    initial_session: CoreDeviceMirrorSession,
    swappable_input: Arc<SwappableInputBackend>,
    audio_ctrl: LiveAudioController,
    streaming_profile: StreamingProfile,
    frame_tx: watch::Sender<Option<VideoFrame>>,
    mut window_shutdown: watch::Receiver<bool>,
    retry_now: Option<Arc<Notify>>,
    telemetry: TelemetryTracker,
) {
    let rt_handle = rt_handle.clone();
    let _ = std::thread::Builder::new()
        .name("idock-hotswap".to_string())
        .stack_size(4 * 1024 * 1024)
        .spawn(move || {
            rt_handle.block_on(async move {
        let seq_counter = Arc::new(AtomicU64::new(0));
        let mux = UsbmuxdClient::new(&usbmuxd_addr);

        let mut transport = initial_transport;
        let mut generation: u64 = 1;
        let mut recovery_budget = RecoveryBudget::default();
        update_telemetry_label(&telemetry, &transport);

        // Background Wi-Fi endpoint pre-warmer: while streaming over USB, quietly wake iOS's
        // `remotepairingdeviced` Wi-Fi listener via USB (using existing keys, zero popup) and
        // refresh `last_known_ip:last_known_port` in `meta.json` so unplugging USB connects
        // over direct TCP fast-path (<500ms) even after overnight iPhone sleep.
        if let ActiveTransport::Usb { ref udid } = transport {
            if !udid.is_empty() && !list_saved_wireless_meta().is_empty() {
                let prewarm_udid = udid.clone();
                let prewarm_mux_addr = usbmuxd_addr.clone();
                let mut prewarm_shutdown = window_shutdown.clone();
                tokio::spawn(async move {
                    let prewarm_mux = UsbmuxdClient::new(&prewarm_mux_addr);
                    let mut woke_remote_pairing = false;
                    let mut delay = Duration::from_millis(800);
                    loop {
                        tokio::select! {
                            res = prewarm_shutdown.changed() => {
                                if res.is_err() || *prewarm_shutdown.borrow() {
                                    break;
                                }
                            }
                            _ = tokio::time::sleep(delay) => {
                                if !woke_remote_pairing {
                                    if let Some((_, dev_id)) =
                                        find_usb_device(prewarm_mux.clone(), prewarm_udid.clone()).await
                                    {
                                        woke_remote_pairing = wake_ios_remote_pairing_over_usb(
                                            &prewarm_mux_addr,
                                            &prewarm_udid,
                                            dev_id,
                                        )
                                        .await;
                                    }
                                }
                                let _ = probe_cached_wireless_endpoint(
                                    &prewarm_udid,
                                    Duration::from_millis(1800),
                                )
                                .await;
                                delay = Duration::from_secs(45);
                            }
                        }
                    }
                });
            }
        }

        // Remember whether USB was already physically connected at startup so an explicit
        // `--wifi` launch while plugged in does not immediately bounce back to USB until re-plugged.
        let mut usb_was_present = match &transport {
            ActiveTransport::Usb { .. } => true,
            ActiveTransport::Wifi { udid } => find_usb_device(mux.clone(), udid.clone()).await.is_some(),
        };

        let has_coredevice_audio = initial_session.audio_rx.is_some();

        let mut pump = Some(RunningPump::spawn(
            initial_session,
            frame_tx.clone(),
            Arc::clone(&seq_counter),
            audio_ctrl.clone(),
            streaming_profile,
            telemetry.clone(),
            generation,
        ));

        if has_coredevice_audio {
            let auto_silence_input: Arc<dyn InputBackend> = swappable_input.clone();
            let auto_silence_audio_ctrl = audio_ctrl.clone();
            let auto_silence_shutdown = window_shutdown.clone();
            let decoder_available = is_any_audio_decoder_available();
            tokio::spawn(async move {
                run_iphone_speaker_auto_silence(
                    auto_silence_input,
                    auto_silence_audio_ctrl,
                    auto_silence_shutdown,
                    decoder_available,
                    IPHONE_AUTO_SILENCE_INITIAL_DELAY,
                    IPHONE_AUTO_SILENCE_STEP_GAP,
                )
                .await;
            });
        }

        let mut poll_tick = tokio::time::interval(Duration::from_millis(450));
        poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Consume the immediate initial tick
        poll_tick.tick().await;

        loop {
            if *window_shutdown.borrow() {
                break;
            }

            let mut need_reconnect = false;
            let mut terminal_error: Option<String> = None;
            let mut want_usb_upgrade: Option<(String, u32)> = None;

            if let Some(active_pump) = pump.as_mut() {
                tokio::select! {
                    res = window_shutdown.changed() => {
                        if res.is_err() || *window_shutdown.borrow() {
                            break;
                        }
                    }
                    exit_res = &mut active_pump.ended_rx => {
                        active_pump.ended = true;
                        match exit_res {
                            Ok(PumpExit::Fault(fault)) if !fault.class.is_retryable() => {
                                warn!(
                                    "Permanent {:?} fault in gen {} -> stopping recovery immediately (F06): {}",
                                    fault.class, fault.generation, fault.detail
                                );
                                terminal_error = Some(fault.detail);
                            }
                            Ok(PumpExit::Fault(fault)) => {
                                warn!(
                                    "Active {:?} CoreDevice stream fault ({:?}, gen={}) -> initiating bounded hot-swap recovery",
                                    transport, fault.class, fault.generation
                                );
                                need_reconnect = true;
                            }
                            Ok(PumpExit::Stopped) | Err(_) => {
                                warn!(
                                    "Active {:?} CoreDevice stream ended unexpectedly -> initiating bounded hot-swap recovery",
                                    transport
                                );
                                need_reconnect = true;
                            }
                        }
                    }
                    _ = poll_tick.tick() => {
                        match &transport {
                            ActiveTransport::Usb { udid } => {
                                if find_usb_device(mux.clone(), udid.clone()).await.is_none() {
                                    info!("HOT-SWAP: USB cable unplugged -> failing over to Wi-Fi Zero-WDA...");
                                    usb_was_present = false;
                                    need_reconnect = true;
                                }
                            }
                            ActiveTransport::Wifi { udid } => {
                                let usb_now = find_usb_device(mux.clone(), udid.clone()).await;
                                match (usb_was_present, usb_now) {
                                    (false, Some((found_udid, dev_id))) => {
                                        usb_was_present = true;
                                        info!("HOT-SWAP: USB cable plugged in -> preparing seamless upgrade to USB Zero-WDA...");
                                        want_usb_upgrade = Some((found_udid, dev_id));
                                    }
                                    (true, None) => {
                                        usb_was_present = false;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            } else {
                need_reconnect = true;
            }

            if let Some(err_msg) = terminal_error {
                telemetry.reset_live_metrics();
                telemetry.record_error(err_msg);
                telemetry.set_state(SessionState::Error);
                if let Some(old_pump) = pump.take() {
                    old_pump.stop_cleanly(Duration::from_millis(450)).await;
                }
                // Wait cleanly until the user closes the mirror window
                while !*window_shutdown.borrow() {
                    if window_shutdown.changed().await.is_err() {
                        break;
                    }
                }
                break;
            }

            if *window_shutdown.borrow() {
                break;
            }

            // 1. Seamless Wi-Fi -> USB Upgrade
            if let Some((usb_udid, dev_id)) = want_usb_upgrade {
                // Give usbmuxd + CoreDeviceProxy a brief moment to settle after cable insertion
                tokio::time::sleep(Duration::from_millis(650)).await;
                if *window_shutdown.borrow() {
                    break;
                }
                let usb_ready = match inspect_usb_device(&usbmuxd_addr, &usb_udid, dev_id).await {
                    Ok(p) => p.coredevice_has_display_stream && p.coredevice_has_hid,
                    Err(e) => {
                        warn!("USB inspect after plug-in failed ({e}); staying on Wi-Fi");
                        false
                    }
                };
                if usb_ready {
                    telemetry.reset_live_metrics();
                    telemetry.set_state(SessionState::Recovering);
                    telemetry.set_backends("Switching Wi-Fi -> USB...", "CoreDevice HID 120Hz");
                    swappable_input.begin_recovery();
                    if let Some(old_pump) = pump.take() {
                        old_pump.stop_cleanly(Duration::from_millis(450)).await;
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    match start_coredevice_mirror_session(
                        &usbmuxd_addr,
                        &usb_udid,
                        dev_id,
                        telemetry.clone(),
                    )
                    .await
                    {
                        Ok(usb_session) => {
                            generation = generation.saturating_add(1);
                            recovery_budget.reset();
                            swappable_input.swap(usb_session.input.clone());
                            telemetry.set_session_epoch(generation);
                            transport = ActiveTransport::Usb { udid: usb_udid };
                            update_telemetry_label(&telemetry, &transport);
                            pump = Some(RunningPump::spawn(
                                usb_session,
                                frame_tx.clone(),
                                Arc::clone(&seq_counter),
                                audio_ctrl.clone(),
                                streaming_profile,
                                telemetry.clone(),
                                generation,
                            ));
                            info!("HOT-SWAP COMPLETE (gen={generation}): Now streaming & controlling over USB Zero-WDA!");
                            continue;
                        }
                        Err(e) => {
                            warn!("USB upgrade handoff failed ({e}); reconnecting automatically...");
                            need_reconnect = true;
                        }
                    }
                }
            }

            // 2. Seamless USB -> Wi-Fi Failover (Fast-Path TCP cache + bounded burst + passive standby + manual retry — F06/F07/ADR-08)
            if need_reconnect {
                let was_usb_unplug = matches!(transport, ActiveTransport::Usb { .. }) && !usb_was_present;
                telemetry.reset_live_metrics();
                telemetry.set_state(SessionState::Recovering);
                telemetry.set_backends(
                    if was_usb_unplug {
                        "Đang chuyển sang Wi-Fi..."
                    } else {
                        "Đang kết nối lại..."
                    },
                    "CoreDevice HID 120Hz",
                );
                // Immediately cancel any in-flight HID calls wedged on the dead USB socket
                swappable_input.begin_recovery();
                if let Some(old_pump) = pump.take() {
                    // When the USB cable is physically unplugged, waiting 450ms for stop_media_stream()
                    // on the dead USB socket only adds latency — signal stop and move to Wi-Fi immediately.
                    let wait = if was_usb_unplug {
                        Duration::from_millis(80)
                    } else {
                        Duration::from_millis(450)
                    };
                    old_pump.stop_cleanly(wait).await;
                }

                let target_udid = match &transport {
                    ActiveTransport::Usb { udid } | ActiveTransport::Wifi { udid } => udid.clone(),
                };
                recovery_budget.reset();
                let mut recovered = false;
                let mut in_standby = false;
                let mut wifi_revoked = false;
                let mut standby_ticks: u32 = 0;
                let mut last_wifi_err: Option<String> = None;

                loop {
                    if *window_shutdown.borrow() {
                        break;
                    }

                    if !in_standby {
                        telemetry.record_reconnect();
                    }

                    // Always prefer USB if the EXACT bound device is present & ready (F07)
                    if let Some((usb_udid, dev_id)) =
                        find_usb_device(mux.clone(), target_udid.clone()).await
                    {
                        if let Ok(p) = inspect_usb_device(&usbmuxd_addr, &usb_udid, dev_id).await {
                            if p.coredevice_has_display_stream && p.coredevice_has_hid {
                                if let Ok(usb_session) = start_coredevice_mirror_session(
                                    &usbmuxd_addr,
                                    &usb_udid,
                                    dev_id,
                                    telemetry.clone(),
                                )
                                .await
                                {
                                    generation = generation.saturating_add(1);
                                    usb_was_present = true;
                                    swappable_input.swap(usb_session.input.clone());
                                    telemetry.set_session_epoch(generation);
                                    transport = ActiveTransport::Usb { udid: usb_udid };
                                    update_telemetry_label(&telemetry, &transport);
                                    pump = Some(RunningPump::spawn(
                                        usb_session,
                                        frame_tx.clone(),
                                        Arc::clone(&seq_counter),
                                        audio_ctrl.clone(),
                                        streaming_profile,
                                        telemetry.clone(),
                                        generation,
                                    ));
                                    info!("HOT-SWAP COMPLETE (gen={generation}): Reconnected over USB Zero-WDA!");
                                    recovered = true;
                                    break;
                                }
                            }
                        }
                    }

                    // Otherwise seamlessly fail over to Wireless Zero-WDA for the EXACT same paired UDID.
                    // In low-power standby, probe Wi-Fi on every 2nd tick (~6s) to avoid mDNS spam.
                    let try_wifi_now = !wifi_revoked && (!in_standby || (standby_ticks % 2 == 0));
                    let has_wifi_pair = !wifi_revoked && !list_saved_wireless_meta().is_empty();
                    if try_wifi_now && has_wifi_pair {
                        let udid_opt = if target_udid.is_empty() {
                            None
                        } else {
                            Some(target_udid.as_str())
                        };
                        match start_wireless_coredevice_mirror_session(
                            None,
                            udid_opt,
                            telemetry.clone(),
                        )
                        .await
                        {
                            Ok(w) => {
                                generation = generation.saturating_add(1);
                                usb_was_present = false;
                                swappable_input.swap(w.session.input.clone());
                                telemetry.set_session_epoch(generation);
                                transport = ActiveTransport::Wifi { udid: w.udid };
                                update_telemetry_label(&telemetry, &transport);
                                pump = Some(RunningPump::spawn(
                                    w.session,
                                    frame_tx.clone(),
                                    Arc::clone(&seq_counter),
                                    audio_ctrl.clone(),
                                    streaming_profile,
                                    telemetry.clone(),
                                    generation,
                                ));
                                info!(
                                    "HOT-SWAP COMPLETE (gen={generation}): Seamlessly switched to Wi-Fi Zero-WDA ({} @ {})!",
                                    w.device_name, w.ip
                                );
                                recovered = true;
                                break;
                            }
                            Err(e) => {
                                let raw_err = e.to_string();
                                let concise = summarize_wifi_failover_error(&raw_err);
                                warn!("Wi-Fi failover attempt failed: {e}");
                                last_wifi_err = Some(concise.clone());
                                if is_wifi_pairing_revoked_error(&raw_err) {
                                    warn!(
                                        "Wi-Fi RemotePairing was revoked by iPhone; stopping Wi-Fi retries until re-paired via USB"
                                    );
                                    wifi_revoked = true;
                                    in_standby = true;
                                    standby_ticks = 0;
                                    telemetry.record_error(concise);
                                    telemetry.set_state(SessionState::Error);
                                    telemetry.set_backends(
                                        "Wi-Fi đã bị hủy ghép đôi — Cắm USB để ghép lại",
                                        "CoreDevice HID 120Hz",
                                    );
                                }
                            }
                        }
                    } else if !in_standby && !has_wifi_pair {
                        warn!("No saved Wi-Fi pairing found (run `idock wifi-pair` once via USB for automatic Wi-Fi failover). Waiting for USB...");
                        last_wifi_err = Some(
                            "Chưa ghép đôi Wi-Fi — cắm cáp USB và bấm 'Ghép Wi-Fi' 1 lần.".into(),
                        );
                    }

                    let sleep_delay = if !in_standby {
                        if let Some(delay) = recovery_budget.next_delay() {
                            if recovery_budget.attempts >= 2 {
                                if let Some(ref reason) = last_wifi_err {
                                    telemetry.record_error(reason.clone());
                                }
                            }
                            warn!(
                                "Recovery attempt {}/{} pending; retrying in {}ms...",
                                recovery_budget.attempts,
                                recovery_budget.max_attempts,
                                delay.as_millis()
                            );
                            delay
                        } else {
                            in_standby = true;
                            standby_ticks = 0;
                            let msg = last_wifi_err.clone().unwrap_or_else(|| {
                                "Chưa thấy iPhone trên Wi-Fi — mở khóa iPhone hoặc cắm lại cáp USB."
                                    .to_string()
                            });
                            warn!("Fast recovery burst exhausted; entering standby: {msg}");
                            telemetry.record_error(msg);
                            telemetry.set_state(SessionState::Recovering);
                            telemetry.set_backends(
                                "Mất tín hiệu — Đang chờ Wi-Fi/USB...",
                                "CoreDevice HID 120Hz",
                            );
                            RecoveryBudget::standby_poll_interval()
                        }
                    } else {
                        standby_ticks = standby_ticks.wrapping_add(1);
                        RecoveryBudget::standby_poll_interval()
                    };

                    if let Some(ref notify) = retry_now {
                        tokio::select! {
                            res = window_shutdown.changed() => {
                                if res.is_err() || *window_shutdown.borrow() {
                                    break;
                                }
                            }
                            _ = notify.notified() => {
                                info!("Manual 'Thử lại Wi-Fi ngay' requested -> running immediate recovery burst");
                                in_standby = false;
                                wifi_revoked = false;
                                standby_ticks = 0;
                                recovery_budget.reset();
                                telemetry.set_state(SessionState::Recovering);
                                telemetry.set_backends(
                                    "Đang thử lại Wi-Fi...",
                                    "CoreDevice HID 120Hz",
                                );
                            }
                            _ = tokio::time::sleep(sleep_delay) => {}
                        }
                    } else {
                        tokio::select! {
                            res = window_shutdown.changed() => {
                                if res.is_err() || *window_shutdown.borrow() {
                                    break;
                                }
                            }
                            _ = tokio::time::sleep(sleep_delay) => {}
                        }
                    }
                }

                if !recovered {
                    break;
                }
            }
        }

        if let Some(old_pump) = pump.take() {
            old_pump.stop_cleanly(Duration::from_millis(450)).await;
        }
            });
        });
}

fn summarize_wifi_failover_error(raw: &str) -> String {
    let loc = idock_core::localize_error_str(raw);
    format!("[{}] {}", loc.code, loc.message_vi)
}

async fn find_usb_device(mux: UsbmuxdClient, bound_udid: String) -> Option<(String, u32)> {
    let devs = mux.list_devices().await.ok()?;
    let usb_devs: Vec<(String, u32)> = devs
        .into_iter()
        .filter(|d| d.connection_type == ConnectionType::Usb)
        .map(|d| (d.udid, d.device_id))
        .collect();
    select_matching_usb_device(&usb_devs, &bound_udid).map(|(u, id)| (u.to_string(), id))
}

fn update_telemetry_label(telemetry: &TelemetryTracker, transport: &ActiveTransport) {
    match transport {
        ActiveTransport::Usb { .. } => {
            telemetry.set_backends("USB Zero-WDA HEVC", "CoreDevice HID 120Hz [USB]");
        }
        ActiveTransport::Wifi { .. } => {
            telemetry.set_backends("Wi-Fi Zero-WDA HEVC", "CoreDevice HID 120Hz [Wi-Fi]");
        }
    }
}

async fn wait_for_shutdown(shutdown: &mut watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow_and_update() {
            return;
        }
        if shutdown.changed().await.is_err() {
            return;
        }
    }
}

async fn ramp_iphone_volume(
    input: &Arc<dyn InputBackend>,
    button: HardwareButton,
    steps: usize,
    step_gap: Duration,
    window_shutdown: &mut watch::Receiver<bool>,
) -> usize {
    debug_assert!(
        matches!(button, HardwareButton::VolumeDown | HardwareButton::VolumeUp),
        "CoreDevice auto-silence must never send HardwareButton::Mute"
    );
    let mut sent = 0usize;
    for i in 0..steps {
        if *window_shutdown.borrow() {
            break;
        }
        let press_res = tokio::select! {
            biased;
            _ = wait_for_shutdown(window_shutdown) => {
                break;
            }
            res = input.press_button(button) => res,
        };
        match press_res {
            Ok(()) => {
                sent += 1;
            }
            Err(e) => {
                warn!(
                    "CoreDevice auto-silence {:?} stopped at step {}/{}: {}",
                    button,
                    i + 1,
                    steps,
                    e
                );
                break;
            }
        }
        if i + 1 < steps && !step_gap.is_zero() {
            tokio::select! {
                biased;
                _ = wait_for_shutdown(window_shutdown) => {
                    break;
                }
                _ = tokio::time::sleep(step_gap) => {}
            }
        }
    }
    sent
}

async fn run_iphone_speaker_auto_silence(
    input: Arc<dyn InputBackend>,
    audio_ctrl: LiveAudioController,
    mut window_shutdown: watch::Receiver<bool>,
    decoder_available: bool,
    initial_delay: Duration,
    step_gap: Duration,
) {
    if !decoder_available {
        return;
    }

    if !initial_delay.is_zero() {
        tokio::select! {
            biased;
            _ = wait_for_shutdown(&mut window_shutdown) => return,
            _ = tokio::time::sleep(initial_delay) => {}
        }
    }
    if *window_shutdown.borrow() {
        return;
    }

    let mut ctrl_rx = audio_ctrl.subscribe();
    let mut silenced = false;

    loop {
        let state = ctrl_rx.borrow_and_update().clone();
        let want_silenced = state.enabled && state.auto_mute_iphone_on_connect;

        if want_silenced && !silenced {
            let sent = ramp_iphone_volume(
                &input,
                HardwareButton::VolumeDown,
                IPHONE_SILENCE_VOL_DOWN_STEPS,
                step_gap,
                &mut window_shutdown,
            )
            .await;
            if *window_shutdown.borrow() {
                return;
            }
            if sent > 0 {
                silenced = true;
                info!(
                    "CoreDevice auto-silence: lowered iPhone speaker volume to 0% ({} VolumeDown steps; PC audio remains active)",
                    sent
                );
            }
            if ctrl_rx.has_changed().unwrap_or(false) {
                continue;
            }
        } else if !want_silenced && silenced {
            let sent = ramp_iphone_volume(
                &input,
                HardwareButton::VolumeUp,
                IPHONE_RESTORE_VOL_UP_STEPS,
                step_gap,
                &mut window_shutdown,
            )
            .await;
            silenced = false;
            if sent > 0 {
                info!(
                    "CoreDevice auto-silence: restored iPhone speaker volume ({} VolumeUp steps)",
                    sent
                );
            }
            if *window_shutdown.borrow() {
                return;
            }
            if ctrl_rx.has_changed().unwrap_or(false) {
                continue;
            }
        }

        tokio::select! {
            biased;
            _ = wait_for_shutdown(&mut window_shutdown) => break,
            res = ctrl_rx.changed() => {
                if res.is_err() {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    struct RecordingButtonBackend {
        buttons: Arc<Mutex<Vec<HardwareButton>>>,
    }

    #[async_trait]
    impl InputBackend for RecordingButtonBackend {
        fn backend_name(&self) -> &'static str {
            "RecordingButtonBackend"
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
        async fn drag(&self, _from: Point, _to: Point, _duration_ms: u64) -> Result<()> {
            Ok(())
        }
        async fn pinch(&self, _center: Point, _scale: f64, _velocity: f64) -> Result<()> {
            Ok(())
        }
        async fn type_text(&self, _text: &str) -> Result<()> {
            Ok(())
        }
        async fn press_button(&self, button: HardwareButton) -> Result<()> {
            self.buttons.lock().unwrap().push(button);
            Ok(())
        }
        async fn get_clipboard(&self) -> Result<String> {
            Ok(String::new())
        }
        async fn set_clipboard(&self, _text: &str) -> Result<()> {
            Ok(())
        }
    }

    async fn wait_until_len(buttons: &Arc<Mutex<Vec<HardwareButton>>>, expected: usize) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        while tokio::time::Instant::now() < deadline {
            if buttons.lock().unwrap().len() >= expected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test]
    async fn auto_silence_lowers_volume_on_connect_restores_on_pc_audio_off_and_stays_quiet_on_disconnect(
    ) {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let input: Arc<dyn InputBackend> = Arc::new(RecordingButtonBackend {
            buttons: Arc::clone(&recorded),
        });
        let ctrl = LiveAudioController::new(idock_core::AudioControlState::default());
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let handle = tokio::spawn(run_iphone_speaker_auto_silence(
            input,
            ctrl.clone(),
            shutdown_rx,
            true,
            Duration::from_millis(1),
            Duration::from_millis(0),
        ));

        wait_until_len(&recorded, IPHONE_SILENCE_VOL_DOWN_STEPS).await;
        {
            let btns = recorded.lock().unwrap();
            assert_eq!(btns.len(), IPHONE_SILENCE_VOL_DOWN_STEPS);
            assert!(btns.iter().all(|b| *b == HardwareButton::VolumeDown));
            assert!(!btns.contains(&HardwareButton::Mute));
        }

        // Changing PC volume/mute must NOT re-trigger iPhone volume changes
        ctrl.set_volume(0.5);
        ctrl.set_muted(true);
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert_eq!(recorded.lock().unwrap().len(), IPHONE_SILENCE_VOL_DOWN_STEPS);

        // Turning PC audio OFF mid-session restores iPhone speaker (~6 VolumeUp steps)
        ctrl.set_enabled(false);
        wait_until_len(
            &recorded,
            IPHONE_SILENCE_VOL_DOWN_STEPS + IPHONE_RESTORE_VOL_UP_STEPS,
        )
        .await;
        {
            let btns = recorded.lock().unwrap();
            assert_eq!(
                btns.len(),
                IPHONE_SILENCE_VOL_DOWN_STEPS + IPHONE_RESTORE_VOL_UP_STEPS
            );
            assert!(btns[IPHONE_SILENCE_VOL_DOWN_STEPS..]
                .iter()
                .all(|b| *b == HardwareButton::VolumeUp));
        }

        // Re-enabling PC audio silences iPhone speaker again
        ctrl.set_enabled(true);
        let expected_after_reenable =
            IPHONE_SILENCE_VOL_DOWN_STEPS * 2 + IPHONE_RESTORE_VOL_UP_STEPS;
        wait_until_len(&recorded, expected_after_reenable).await;
        assert_eq!(recorded.lock().unwrap().len(), expected_after_reenable);

        // Closing mirror window keeps iPhone safely quiet (no VolumeUp on disconnect)
        let _ = shutdown_tx.send(true);
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .expect("auto-silence task must exit promptly on shutdown")
            .unwrap();
        assert_eq!(recorded.lock().unwrap().len(), expected_after_reenable);
    }

    #[tokio::test]
    async fn auto_silence_skips_when_decoder_missing_or_setting_disabled() {
        // 1. Missing decoder -> never silences iPhone
        let recorded_no_dec = Arc::new(Mutex::new(Vec::new()));
        let input_no_dec: Arc<dyn InputBackend> = Arc::new(RecordingButtonBackend {
            buttons: Arc::clone(&recorded_no_dec),
        });
        let ctrl1 = LiveAudioController::new(idock_core::AudioControlState::default());
        let (_stx1, srx1) = watch::channel(false);
        run_iphone_speaker_auto_silence(
            input_no_dec,
            ctrl1,
            srx1,
            false,
            Duration::from_millis(1),
            Duration::from_millis(0),
        )
        .await;
        assert!(recorded_no_dec.lock().unwrap().is_empty());

        // 2. Setting disabled -> never silences until enabled; toggling off restores
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let input: Arc<dyn InputBackend> = Arc::new(RecordingButtonBackend {
            buttons: Arc::clone(&recorded),
        });
        let ctrl2 = LiveAudioController::new(idock_core::AudioControlState {
            auto_mute_iphone_on_connect: false,
            ..Default::default()
        });
        let (stx2, srx2) = watch::channel(false);
        let handle = tokio::spawn(run_iphone_speaker_auto_silence(
            input,
            ctrl2.clone(),
            srx2,
            true,
            Duration::from_millis(1),
            Duration::from_millis(0),
        ));
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(recorded.lock().unwrap().is_empty());

        // Turning auto_mute ON mid-session silences iPhone
        ctrl2.set_auto_mute_iphone_on_connect(true);
        wait_until_len(&recorded, IPHONE_SILENCE_VOL_DOWN_STEPS).await;
        assert_eq!(recorded.lock().unwrap().len(), IPHONE_SILENCE_VOL_DOWN_STEPS);

        // Turning auto_mute OFF mid-session restores iPhone
        ctrl2.set_auto_mute_iphone_on_connect(false);
        wait_until_len(
            &recorded,
            IPHONE_SILENCE_VOL_DOWN_STEPS + IPHONE_RESTORE_VOL_UP_STEPS,
        )
        .await;
        assert_eq!(
            recorded.lock().unwrap().len(),
            IPHONE_SILENCE_VOL_DOWN_STEPS + IPHONE_RESTORE_VOL_UP_STEPS
        );

        let _ = stx2.send(true);
        handle.await.unwrap();
    }
}
