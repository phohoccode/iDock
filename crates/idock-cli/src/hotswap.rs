use crate::session_recovery::{
    classify_pump_error, select_matching_usb_device, PumpExit, RecoveryBudget, SessionFault,
};
use async_trait::async_trait;
use idock_core::{
    ConnectionType, HardwareButton, InputBackend, Point, Result, ScreenSize, SessionState,
    TelemetryTracker, VideoFrame, VideoSource,
};
use idock_ios::{
    inspect_usb_device, list_saved_wireless_meta, probe_cached_wireless_endpoint,
    start_coredevice_mirror_session, start_wireless_coredevice_mirror_session,
    wake_ios_remote_pairing_over_usb, CoreDeviceMirrorSession, UsbmuxdClient,
};
use idock_video::CoreDeviceHevcVideoSource;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::{oneshot, watch, Notify};
use tracing::{info, warn};

/// Thread-safe hot-swappable `InputBackend` proxy so the open GPU mirror window can switch
/// seamlessly between USB CoreDevice HID and Wi-Fi CoreDevice HID without restarting,
/// while enforcing monotonic generation barriers (T02 / T04 / A14).
pub struct SwappableInputBackend {
    inner: RwLock<Arc<dyn InputBackend>>,
    generation: AtomicU64,
}

impl SwappableInputBackend {
    pub fn new(initial: Arc<dyn InputBackend>) -> Self {
        Self {
            inner: RwLock::new(initial),
            generation: AtomicU64::new(1),
        }
    }

    #[allow(dead_code)]
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn swap(&self, next: Arc<dyn InputBackend>) -> u64 {
        let next_gen = self
            .generation
            .fetch_add(1, Ordering::AcqRel)
            .saturating_add(1);
        if let Ok(mut guard) = self.inner.write() {
            *guard = next;
        }
        next_gen
    }

    fn current(&self) -> Arc<dyn InputBackend> {
        self.inner
            .read()
            .expect("SwappableInputBackend lock poisoned")
            .clone()
    }
}

#[async_trait]
impl InputBackend for SwappableInputBackend {
    fn backend_name(&self) -> &'static str {
        "CoreDevice HID 120Hz [Auto USB/Wi-Fi]"
    }

    async fn connect(&self) -> Result<()> {
        self.current().connect().await
    }

    async fn health_check(&self) -> Result<bool> {
        self.current().health_check().await
    }

    async fn screen_size(&self) -> Result<ScreenSize> {
        self.current().screen_size().await
    }

    async fn tap(&self, point: Point) -> Result<()> {
        self.current().tap(point).await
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

    async fn touch_down(&self, point: Point) -> Result<()> {
        self.current().touch_down(point).await
    }

    async fn touch_move(&self, point: Point) -> Result<()> {
        self.current().touch_move(point).await
    }

    async fn touch_up(&self, point: Point) -> Result<()> {
        self.current().touch_up(point).await
    }

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()> {
        self.current().drag(from, to, duration_ms).await
    }

    async fn pinch(&self, center: Point, scale: f64, velocity: f64) -> Result<()> {
        self.current().pinch(center, scale, velocity).await
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        self.current().type_text(text).await
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()> {
        self.current().press_button(button).await
    }

    async fn get_clipboard(&self) -> Result<String> {
        self.current().get_clipboard().await
    }

    async fn set_clipboard(&self, text: &str) -> Result<()> {
        self.current().set_clipboard(text).await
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
    fn spawn(
        session: CoreDeviceMirrorSession,
        frame_tx: watch::Sender<Option<VideoFrame>>,
        seq_counter: Arc<AtomicU64>,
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

        let mut pump = Some(RunningPump::spawn(
            initial_session,
            frame_tx.clone(),
            Arc::clone(&seq_counter),
            telemetry.clone(),
            generation,
        ));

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
                            transport = ActiveTransport::Usb { udid: usb_udid };
                            update_telemetry_label(&telemetry, &transport);
                            pump = Some(RunningPump::spawn(
                                usb_session,
                                frame_tx.clone(),
                                Arc::clone(&seq_counter),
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
                                    transport = ActiveTransport::Usb { udid: usb_udid };
                                    update_telemetry_label(&telemetry, &transport);
                                    pump = Some(RunningPump::spawn(
                                        usb_session,
                                        frame_tx.clone(),
                                        Arc::clone(&seq_counter),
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
                    let try_wifi_now = !in_standby || (standby_ticks % 2 == 0);
                    let has_wifi_pair = !list_saved_wireless_meta().is_empty();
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
                                transport = ActiveTransport::Wifi { udid: w.udid };
                                update_telemetry_label(&telemetry, &transport);
                                pump = Some(RunningPump::spawn(
                                    w.session,
                                    frame_tx.clone(),
                                    Arc::clone(&seq_counter),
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
                                let concise = summarize_wifi_failover_error(&e.to_string());
                                warn!("Wi-Fi failover attempt failed: {e}");
                                last_wifi_err = Some(concise);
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

#[cfg(test)]
mod tests {
    use super::*;
    use idock_input::MockInputBackend;
    use std::sync::Mutex;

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
}
