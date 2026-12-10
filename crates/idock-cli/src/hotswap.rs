use async_trait::async_trait;
use idock_core::{
    ConnectionType, HardwareButton, InputBackend, Point, Result, ScreenSize, SessionState,
    TelemetryTracker, VideoFrame, VideoSource,
};
use idock_ios::{
    inspect_usb_device, list_saved_wireless_meta, start_coredevice_mirror_session,
    start_wireless_coredevice_mirror_session, CoreDeviceMirrorSession, UsbmuxdClient,
};
use idock_video::CoreDeviceHevcVideoSource;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::{oneshot, watch};
use tracing::{info, warn};

/// Thread-safe hot-swappable `InputBackend` proxy so the open GPU mirror window can switch
/// seamlessly between USB CoreDevice HID and Wi-Fi CoreDevice HID without restarting.
pub struct SwappableInputBackend {
    inner: RwLock<Arc<dyn InputBackend>>,
}

impl SwappableInputBackend {
    pub fn new(initial: Arc<dyn InputBackend>) -> Self {
        Self {
            inner: RwLock::new(initial),
        }
    }

    pub fn swap(&self, next: Arc<dyn InputBackend>) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = next;
        }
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
    ended_rx: oneshot::Receiver<()>,
    ended: bool,
}

impl RunningPump {
    fn spawn(
        session: CoreDeviceMirrorSession,
        frame_tx: watch::Sender<Option<VideoFrame>>,
        seq_counter: Arc<AtomicU64>,
        telemetry: TelemetryTracker,
    ) -> Self {
        let session_stop_tx = session.stop_tx;
        let (decoder_stop_tx, decoder_stop_rx) = watch::channel(false);
        let (ended_tx, ended_rx) = oneshot::channel();

        let source: Box<dyn VideoSource> = Box::new(
            CoreDeviceHevcVideoSource::new(session.hevc_rx, telemetry).with_seq_counter(seq_counter),
        );

        tokio::spawn(async move {
            if let Err(e) = source.run(frame_tx, decoder_stop_rx).await {
                warn!("CoreDevice HEVC decoder pump exited: {e}");
            }
            let _ = ended_tx.send(());
        });

        Self {
            session_stop_tx,
            decoder_stop_tx,
            ended_rx,
            ended: false,
        }
    }

