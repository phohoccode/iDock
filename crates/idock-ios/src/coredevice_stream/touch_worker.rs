use super::hid_input::CoreDeviceInputBackend;
use super::{lock_hid, run_hid_op, HidChannelReconnector, LiveTouchCmd};
use idevice::services::core_device::hid::{
    DigitizerEdge, DigitizerEventType, DigitizerTarget, IndigoHidClient, UniversalHidServiceClient,
    TOUCHSCREEN_STATE_CONTACT, TOUCHSCREEN_STATE_RELEASE,
};
use idevice::ReadWrite;
use idock_core::{Point, ScreenSize, TelemetryTracker};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch, Mutex};
use tracing::debug;

/// Minimum interval between consecutive `TouchMove` RPCs over Wi-Fi `CdTunnel` (~55 Hz) so
/// fast mouse drags don't flood the shared userspace TCP/TLS-PSK tunnel while keeping full
/// 120 Hz zero-pacing responsiveness over USB.
const WIFI_TOUCH_MOVE_MIN_INTERVAL: Duration = Duration::from_millis(18);

/// Spawns the strict-FIFO live-touch worker so Down -> Move -> Up never reorder, with Wi-Fi
/// move pacing (~55 Hz), per-event timeouts, and immediate in-place HID/Indigo channel
/// self-healing (no video/audio interruption) when an XPC frame times out.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_live_touch_worker(
    uhid_w: Arc<Mutex<UniversalHidServiceClient<Box<dyn ReadWrite>>>>,
    indigo_w: Arc<Mutex<Option<IndigoHidClient<Box<dyn ReadWrite>>>>>,
    reconnector: Arc<HidChannelReconnector>,
    tel_w: TelemetryTracker,
    mut hid_stop_rx: watch::Receiver<bool>,
    sz: ScreenSize,
    mut touch_rx: mpsc::UnboundedReceiver<LiveTouchCmd>,
) {
    tokio::spawn(async move {
        let mut down_active = false;
        let mut last_pt = Point::new(0.0, 0.0);
        let mut active_edge = DigitizerEdge::None;
        let is_wifi = reconnector.is_wifi();
        let op_timeout = if is_wifi {
            Duration::from_millis(1200)
        } else {
            Duration::from_millis(800)
        };
        let mut last_move_sent_at = Instant::now() - WIFI_TOUCH_MOVE_MIN_INTERVAL;

        let w = sz.width.max(1) as f64;
        let h = sz.height.max(1) as f64;

        let to_norm =
            |pt: Point| -> (f64, f64) { ((pt.x / w).clamp(0.0, 1.0), (pt.y / h).clamp(0.0, 1.0)) };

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
                        let mut ok = false;
                        if let Ok(mut guard) =
                            lock_hid(&indigo_w, &mut hid_stop_rx, "touch_down_edge").await
                        {
                            if let Some(ind) = guard.as_mut() {
                                ok = run_hid_op(
                                    &mut hid_stop_rx,
                                    op_timeout,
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
                            }
                        }
                        if !ok && !*hid_stop_rx.borrow() {
                            down_active = false;
                            active_edge = DigitizerEdge::None;
                            reconnector.reopen_indigo(&indigo_w, &mut hid_stop_rx).await;
                        }
                    } else {
                        let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                        let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_down").await {
                            Ok(mut u) => run_hid_op(
                                &mut hid_stop_rx,
                                op_timeout,
                                "touch_down",
                                u.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None),
                            )
                            .await
                            .is_ok(),
                            Err(_) => false,
                        };
                        if !ok && !*hid_stop_rx.borrow() {
                            // A cancelled future may leave `uhid`'s XPC stream framing desynchronized;
                            // heal immediately in-place so the next touch works cleanly!
                            down_active = false;
                            if reconnector.reopen_uhid(&uhid_w, &mut hid_stop_rx).await {
                                // Best-effort retry the user's touch down on the healed channel
                                if let Ok(mut u) =
                                    lock_hid(&uhid_w, &mut hid_stop_rx, "touch_down_retry").await
                                {
                                    if run_hid_op(
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        "touch_down_retry",
                                        u.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None),
                                    )
                                    .await
                                    .is_ok()
                                    {
                                        down_active = true;
                                    }
                                }
                            }
                        }
                    }
                    last_move_sent_at = Instant::now();
                    tel_w.record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
                }
                LiveTouchCmd::Move(mut pt) => {
                    // Coalesce move backlog while preserving any trailing Up/Down edge event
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

                    // On Wi-Fi, pace pure Move RPCs to ~55 Hz (never delaying an Up edge!)
                    // so fast drags don't flood the shared TLS-PSK CdTunnel.
                    if is_wifi
                        && deferred_up.is_none()
                        && last_move_sent_at.elapsed() < WIFI_TOUCH_MOVE_MIN_INTERVAL
                    {
                        let wait = WIFI_TOUCH_MOVE_MIN_INTERVAL
                            .saturating_sub(last_move_sent_at.elapsed());
                        let deadline = tokio::time::Instant::now() + wait;
                        loop {
                            let sleep = tokio::time::sleep_until(deadline);
                            tokio::pin!(sleep);
                            tokio::select! {
                                biased;
                                changed = hid_stop_rx.changed() => {
                                    if changed.is_err() || *hid_stop_rx.borrow() {
                                        break;
                                    }
                                }
                                maybe = touch_rx.recv() => {
                                    match maybe {
                                        Some(LiveTouchCmd::Move(newer)) => pt = newer,
                                        Some(LiveTouchCmd::Up(up_pt)) => {
                                            deferred_up = Some(up_pt);
                                            break;
                                        }
                                        Some(LiveTouchCmd::Down(d_pt)) => {
                                            pt = d_pt;
                                            break;
                                        }
                                        None => break,
                                    }
                                }
                                _ = &mut sleep => break,
                            }
                        }
                    }

                    if down_active {
                        last_pt = pt;
                        if active_edge != DigitizerEdge::None {
                            let norm = to_norm(pt);
                            let mut ok = false;
                            if let Ok(mut guard) =
                                lock_hid(&indigo_w, &mut hid_stop_rx, "touch_move_edge").await
                            {
                                if let Some(ind) = guard.as_mut() {
                                    ok = run_hid_op(
                                        &mut hid_stop_rx,
                                        op_timeout,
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
                                }
                            }
                            if !ok && !*hid_stop_rx.borrow() {
                                down_active = false;
                                active_edge = DigitizerEdge::None;
                                reconnector.reopen_indigo(&indigo_w, &mut hid_stop_rx).await;
                            }
                        } else {
                            let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                            let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_move").await {
                                Ok(mut u) => run_hid_op(
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    "touch_move",
                                    u.send_touchscreen(TOUCHSCREEN_STATE_CONTACT, x, y, None),
                                )
                                .await
                                .is_ok(),
                                Err(_) => false,
                            };
                            if !ok && !*hid_stop_rx.borrow() {
                                down_active = false;
                                reconnector.reopen_uhid(&uhid_w, &mut hid_stop_rx).await;
                            }
                        }
                        last_move_sent_at = Instant::now();
                    }

                    if let Some(up_pt) = deferred_up {
                        if down_active {
                            last_pt = pt;
                            if active_edge != DigitizerEdge::None {
                                let norm = to_norm(up_pt);
                                let mut ok = false;
                                if let Ok(mut guard) =
                                    lock_hid(&indigo_w, &mut hid_stop_rx, "touch_up_edge").await
                                {
                                    if let Some(ind) = guard.as_mut() {
                                        ok = run_hid_op(
                                            &mut hid_stop_rx,
                                            op_timeout,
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
                                    }
                                }
                                if !ok && !*hid_stop_rx.borrow() {
                                    reconnector.reopen_indigo(&indigo_w, &mut hid_stop_rx).await;
                                }
                            } else {
                                let (ux, uy) =
                                    CoreDeviceInputBackend::to_hid_xy_with_size(sz, up_pt);
                                let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up").await
                                {
                                    Ok(mut u) => run_hid_op(
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        "touch_up",
                                        u.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, ux, uy, None),
                                    )
                                    .await
                                    .is_ok(),
                                    Err(_) => false,
                                };
                                if !ok
                                    && !*hid_stop_rx.borrow()
                                    && reconnector.reopen_uhid(&uhid_w, &mut hid_stop_rx).await
                                {
                                    if let Ok(mut u) =
                                        lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up_retry").await
                                    {
                                        let _ = run_hid_op(
                                            &mut hid_stop_rx,
                                            op_timeout,
                                            "touch_up_retry",
                                            u.send_touchscreen(
                                                TOUCHSCREEN_STATE_RELEASE,
                                                ux,
                                                uy,
                                                None,
                                            ),
                                        )
                                        .await;
                                    }
                                }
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
                            let mut ok = false;
                            if let Ok(mut guard) =
                                lock_hid(&indigo_w, &mut hid_stop_rx, "touch_up_edge").await
                            {
                                if let Some(ind) = guard.as_mut() {
                                    ok = run_hid_op(
                                        &mut hid_stop_rx,
                                        op_timeout,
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
                                }
                            }
                            if !ok && !*hid_stop_rx.borrow() {
                                reconnector.reopen_indigo(&indigo_w, &mut hid_stop_rx).await;
                            }
                        } else {
                            let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
                            let ok = match lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up").await {
                                Ok(mut u) => run_hid_op(
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    "touch_up",
                                    u.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x, y, None),
                                )
                                .await
                                .is_ok(),
                                Err(_) => false,
                            };
                            if !ok
                                && !*hid_stop_rx.borrow()
                                && reconnector.reopen_uhid(&uhid_w, &mut hid_stop_rx).await
                            {
                                if let Ok(mut u) =
                                    lock_hid(&uhid_w, &mut hid_stop_rx, "touch_up_retry").await
                                {
                                    let _ = run_hid_op(
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        "touch_up_retry",
                                        u.send_touchscreen(TOUCHSCREEN_STATE_RELEASE, x, y, None),
                                    )
                                    .await;
                                }
                            }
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
