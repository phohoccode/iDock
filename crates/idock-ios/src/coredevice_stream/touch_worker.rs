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

/// Adaptive send-start-to-send-start cadence for consecutive `TouchMove` RPCs over Wi-Fi
/// `CdTunnel`: ~100 Hz (`10 ms`) when the tunnel is responsive, relaxing to ~62 Hz (`16 ms`)
/// only when the previous send exceeded `WIFI_CONGESTED_SEND_THRESHOLD`.
///
/// Crucially measured from **send start** (not post-send completion) so network RTT is never
/// added on top of a fixed sleep, and NEVER applied to `TouchDown`, the first `TouchMove` after
/// `TouchDown`, or `TouchUp`.
const WIFI_TOUCH_MOVE_MIN_INTERVAL_FAST: Duration = Duration::from_millis(10);
const WIFI_TOUCH_MOVE_MIN_INTERVAL_CONGESTED: Duration = Duration::from_millis(16);
const WIFI_CONGESTED_SEND_THRESHOLD: Duration = Duration::from_millis(14);

/// Point-bounded screen edge strips where an inward drag triggers an iOS system edge-swipe via
/// Indigo (Top: Notification/Control Center, Bottom: Home/App Switcher, Left: Back).
/// Using `min(points, normalized_cap)` keeps edge zones consistent across iPhone SE (375x667),
/// iPhone 14/15/16 Pro (393x852), Pro Max (440x956), and Landscape (852x393 / 956x440) without
/// swallowing bottom tab-bar buttons or bloating the left bezel in landscape.
const TOP_EDGE_MAX_PT: f64 = 44.0;
const TOP_EDGE_MAX_NY: f64 = 0.055;
const BOTTOM_EDGE_MAX_PT: f64 = 28.0;
const BOTTOM_EDGE_MAX_NY: f64 = 0.042;
const LEFT_EDGE_MAX_PT: f64 = 16.0;
const LEFT_EDGE_MAX_NX: f64 = 0.04;

/// Inward travel (in iOS logical points) required to commit a pending edge touch as a system
/// edge-swipe gesture.
const EDGE_SWIPE_COMMIT_PT: f64 = 10.0;
/// Tangential or outward travel (in iOS logical points) that immediately commits to direct `uhid`
/// touch (e.g., swiping left/right on Dynamic Island to hide/switch a Live Activity).
const DIRECT_TOUCH_COMMIT_PT: f64 = 8.0;
/// Inward component must dominate tangential movement by this ratio to count as an edge-swipe.
const EDGE_SWIPE_DIRECTION_RATIO: f64 = 1.15;
/// Holding still inside an edge zone for this duration commits to direct `uhid` touch so
/// long-pressing Dynamic Island expands Live Activities / media controls smoothly.
const EDGE_HOLD_DIRECT_TIMEOUT: Duration = Duration::from_millis(75);
/// Brief dwell between `CONTACT` and `RELEASE` for a quick deferred tap inside an edge zone so
/// SpringBoard / Dynamic Island always samples both states across distinct 60 Hz scan frames.
const DEFERRED_TAP_DWELL: Duration = Duration::from_millis(18);

/// Computes the remaining pacing sleep before the next Wi-Fi `TouchMove`, measured strictly from
/// `last_move_started_at` (send start) so RTT never compounds with the interval.
/// Returns `Duration::ZERO` on USB, on the first move after `TouchDown` (`last_move_started_at`
/// is `None`), when a trailing `TouchUp` is queued, or when the previous send already exceeded
/// the target cadence.
#[inline]
pub(crate) fn compute_wifi_move_wait(
    is_wifi: bool,
    has_deferred_up: bool,
    last_move_started_at: Option<Instant>,
    last_move_send_duration: Duration,
    now: Instant,
) -> Duration {
    if !is_wifi || has_deferred_up {
        return Duration::ZERO;
    }
    let Some(started_at) = last_move_started_at else {
        return Duration::ZERO;
    };
    let target_interval = if last_move_send_duration >= WIFI_CONGESTED_SEND_THRESHOLD {
        WIFI_TOUCH_MOVE_MIN_INTERVAL_CONGESTED
    } else {
        WIFI_TOUCH_MOVE_MIN_INTERVAL_FAST
    };
    target_interval.saturating_sub(now.saturating_duration_since(started_at))
}

