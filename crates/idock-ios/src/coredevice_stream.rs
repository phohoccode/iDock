use crate::inspect::make_usbmuxd_provider;
use async_trait::async_trait;
use idevice::services::core_device::display_stream::{
    build_frame_ack, build_keyframe_request, build_liveness, build_rctl, build_screen_audio_offer,
    build_screen_video_offer, build_start_audio_parameters, build_start_video_parameters, is_rtcp,
    parse_answer_media_blob, CallInfoBlob, DisplayServiceClient, HevcDepacketizer, ReportBlock,
    RtpPacket, SenderReport,
};
use idevice::services::core_device::hid::{
    ButtonState, DigitizerEdge, DigitizerEventType, DigitizerTarget, IndigoHidClient,
    TouchscreenContact, UniversalHidServiceClient, TOUCHSCREEN_STATE_CONTACT,
    TOUCHSCREEN_STATE_RELEASE,
};
use idevice::services::core_device::{
    DataInclusionPolicy, PasteboardServiceClient, GENERAL_PASTEBOARD,
};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::rsd::RsdHandshake;
use idevice::{IdeviceService, ReadWrite, RsdService};
use idock_core::{
    inspect_hevc_annex_b, vietnamese_char_for_mode, AvSyncTracker, ClockAnchor,
    CompressedAccessUnit, CoreDeviceAudioPacket, HardwareButton, IdockError, InputBackend,
    KeyAction, Point, Result, RtcpSrClockMapper, ScreenSize, TelemetryTracker, TimestampProvenance,
    VietnameseInputMode,
};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch, Mutex};
use tracing::{debug, info, warn};

/// Bounded compressed HEVC queue budget (T03 / A02 / S02): max 16 complete AUs and 4 MiB total.
const MAX_COMPRESSED_QUEUE_UNITS: usize = 16;
const MAX_COMPRESSED_QUEUE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
enum LiveTouchCmd {
    Down(Point),
    Move(Point),
    Up(Point),
}

const HID_LOCK_TIMEOUT: Duration = Duration::from_millis(800);
const HID_SINGLE_OP_TIMEOUT: Duration = Duration::from_millis(1200);
const HID_STEP_OP_TIMEOUT: Duration = Duration::from_millis(700);
const HID_MOD_LEFT_SHIFT: u64 = 0xE1;
const HID_MOD_LEFT_GUI: u64 = 0xE3;
const CLIPBOARD_RESTORE_IDLE_DELAY: Duration = Duration::from_millis(800);
const CLIPBOARD_BACKUP_INLINE_THRESHOLD: i64 = 256 * 1024;
const CLIPBOARD_BACKUP_TIMEOUT: Duration = Duration::from_millis(400);
const UNICODE_PASTE_SETTLE_DELAY: Duration = Duration::from_millis(25);

