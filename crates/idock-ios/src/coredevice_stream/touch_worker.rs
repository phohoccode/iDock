use super::hid_input::CoreDeviceInputBackend;
use super::{lock_hid, run_hid_op, LiveTouchCmd};
use idevice::services::core_device::hid::{
    DigitizerEdge, DigitizerEventType, DigitizerTarget, IndigoHidClient, UniversalHidServiceClient,
    TOUCHSCREEN_STATE_CONTACT, TOUCHSCREEN_STATE_RELEASE,
};
use idevice::ReadWrite;
use idock_core::{Point, ScreenSize, TelemetryTracker};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch, Mutex};
use tracing::{debug, warn};

/// Spawns the strict-FIFO 120Hz live-touch worker so Down -> Move -> Up never reorder,
/// with per-event timeouts, transport-switch cancellation, and dead-tunnel detection.
pub(super) fn spawn_live_touch_worker(
    uhid_w: Arc<Mutex<UniversalHidServiceClient<Box<dyn ReadWrite>>>>,
    indigo_w: Arc<Mutex<Option<IndigoHidClient<Box<dyn ReadWrite>>>>>,
    tel_w: TelemetryTracker,
    stop_on_err: watch::Sender<bool>,
    mut hid_stop_rx: watch::Receiver<bool>,
    sz: ScreenSize,
    mut touch_rx: mpsc::UnboundedReceiver<LiveTouchCmd>,
) {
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