    async fn stop_cleanly(self) {
        let _ = self.session_stop_tx.send(true);
        let _ = self.decoder_stop_tx.send(true);
        if !self.ended {
            // Wait briefly for DisplayService stop_media_stream() & decoder teardown
            let _ = tokio::time::timeout(Duration::from_millis(450), self.ended_rx).await;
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
pub fn spawn_hotswap_supervisor(
    rt_handle: &tokio::runtime::Handle,
    usbmuxd_addr: String,
    initial_transport: ActiveTransport,
    initial_session: CoreDeviceMirrorSession,
    swappable_input: Arc<SwappableInputBackend>,
    frame_tx: watch::Sender<Option<VideoFrame>>,
    mut window_shutdown: watch::Receiver<bool>,
    telemetry: TelemetryTracker,
) {
    let rt_handle = rt_handle.clone();
    let _ = std::thread::Builder::new()
        .name("idock-hotswap".to_string())
        .spawn(move || {
            rt_handle.block_on(async move {
        let seq_counter = Arc::new(AtomicU64::new(0));
        let mux = UsbmuxdClient::new(&usbmuxd_addr);

        let mut transport = initial_transport;
        update_telemetry_label(&telemetry, &transport);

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
        ));

        let mut poll_tick = tokio::time::interval(Duration::from_millis(850));
        poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Consume the immediate initial tick
        poll_tick.tick().await;

        loop {
            if *window_shutdown.borrow() {
                break;
            }

            let mut need_reconnect = false;
            let mut want_usb_upgrade: Option<(String, u32)> = None;

            if let Some(active_pump) = pump.as_mut() {
                tokio::select! {
                    res = window_shutdown.changed() => {
                        if res.is_err() || *window_shutdown.borrow() {
                            break;
                        }
                    }
                    _ = &mut active_pump.ended_rx => {
                        warn!("Active {:?} CoreDevice stream ended unexpectedly -> initiating hot-swap reconnect", transport);
                        active_pump.ended = true;
                        need_reconnect = true;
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
                    telemetry.set_state(SessionState::Recovering);
                    telemetry.set_backends("Switching Wi-Fi -> USB...", "CoreDevice HID 120Hz");
                    if let Some(old_pump) = pump.take() {
                        old_pump.stop_cleanly().await;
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
                            swappable_input.swap(usb_session.input.clone());
                            transport = ActiveTransport::Usb { udid: usb_udid };
                            update_telemetry_label(&telemetry, &transport);
                            pump = Some(RunningPump::spawn(
                                usb_session,
                                frame_tx.clone(),
                                Arc::clone(&seq_counter),
                                telemetry.clone(),
                            ));
                            info!("HOT-SWAP COMPLETE: Now streaming & controlling over USB Zero-WDA!");
                            continue;
                        }
                        Err(e) => {
                            warn!("USB upgrade handoff failed ({e}); reconnecting automatically...");
                            need_reconnect = true;
                        }
                    }
                }
            }

            // 2. Seamless USB -> Wi-Fi Failover (or automatic reconnect if either link drops)
            if need_reconnect {
                telemetry.set_state(SessionState::Recovering);
                telemetry.set_backends("Reconnecting (USB/Wi-Fi)...", "CoreDevice HID 120Hz");
                if let Some(old_pump) = pump.take() {
                    old_pump.stop_cleanly().await;
                }

                let target_udid = match &transport {
                    ActiveTransport::Usb { udid } | ActiveTransport::Wifi { udid } => udid.clone(),
                };

                loop {
                    if *window_shutdown.borrow() {
                        break;
                    }

                    // Always prefer USB if cable is present & ready
                    if let Some((usb_udid, dev_id)) = find_usb_device(mux.clone(), target_udid.clone()).await {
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
                                    usb_was_present = true;
                                    swappable_input.swap(usb_session.input.clone());
                                    transport = ActiveTransport::Usb { udid: usb_udid };
                                    update_telemetry_label(&telemetry, &transport);
                                    pump = Some(RunningPump::spawn(
                                        usb_session,
                                        frame_tx.clone(),
                                        Arc::clone(&seq_counter),
                                        telemetry.clone(),
                                    ));
                                    info!("HOT-SWAP COMPLETE: Reconnected over USB Zero-WDA!");
                                    break;
                                }
                            }
                        }
                    }

                    // Otherwise seamlessly fail over to Wireless Zero-WDA if paired
                    if !list_saved_wireless_meta().is_empty() {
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
                                usb_was_present = false;
                                swappable_input.swap(w.session.input.clone());
                                transport = ActiveTransport::Wifi { udid: w.udid };
                                update_telemetry_label(&telemetry, &transport);
                                pump = Some(RunningPump::spawn(
                                    w.session,
                                    frame_tx.clone(),
                                    Arc::clone(&seq_counter),
                                    telemetry.clone(),
                                ));
                                info!(
                                    "HOT-SWAP COMPLETE: Seamlessly switched to Wi-Fi Zero-WDA ({} @ {})!",
                                    w.device_name, w.ip
                                );
                                break;
                            }
                            Err(e) => {
                                warn!("Wi-Fi failover attempt pending ({e}); retrying in 1.2s...");
                            }
                        }
                    } else {
                        warn!("No saved Wi-Fi pairing found (run `idock wifi-pair` once via USB for automatic Wi-Fi failover). Waiting for USB...");
                    }

                    tokio::select! {
                        res = window_shutdown.changed() => {
                            if res.is_err() || *window_shutdown.borrow() {
                                break;
                            }
                        }
                        _ = tokio::time::sleep(Duration::from_millis(1200)) => {}
                    }
                }
            }
        }

        if let Some(old_pump) = pump.take() {
            old_pump.stop_cleanly().await;
        }
            });
        });
}

async fn find_usb_device(mux: UsbmuxdClient, preferred_udid: String) -> Option<(String, u32)> {
    let devs = mux.list_devices().await.ok()?;
    let usb_devs: Vec<_> = devs
        .into_iter()
        .filter(|d| d.connection_type == ConnectionType::Usb)
        .collect();
    if !preferred_udid.is_empty() {
        if let Some(m) = usb_devs.iter().find(|d| d.udid == preferred_udid) {
            return Some((m.udid.clone(), m.device_id));
        }
    }
    usb_devs.first().map(|d| (d.udid.clone(), d.device_id))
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
