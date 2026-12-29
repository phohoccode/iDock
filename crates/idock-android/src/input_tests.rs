use super::*;
use crate::scrcpy_proto::{
    CTRL_TYPE_BACK_OR_SCREEN_ON, CTRL_TYPE_INJECT_TEXT, CTRL_TYPE_INJECT_TOUCH_EVENT,
    CTRL_TYPE_SET_CLIPBOARD, CTRL_TYPE_SET_DISPLAY_POWER,
};

#[tokio::test]
async fn android_input_updates_video_dims_atomically_and_routes_vietnamese_unicode_cleanly() {
    let (tx, mut rx) = mpsc::channel(32);
    let guard = ClipboardLoopGuard::default();
    let sid = SessionId::next();
    let backend = AndroidScrcpyInputBackend::new(
        sid,
        ScreenSize::new(1080, 2400),
        tx,
        Arc::new(Mutex::new(String::new())),
        Some(guard.clone()),
    );

    assert_eq!(
        backend.touch_coordinate_space(),
        TouchCoordinateSpace::OrientedScreen
    );
    assert!(backend.supports_live_touch());
    assert!(backend.supports_native_scroll());

    // Rotate to landscape 2400x1080 and inject touch -> wire packet MUST carry 2400x1080
    backend.update_video_dimensions(ScreenSize::new(2400, 1080));
    backend.touch_down(Point::new(1800.0, 500.0)).await.unwrap();
    let pkt = rx.recv().await.unwrap();
    assert_eq!(pkt[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
    assert_eq!(u16::from_be_bytes([pkt[18], pkt[19]]), 2400);
    assert_eq!(u16::from_be_bytes([pkt[20], pkt[21]]), 1080);

    // Pure ASCII uses INJECT_TEXT
    backend.type_text("hello").await.unwrap();
    let pkt_ascii = rx.recv().await.unwrap();
    assert_eq!(pkt_ascii[0], CTRL_TYPE_INJECT_TEXT);

    // Vietnamese Unicode uses SET_CLIPBOARD(paste=true) and arms ClipboardLoopGuard!
    backend.type_text("Tiếng Việt").await.unwrap();
    let pkt_vi = rx.recv().await.unwrap();
    assert_eq!(pkt_vi[0], CTRL_TYPE_SET_CLIPBOARD);
    assert_eq!(pkt_vi[9], 1); // paste=true
    assert!(!guard.accept_device_to_host(sid, "Tiếng Việt"));

    // Back button uses BACK_OR_SCREEN_ON down+up
    backend.press_button(HardwareButton::Back).await.unwrap();
    let b_dn = rx.recv().await.unwrap();
    let b_up = rx.recv().await.unwrap();
    assert_eq!(b_dn, [CTRL_TYPE_BACK_OR_SCREEN_ON, ACTION_DOWN]);
    assert_eq!(b_up, [CTRL_TYPE_BACK_OR_SCREEN_ON, ACTION_UP]);

    // Screen Off
    backend.set_display_power(false).await.unwrap();
    let pwr = rx.recv().await.unwrap();
    assert_eq!(pwr, [CTRL_TYPE_SET_DISPLAY_POWER, 0]);
}

#[tokio::test]
async fn release_active_touch_and_detach_prevents_stuck_touch_across_reconfigure() {
    let sid = SessionId::next();
    let (tx, mut rx) = mpsc::channel(16);
    let backend = AndroidScrcpyInputBackend::new(
        sid,
        ScreenSize::new(1080, 2400),
        tx,
        Arc::new(Mutex::new(String::new())),
        None,
    );

    backend.touch_down(Point::new(500.0, 1200.0)).await.unwrap();
    backend.touch_move(Point::new(540.0, 1100.0)).await.unwrap();
    let _dn = rx.recv().await.unwrap();
    let _mv = rx.recv().await.unwrap();

    // Trigger reconfigure teardown mid-drag -> MUST emit ACTION_UP at last move point & detach!
    backend.release_active_touch_and_detach().await;
    let up = rx.recv().await.expect("must emit synthetic ACTION_UP");
    assert_eq!(up[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
    assert_eq!(up[1], ACTION_UP);
    assert_eq!(i32::from_be_bytes(up[10..14].try_into().unwrap()), 540);
    assert_eq!(i32::from_be_bytes(up[14..18].try_into().unwrap()), 1100);
    assert!(!backend.health_check().await.unwrap());
    assert!(
        backend.touch_move(Point::new(600.0, 1000.0)).await.is_err(),
        "detached backend must reject stale moves until new generation swaps sender"
    );
}

#[tokio::test]
async fn live_pinch_rotate_device_and_expand_notifications_emit_exact_wire_packets() {
    let sid = SessionId::next();
    let (tx, mut rx) = mpsc::channel(32);
    let backend = AndroidScrcpyInputBackend::new(
        sid,
        ScreenSize::new(1080, 2400),
        tx,
        Arc::new(Mutex::new(String::new())),
        None,
    );

    assert!(backend.rotate_device().await.unwrap());
    assert_eq!(
        rx.recv().await.unwrap(),
        vec![crate::scrcpy_proto::CTRL_TYPE_ROTATE_DEVICE]
    );

    backend
        .press_button(HardwareButton::ExpandNotifications)
        .await
        .unwrap();
    assert_eq!(
        rx.recv().await.unwrap(),
        vec![crate::scrcpy_proto::CTRL_TYPE_EXPAND_NOTIFICATION_PANEL]
    );

    assert!(backend
        .pinch_start(Point::new(540.0, 1200.0), 150.0)
        .await
        .unwrap());
    let p1 = rx.recv().await.unwrap();
    let p2 = rx.recv().await.unwrap();
    assert_eq!(p1[1], ACTION_DOWN);
    assert_eq!(p2[1], ACTION_DOWN);

    assert!(backend
        .pinch_update(Point::new(540.0, 1200.0), 260.0)
        .await
        .unwrap());
    let m1 = rx.recv().await.unwrap();
    let m2 = rx.recv().await.unwrap();
    assert_eq!(m1[1], ACTION_MOVE);
    assert_eq!(m2[1], ACTION_MOVE);

    assert!(backend
        .pinch_end(Point::new(540.0, 1200.0), 260.0)
        .await
        .unwrap());
    let u1 = rx.recv().await.unwrap();
    let u2 = rx.recv().await.unwrap();
    assert_eq!(u1[1], ACTION_UP);
    assert_eq!(u2[1], ACTION_UP);
}