type UhidSlot = Arc<Mutex<UniversalHidServiceClient<Box<dyn ReadWrite>>>>;
type IndigoSlot = Arc<Mutex<Option<IndigoHidClient<Box<dyn ReadWrite>>>>>;

#[derive(Debug, Clone, Copy)]
struct PendingEdgeTouch {
    edge: DigitizerEdge,
    start_pt: Point,
    start_norm: (f64, f64),
    deadline: tokio::time::Instant,
    t0: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeDisambiguation {
    Undecided,
    CommitEdge(DigitizerEdge),
    CommitDirectTouch,
}

#[inline]
fn edge_candidate_for_point(sz: ScreenSize, pt: Point) -> Option<DigitizerEdge> {
    let w = sz.width.max(1) as f64;
    let h = sz.height.max(1) as f64;
    let top_band = (h * TOP_EDGE_MAX_NY).min(TOP_EDGE_MAX_PT);
    let bottom_band = (h * BOTTOM_EDGE_MAX_NY).min(BOTTOM_EDGE_MAX_PT);
    let left_band = (w * LEFT_EDGE_MAX_NX).min(LEFT_EDGE_MAX_PT);

    if pt.y >= h - bottom_band {
        Some(DigitizerEdge::Bottom)
    } else if pt.y <= top_band {
        Some(DigitizerEdge::Top)
    } else if pt.x <= left_band {
        Some(DigitizerEdge::Left)
    } else {
        None
    }
}

#[inline]
fn edge_start_norm(edge: DigitizerEdge, norm: (f64, f64)) -> (f64, f64) {
    match edge {
        DigitizerEdge::Bottom => (norm.0, 0.995),
        DigitizerEdge::Top => (norm.0, 0.005),
        DigitizerEdge::Left => (0.005, norm.1),
        DigitizerEdge::Right => (0.995, norm.1),
        DigitizerEdge::None => norm,
    }
}

fn classify_edge_drag(edge: DigitizerEdge, start: Point, cur: Point) -> EdgeDisambiguation {
    let dx = cur.x - start.x;
    let dy = cur.y - start.y;
    let (inward, tangential) = match edge {
        DigitizerEdge::Top => (dy, dx.abs()),
        DigitizerEdge::Bottom => (-dy, dx.abs()),
        DigitizerEdge::Left => (dx, dy.abs()),
        DigitizerEdge::Right => (-dx, dy.abs()),
        DigitizerEdge::None => return EdgeDisambiguation::CommitDirectTouch,
    };
    if inward >= EDGE_SWIPE_COMMIT_PT && inward >= tangential * EDGE_SWIPE_DIRECTION_RATIO {
        return EdgeDisambiguation::CommitEdge(edge);
    }
    let dist = dx.hypot(dy);
    if tangential >= DIRECT_TOUCH_COMMIT_PT
        || inward <= -DIRECT_TOUCH_COMMIT_PT
        || (dist >= EDGE_SWIPE_COMMIT_PT && inward < tangential * EDGE_SWIPE_DIRECTION_RATIO)
    {
        return EdgeDisambiguation::CommitDirectTouch;
    }
    EdgeDisambiguation::Undecided
}

#[allow(clippy::too_many_arguments)]
async fn send_uhid_touch(
    uhid_w: &UhidSlot,
    reconnector: &HidChannelReconnector,
    tel_w: &TelemetryTracker,
    hid_stop_rx: &mut watch::Receiver<bool>,
    op_timeout: Duration,
    sz: ScreenSize,
    pt: Point,
    state: u8,
    stage: &'static str,
    retry_stage: Option<&'static str>,
    is_move: bool,
) -> bool {
    let t_send = Instant::now();
    let (x, y) = CoreDeviceInputBackend::to_hid_xy_with_size(sz, pt);
    let ok = match lock_hid(uhid_w, hid_stop_rx, stage).await {
        Ok(mut u) => {
            let _scope = reconnector.uhid_probe().enter_send();
            run_hid_op(
                hid_stop_rx,
                op_timeout,
                stage,
                u.send_touchscreen(state, x, y, None),
            )
            .await
            .is_ok()
        }
        Err(_) => false,
    };
    if ok {
        tel_w.record_hid_send(t_send.elapsed().as_secs_f32() * 1000.0, is_move);
        return true;
    }
    if *hid_stop_rx.borrow() {
        return false;
    }
    if reconnector.reopen_uhid(uhid_w, hid_stop_rx).await {
        if let Some(r_stage) = retry_stage {
            if let Ok(mut u) = lock_hid(uhid_w, hid_stop_rx, r_stage).await {
                let _scope = reconnector.uhid_probe().enter_send();
                let retried = run_hid_op(
                    hid_stop_rx,
                    op_timeout,
                    r_stage,
                    u.send_touchscreen(state, x, y, None),
                )
                .await
                .is_ok();
                if retried {
                    tel_w.record_hid_send(t_send.elapsed().as_secs_f32() * 1000.0, is_move);
                }
                return retried;
            }
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
async fn send_indigo_edge(
    indigo_w: &IndigoSlot,
    reconnector: &HidChannelReconnector,
    tel_w: &TelemetryTracker,
    hid_stop_rx: &mut watch::Receiver<bool>,
    op_timeout: Duration,
    norm: (f64, f64),
    event_type: DigitizerEventType,
    edge: DigitizerEdge,
    stage: &'static str,
    is_move: bool,
) -> bool {
    let t_send = Instant::now();
    let mut ok = false;
    if let Ok(mut guard) = lock_hid(indigo_w, hid_stop_rx, stage).await {
        if let Some(ind) = guard.as_mut() {
            let _scope = reconnector.indigo_probe().enter_send();
            ok = run_hid_op(
                hid_stop_rx,
                op_timeout,
                stage,
                ind.send_digitizer(norm, None, event_type, edge, DigitizerTarget::MainScreen),
            )
            .await
            .is_ok();
        }
    }
    if ok {
        tel_w.record_hid_send(t_send.elapsed().as_secs_f32() * 1000.0, is_move);
    } else if !*hid_stop_rx.borrow() {
        reconnector.reopen_indigo(indigo_w, hid_stop_rx).await;
    }
    ok
}

/// Spawns the strict-FIFO live-touch worker so Down -> Move -> Up never reorder, with smart edge
/// disambiguation (so Dynamic Island / status-bar taps, long-presses, and horizontal swipes work
/// alongside system edge-swipes), Wi-Fi move pacing (~55 Hz), per-event timeouts, and immediate
/// in-place HID/Indigo channel self-healing (no video/audio interruption).
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_live_touch_worker(
    uhid_w: UhidSlot,
    indigo_w: IndigoSlot,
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
        let mut pending_edge: Option<PendingEdgeTouch> = None;
        let is_wifi = reconnector.is_wifi();
        let op_timeout = if is_wifi {
            Duration::from_millis(1200)
        } else {
            Duration::from_millis(800)
        };
        let mut last_move_started_at: Option<Instant> = None;
        let mut last_move_send_duration = Duration::ZERO;

        let w = sz.width.max(1) as f64;
        let h = sz.height.max(1) as f64;

        let to_norm =
            |pt: Point| -> (f64, f64) { ((pt.x / w).clamp(0.0, 1.0), (pt.y / h).clamp(0.0, 1.0)) };

        loop {
            let cmd = if let Some(pending) = pending_edge {
                let hold_timer = tokio::time::sleep_until(pending.deadline);
                tokio::pin!(hold_timer);
                tokio::select! {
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
                    _ = &mut hold_timer => {
                        // User held still inside an edge zone (e.g. long-pressing Dynamic Island)
                        // -> commit to continuous direct `uhid` contact.
                        pending_edge = None;
                        debug!(
                            "Edge hold timeout ({:?}) -> committing direct uhid contact at ({:.1},{:.1})",
                            pending.edge, pending.start_pt.x, pending.start_pt.y
                        );
                        let ok = send_uhid_touch(
                            &uhid_w,
                            &reconnector,
                            &tel_w,
                            &mut hid_stop_rx,
                            op_timeout,
                            sz,
                            pending.start_pt,
                            TOUCHSCREEN_STATE_CONTACT,
                            "touch_down_hold",
                            Some("touch_down_retry"),
                            false,
                        )
                        .await;
                        down_active = ok;
                        active_edge = DigitizerEdge::None;
                        last_pt = pending.start_pt;
                        last_move_started_at = None;
                        last_move_send_duration = Duration::ZERO;
                        tel_w.record_input_rtt(pending.t0.elapsed().as_secs_f32() * 1000.0);
                        continue;
                    }
                }
            } else {
                tokio::select! {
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
                }
            };
            if *hid_stop_rx.borrow() {
                break;
            }
            match cmd {
                LiveTouchCmd::Down(pt, enqueued_at) => {
                    tel_w.record_hid_worker_queue_delay(
                        enqueued_at.elapsed().as_secs_f32() * 1000.0,
                    );
                    let t0 = Instant::now();
                    last_pt = pt;
                    pending_edge = None;
                    active_edge = DigitizerEdge::None;

                    let (nx, ny) = to_norm(pt);
                    if let Some(edge) = edge_candidate_for_point(sz, pt) {
                        // Defer commitment briefly so quick taps, long-presses, and horizontal
                        // swipes on Dynamic Island / status bar / edge buttons go to `uhid`,
                        // while clear inward drags trigger Indigo system edge-swipes.
                        down_active = false;
                        last_move_started_at = None;
                        last_move_send_duration = Duration::ZERO;
                        pending_edge = Some(PendingEdgeTouch {
                            edge,
                            start_pt: pt,
                            start_norm: (nx, ny),
                            deadline: tokio::time::Instant::now() + EDGE_HOLD_DIRECT_TIMEOUT,
                            t0,
                        });
                        continue;
                    }

                    down_active = send_uhid_touch(
                        &uhid_w,
                        &reconnector,
                        &tel_w,
                        &mut hid_stop_rx,
                        op_timeout,
                        sz,
                        pt,
                        TOUCHSCREEN_STATE_CONTACT,
                        "touch_down",
                        Some("touch_down_retry"),
                        false,
                    )
                    .await;
                    // Never throttle the very first TouchMove after TouchDown!
                    last_move_started_at = None;
                    last_move_send_duration = Duration::ZERO;
                    tel_w.record_input_rtt(t0.elapsed().as_secs_f32() * 1000.0);
                }
                LiveTouchCmd::Move(mut pt, mut enqueued_at) => {
                    // Coalesce move backlog while preserving any trailing Up/Down edge event
                    let mut deferred_up: Option<Point> = None;
                    while let Ok(next) = touch_rx.try_recv() {
                        match next {
                            LiveTouchCmd::Move(newer, ts) => {
                                pt = newer;
                                enqueued_at = ts;
                            }
                            LiveTouchCmd::Up(up_pt, _) => {
                                deferred_up = Some(up_pt);
                                break;
                            }
                            LiveTouchCmd::Down(d_pt, ts) => {
                                pt = d_pt;
                                enqueued_at = ts;
                                break;
                            }
                        }
                    }

                    // Resolve any pending edge disambiguation before pacing or sending moves
                    if let Some(pending) = pending_edge {
                        let probe_pt = deferred_up.unwrap_or(pt);
                        match classify_edge_drag(pending.edge, pending.start_pt, probe_pt) {
                            EdgeDisambiguation::CommitEdge(edge) => {
                                pending_edge = None;
                                let start_norm = edge_start_norm(edge, pending.start_norm);
                                debug!(
                                    "Indigo edge Start edge={:?} norm=({:.3},{:.3})",
                                    edge, start_norm.0, start_norm.1
                                );
                                let ok = send_indigo_edge(
                                    &indigo_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    start_norm,
                                    DigitizerEventType::Start,
                                    edge,
                                    "touch_down_edge",
                                    false,
                                )
                                .await;
                                down_active = ok;
                                active_edge = if ok { edge } else { DigitizerEdge::None };
                                last_pt = pending.start_pt;
                                last_move_started_at = None;
                                last_move_send_duration = Duration::ZERO;
                                tel_w.record_input_rtt(pending.t0.elapsed().as_secs_f32() * 1000.0);
                            }
                            EdgeDisambiguation::CommitDirectTouch => {
                                pending_edge = None;
                                debug!(
                                    "Edge tangential/outward move ({:?}) -> direct uhid drag from ({:.1},{:.1})",
                                    pending.edge, pending.start_pt.x, pending.start_pt.y
                                );
                                let ok = send_uhid_touch(
                                    &uhid_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    sz,
                                    pending.start_pt,
                                    TOUCHSCREEN_STATE_CONTACT,
                                    "touch_down_direct",
                                    Some("touch_down_retry"),
                                    false,
                                )
                                .await;
                                down_active = ok;
                                active_edge = DigitizerEdge::None;
                                last_pt = pending.start_pt;
                                last_move_started_at = None;
                                last_move_send_duration = Duration::ZERO;
                                tel_w.record_input_rtt(pending.t0.elapsed().as_secs_f32() * 1000.0);
                            }
                            EdgeDisambiguation::Undecided => {
                                if let Some(up_pt) = deferred_up {
                                    // Quick tap with minor cursor jitter inside an edge zone!
                                    pending_edge = None;
                                    debug!(
                                        "Edge quick tap ({:?}) -> direct uhid tap at ({:.1},{:.1})",
                                        pending.edge, pending.start_pt.x, pending.start_pt.y
                                    );
                                    if send_uhid_touch(
                                        &uhid_w,
                                        &reconnector,
                                        &tel_w,
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        sz,
                                        pending.start_pt,
                                        TOUCHSCREEN_STATE_CONTACT,
                                        "touch_tap_down",
                                        Some("touch_down_retry"),
                                        false,
                                    )
                                    .await
                                    {
                                        tokio::time::sleep(DEFERRED_TAP_DWELL).await;
                                        let _ = send_uhid_touch(
                                            &uhid_w,
                                            &reconnector,
                                            &tel_w,
                                            &mut hid_stop_rx,
                                            op_timeout,
                                            sz,
                                            up_pt,
                                            TOUCHSCREEN_STATE_RELEASE,
                                            "touch_tap_up",
                                            Some("touch_up_retry"),
                                            false,
                                        )
                                        .await;
                                    }
                                    tel_w.record_input_rtt(
                                        pending.t0.elapsed().as_secs_f32() * 1000.0,
                                    );
                                }
                                continue;
                            }
                        }
                    }

                    // On Wi-Fi, pace pure Move RPCs measured from the START of the previous send
                    // (zero post-send sleep compounding with RTT, 0ms on first move after Down,
                    // and never delaying an Up edge).
                    let wait = compute_wifi_move_wait(
                        is_wifi,
                        deferred_up.is_some(),
                        last_move_started_at,
                        last_move_send_duration,
                        Instant::now(),
                    );
                    if !wait.is_zero() {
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
                                        Some(LiveTouchCmd::Move(newer, ts)) => {
                                            pt = newer;
                                            enqueued_at = ts;
                                        }
                                        Some(LiveTouchCmd::Up(up_pt, _)) => {
                                            deferred_up = Some(up_pt);
                                            break;
                                        }
                                        Some(LiveTouchCmd::Down(d_pt, ts)) => {
                                            pt = d_pt;
                                            enqueued_at = ts;
                                            break;
                                        }
                                        None => break,
                                    }
                                }
                                _ = &mut sleep => break,
                            }
                        }
                    }

                    tel_w.record_hid_worker_queue_delay(
                        enqueued_at.elapsed().as_secs_f32() * 1000.0,
                    );

                    if down_active {
                        last_pt = pt;
                        let send_started = Instant::now();
                        last_move_started_at = Some(send_started);
                        if active_edge != DigitizerEdge::None {
                            let norm = to_norm(pt);
                            if !send_indigo_edge(
                                &indigo_w,
                                &reconnector,
                                &tel_w,
                                &mut hid_stop_rx,
                                op_timeout,
                                norm,
                                DigitizerEventType::Position,
                                active_edge,
                                "touch_move_edge",
                                true,
                            )
                            .await
                            {
                                down_active = false;
                                active_edge = DigitizerEdge::None;
                            }
                        } else if !send_uhid_touch(
                            &uhid_w,
                            &reconnector,
                            &tel_w,
                            &mut hid_stop_rx,
                            op_timeout,
                            sz,
                            pt,
                            TOUCHSCREEN_STATE_CONTACT,
                            "touch_move",
                            None,
                            true,
                        )
                        .await
                        {
                            down_active = false;
                        }
                        last_move_send_duration = send_started.elapsed();
                    }

                    if let Some(up_pt) = deferred_up {
                        if down_active {
                            last_pt = up_pt;
                            if active_edge != DigitizerEdge::None {
                                let norm = to_norm(up_pt);
                                let _ = send_indigo_edge(
                                    &indigo_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    norm,
                                    DigitizerEventType::End,
                                    active_edge,
                                    "touch_up_edge",
                                    false,
                                )
                                .await;
                            } else {
                                let _ = send_uhid_touch(
                                    &uhid_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    sz,
                                    up_pt,
                                    TOUCHSCREEN_STATE_RELEASE,
                                    "touch_up",
                                    Some("touch_up_retry"),
                                    false,
                                )
                                .await;
                            }
                        }
                        down_active = false;
                        active_edge = DigitizerEdge::None;
                        last_move_started_at = None;
                        last_move_send_duration = Duration::ZERO;
                    }
                }
                LiveTouchCmd::Up(pt, enqueued_at) => {
                    tel_w.record_hid_worker_queue_delay(
                        enqueued_at.elapsed().as_secs_f32() * 1000.0,
                    );
                    if let Some(pending) = pending_edge.take() {
                        match classify_edge_drag(pending.edge, pending.start_pt, pt) {
                            EdgeDisambiguation::CommitEdge(edge) => {
                                // Fast flick directly from Down -> Up across the edge threshold
                                let start_norm = edge_start_norm(edge, pending.start_norm);
                                let end_norm = to_norm(pt);
                                if send_indigo_edge(
                                    &indigo_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    start_norm,
                                    DigitizerEventType::Start,
                                    edge,
                                    "touch_down_edge",
                                    false,
                                )
                                .await
                                {
                                    let _ = send_indigo_edge(
                                        &indigo_w,
                                        &reconnector,
                                        &tel_w,
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        end_norm,
                                        DigitizerEventType::End,
                                        edge,
                                        "touch_up_edge",
                                        false,
                                    )
                                    .await;
                                }
                            }
                            EdgeDisambiguation::Undecided
                            | EdgeDisambiguation::CommitDirectTouch => {
                                // Clean tap on Dynamic Island, status bar, or edge button
                                debug!(
                                    "Edge tap ({:?}) -> direct uhid tap at ({:.1},{:.1})",
                                    pending.edge, pending.start_pt.x, pending.start_pt.y
                                );
                                if send_uhid_touch(
                                    &uhid_w,
                                    &reconnector,
                                    &tel_w,
                                    &mut hid_stop_rx,
                                    op_timeout,
                                    sz,
                                    pending.start_pt,
                                    TOUCHSCREEN_STATE_CONTACT,
                                    "touch_tap_down",
                                    Some("touch_down_retry"),
                                    false,
                                )
                                .await
                                {
                                    tokio::time::sleep(DEFERRED_TAP_DWELL).await;
                                    let _ = send_uhid_touch(
                                        &uhid_w,
                                        &reconnector,
                                        &tel_w,
                                        &mut hid_stop_rx,
                                        op_timeout,
                                        sz,
                                        pt,
                                        TOUCHSCREEN_STATE_RELEASE,
                                        "touch_tap_up",
                                        Some("touch_up_retry"),
                                        false,
                                    )
                                    .await;
                                }
                            }
                        }
                        tel_w.record_input_rtt(pending.t0.elapsed().as_secs_f32() * 1000.0);
                        down_active = false;
                        active_edge = DigitizerEdge::None;
                        continue;
                    }

                    if down_active {
                        last_pt = pt;
                        if active_edge != DigitizerEdge::None {
                            let norm = to_norm(pt);
                            debug!(
                                "Indigo edge End edge={:?} norm=({:.3},{:.3})",
                                active_edge, norm.0, norm.1
                            );
                            let _ = send_indigo_edge(
                                &indigo_w,
                                &reconnector,
                                &tel_w,
                                &mut hid_stop_rx,
                                op_timeout,
                                norm,
                                DigitizerEventType::End,
                                active_edge,
                                "touch_up_edge",
                                false,
                            )
                            .await;
                        } else {
                            let _ = send_uhid_touch(
                                &uhid_w,
                                &reconnector,
                                &tel_w,
                                &mut hid_stop_rx,
                                op_timeout,
                                sz,
                                pt,
                                TOUCHSCREEN_STATE_RELEASE,
                                "touch_up",
                                Some("touch_up_retry"),
                                false,
                            )
                            .await;
                        }
                    }
                    down_active = false;
                    active_edge = DigitizerEdge::None;
                    last_move_started_at = None;
                    last_move_send_duration = Duration::ZERO;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wifi_move_pacing_measures_from_send_start_and_never_delays_first_move_or_up() {
        let t0 = Instant::now();
        // First move after TouchDown -> 0 ms wait
        assert_eq!(
            compute_wifi_move_wait(true, false, None, Duration::ZERO, t0),
            Duration::ZERO
        );
        // USB -> always 0 ms wait
        assert_eq!(
            compute_wifi_move_wait(false, false, Some(t0), Duration::from_millis(2), t0),
            Duration::ZERO
        );
        // Trailing Up queued -> always 0 ms wait
        assert_eq!(
            compute_wifi_move_wait(true, true, Some(t0), Duration::from_millis(2), t0),
            Duration::ZERO
        );
        // Healthy Wi-Fi send took 3ms; 3ms elapsed since send start -> wait only remaining 7ms (not 18ms!)
        let after_3ms = t0 + Duration::from_millis(3);
        assert_eq!(
            compute_wifi_move_wait(true, false, Some(t0), Duration::from_millis(3), after_3ms),
            Duration::from_millis(7)
        );
        // Wi-Fi send took 12ms (>= 10ms fast interval) -> 0 ms extra sleep (no RTT + 18ms double stall!)
        let after_12ms = t0 + Duration::from_millis(12);
        assert_eq!(
            compute_wifi_move_wait(true, false, Some(t0), Duration::from_millis(12), after_12ms),
            Duration::ZERO
        );
        // Congested Wi-Fi send took 15ms (>= 14ms threshold -> 16ms target), 15ms elapsed -> only 1ms wait!
        let after_15ms = t0 + Duration::from_millis(15);
        assert_eq!(
            compute_wifi_move_wait(true, false, Some(t0), Duration::from_millis(15), after_15ms),
            Duration::from_millis(1)
        );
    }

    #[test]
    fn dynamic_island_and_edge_zones_scale_across_screen_sizes_and_orientations() {
        let se = ScreenSize::new(375, 667);
        let pro = ScreenSize::new(393, 852);
        let pro_max = ScreenSize::new(440, 956);
        let landscape_pro = ScreenSize::new(852, 393);
        let landscape_max = ScreenSize::new(956, 440);

        // Dynamic Island center on iPhone 15/16 Pro (y=30pt) & Pro Max (y=32pt)
        assert_eq!(
            edge_candidate_for_point(pro, Point::new(196.0, 30.0)),
            Some(DigitizerEdge::Top)
        );
        assert_eq!(
            edge_candidate_for_point(pro_max, Point::new(220.0, 32.0)),
            Some(DigitizerEdge::Top)
        );
        // Status bar top-right Control Center pull zone on SE
        assert_eq!(
            edge_candidate_for_point(se, Point::new(340.0, 16.0)),
            Some(DigitizerEdge::Top)
        );
        // Navigation bar button below top band (y=50pt on Pro/SE) -> immediate direct touch
        assert_eq!(edge_candidate_for_point(pro, Point::new(40.0, 50.0)), None);
        assert_eq!(edge_candidate_for_point(se, Point::new(40.0, 44.0)), None);

        // Bottom Home Bar strip (within 28pt of bottom) vs bottom tab-bar icons (40pt above bottom)
        assert_eq!(
            edge_candidate_for_point(pro, Point::new(196.0, 838.0)),
            Some(DigitizerEdge::Bottom)
        );
        assert_eq!(
            edge_candidate_for_point(pro, Point::new(196.0, 812.0)),
            None,
            "bottom tab-bar icon area (40pt above bottom) must not incur edge hold delay"
        );
        assert_eq!(
            edge_candidate_for_point(pro_max, Point::new(220.0, 940.0)),
            Some(DigitizerEdge::Bottom)
        );
        assert_eq!(
            edge_candidate_for_point(pro_max, Point::new(220.0, 912.0)),
            None
        );

        // Left bezel Back zone capped at 16pt even in wide landscape (must NOT bloat to 37pt!)
        assert_eq!(
            edge_candidate_for_point(pro, Point::new(10.0, 420.0)),
            Some(DigitizerEdge::Left)
        );
        assert_eq!(
            edge_candidate_for_point(landscape_pro, Point::new(10.0, 200.0)),
            Some(DigitizerEdge::Left)
        );
        assert_eq!(
            edge_candidate_for_point(landscape_pro, Point::new(24.0, 200.0)),
            None,
            "landscape x=24pt must be direct touch, not swallowed by 4% normalized band"
        );
        assert_eq!(
            edge_candidate_for_point(landscape_max, Point::new(24.0, 220.0)),
            None
        );
        // Landscape top & bottom strips stay tight
        assert_eq!(
            edge_candidate_for_point(landscape_pro, Point::new(426.0, 14.0)),
            Some(DigitizerEdge::Top)
        );
        assert_eq!(
            edge_candidate_for_point(landscape_pro, Point::new(426.0, 382.0)),
            Some(DigitizerEdge::Bottom)
        );
        assert_eq!(
            edge_candidate_for_point(landscape_pro, Point::new(426.0, 200.0)),
            None
        );
    }

    #[test]
    fn disambiguates_dynamic_island_tap_and_swipe_from_notification_pulldown() {
        let start = Point::new(196.0, 30.0);

        // Minor hand jitter during tap stays Undecided (resolves as direct uhid tap on Up)
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Top, start, Point::new(198.0, 33.0)),
            EdgeDisambiguation::Undecided
        );
        // Horizontal swipe on Dynamic Island (hide/switch Live Activity) -> direct uhid touch
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Top, start, Point::new(182.0, 32.0)),
            EdgeDisambiguation::CommitDirectTouch
        );
        // Clear pull-down from top edge (Notification Center / Control Center) -> Indigo Edge::Top
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Top, start, Point::new(198.0, 44.0)),
            EdgeDisambiguation::CommitEdge(DigitizerEdge::Top)
        );
    }

    #[test]
    fn disambiguates_bottom_and_left_edge_swipes_from_taps() {
        // Bottom edge: tap jitter vs upward Home swipe vs horizontal drag
        let bot = Point::new(196.0, 830.0);
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Bottom, bot, Point::new(197.0, 827.0)),
            EdgeDisambiguation::Undecided
        );
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Bottom, bot, Point::new(198.0, 815.0)),
            EdgeDisambiguation::CommitEdge(DigitizerEdge::Bottom)
        );
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Bottom, bot, Point::new(212.0, 829.0)),
            EdgeDisambiguation::CommitDirectTouch
        );

        // Left edge: vertical scroll vs rightward Back swipe
        let left = Point::new(10.0, 420.0);
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Left, left, Point::new(11.0, 435.0)),
            EdgeDisambiguation::CommitDirectTouch
        );
        assert_eq!(
            classify_edge_drag(DigitizerEdge::Left, left, Point::new(24.0, 422.0)),
            EdgeDisambiguation::CommitEdge(DigitizerEdge::Left)
        );
    }
}