#[derive(Debug, Clone)]
enum ClipboardBackup {
    Text(String),
    Image { uti: &'static str, bytes: Vec<u8> },
    Empty,
}

#[derive(Debug, Default)]
struct SavedClipboardState {
    backup: Option<ClipboardBackup>,
    generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TextRun {
    AsciiHid(String),
    UnicodePaste(String),
}

/// Races an async HID operation against both `timeout` and session teardown (`stop_rx`),
/// preventing any abrupt USB unplug or half-open Wi-Fi socket from wedging the input dispatcher.
async fn run_hid_op<T, F>(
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
async fn lock_hid<'a, T>(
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

/// Zero-WDA Native CoreDevice Input Backend (`dtuhidd` via `UniversalHidServiceClient` +
/// `IndigoHidClient`) with a dedicated strict-FIFO 120Hz live-touch worker and
/// transport-switch cancellation.
pub struct CoreDeviceInputBackend {
    screen_size: ScreenSize,
    uhid: Arc<Mutex<UniversalHidServiceClient<Box<dyn ReadWrite>>>>,
    indigo: Arc<Mutex<Option<IndigoHidClient<Box<dyn ReadWrite>>>>>,
    pasteboard: Arc<Mutex<Option<PasteboardServiceClient<Box<dyn ReadWrite>>>>>,
    pasteboard_available: bool,
    vietnamese_mode: AtomicU8,
    saved_clipboard: Arc<StdMutex<SavedClipboardState>>,
    unicode_drop_warned: AtomicBool,
    touch_tx: mpsc::UnboundedSender<LiveTouchCmd>,
    stop_rx: watch::Receiver<bool>,
    telemetry: TelemetryTracker,
}

impl CoreDeviceInputBackend {
    /// Converts logical screen coordinates `(0..width, 0..height)` into `mainTouchscreen`'s
    /// normalized 16-bit HID digitizer coordinate space `(0..65535, 0..65535)`.
    fn to_hid_xy_with_size(screen_size: ScreenSize, point: Point) -> (u16, u16) {
        let nx = (point.x / screen_size.width.max(1) as f64).clamp(0.0, 1.0);
        let ny = (point.y / screen_size.height.max(1) as f64).clamp(0.0, 1.0);
        ((nx * 65535.0).round() as u16, (ny * 65535.0).round() as u16)
    }

    fn to_hid_xy(&self, point: Point) -> (u16, u16) {
        Self::to_hid_xy_with_size(self.screen_size, point)
    }

    fn is_stopped(&self) -> bool {
        *self.stop_rx.borrow()
    }
}

#[async_trait]
impl InputBackend for CoreDeviceInputBackend {
    fn backend_name(&self) -> &'static str {
        "CoreDevice Native HID 120Hz (Zero-WDA)"
    }

    async fn connect(&self) -> Result<()> {
        Ok(())
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(!self.is_stopped())
    }

    async fn screen_size(&self) -> Result<ScreenSize> {
        Ok(self.screen_size)
    }

    async fn tap(&self, point: Point) -> Result<()> {
        let t0 = Instant::now();
        let (x, y) = self.to_hid_xy(point);
        debug!(
            "CoreDevice HID tap logical=({:.1},{:.1}) -> hid16=({x},{y})",
            point.x, point.y
        );
        let mut stop_rx = self.stop_rx.clone();
        let mut uhid = lock_hid(&self.uhid, &mut stop_rx, "tap").await?;
        run_hid_op(&mut stop_rx, HID_SINGLE_OP_TIMEOUT, "tap", uhid.tap(x, y)).await?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    fn supports_live_touch(&self) -> bool {
        true
    }

    fn supports_clipboard(&self) -> bool {
        self.pasteboard_available
    }

    fn supports_unicode_text(&self) -> bool {
        true
    }

    fn vietnamese_input_mode(&self) -> VietnameseInputMode {
        VietnameseInputMode::from_u8(self.vietnamese_mode.load(Ordering::Acquire))
    }

    fn set_vietnamese_input_mode(&self, mode: VietnameseInputMode) {
        self.vietnamese_mode.store(mode.to_u8(), Ordering::Release);
        info!("CoreDevice Vietnamese input mode set to {:?}", mode);
    }

    async fn touch_down(&self, point: Point) -> Result<()> {
        if self.is_stopped() {
            return Err(IdockError::Input("HID session closed".into()));
        }
        self.touch_tx
            .send(LiveTouchCmd::Down(point))
            .map_err(|_| IdockError::Input("live touch worker stopped".into()))
    }

    async fn touch_move(&self, point: Point) -> Result<()> {
        if self.is_stopped() {
            return Err(IdockError::Input("HID session closed".into()));
        }
        self.touch_tx
            .send(LiveTouchCmd::Move(point))
            .map_err(|_| IdockError::Input("live touch worker stopped".into()))
    }

    async fn touch_up(&self, point: Point) -> Result<()> {
        if self.is_stopped() {
            return Err(IdockError::Input("HID session closed".into()));
        }
        self.touch_tx
            .send(LiveTouchCmd::Up(point))
            .map_err(|_| IdockError::Input("live touch worker stopped".into()))
    }

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()> {
        let t0 = Instant::now();
        let h = self.screen_size.height.max(1) as f64;

        // Bottom Home Indicator swipe:
        // - Fast swipe up (< 320ms)  -> Single Home (exit app to Home Screen)
        // - Swipe up & hold (>= 320ms) -> Double Home (open App Switcher)
        if from.y >= h * 0.90 && (from.y - to.y) >= h * 0.10 {
            if duration_ms >= 320 {
                info!("Bottom Home-bar swipe-and-hold ({duration_ms}ms) -> opening App Switcher");
                self.press_button(HardwareButton::AppSwitcher).await?;
            } else {
                info!("Bottom Home-bar fast swipe ({duration_ms}ms) -> triggering native iOS Home");
                self.press_button(HardwareButton::Home).await?;
            }
            self.telemetry
                .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
            return Ok(());
        }

        let (x1, y1) = self.to_hid_xy(from);
        let (x2, y2) = self.to_hid_xy(to);
        let steps = ((duration_ms / 16).clamp(6, 30)) as u32;
        let delay = (duration_ms / steps as u64).clamp(6, 25);
        let total_timeout = Duration::from_millis((duration_ms + 1500).clamp(1800, 4000));

        let mut stop_rx = self.stop_rx.clone();
        let mut uhid = lock_hid(&self.uhid, &mut stop_rx, "drag").await?;
        run_hid_op(
            &mut stop_rx,
            total_timeout,
            "drag",
            uhid.drag(x1, y1, x2, y2, steps, delay),
        )
        .await?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    async fn pinch(&self, center: Point, scale: f64, _velocity: f64) -> Result<()> {
        let t0 = Instant::now();
        let start_off = 55.0_f64;
        let end_off = (start_off * scale).clamp(15.0, 180.0);
        let steps = 10u32;

        let mut stop_rx = self.stop_rx.clone();
        let mut uhid = lock_hid(&self.uhid, &mut stop_rx, "pinch").await?;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let off = start_off + (end_off - start_off) * t;
            let (x1, y1) = self.to_hid_xy(Point::new(center.x - off, center.y));
            let (x2, y2) = self.to_hid_xy(Point::new(center.x + off, center.y));
            let c1 = TouchscreenContact {
                identity: 0,
                touching: true,
                x: x1,
                y: y1,
            };
            let c2 = TouchscreenContact {
                identity: 1,
                touching: true,
                x: x2,
                y: y2,
            };
            run_hid_op(
                &mut stop_rx,
                HID_STEP_OP_TIMEOUT,
                "pinch",
                uhid.send_multitouch(&[c1, c2], None),
            )
            .await?;
            tokio::select! {
                biased;
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() {
                        return Err(IdockError::Input("CoreDevice HID pinch: cancelled".into()));
                    }
                }
                _ = tokio::time::sleep(Duration::from_millis(14)) => {}
            }
        }
        let (rx1, ry1) = self.to_hid_xy(Point::new(center.x - end_off, center.y));
        let (rx2, ry2) = self.to_hid_xy(Point::new(center.x + end_off, center.y));
        let release = [
            TouchscreenContact {
                identity: 0,
                touching: false,
                x: rx1,
                y: ry1,
            },
            TouchscreenContact {
                identity: 1,
                touching: false,
                x: rx2,
                y: ry2,
            },
        ];
        run_hid_op(
            &mut stop_rx,
            HID_STEP_OP_TIMEOUT,
            "pinch_release",
            uhid.send_multitouch(&release, None),
        )
        .await?;
        self.telemetry
            .record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
        Ok(())
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let mut stop_rx = self.stop_rx.clone();
        let mode = self.vietnamese_input_mode();
        let runs = split_text_into_runs(text, mode);

        for run in runs {
            if *stop_rx.borrow() {
                return Err(IdockError::Input(
                    "CoreDevice HID type_text: cancelled".into(),
                ));
            }
            match run {
                TextRun::AsciiHid(ascii) => {
                    let mut indigo_guard = lock_hid(&self.indigo, &mut stop_rx, "type_text").await?;
                    let Some(indigo) = indigo_guard.as_mut() else {
                        return Err(IdockError::Input("IndigoHidClient not connected".into()));
                    };
                    send_ascii_hid_run(indigo, &mut stop_rx, &ascii).await?;
                }
                TextRun::UnicodePaste(unicode) => {
                    if self.pasteboard_available {
                        self.paste_unicode_run(&unicode).await?;
                    } else {
                        if !self.unicode_drop_warned.swap(true, Ordering::AcqRel) {
                            warn!(
                                "CoreDevice PasteboardService unavailable; non-ASCII Vietnamese/Unicode characters cannot be injected via raw HID"
                            );
                        }
                        // Best-effort fallback: still send any ASCII characters in the segment.
                        let ascii_fallback: String = unicode
                            .chars()
                            .filter(|c| char_to_hid_usage(*c).is_some())
                            .collect();
                        if !ascii_fallback.is_empty() {
                            let mut indigo_guard =
                                lock_hid(&self.indigo, &mut stop_rx, "type_text_fallback").await?;
                            if let Some(indigo) = indigo_guard.as_mut() {
                                send_ascii_hid_run(indigo, &mut stop_rx, &ascii_fallback).await?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    async fn send_key_action(&self, action: KeyAction) -> Result<bool> {
        let mut stop_rx = self.stop_rx.clone();
        let mut indigo_guard = lock_hid(&self.indigo, &mut stop_rx, "send_key_action").await?;
        let Some(indigo) = indigo_guard.as_mut() else {
            return Err(IdockError::Input("IndigoHidClient not connected".into()));
        };
        let (modifiers, usage) = key_action_to_hid(action);
        send_indigo_key_combo(indigo, &mut stop_rx, modifiers, usage).await?;
        Ok(true)
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()> {
        let mut stop_rx = self.stop_rx.clone();
        let mut indigo_guard = lock_hid(&self.indigo, &mut stop_rx, "press_button").await?;
        let Some(indigo) = indigo_guard.as_mut() else {
            return Err(IdockError::Input("IndigoHidClient not connected".into()));
        };

        if button == HardwareButton::Home {
            info!("CoreDevice HID Home -> sending Indigo Consumer Menu (0x0C/0x40)");
            run_hid_op(
                &mut stop_rx,
                HID_SINGLE_OP_TIMEOUT,
                "home_down",
                indigo.send_button(0x0C, 0x40, ButtonState::Down),
            )
            .await?;
            tokio::time::sleep(Duration::from_millis(45)).await;
            run_hid_op(
                &mut stop_rx,
                HID_SINGLE_OP_TIMEOUT,
                "home_up",
                indigo.send_button(0x0C, 0x40, ButtonState::Up),
            )
            .await?;
            return Ok(());
        }

        if button == HardwareButton::AppSwitcher {
            info!("CoreDevice HID AppSwitcher -> sending double Indigo Home (0x0C/0x40 x2)");
            for i in 0..2 {
                run_hid_op(
                    &mut stop_rx,
                    HID_SINGLE_OP_TIMEOUT,
                    "appswitch_down",
                    indigo.send_button(0x0C, 0x40, ButtonState::Down),
                )
                .await?;
                tokio::time::sleep(Duration::from_millis(40)).await;
                run_hid_op(
                    &mut stop_rx,
                    HID_SINGLE_OP_TIMEOUT,
                    "appswitch_up",
                    indigo.send_button(0x0C, 0x40, ButtonState::Up),
                )
                .await?;
                if i == 0 {
                    tokio::time::sleep(Duration::from_millis(90)).await;
                }
            }
            return Ok(());
        }

        // Consumer Page 0x0C: VolUp = 0xE9, VolDown = 0xEA, Power/Lock = 0x30
        let (page, code) = match button {
            HardwareButton::Home | HardwareButton::AppSwitcher => (0x0Cu64, 0x40u64),
            HardwareButton::VolumeUp => (0x0Cu64, 0xE9u64),
            HardwareButton::VolumeDown => (0x0Cu64, 0xEAu64),
            HardwareButton::Mute => (0x0Cu64, 0xE2u64),
            HardwareButton::Lock => (0x0Cu64, 0x30u64),
        };
        run_hid_op(
            &mut stop_rx,
            HID_SINGLE_OP_TIMEOUT,
            "button_down",
            indigo.send_button(page, code, ButtonState::Down),
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(40)).await;
        run_hid_op(
            &mut stop_rx,
            HID_SINGLE_OP_TIMEOUT,
            "button_up",
            indigo.send_button(page, code, ButtonState::Up),
        )
        .await?;
        Ok(())
    }

    async fn get_clipboard(&self) -> Result<String> {
        if !self.pasteboard_available {
            return Ok(String::new());
        }
        self.cancel_pending_clipboard_restore();
        let mut stop_rx = self.stop_rx.clone();
        let mut pb_guard = lock_hid(&self.pasteboard, &mut stop_rx, "get_clipboard").await?;
        let Some(pb) = pb_guard.as_mut() else {
            return Ok(String::new());
        };
        let snap = run_hid_op(
            &mut stop_rx,
            HID_SINGLE_OP_TIMEOUT,
            "get_clipboard",
            pb.get_with_policy(
                GENERAL_PASTEBOARD,
                DataInclusionPolicy::Threshold(1024 * 1024),
            ),
        )
        .await?;
        Ok(snap.text().unwrap_or_default())
    }

    async fn set_clipboard(&self, text: &str) -> Result<()> {
        if !self.pasteboard_available {
            return Ok(());
        }
        self.cancel_pending_clipboard_restore();
        let mut stop_rx = self.stop_rx.clone();
        let mut pb_guard = lock_hid(&self.pasteboard, &mut stop_rx, "set_clipboard").await?;
        let Some(pb) = pb_guard.as_mut() else {
            return Ok(());
        };
        run_hid_op(
            &mut stop_rx,
            HID_SINGLE_OP_TIMEOUT,
            "set_clipboard",
            pb.set_text(text, GENERAL_PASTEBOARD),
        )
        .await
    }
}

impl CoreDeviceInputBackend {
    fn cancel_pending_clipboard_restore(&self) {
        let mut st = self
            .saved_clipboard
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        st.generation = st.generation.wrapping_add(1);
        st.backup = None;
    }

    /// Injects a Unicode (e.g. Vietnamese accented) text run by placing it on the iPhone
    /// pasteboard, triggering hardware `Cmd+V`, and scheduling an idle restore of the
    /// user's previous iPhone clipboard after `CLIPBOARD_RESTORE_IDLE_DELAY`.
    async fn paste_unicode_run(&self, text: &str) -> Result<()> {
        let mut stop_rx = self.stop_rx.clone();

        let need_snapshot = {
            let st = self
                .saved_clipboard
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            st.backup.is_none()
        };

        let my_gen = {
            let mut pb_guard =
                lock_hid(&self.pasteboard, &mut stop_rx, "paste_unicode_pb").await?;
            let Some(pb) = pb_guard.as_mut() else {
                return Err(IdockError::Input(
                    "PasteboardServiceClient not connected".into(),
                ));
            };

            if need_snapshot {
                let backup = match run_hid_op(
                    &mut stop_rx,
                    CLIPBOARD_BACKUP_TIMEOUT,
                    "clipboard_backup",
                    pb.get_with_policy(
                        GENERAL_PASTEBOARD,
                        DataInclusionPolicy::Threshold(CLIPBOARD_BACKUP_INLINE_THRESHOLD),
                    ),
                )
                .await
                {
                    Ok(snap) => {
                        if let Some(orig_text) = snap.text() {
                            ClipboardBackup::Text(orig_text)
                        } else if let Some((uti, bytes)) = snap.image() {
                            ClipboardBackup::Image { uti, bytes }
                        } else {
                            ClipboardBackup::Empty
                        }
                    }
                    Err(e) => {
                        debug!("Could not snapshot iPhone clipboard before Unicode paste: {e}");
                        ClipboardBackup::Empty
                    }
                };
                let mut st = self
                    .saved_clipboard
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if st.backup.is_none() {
                    st.backup = Some(backup);
                }
            }

            let gen_now = {
                let mut st = self
                    .saved_clipboard
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                st.generation = st.generation.wrapping_add(1);
                st.generation
            };

            run_hid_op(
                &mut stop_rx,
                HID_SINGLE_OP_TIMEOUT,
                "paste_unicode_set",
                pb.set_text(text, GENERAL_PASTEBOARD),
            )
            .await?;

            gen_now
        };

        {
            let mut indigo_guard =
                lock_hid(&self.indigo, &mut stop_rx, "paste_unicode_cmd_v").await?;
            let Some(indigo) = indigo_guard.as_mut() else {
                return Err(IdockError::Input("IndigoHidClient not connected".into()));
            };
            send_indigo_key_combo(indigo, &mut stop_rx, &[HID_MOD_LEFT_GUI], 0x19).await?;
        }

        // Let iOS finish reading the pasteboard before subsequent keystrokes or paste runs.
        tokio::select! {
            biased;
            _ = wait_until_stopped(&mut stop_rx) => return Ok(()),
            _ = tokio::time::sleep(UNICODE_PASTE_SETTLE_DELAY) => {}
        }

        // Schedule idle restore of the user's previous iPhone clipboard.
        let pb_restore = Arc::clone(&self.pasteboard);
        let saved_restore = Arc::clone(&self.saved_clipboard);
        let mut restore_stop = self.stop_rx.clone();
        tokio::spawn(async move {
            tokio::select! {
                biased;
                _ = wait_until_stopped(&mut restore_stop) => return,
                _ = tokio::time::sleep(CLIPBOARD_RESTORE_IDLE_DELAY) => {}
            }
            let to_restore = {
                let mut st = saved_restore.lock().unwrap_or_else(|e| e.into_inner());
                if st.generation != my_gen {
                    return;
                }
                st.backup.take()
            };
            let Some(backup) = to_restore else {
                return;
            };
            if *restore_stop.borrow() {
                return;
            }
            let Ok(mut pb_guard) =
                lock_hid(&pb_restore, &mut restore_stop, "clipboard_restore").await
            else {
                return;
            };
            let Some(pb) = pb_guard.as_mut() else {
                return;
            };
            match backup {
                ClipboardBackup::Text(orig) => {
                    let _ = run_hid_op(
                        &mut restore_stop,
                        HID_SINGLE_OP_TIMEOUT,
                        "clipboard_restore_text",
                        pb.set_text(&orig, GENERAL_PASTEBOARD),
                    )
                    .await;
                }
                ClipboardBackup::Image { uti, bytes } => {
                    let _ = run_hid_op(
                        &mut restore_stop,
                        HID_SINGLE_OP_TIMEOUT,
                        "clipboard_restore_image",
                        pb.set_image(&bytes, uti, GENERAL_PASTEBOARD),
                    )
                    .await;
                }
                ClipboardBackup::Empty => {}
            }
        });

        Ok(())
    }
}

async fn wait_until_stopped(stop_rx: &mut watch::Receiver<bool>) {
    loop {
        if *stop_rx.borrow_and_update() {
            return;
        }
        if stop_rx.changed().await.is_err() {
            return;
        }
    }
}

async fn send_ascii_hid_run(
    indigo: &mut IndigoHidClient<Box<dyn ReadWrite>>,
    stop_rx: &mut watch::Receiver<bool>,
    ascii: &str,
) -> Result<()> {
    for ch in ascii.chars() {
        if *stop_rx.borrow() {
            return Err(IdockError::Input(
                "CoreDevice HID type_text: cancelled".into(),
            ));
        }
        if let Some((usage, shift)) = char_to_hid_usage(ch) {
            if shift {
                run_hid_op(
                    stop_rx,
                    HID_STEP_OP_TIMEOUT,
                    "key_shift_down",
                    indigo.send_keyboard(HID_MOD_LEFT_SHIFT, ButtonState::Down),
                )
                .await?;
            }
            let key_res = async {
                run_hid_op(
                    stop_rx,
                    HID_STEP_OP_TIMEOUT,
                    "key_down",
                    indigo.send_keyboard(usage as u64, ButtonState::Down),
                )
                .await?;
                tokio::time::sleep(Duration::from_millis(8)).await;
                run_hid_op(
                    stop_rx,
                    HID_STEP_OP_TIMEOUT,
                    "key_up",
                    indigo.send_keyboard(usage as u64, ButtonState::Up),
                )
                .await
            }
            .await;
            if shift {
                let _ = run_hid_op(
                    stop_rx,
                    HID_STEP_OP_TIMEOUT,
                    "key_shift_up",
                    indigo.send_keyboard(HID_MOD_LEFT_SHIFT, ButtonState::Up),
                )
                .await;
            }
            key_res?;
        }
    }
    Ok(())
}

async fn send_indigo_key_combo(
    indigo: &mut IndigoHidClient<Box<dyn ReadWrite>>,
    stop_rx: &mut watch::Receiver<bool>,
    modifiers: &[u64],
    usage: u64,
) -> Result<()> {
    for &m in modifiers {
        run_hid_op(
            stop_rx,
            HID_STEP_OP_TIMEOUT,
            "key_mod_down",
            indigo.send_keyboard(m, ButtonState::Down),
        )
        .await?;
    }
    if !modifiers.is_empty() {
        tokio::time::sleep(Duration::from_millis(12)).await;
    }

    let key_res = async {
        run_hid_op(
            stop_rx,
            HID_STEP_OP_TIMEOUT,
            "key_combo_down",
            indigo.send_keyboard(usage, ButtonState::Down),
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(15)).await;
        run_hid_op(
            stop_rx,
            HID_STEP_OP_TIMEOUT,
            "key_combo_up",
            indigo.send_keyboard(usage, ButtonState::Up),
        )
        .await
    }
    .await;

    if !modifiers.is_empty() {
        tokio::time::sleep(Duration::from_millis(10)).await;
        for &m in modifiers.iter().rev() {
            let _ = run_hid_op(
                stop_rx,
                HID_STEP_OP_TIMEOUT,
                "key_mod_up",
                indigo.send_keyboard(m, ButtonState::Up),
            )
            .await;
        }
    }
    key_res
}

fn key_action_to_hid(action: KeyAction) -> (&'static [u64], u64) {
    match action {
        KeyAction::ArrowRight => (&[], 0x4F),
        KeyAction::ArrowLeft => (&[], 0x50),
        KeyAction::ArrowDown => (&[], 0x51),
        KeyAction::ArrowUp => (&[], 0x52),
        KeyAction::Delete => (&[], 0x4C),
        KeyAction::Tab => (&[], 0x2B),
        KeyAction::SelectAll => (&[HID_MOD_LEFT_GUI], 0x04),
        KeyAction::Copy => (&[HID_MOD_LEFT_GUI], 0x06),
        KeyAction::Paste => (&[HID_MOD_LEFT_GUI], 0x19),
        KeyAction::Cut => (&[HID_MOD_LEFT_GUI], 0x1B),
        KeyAction::Undo => (&[HID_MOD_LEFT_GUI], 0x1D),
        KeyAction::Redo => (&[HID_MOD_LEFT_GUI, HID_MOD_LEFT_SHIFT], 0x1D),
    }
}

fn is_control_key_char(ch: char) -> bool {
    matches!(ch, '\u{0008}' | '\n' | '\r' | '\t')
}

/// Splits text into ordered `AsciiHid` and `UnicodePaste` runs according to the active
/// `VietnameseInputMode`:
/// - In `Vni` / `Telex` modes, all 134 Vietnamese accented characters are transcoded into
///   native ASCII HID keystrokes so iOS composes them directly with zero `dtpasteboardd` popups;
///   only non-Vietnamese Unicode (e.g. emoji, CJK) falls back to `UnicodePaste`.
/// - In `Pasteboard` mode, printable segments containing any non-ASCII character are kept intact
///   as a single `UnicodePaste` run while control keys (`\u{0008}`, `\n`, `\r`, `\t`) stay on HID.
fn split_text_into_runs(text: &str, mode: VietnameseInputMode) -> Vec<TextRun> {
    if mode != VietnameseInputMode::Pasteboard {
        let mut runs: Vec<TextRun> = Vec::new();
        for ch in text.chars() {
            if char_to_hid_usage(ch).is_some() {
                if let Some(TextRun::AsciiHid(prev)) = runs.last_mut() {
                    prev.push(ch);
                } else {
                    runs.push(TextRun::AsciiHid(ch.to_string()));
                }
            } else if let Some(seq) = vietnamese_char_for_mode(ch, mode) {
                if let Some(TextRun::AsciiHid(prev)) = runs.last_mut() {
                    prev.push_str(seq);
                } else {
                    runs.push(TextRun::AsciiHid(seq.to_string()));
                }
            } else if let Some(TextRun::UnicodePaste(prev)) = runs.last_mut() {
                prev.push(ch);
            } else {
                runs.push(TextRun::UnicodePaste(ch.to_string()));
            }
        }
        return runs;
    }

    let mut runs: Vec<TextRun> = Vec::new();
    let mut printable_buf = String::new();
    let mut printable_has_unicode = false;

    let flush_printable = |runs: &mut Vec<TextRun>, buf: &mut String, has_unicode: &mut bool| {
        if buf.is_empty() {
            return;
        }
        let seg = std::mem::take(buf);
        if *has_unicode {
            runs.push(TextRun::UnicodePaste(seg));
        } else if let Some(TextRun::AsciiHid(prev)) = runs.last_mut() {
            prev.push_str(&seg);
        } else {
            runs.push(TextRun::AsciiHid(seg));
        }
        *has_unicode = false;
    };

    for ch in text.chars() {
        if is_control_key_char(ch) {
            flush_printable(&mut runs, &mut printable_buf, &mut printable_has_unicode);
            if let Some(TextRun::AsciiHid(prev)) = runs.last_mut() {
                prev.push(ch);
            } else {
                runs.push(TextRun::AsciiHid(ch.to_string()));
            }
        } else {
            if char_to_hid_usage(ch).is_none() {
                printable_has_unicode = true;
            }
            printable_buf.push(ch);
        }
    }
    flush_printable(&mut runs, &mut printable_buf, &mut printable_has_unicode);
    runs
}

/// Active Zero-WDA Native CoreDevice Display + HID session.
pub struct CoreDeviceMirrorSession {
    pub screen_size: ScreenSize,
    pub input: Arc<CoreDeviceInputBackend>,
    pub hevc_rx: mpsc::Receiver<CompressedAccessUnit>,
    pub hevc_queued_bytes: Arc<AtomicUsize>,
    /// Bounded non-blocking channel carrying raw CoreDevice RTP audio packets (PT 101).
    /// Callers that do not enable audio can ignore/drop this receiver with zero impact
    /// on video or HID loops.
    pub audio_rx: Option<mpsc::Receiver<CoreDeviceAudioPacket>>,
    /// Provenance-gated A/V clock synchronization tracker shared between video RTP ingress
    /// and the audio playback boundary (only locks when both streams carry verified RTCP SRs).
    pub av_sync: AvSyncTracker,
    pub stop_tx: watch::Sender<bool>,
}

/// Starts a Zero-WDA Native CoreDevice session (`com.apple.coredevice.displayservice` RTP/HEVC
/// stream + `dtuhidd` touchscreen/keyboard/button HID) over the USB `CoreDeviceProxy` tunnel.
pub async fn start_coredevice_mirror_session(
    usbmuxd_addr: &str,
    udid: &str,
    device_id: u32,
    telemetry: TelemetryTracker,
) -> Result<CoreDeviceMirrorSession> {
    let provider = make_usbmuxd_provider(usbmuxd_addr, udid, device_id)?;
    // Keep iOS wireless lockdown & Wi-Fi debugging awake while USB is connected so pulling
    // the cable out transitions cleanly to Wi-Fi Zero-WDA even after an iPhone reboot/sleep.
    crate::wireless::ensure_ios_wifi_lockdown_enabled(provider.as_ref()).await;
    let cdp = CoreDeviceProxy::connect(provider.as_ref())
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::proxy".into(),
            message: e.to_string(),
        })?;
    let rsd_port = cdp.tunnel_info().server_rsd_port;
    let handle = cdp
        .create_software_tunnel()
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::tunnel".into(),
            message: e.to_string(),
        })?
        .to_async_handle();

    start_coredevice_mirror_over_tunnel(handle, rsd_port, None, telemetry).await
}

/// Starts a Zero-WDA Native CoreDevice session over any established userspace `AdapterHandle`
/// (shared between USB `CoreDeviceProxy` and Wi-Fi `RemotePairing` TLS-PSK `CdTunnel`).
pub async fn start_coredevice_mirror_over_tunnel(
    mut handle: idevice::tcp::handle::AdapterHandle,
    rsd_port: u16,
    keepalive: Option<Box<dyn std::any::Any + Send>>,
    telemetry: TelemetryTracker,
) -> Result<CoreDeviceMirrorSession> {
    let rsd_stream = tokio::time::timeout(Duration::from_secs(4), handle.connect(rsd_port))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "coredevice::rsd_connect_timeout".into(),
            message: format!("Timed out connecting to RSD port {rsd_port}"),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::rsd_connect".into(),
            message: e.to_string(),
        })?;
    let mut handshake = tokio::time::timeout(Duration::from_secs(4), RsdHandshake::new(rsd_stream))
        .await
        .map_err(|_| IdockError::Protocol {
            stage: "coredevice::rsd_handshake_timeout".into(),
            message: "Timed out during CoreDevice RSD handshake".into(),
        })?
        .map_err(|e| IdockError::Protocol {
            stage: "coredevice::rsd_handshake".into(),
            message: e.to_string(),
        })?;

    let mut display_client = tokio::time::timeout(
        Duration::from_secs(4),
        DisplayServiceClient::connect_rsd(&mut handle, &mut handshake),
    )
    .await
    .map_err(|_| IdockError::Video("DisplayServiceClient connect timed out".into()))?
    .map_err(|e| IdockError::Video(format!("DisplayServiceClient connect failed: {e}")))?;

    // Query display dimensions (logical touch space)
    let support = tokio::time::timeout(
        Duration::from_secs(2),
        display_client.get_media_support_info(),
    )
    .await
    .ok()
    .and_then(|r| r.ok());
    let screen_size = support
        .as_ref()
        .and_then(extract_display_logical_size)
        .unwrap_or(ScreenSize::new(393, 852));
    info!(
        "CoreDevice DisplayService connected (logical screen {}x{})",
        screen_size.width, screen_size.height
    );

    // Stop any stale leftover session cleanly (bounded timeout so handoff never stalls)
    let _ = tokio::time::timeout(Duration::from_secs(2), display_client.stop_media_stream()).await;

    let host_ip = handle.host_ip().to_string();
    let peer_ip = handle.peer_ip().to_string();

    let audio_udp = handle
        .bind_udp(0)
        .await
        .map_err(|e| IdockError::Video(format!("bind audio UDP: {e}")))?;
    let video_udp = handle
        .bind_udp(0)
        .await
        .map_err(|e| IdockError::Video(format!("bind video UDP: {e}")))?;

    let client_session_id = uuid::Uuid::new_v4();
    let call_info = CallInfoBlob {
        call_id: 1,
        client_version: 1,
        device_type: "Mac".into(),
        framework_version: "2200.1".into(),
        os_version: "15.0".into(),
        device_name: Some("iDock Desktop".into()),
        audio_device_uid: None,
    };

    // 1. Start audio session first (required by AVConference to establish CoreDevice screen session)
    let audio_call_id = uuid::Uuid::new_v4().to_string().to_uppercase();
    let audio_offer = build_screen_audio_offer(&audio_call_id, &call_info)
        .map_err(|e| IdockError::Video(format!("audio offer: {e}")))?;
    let audio_params = build_start_audio_parameters(
        &host_ip,
        audio_udp.local_port(),
        &peer_ip,
        0,
        audio_offer,
        0xFFFF,
        client_session_id,
    );
    match tokio::time::timeout(
        Duration::from_secs(4),
        display_client.start_media_stream(audio_params),
    )
    .await
    {
        Ok(Ok(resp)) => {
            log_negotiated_answer("audio", &resp);
            debug!("CoreDevice audio stream started: {resp:?}");
        }
        Ok(Err(e)) => warn!("CoreDevice audio stream setup warning (continuing to video): {e}"),
        Err(_) => warn!("CoreDevice audio stream setup timed out (continuing to video)"),
    }

    // 2. Start video stream (HEVC plaintext RTP -> video_udp).
    // Right after an unclean USB unplug, iOS DisplayService may need a brief moment to release
    // the previous USB AVConference call; retry once after an explicit stop_media_stream().
    let our_ssrc: u32 = 0x1D0C_0001;
    let build_video_start = || {
        let video_call_id = uuid::Uuid::new_v4().to_string().to_uppercase();
        let video_offer = build_screen_video_offer(&video_call_id, &call_info, our_ssrc)
            .map_err(|e| IdockError::Video(format!("video offer: {e}")))?;
        Result::Ok(build_start_video_parameters(
            &host_ip,
            video_udp.local_port(),
            &peer_ip,
            0,
            video_offer,
            0xFFFF,
            1,
            client_session_id,
        ))
    };
    let video_params = build_video_start()?;
    let video_resp = match tokio::time::timeout(
        Duration::from_secs(5),
        display_client.start_media_stream(video_params),
    )
    .await
    {
        Ok(Ok(resp)) => resp,
        first_failure => {
            let reason = match first_failure {
                Ok(Err(e)) => e.to_string(),
                Err(_) => "timed out after 5s".to_string(),
                Ok(Ok(_)) => unreachable!(),
            };
            let (non_retryable, friendly_first) = classify_coredevice_display_error(&reason);
            if non_retryable {
                warn!("CoreDevice start_media_stream(video) rejected by iOS state (non-retryable): {friendly_first}");
                return Err(IdockError::Video(friendly_first));
            }
            warn!(
                "CoreDevice start_media_stream(video) initial attempt failed ({friendly_first}); retrying once after teardown settle..."
            );
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ =
                tokio::time::timeout(Duration::from_secs(2), display_client.stop_media_stream())
                    .await;
            tokio::time::sleep(Duration::from_millis(150)).await;
            let retry_params = build_video_start()?;
            tokio::time::timeout(
                Duration::from_secs(5),
                display_client.start_media_stream(retry_params),
            )
            .await
            .map_err(|_| {
                IdockError::Video(
                    "Hết thời gian chờ iPhone mở luồng hiển thị CoreDevice. Hãy mở khóa iPhone rồi thử lại."
                        .into(),
                )
            })?
            .map_err(|e| {
                let (_, friendly) = classify_coredevice_display_error(&e.to_string());
                IdockError::Video(friendly)
            })?
        }
    };
    info!(
        "CoreDevice HEVC video stream active on tunnel UDP port {}",
        video_udp.local_port()
    );
    log_negotiated_answer("video", &video_resp);
    if let Ok(Ok(status)) = tokio::time::timeout(
        Duration::from_secs(2),
        display_client.get_media_stream_server_status(),
    )
    .await
    {
        debug!("CoreDevice DisplayService server status: {status:?}");
    }
    let initial_peer_port = extract_sender_port(&video_resp);

    // 3. Connect authenticated HID channels (`UniversalHidServiceClient` + `IndigoHidClient`)
    let mut uhid = tokio::time::timeout(
        Duration::from_secs(4),
        UniversalHidServiceClient::connect_rsd(&mut handle, &mut handshake),
    )
    .await
    .map_err(|_| IdockError::Input("UniversalHidServiceClient connect timed out".into()))?
    .map_err(|e| IdockError::Input(format!("UniversalHidServiceClient connect failed: {e}")))?;

    match tokio::time::timeout(Duration::from_secs(2), uhid.list_connected_services()).await {
        Ok(Ok(surfaces)) if !surfaces.is_empty() => {
            info!(
                "CoreDevice HID connected surfaces ({}): {:?}",
                surfaces.len(),
                surfaces
            );
        }
        Ok(Ok(_)) => {
            // Right after an abrupt USB unplug -> Wi-Fi failover, dtuhidd can take ~150ms to
            // bind surfaces to the newly started DisplayService stream. Re-check once.
            tokio::time::sleep(Duration::from_millis(180)).await;
            if let Ok(Ok(surfaces)) =
                tokio::time::timeout(Duration::from_secs(2), uhid.list_connected_services()).await
            {
                info!(
                    "CoreDevice HID connected surfaces after settle ({}): {:?}",
                    surfaces.len(),
                    surfaces
                );
            }
        }
        Ok(Err(e)) => {
            warn!("Could not list CoreDevice HID surfaces: {e}");
        }
        Err(_) => {
            warn!("Timed out listing CoreDevice HID surfaces");
        }
    }

    // Give IndigoHidClient a generous 4s timeout + 1 brief retry so keyboard/buttons/edge-swipes
    // never silently degrade to `None` during a Wi-Fi hot-swap.
    let mut indigo = tokio::time::timeout(
        Duration::from_secs(4),
        IndigoHidClient::connect_rsd(&mut handle, &mut handshake),
    )
    .await
    .ok()
    .and_then(|r| r.ok());
    if indigo.is_none() {
        warn!("IndigoHidClient initial connect failed/timed out; retrying once after 200ms...");
        tokio::time::sleep(Duration::from_millis(200)).await;
        indigo = tokio::time::timeout(
            Duration::from_secs(3),
            IndigoHidClient::connect_rsd(&mut handle, &mut handshake),
        )
        .await
        .ok()
        .and_then(|r| r.ok());
    }
    let pasteboard = tokio::time::timeout(
        Duration::from_secs(3),
        PasteboardServiceClient::connect_rsd(&mut handle, &mut handshake),
    )
    .await
    .ok()
    .and_then(|r| match r {
        Ok(client) => Some(client),
        Err(e) => {
            warn!("CoreDevice PasteboardServiceClient unavailable: {e}");
            None
        }
    });
    let pasteboard_available = pasteboard.is_some();
    info!(
        "CoreDevice Native HID authenticated (uhid=OK, indigo={}, pasteboard={})",
        indigo.is_some(),
        pasteboard_available
    );

    let uhid = Arc::new(Mutex::new(uhid));
    let indigo = Arc::new(Mutex::new(indigo));
    let pasteboard = Arc::new(Mutex::new(pasteboard));
    let (touch_tx, mut touch_rx) = mpsc::unbounded_channel::<LiveTouchCmd>();
    let (stop_tx, mut stop_rx) = watch::channel(false);

    // Dedicated strict-FIFO 120Hz touch worker so Down -> Move -> Up never reorder,
    // with per-event timeout + transport-switch cancellation + dead-tunnel detection.
    {
        let uhid_w = Arc::clone(&uhid);
        let indigo_w = Arc::clone(&indigo);
        let tel_w = telemetry.clone();
        let stop_on_err = stop_tx.clone();
        let mut hid_stop_rx = stop_rx.clone();
        let sz = screen_size;
        tokio::spawn(async move {
            let mut down_active = false;
            let mut last_pt = Point::new(0.0, 0.0);
            let mut active_edge = DigitizerEdge::None;
            let mut consecutive_hid_errors: u32 = 0;

            let w = sz.width.max(1) as f64;
            let h = sz.height.max(1) as f64;

            let to_norm = |pt: Point| -> (f64, f64) {
                ((pt.x / w).clamp(0.0, 1.0), (pt.y / h).clamp(0.0, 1.0))
            };

            let record_hid_result = |ok: bool, errs: &mut u32, stop_rx: &watch::Receiver<bool>| {
                if ok {
                    *errs = 0;
                } else if !*stop_rx.borrow() {
                    *errs += 1;
                    if *errs >= 3 {
                        warn!(
                                "CoreDevice HID failed {}x consecutively (dead/stalled tunnel) -> triggering reconnect",
                                *errs
                            );
                        let _ = stop_on_err.send(true);
                        *errs = 0;
                    }
                }
            };

            loop {
                let cmd = tokio::select! {
                    biased;
                    changed = hid_stop_rx.changed() => {
                        if changed.is_err() || *hid_stop_rx.borrow() {
                            break;
                        }
                        continue;
                    }
                    maybe = touch_rx.recv() => {
                        match maybe {
                            Some(c) => c,
                            None => break,
                        }
                    }
                };
                if *hid_stop_rx.borrow() {
                    break;
                }
                match cmd {
                    LiveTouchCmd::Down(pt) => {
                        let t0 = Instant::now();
                        down_active = true;
                        last_pt = pt;

                        let (nx, ny) = to_norm(pt);
                        active_edge = if ny >= 0.95 {
                            DigitizerEdge::Bottom
                        } else if ny <= 0.05 {
                            DigitizerEdge::Top
                        } else if nx <= 0.04 {
                            DigitizerEdge::Left
                        } else {
                            DigitizerEdge::None
                        };

                        if active_edge != DigitizerEdge::None {
                            let start_norm = match active_edge {
                                DigitizerEdge::Bottom => (nx, 0.995),
                                DigitizerEdge::Top => (nx, 0.005),
                                DigitizerEdge::Left => (0.005, ny),
                                DigitizerEdge::Right => (0.995, ny),
                                DigitizerEdge::None => (nx, ny),
                            };
                            debug!(
                                "Indigo edge Start edge={:?} norm=({:.3},{:.3})",
                                active_edge, start_norm.0, start_norm.1
                            );
                            if let Ok(mut guard) =
                                lock_hid(&indigo_w, &mut hid_stop_rx, "touch_down_edge").await
                            {
                                if let Some(ind) = guard.as_mut() {
                                    let ok = run_hid_op(
                                        &mut hid_stop_rx,
                                        Duration::from_millis(800),
                                        "touch_down_edge",
                                        ind.send_digitizer(
                                            start_norm,
                                            None,
                                            DigitizerEventType::Start,
                                            active_edge,
                                            DigitizerTarget::MainScreen,
                                        ),
                                    )
                                    .await
                                    .is_ok();
                                    record_hid_result(
                                        ok,
                                        &mut consecutive_hid_errors,
                                        &hid_stop_rx,
                                    );
                                }
                            }
                        } else {
                            let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                            let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_down").await {
                                Ok(mut u) => run_hid_op(
                                    &mut hid_stop_rx,
                                    Duration::from_millis(800),
                                    "touch_down",
                                    u.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None),
                                )
                                .await
                                .is_ok(),
                                Err(_) => false,
                            };
                            record_hid_result(ok, &mut consecutive_hid_errors, &hid_stop_rx);
                        }
                        tel_w.record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
                    }
                    LiveTouchCmd::Move(mut pt) => {
                        // Coalesce move backlog while preserving any trailing Up event
                        let mut deferred_up: Option<Point> = None;
                        while let Ok(next) = touch_rx.try_recv() {
                            match next {
                                LiveTouchCmd::Move(newer) => pt = newer,
                                LiveTouchCmd::Up(up_pt) => {
                                    deferred_up = Some(up_pt);
                                    break;
                                }
                                LiveTouchCmd::Down(d_pt) => {
                                    pt = d_pt;
                                    break;
                                }
                            }
                        }

                        if down_active {
                            last_pt = pt;
                            if active_edge != DigitizerEdge::None {
                                let norm = to_norm(pt);
                                if let Ok(mut guard) =
                                    lock_hid(&indigo_w, &mut hid_stop_rx, "touch_move_edge").await
                                {
                                    if let Some(ind) = guard.as_mut() {
                                        let ok = run_hid_op(
                                            &mut hid_stop_rx,
                                            Duration::from_millis(800),
                                            "touch_move_edge",
                                            ind.send_digitizer(
                                                norm,
                                                None,
                                                DigitizerEventType::Position,
                                                active_edge,
                                                DigitizerTarget::MainScreen,
                                            ),
                                        )
                                        .await
                                        .is_ok();
                                        record_hid_result(
                                            ok,
                                            &mut consecutive_hid_errors,
                                            &hid_stop_rx,
                                        );
                                    }
                                }
                            } else {
                                let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                                let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_move")
                                    .await
                                {
                                    Ok(mut u) => run_hid_op(
                                        &mut hid_stop_rx,
                                        Duration::from_millis(800),
                                        "touch_move",
                                        u.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None),
                                    )
                                    .await
                                    .is_ok(),
                                    Err(_) => false,
                                };
                                record_hid_result(ok, &mut consecutive_hid_errors, &hid_stop_rx);
                            }
                        }

                        if let Some(up_pt) = deferred_up {
                            if down_active {
                                last_pt = pt;
                                if active_edge != DigitizerEdge::None {
                                    let norm = to_norm(up_pt);
                                    if let Ok(mut guard) =
                                        lock_hid(&indigo_w, &mut hid_stop_rx, "touch_up_edge").await
                                    {
                                        if let Some(ind) = guard.as_mut() {
                                            let ok = run_hid_op(
                                                &mut hid_stop_rx,
                                                Duration::from_millis(800),
                                                "touch_up_edge",
                                                ind.send_digitizer(
                                                    norm,
                                                    None,
                                                    DigitizerEventType::End,
                                                    active_edge,
                                                    DigitizerTarget::MainScreen,
                                                ),
                                            )
                                            .await
                                            .is_ok();
                                            record_hid_result(
                                                ok,
                                                &mut consecutive_hid_errors,
                                                &hid_stop_rx,
                                            );
                                        }
                                    }
                                } else {
                                    let (ux, uy) =
                                        CoreDeviceInputBackend::to_hid_xy_with_size(sz, up_pt);
                                    let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up")
                                        .await
                                    {
                                        Ok(mut u) => run_hid_op(
                                            &mut hid_stop_rx,
                                            Duration::from_millis(800),
                                            "touch_up",
                                            u.send_touchscreen(
                                                TOUCHSCREEN_STATE_RELEASE,
                                                ux,
                                                uy,
                                                None,
                                            ),
                                        )
                                        .await
                                        .is_ok(),
                                        Err(_) => false,
                                    };
                                    record_hid_result(
                                        ok,
                                        &mut consecutive_hid_errors,
                                        &hid_stop_rx,
                                    );
                                }
                            }
                            down_active = false;
                            active_edge = DigitizerEdge::None;
                        }
                    }
                    LiveTouchCmd::Up(pt) => {
                        if down_active {
                            last_pt = pt;
                            if active_edge != DigitizerEdge::None {
                                let norm = to_norm(pt);
                                debug!(
                                    "Indigo edge End edge={:?} norm=({:.3},{:.3})",
                                    active_edge, norm.0, norm.1
                                );
                                if let Ok(mut guard) =
                                    lock_hid(&indigo_w, &mut hid_stop_rx, "touch_up_edge").await
                                {
                                    if let Some(ind) = guard.as_mut() {
                                        let ok = run_hid_op(
                                            &mut hid_stop_rx,
                                            Duration::from_millis(800),
                                            "touch_up_edge",
                                            ind.send_digitizer(
                                                norm,
                                                None,
                                                DigitizerEventType::End,
                                                active_edge,
                                                DigitizerTarget::MainScreen,
                                            ),
                                        )
                                        .await
                                        .is_ok();
                                        record_hid_result(
                                            ok,
                                            &mut consecutive_hid_errors,
                                            &hid_stop_rx,
                                        );
                                    }
                                }
                            } else {
                                let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                                let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up").await
                                {
                                    Ok(mut u) => run_hid_op(
                                        &mut hid_stop_rx,
                                        Duration::from_millis(800),
                                        "touch_up",
                                        u.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x, y, None),
                                    )
                                    .await
                                    .is_ok(),
                                    Err(_) => false,
                                };
                                record_hid_result(ok, &mut consecutive_hid_errors, &hid_stop_rx);
                            }
                        }
                        down_active = false;
                        active_edge = DigitizerEdge::None;
                    }
                }
            }
            // Best-effort release on session teardown so touch never remains stuck pressed (T04)
            if down_active {
                if active_edge != DigitizerEdge::None {
                    let norm = to_norm(last_pt);
                    if let Ok(mut guard) =
                        tokio::time::timeout(Duration::from_millis(120), indigo_w.lock()).await
                    {
                        if let Some(ind) = guard.as_mut() {
                            let _ = tokio::time::timeout(
                                Duration::from_millis(150),
                                ind.send_digitizer(
                                    norm,
                                    None,
                                    DigitizerEventType::End,
                                    active_edge,
                                    DigitizerTarget::MainScreen,
                                ),
                            )
                            .await;
                        }
                    }
                } else {
                    let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, last_pt);
                    if let Ok(mut u) =
                        tokio::time::timeout(Duration::from_millis(120), uhid_w.lock()).await
                    {
                        let _ = tokio::time::timeout(
                            Duration::from_millis(150),
                            u.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x, y, None),
                        )
                        .await;
                    }
                }
            }
        });
    }

    let input = Arc::new(CoreDeviceInputBackend {
        screen_size,
        uhid,
        indigo,
        pasteboard,
        pasteboard_available,
        vietnamese_mode: AtomicU8::new(VietnameseInputMode::default().to_u8()),
        saved_clipboard: Arc::new(StdMutex::new(SavedClipboardState::default())),
        unicode_drop_warned: AtomicBool::new(false),
        touch_tx,
        stop_rx: stop_tx.subscribe(),
        telemetry: telemetry.clone(),
    });

    // Keep HEVC queue tightly bounded in both AU count and total bytes (T03 / A02 / S02)
    // so Wi-Fi bursts never build multi-second latency or unbounded memory.
    let (hevc_tx, hevc_rx) = mpsc::channel::<CompressedAccessUnit>(MAX_COMPRESSED_QUEUE_UNITS);
    let (audio_tx, audio_rx) = mpsc::channel::<CoreDeviceAudioPacket>(256);
    let hevc_queued_bytes = Arc::new(AtomicUsize::new(0));
    let hevc_queued_bytes_prod = Arc::clone(&hevc_queued_bytes);
    let av_sync = AvSyncTracker::new(telemetry.snapshot().session_epoch.max(1));
    let av_sync_stream = av_sync.clone();
    let stream_telemetry = telemetry;

    // Spawn RTP/HEVC depacketizer + Apple DeviceHub RTCP loop (per-frame ACK + 50ms RCTL + 1s Liveness
    // + Wi-Fi packet-loss FIR/PLI keyframe recovery + 8s stale-tunnel watchdog)
    tokio::spawn(async move {
        let _keep_control = keepalive;
        let mut display_client = display_client;
        let _keep_handle = handle;

        let mut depacketizer = HevcDepacketizer::new();
        let mut video_sr_mapper = RtcpSrClockMapper::new(24_000);
        let mut audio_sr_mapper = RtcpSrClockMapper::new(48_000);
        let mut peer_port: Option<u16> = initial_peer_port;
        let mut audio_peer_port: Option<u16> = None;
        let mut media_ssrc: u32 = 0;
        let mut base_seq: Option<u16> = None;
        let mut prev_seq: Option<u16> = None;
        let mut highest_seq_u16: u16 = 0;
        let mut highest_seq: u32 = 0;
        let mut frame_count: u16 = 0;
        let mut fir_seq: u8 = 1;
        let mut last_lsr: u32 = 0;
        let mut last_audio_ts: Option<u32> = None;
        let mut logged_audio_active_payload = false;
        let mut logged_audio_ts_delta = false;
        let mut last_video_frame_ts: Option<u32> = None;
        let mut logged_video_ts_samples = 0u32;
        let mut requested_initial_keyframe = false;
        let mut pending_discontinuity = false;
        let mut pending_au: Vec<u8> = Vec::with_capacity(64 * 1024);
        let session_start = Instant::now();
        // F08 + VFR-safe watchdog:
        // - `last_video_channel_rx_at` tracks ANY traffic on `video_udp` (Video RTCP SR + Video RTP),
        //   and is NEVER reset by `audio_udp` (so audio RTCP cannot mask a dead video channel).
        // - `last_video_frame_rx_at` tracks completed video frames (`pkt.marker`) so a startup stall
        //   (RTCP alive but zero initial video frames after handoff) still triggers recovery, while a
        //   static iPhone VFR screen (Video RTCP SR alive after frames started) is never killed falsely.
        let mut last_video_channel_rx_at = Instant::now();
        let mut last_video_frame_rx_at = Instant::now();
        let mut last_fir_at = Instant::now() - Duration::from_secs(5);

        let mut rctl_tick = tokio::time::interval(Duration::from_millis(50));
        rctl_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        let mut liveness_tick = tokio::time::interval(Duration::from_secs(1));
        liveness_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                changed = stop_rx.changed() => {
                    if changed.is_err() || *stop_rx.borrow() {
                        break;
                    }
                }
                _ = rctl_tick.tick() => {
                    // Periodic 50ms RCTL receiver-control report required by Apple AVConference
                    if let Some(pp) = peer_port {
                        let clock_ms = (session_start.elapsed().as_millis() & 0xFFFF) as u16;
                        let rel_seq = base_seq
                            .map(|b| highest_seq_u16.wrapping_sub(b))
                            .unwrap_or(0);
                        let rctl = build_rctl(our_ssrc, clock_ms, frame_count, rel_seq);
                        if video_udp.send_to(pp, rctl).await.is_err() {
                            warn!("CoreDevice RCTL send failed (tunnel closed) -> exiting stream");
                            break;
                        }
                    }
                }
                _ = liveness_tick.tick() => {
                    // F08: Watchdog monitors the video UDP channel only (audio RTCP never resets it),
                    // while respecting iOS VFR static screens where Video RTCP SRs continue without new RTP frames.
                    let video_channel_silent = last_video_channel_rx_at.elapsed();
                    let video_frame_silent = last_video_frame_rx_at.elapsed();
                    if video_channel_silent >= Duration::from_secs(8) {
                        warn!(
                            "CoreDevice video channel silent for {:.1}s (stalled Wi-Fi/USB stream) -> triggering recovery",
                            video_channel_silent.as_secs_f32()
                        );
                        break;
                    }
                    if frame_count == 0 && video_frame_silent >= Duration::from_secs(10) {
                        warn!(
                            "CoreDevice received 0 video frames after {:.1}s (startup video stall) -> triggering recovery",
                            video_frame_silent.as_secs_f32()
                        );
                        break;
                    }
                    if let Some(pp) = peer_port {
                        let blocks = if media_ssrc != 0 {
                            vec![ReportBlock {
                                source_ssrc: media_ssrc,
                                highest_seq,
                                lsr: last_lsr,
                                ..Default::default()
                            }]
                        } else {
                            vec![]
                        };
                        let need_refresh = (!depacketizer.has_parameter_sets()
                            || (frame_count == 0 && video_frame_silent >= Duration::from_secs(2))
                            || video_channel_silent >= Duration::from_secs(2))
                            && media_ssrc != 0;
                        let pkt = if need_refresh {
                            let p = build_keyframe_request(our_ssrc, "idock", media_ssrc, &blocks, fir_seq);
                            fir_seq = fir_seq.wrapping_add(1);
                            last_fir_at = Instant::now();
                            p
                        } else {
                            build_liveness(our_ssrc, "idock", &blocks)
                        };
                        if video_udp.send_to(pp, pkt).await.is_err() {
                            warn!("CoreDevice RTCP liveness send failed -> triggering auto-reconnect");
                            break;
                        }
                    }
                }
                audio_res = audio_udp.recv() => {
                    if let Ok(dg) = audio_res {
                        if audio_peer_port.is_none() && dg.source_port != 0 {
                            audio_peer_port = Some(dg.source_port);
                        }
                        if is_rtcp(&dg.data) {
                            let _ = audio_sr_mapper.update_from_rtcp(&dg.data);
                            if let (Some(sr), Some(ap)) = (SenderReport::parse_first(&dg.data), audio_peer_port) {
                                let blocks = [ReportBlock {
                                    source_ssrc: sr.ssrc,
                                    lsr: sr.ntp_middle,
                                    ..Default::default()
                                }];
                                let _ = audio_udp.send_to(ap, build_liveness(our_ssrc + 1, "idock", &blocks)).await;
                            }
                        } else if let Some(apkt) = RtpPacket::parse(&dg.data) {
                            // P08 CoreDevice audio discovery probe: observe real RTP audio payload metadata
                            let prev_pkts = stream_telemetry.snapshot().audio_rtp_packets;
                            let ts_delta = last_audio_ts.map(|p| apkt.timestamp.wrapping_sub(p));
                            last_audio_ts = Some(apkt.timestamp);
                            if prev_pkts == 0 {
                                let head_hex: String = apkt
                                    .payload
                                    .iter()
                                    .take(16)
                                    .map(|b| format!("{b:02X}"))
                                    .collect::<Vec<_>>()
                                    .join(" ");
                                info!(
                                    "P08 CoreDevice audio RTP first: pt={}, ssrc=0x{:08X}, ts={}, payload={}B, head=[{}]",
                                    apkt.payload_type, apkt.ssrc, apkt.timestamp, apkt.payload.len(), head_hex
                                );
                            } else if !logged_audio_ts_delta {
                                if let Some(dt) = ts_delta {
                                    if dt > 0 {
                                        logged_audio_ts_delta = true;
                                        info!(
                                            "P08 CoreDevice audio RTP cadence: pt={}, ts_delta={} ticks, payload={}B",
                                            apkt.payload_type, dt, apkt.payload.len()
                                        );
                                    }
                                }
                            }
                            if !logged_audio_active_payload && apkt.payload.len() > 8 {
                                logged_audio_active_payload = true;
                                let head_hex: String = apkt
                                    .payload
                                    .iter()
                                    .take(24)
                                    .map(|b| format!("{b:02X}"))
                                    .collect::<Vec<_>>()
                                    .join(" ");
                                info!(
                                    "P08 CoreDevice audio ACTIVE payload observed: pt={}, ts_delta={:?}, payload={}B, head=[{}]",
                                    apkt.payload_type, ts_delta, apkt.payload.len(), head_hex
                                );
                            }
                            stream_telemetry.record_audio_rtp_packet(apkt.payload_type);
                            if !apkt.payload.is_empty() {
                                // Non-blocking try_send: audio must NEVER stall video RTP or HID!
                                let _ = audio_tx.try_send(CoreDeviceAudioPacket {
                                    payload_type: apkt.payload_type,
                                    sequence_number: apkt.sequence_number,
                                    timestamp: apkt.timestamp,
                                    received_at: Instant::now(),
                                    ntp_media_time_us: audio_sr_mapper.rtp_to_ntp_us(apkt.timestamp),
                                    payload: apkt.payload.to_vec(),
                                });
                            }
                        }
                    }
                }
                res = video_udp.recv() => {
                    let Ok(dg) = res else { break };
                    last_video_channel_rx_at = Instant::now();
                    if peer_port.is_none() && dg.source_port != 0 {
                        peer_port = Some(dg.source_port);
                    }
                    let data = &dg.data;
                    if is_rtcp(data) {
                        let _ = video_sr_mapper.update_from_rtcp(data);
                        if let Some(sr) = SenderReport::parse_first(data) {
                            media_ssrc = sr.ssrc;
                            last_lsr = sr.ntp_middle;
                            if let Some(pp) = peer_port {
                                let blocks = [ReportBlock {
                                    source_ssrc: sr.ssrc,
                                    highest_seq,
                                    lsr: sr.ntp_middle,
                                    ..Default::default()
                                }];
                                let reply = if !requested_initial_keyframe || !depacketizer.has_parameter_sets() {
                                    requested_initial_keyframe = true;
                                    let r = build_keyframe_request(our_ssrc, "idock", sr.ssrc, &blocks, fir_seq);
                                    fir_seq = fir_seq.wrapping_add(1);
                                    last_fir_at = Instant::now();
                                    r
                                } else {
                                    build_liveness(our_ssrc, "idock", &blocks)
                                };
                                let _ = video_udp.send_to(pp, reply).await;
                            }
                        }
                        continue;
                    }

                    if let Some(pkt) = RtpPacket::parse(data) {
                        if pkt.ssrc != 0 {
                            media_ssrc = pkt.ssrc;
                        }
                        if base_seq.is_none() {
                            base_seq = Some(pkt.sequence_number);
                        }
                        // Detect Wi-Fi RTP packet loss gaps -> flush partial AU, mark discontinuity, and request IDR keyframe (T03)
                        if let Some(prev) = prev_seq {
                            let expected = prev.wrapping_add(1);
                            if pkt.sequence_number != expected {
                                debug!(
                                    "CoreDevice RTP gap detected (expected {}, got {}) -> marking discontinuity & requesting IDR refresh",
                                    expected, pkt.sequence_number
                                );
                                if !pending_au.is_empty() {
                                    pending_au.clear();
                                    stream_telemetry.record_compressed_drop();
                                }
                                pending_discontinuity = true;
                                stream_telemetry.record_discontinuity();
                                if let Some(pp) = peer_port {
                                    if media_ssrc != 0 && last_fir_at.elapsed() >= Duration::from_millis(400) {
                                        let p = build_keyframe_request(our_ssrc, "idock", media_ssrc, &[], fir_seq);
                                        fir_seq = fir_seq.wrapping_add(1);
                                        last_fir_at = Instant::now();
                                        let _ = video_udp.send_to(pp, p).await;
                                    }
                                }
                            }
                        }
                        prev_seq = Some(pkt.sequence_number);
                        highest_seq_u16 = pkt.sequence_number;
                        highest_seq = pkt.sequence_number as u32;

                        depacketizer.push(pkt.sequence_number, pkt.timestamp, pkt.payload);
                        let chunk = depacketizer.take_output();
                        if !chunk.is_empty() {
                            pending_au.extend_from_slice(&chunk);
                        }

                        // Marker bit marks end of a video frame: send per-frame ACK & enqueue bounded AU to WMF (T03)
                        if pkt.marker {
                            if let Some(prev_vts) = last_video_frame_ts {
                                let vdt = pkt.timestamp.wrapping_sub(prev_vts);
                                if vdt > 0 && logged_video_ts_samples < 3 {
                                    logged_video_ts_samples += 1;
                                    debug!(
                                        "CoreDevice video RTP frame delta #{}: pt={}, ts_delta={} ticks",
                                        logged_video_ts_samples, pkt.payload_type, vdt
                                    );
                                }
                            }
                            last_video_frame_ts = Some(pkt.timestamp);
                            last_video_frame_rx_at = Instant::now();
                            if let Some(v_ntp_us) = video_sr_mapper.rtp_to_ntp_us(pkt.timestamp) {
                                let epoch = stream_telemetry.snapshot().session_epoch.max(1);
                                let dec = av_sync_stream.update_video(ClockAnchor {
                                    epoch,
                                    provenance: TimestampProvenance::SourceTicks { clock_hz: 24_000 },
                                    media_time_us: v_ntp_us,
                                    host_time_us: av_sync_stream.host_time_us_at(last_video_frame_rx_at),
                                });
                                stream_telemetry.set_av_sync(dec.state.as_str(), dec.offset_ms);
                            }
                            frame_count = frame_count.wrapping_add(1);
                            if let Some(pp) = peer_port {
                                let ack = build_frame_ack(our_ssrc, pkt.timestamp);
                                let _ = video_udp.send_to(pp, ack).await;
                            }
                            if !pending_au.is_empty() {
                                let au_bytes = std::mem::take(&mut pending_au);
                                let au_len = au_bytes.len();
                                let flags = inspect_hevc_annex_b(&au_bytes);
                                let cur_bytes = hevc_queued_bytes_prod.load(Ordering::Acquire);
                                let over_budget = cur_bytes.saturating_add(au_len) > MAX_COMPRESSED_QUEUE_BYTES
                                    && !flags.is_irap;

                                if over_budget {
                                    pending_discontinuity = true;
                                    stream_telemetry.record_compressed_drop();
                                    stream_telemetry.record_discontinuity();
                                    if let Some(pp) = peer_port {
                                        if media_ssrc != 0 && last_fir_at.elapsed() >= Duration::from_millis(400) {
                                            let p = build_keyframe_request(our_ssrc, "idock", media_ssrc, &[], fir_seq);
                                            fir_seq = fir_seq.wrapping_add(1);
                                            last_fir_at = Instant::now();
                                            let _ = video_udp.send_to(pp, p).await;
                                        }
                                    }
                                } else {
                                    let unit = CompressedAccessUnit {
                                        data: au_bytes,
                                        rtp_timestamp: Some(pkt.timestamp),
                                        ingress_at: Instant::now(),
                                        is_keyframe: flags.is_irap,
                                        has_param_sets: flags.has_all_param_sets(),
                                        discontinuity: pending_discontinuity,
                                    };
                                    match hevc_tx.try_send(unit) {
                                        Ok(()) => {
                                            pending_discontinuity = false;
                                            hevc_queued_bytes_prod.fetch_add(au_len, Ordering::AcqRel);
                                        }
                                        Err(_) => {
                                            // Queue full: mark discontinuity so decoder flushes & waits for a clean IDR (T03 / S02)
                                            pending_discontinuity = true;
                                            stream_telemetry.record_compressed_drop();
                                            stream_telemetry.record_discontinuity();
                                            if let Some(pp) = peer_port {
                                                if media_ssrc != 0 && last_fir_at.elapsed() >= Duration::from_millis(400) {
                                                    let p = build_keyframe_request(our_ssrc, "idock", media_ssrc, &[], fir_seq);
                                                    fir_seq = fir_seq.wrapping_add(1);
                                                    last_fir_at = Instant::now();
                                                    let _ = video_udp.send_to(pp, p).await;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Cleanly notify iOS DisplayService on teardown so USB <-> Wi-Fi hot-swap
        // can re-acquire the display stream immediately without waiting for timeout.
        let _ = tokio::time::timeout(
            Duration::from_millis(350),
            display_client.stop_media_stream(),
        )
        .await;
    });

    Ok(CoreDeviceMirrorSession {
        screen_size,
        input,
        hevc_rx,
        hevc_queued_bytes,
        audio_rx: Some(audio_rx),
        av_sync,
        stop_tx,
    })
}

fn log_negotiated_answer(kind: &str, resp: &plist::Value) {
    let Some(dict) = resp.as_dictionary() else {
        return;
    };
    let answer_bytes = dict
        .get("negotiatorAnswer")
        .or_else(|| dict.get("avcMediaStreamNegotiatorAnswer"))
        .and_then(|v| v.as_data());
    if let Some(bytes) = answer_bytes {
        match parse_answer_media_blob(bytes) {
            Ok(blob) => {
                for g in &blob.stream_groups {
                    for p in &g.payloads {
                        info!(
                            "CoreDevice {kind} answer payload: group={}, codec_type={}, rtp_pt={}, sample_rate={}Hz, p_time={}ms, flags=0x{:X}",
                            g.stream_group, p.codec_type, p.rtp_payload, p.rtp_sample_rate, p.p_time, p.media_flags
                        );
                    }
                }
                if blob.stream_groups.is_empty() {
                    debug!(
                        "CoreDevice {kind} answer decoded (0 stream_groups, general_info={:?})",
                        blob.general_info
                    );
                }
            }
            Err(e) => {
                debug!("CoreDevice {kind} answer blob parse note: {e}");
            }
        }
    } else {
        let keys: Vec<&str> = dict.keys().map(|k| k.as_str()).collect();
        info!("CoreDevice {kind} start_media_stream response keys: {keys:?}");
    }
}

fn extract_sender_port(resp: &plist::Value) -> Option<u16> {
    let dict = resp.as_dictionary()?;
    dict.get("senderPort")
        .or_else(|| dict.get("port"))
        .and_then(|v| v.as_unsigned_integer())
        .map(|p| p as u16)
}

fn extract_display_logical_size(val: &plist::Value) -> Option<ScreenSize> {
    let dict = val.as_dictionary()?;
    // Search common displayInfo / displays structures if present
    let displays = dict
        .get("displays")
        .or_else(|| dict.get("displayInfo"))
        .and_then(|v| v.as_array())?;
    let first = displays.first()?.as_dictionary()?;
    let w = first.get("width").and_then(|v| v.as_unsigned_integer())? as u32;
    let h = first.get("height").and_then(|v| v.as_unsigned_integer())? as u32;
    let scale = first
        .get("scale")
        .and_then(|v| {
            v.as_real()
                .or_else(|| v.as_unsigned_integer().map(|n| n as f64))
        })
        .unwrap_or(3.0);
    if w > 600 && scale > 1.0 {
        Some(ScreenSize::new(
            (w as f64 / scale).round() as u32,
            (h as f64 / scale).round() as u32,
        ))
    } else if w > 0 && h > 0 {
        Some(ScreenSize::new(w, h))
    } else {
        None
    }
}

/// Maps printable ASCII & control keys to USB HID Keyboard/Keypad usage codes (page 0x07).
fn char_to_hid_usage(ch: char) -> Option<(u8, bool)> {
    match ch {
        'a'..='z' => Some((0x04 + (ch as u8 - b'a'), false)),
        'A'..='Z' => Some((0x04 + (ch as u8 - b'A'), true)),
        '1'..='9' => Some((0x1E + (ch as u8 - b'1'), false)),
        '0' => Some((0x27, false)),
        '\n' | '\r' => Some((0x28, false)),
        '\u{0008}' => Some((0x2A, false)),
        '\t' => Some((0x2B, false)),
        ' ' => Some((0x2C, false)),
        '-' => Some((0x2D, false)),
        '_' => Some((0x2D, true)),
        '=' => Some((0x2E, false)),
        '+' => Some((0x2E, true)),
        '[' => Some((0x2F, false)),
        '{' => Some((0x2F, true)),
        ']' => Some((0x30, false)),
        '}' => Some((0x30, true)),
        '\\' => Some((0x31, false)),
        '|' => Some((0x31, true)),
        ';' => Some((0x33, false)),
        ':' => Some((0x33, true)),
        '\'' => Some((0x34, false)),
        '"' => Some((0x34, true)),
        '`' => Some((0x35, false)),
        '~' => Some((0x35, true)),
        ',' => Some((0x36, false)),
        '<' => Some((0x36, true)),
        '.' => Some((0x37, false)),
        '>' => Some((0x37, true)),
        '/' => Some((0x38, false)),
        '?' => Some((0x38, true)),
        '!' => Some((0x1E, true)),
        '@' => Some((0x1F, true)),
        '#' => Some((0x20, true)),
        '$' => Some((0x21, true)),
        '%' => Some((0x22, true)),
        '^' => Some((0x23, true)),
        '&' => Some((0x24, true)),
        '*' => Some((0x25, true)),
        '(' => Some((0x26, true)),
        ')' => Some((0x27, true)),
        _ => None,
    }
}

/// Classifies raw Apple `CoreDeviceError` / `DisplayService` responses into a concise Vietnamese
/// message without dumping multi-kilobyte `userInfoWithNSSecureCoding` plist byte arrays to the UI.
/// Returns `(non_retryable, friendly_message)`.
pub(crate) fn classify_coredevice_display_error(raw: &str) -> (bool, String) {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("phone or voip call") || raw.contains("Integer(9022)") || raw.contains("9022")
    {
        return (
            true,
            "[DEVICE_BUSY:CALL_IN_PROGRESS] iPhone đang trong cuộc gọi hoặc ứng dụng VoIP (Zalo, Messenger, Discord, FaceTime...) đang giữ âm thanh/CallKit. Hãy kết thúc cuộc gọi rồi bấm Kết nối lại, hoặc dùng 'Chỉ xem (AirPlay)'."
                .to_string(),
        );
    }
    if lower.contains("device is locked")
        || lower.contains("passcode")
        || lower.contains("unlock the device")
    {
        return (
            true,
            "[DEVICE_BUSY:LOCKED] Màn hình iPhone đang khóa — hãy mở khóa iPhone rồi bấm Kết nối lại."
                .to_string(),
        );
    }
    if let Some(desc) = extract_ns_localized_description(raw) {
        return (
            false,
            format!("iPhone từ chối mở luồng hiển thị CoreDevice: {desc}"),
        );
    }
    (
        false,
        "Không thể mở luồng hiển thị CoreDevice trên iPhone — hãy mở khóa màn hình iPhone rồi thử lại."
            .to_string(),
    )
}

fn extract_ns_localized_description(raw: &str) -> Option<&str> {
    let key = "\"NSLocalizedDescription\": String(\"";
    let start = raw.find(key)? + key.len();
    let rest = &raw[start..];
    let end = rest.find("\")")?;
    let desc = rest[..end].trim();
    if desc.is_empty() {
        None
    } else {
        Some(desc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_coredevice_error_9022_as_non_retryable_call_in_progress() {
        let raw = r#"device returned an error: Dictionary({"code": Integer(9022), "userInfo": Dictionary({"NSLocalizedDescription": String("A phone or VoIP call is currently in progress on the device.")})})"#;
        let (non_retryable, msg) = classify_coredevice_display_error(raw);
        assert!(non_retryable);
        assert!(msg.contains("[DEVICE_BUSY:CALL_IN_PROGRESS]"));
        assert!(!msg.contains("userInfoWithNSSecureCoding"));
    }

    #[test]
    fn extracts_clean_ns_localized_description_without_plist_dump() {
        let raw = r#"Dictionary({"userInfoWithNSSecureCoding": Data([1,2,3]), "userInfo": Dictionary({"NSLocalizedDescription": String("Display stream busy right now.")})})"#;
        let (non_retryable, msg) = classify_coredevice_display_error(raw);
        assert!(!non_retryable);
        assert!(msg.contains("Display stream busy right now."));
        assert!(!msg.contains("Data([1,2,3])"));
    }

    #[test]
    fn splits_ascii_and_vietnamese_runs_preserving_control_keys_for_hid() {
        // VNI mode: Vietnamese transcodes to pure HID ASCII with zero Pasteboard runs
        assert_eq!(
            split_text_into_runs("\u{0008}\u{0008}ươ", VietnameseInputMode::Vni),
            vec![TextRun::AsciiHid("\u{0008}\u{0008}u7o7".into())]
        );
        assert_eq!(
            split_text_into_runs("Xin chào Việt Nam\n", VietnameseInputMode::Vni),
            vec![TextRun::AsciiHid("Xin cha2o Vie65t Nam\n".into())]
        );
        // Non-Vietnamese emoji still falls back to UnicodePaste
        assert_eq!(
            split_text_into_runs("Chào 😀", VietnameseInputMode::Vni),
            vec![
                TextRun::AsciiHid("Cha2o ".into()),
                TextRun::UnicodePaste("😀".into()),
            ]
        );
        // Telex mode: transcodes to Telex HID ASCII
        assert_eq!(
            split_text_into_runs("tiếng việt", VietnameseInputMode::Telex),
            vec![TextRun::AsciiHid("tieesng vieejt".into())]
        );
        // Pasteboard mode: preserves full Unicode segments + HID control keys
        assert_eq!(
            split_text_into_runs("hello world\n", VietnameseInputMode::Pasteboard),
            vec![TextRun::AsciiHid("hello world\n".into())]
        );
        assert_eq!(
            split_text_into_runs("\u{0008}\u{0008}ươ", VietnameseInputMode::Pasteboard),
            vec![
                TextRun::AsciiHid("\u{0008}\u{0008}".into()),
                TextRun::UnicodePaste("ươ".into()),
            ]
        );
        assert_eq!(
            split_text_into_runs("xin chào bạn\n", VietnameseInputMode::Pasteboard),
            vec![
                TextRun::UnicodePaste("xin chào bạn".into()),
                TextRun::AsciiHid("\n".into()),
            ]
        );
        assert_eq!(
            split_text_into_runs("abc\u{0008}ế\tdef", VietnameseInputMode::Pasteboard),
            vec![
                TextRun::AsciiHid("abc\u{0008}".into()),
                TextRun::UnicodePaste("ế".into()),
                TextRun::AsciiHid("\tdef".into()),
            ]
        );
    }

    #[test]
    fn maps_key_actions_to_expected_usb_hid_combos() {
        assert_eq!(key_action_to_hid(KeyAction::Paste), (&[HID_MOD_LEFT_GUI][..], 0x19));
        assert_eq!(key_action_to_hid(KeyAction::Copy), (&[HID_MOD_LEFT_GUI][..], 0x06));
        assert_eq!(key_action_to_hid(KeyAction::SelectAll), (&[HID_MOD_LEFT_GUI][..], 0x04));
        assert_eq!(
            key_action_to_hid(KeyAction::Redo),
            (&[HID_MOD_LEFT_GUI, HID_MOD_LEFT_SHIFT][..], 0x1D)
        );
        assert_eq!(key_action_to_hid(KeyAction::ArrowLeft), (&[][..], 0x50));
        assert_eq!(key_action_to_hid(KeyAction::Delete), (&[][..], 0x4C));
    }
}
