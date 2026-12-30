use super::*;
use crate::capability::SessionMode;
use crate::network_stats::NetworkHealthClass;
use crate::session_epoch::SourceQualityControl;
use std::time::Duration;

#[test]
fn hysteresis_prevents_oscillation_on_transient_jitter_spikes() {
    let mut ctrl = HostAdaptiveController::new(SessionMode::CoreDeviceWifi, 1);
    let spike = RollingPressureSignals {
        decode_p95_ms: 25.0,
        frame_age_p95_ms: 70.0,
        compressed_drops_delta: 2,
        ..Default::default()
    };
    let calm = RollingPressureSignals {
        decode_p95_ms: 4.5,
        frame_age_p95_ms: 12.0,
        fps: 60.0,
        ..Default::default()
    };

    // Alternating 1-tick spikes and calm ticks MUST NOT escalate
    for _ in 0..10 {
        let d1 = ctrl.evaluate(spike, Duration::from_secs(1));
        let d2 = ctrl.evaluate(calm, Duration::from_secs(1));
        assert_eq!(d1.pressure, PressureClass::Healthy);
        assert_eq!(d2.pressure, PressureClass::Healthy);
        assert_eq!(d1.scope, AdaptationScope::ReceiverSideOnly);
    }
}

#[test]
fn escalates_under_sustained_pressure_respects_dwell_and_recovers_cleanly() {
    let mut ctrl = HostAdaptiveController::new(SessionMode::CoreDeviceWifi, 1);
    let high = RollingPressureSignals {
        decode_p95_ms: 22.0,
        frame_age_p95_ms: 65.0,
        decoded_drops_delta: 5,
        ..Default::default()
    };
    let calm = RollingPressureSignals {
        decode_p95_ms: 4.0,
        frame_age_p95_ms: 10.0,
        fps: 60.0,
        ..Default::default()
    };

    // 3 consecutive ticks -> Healthy -> Elevated
    assert_eq!(
        ctrl.evaluate(high, Duration::from_secs(1)).pressure,
        PressureClass::Healthy
    );
    assert_eq!(
        ctrl.evaluate(high, Duration::from_secs(1)).pressure,
        PressureClass::Healthy
    );
    let d3 = ctrl.evaluate(high, Duration::from_secs(1));
    assert_eq!(d3.pressure, PressureClass::Elevated);
    assert!(d3.changed);

    // Within 4s dwell, even sustained high ticks do not step up immediately
    for _ in 0..3 {
        assert_eq!(
            ctrl.evaluate(high, Duration::from_secs(1)).pressure,
            PressureClass::Elevated
        );
    }
    // Once dwell (>=4s) elapsed, steps up to High
    let d_hi = ctrl.evaluate(high, Duration::from_secs(1));
    assert_eq!(d_hi.pressure, PressureClass::High);
    assert!(d_hi.changed);
    assert_eq!(d_hi.action, HostAdaptationAction::DropStaleDecoded);

    // Recovery requires 5 calm ticks + dwell
    for _ in 0..4 {
        assert_eq!(
            ctrl.evaluate(calm, Duration::from_secs(1)).pressure,
            PressureClass::High
        );
    }
    let d_rec = ctrl.evaluate(calm, Duration::from_secs(1));
    assert_eq!(d_rec.pressure, PressureClass::Elevated);
    assert!(d_rec.changed);

    // Epoch reset immediately restores Healthy
    ctrl.reset_for_epoch(2, SessionMode::CoreDeviceUsb);
    assert_eq!(ctrl.current_pressure(), PressureClass::Healthy);
}

#[test]
fn effective_profile_clamps_unproven_fps_and_marks_receiver_side_only() {
    let plan = resolve_effective_profile(StreamingProfile::Auto, 120, SessionMode::CoreDeviceWifi);
    assert_eq!(plan.effective_max_fps, 60);
    assert_eq!(plan.adaptation_scope, AdaptationScope::ReceiverSideOnly);
    assert_eq!(plan.source_quality_control, SourceQualityControl::ReadOnly);
    assert!(plan.constraint_reason.is_some());

    let hq = resolve_effective_profile(
        StreamingProfile::HighQuality,
        60,
        SessionMode::CoreDeviceUsb,
    );
    assert!(hq.prefer_mailbox_present);
    assert!(hq.constraint_reason.is_none());
}

#[test]
fn workload_classifier_distinguishes_typing_gaming_and_video_with_hysteresis() {
    let mut clf = WorkloadClassifier::new();
    let dt = Duration::from_secs(1);

    // Typing burst -> switches after 2 ticks
    let typing = WorkloadSignals {
        typing_events_delta: 3,
        secs_since_last_typing: 0.2,
        secs_since_last_pointer: 5.0,
        ..Default::default()
    };
    assert_eq!(clf.evaluate(typing, dt), WorkloadMode::Balanced);
    assert_eq!(clf.evaluate(typing, dt), WorkloadMode::Typing);

    // Wait dwell (3s) then switch to Gaming (landscape + active touch/pointer)
    let gaming = WorkloadSignals {
        pointer_events_delta: 6,
        fps: 58.0,
        bitrate_kbps: 15_000,
        is_landscape: true,
        secs_since_last_typing: 5.0,
        secs_since_last_pointer: 0.1,
        ..Default::default()
    };
    clf.evaluate(gaming, dt);
    clf.evaluate(gaming, dt);
    assert_eq!(clf.evaluate(gaming, dt), WorkloadMode::Gaming);

    // Wait dwell then switch to Video (active audio + steady FPS + hands off input)
    let video = WorkloadSignals {
        audio_active_packets_delta: 40,
        fps: 30.0,
        bitrate_kbps: 4_000,
        secs_since_last_typing: 10.0,
        secs_since_last_pointer: 10.0,
        ..Default::default()
    };
    clf.evaluate(video, dt);
    clf.evaluate(video, dt);
    assert_eq!(clf.evaluate(video, dt), WorkloadMode::Video);
}

#[test]
fn freeze_detector_ignores_static_vfr_screen_but_escalates_on_genuine_stall() {
    let mut det = VfrFreezeDetector::new();
    let dt = Duration::from_secs(1);

    // Static iPhone VFR screen: 0 RTP frames, not awaiting keyframe, RTCP alive -> MUST NOT fire!
    let static_vfr = FreezeSignals {
        awaiting_keyframe: false,
        video_rtp_frames_delta: 0,
        decoded_frames_delta: 0,
        channel_silent_secs: 0.2,
        has_received_first_frame: true,
        ..Default::default()
    };
    for _ in 0..10 {
        assert_eq!(det.evaluate(static_vfr, dt), FreezeAction::None);
    }
    assert_eq!(det.recovery_count(), 0);

    // Genuine stall: video RTP arriving but 0 decoded frames
    let stalled = FreezeSignals {
        awaiting_keyframe: true,
        video_rtp_frames_delta: 30,
        decoded_frames_delta: 0,
        channel_silent_secs: 0.1,
        has_received_first_frame: true,
        ..Default::default()
    };
    assert_eq!(det.evaluate(stalled, dt), FreezeAction::None); // 1s
    assert_eq!(det.evaluate(stalled, dt), FreezeAction::SendFirBurst); // 2s >= 1.5s
    assert_eq!(det.evaluate(stalled, dt), FreezeAction::None); // 3s
    assert_eq!(
        det.evaluate(stalled, dt),
        FreezeAction::FlushAndResetDecoder
    ); // 4s >= 3.5s
    assert_eq!(det.evaluate(stalled, dt), FreezeAction::None); // 5s
    assert_eq!(det.evaluate(stalled, dt), FreezeAction::None); // 6s
    assert_eq!(
        det.evaluate(stalled, dt),
        FreezeAction::EscalateSessionRecovery
    ); // 7s >= 6.5s

    // Decoded frame arrives -> clean reset
    let healthy = FreezeSignals {
        awaiting_keyframe: false,
        video_rtp_frames_delta: 60,
        decoded_frames_delta: 60,
        has_received_first_frame: true,
        ..Default::default()
    };
    assert_eq!(det.evaluate(healthy, dt), FreezeAction::None);
    assert!(!det.is_frozen());
}

#[test]
fn adaptive_engine_expands_audio_buffer_on_weak_wifi_and_guards_mode_stepdown() {
    let mut engine =
        AdaptiveStreamingEngine::new(SessionMode::CoreDeviceUsb, StreamingProfile::Auto, 1);
    let dt = Duration::from_secs(1);

    // Weak Wi-Fi -> expands audio buffer & reorder wait immediately without stepping down on 1 tick
    let weak_wifi = AdaptiveTickInput {
        network_jitter_ms: 25.0,
        packet_loss_pct: 4.0,
        is_wifi: true,
        is_high_bitrate_mode: false,
        ..Default::default()
    };
    let t1 = engine.evaluate(weak_wifi, dt);
    assert_eq!(t1.network, NetworkHealthClass::Weak);
    assert!(t1.audio_target_buffer_ms >= 70.0);
    assert!(t1.audio_reorder_wait_ms >= 30);
    assert!(!t1.request_mode_stepdown);
    assert!(t1.status_label_vi.contains("Mạng yếu"));

    // Sustained severe congestion on USB high-bitrate mode -> requests step-down ONLY at >= 8s
    let congested_usb = AdaptiveTickInput {
        network_jitter_ms: 45.0,
        packet_loss_pct: 10.0,
        is_wifi: false,
        is_high_bitrate_mode: true,
        ..Default::default()
    };
    for _ in 0..7 {
        assert!(!engine.evaluate(congested_usb, dt).request_mode_stepdown);
    }
    assert!(engine.evaluate(congested_usb, dt).request_mode_stepdown);
    // Cooldown prevents immediate re-trigger
    assert!(!engine.evaluate(congested_usb, dt).request_mode_stepdown);
}

#[test]
fn high_quality_preserves_burst_safe_audio_cushion() {
    let dt = Duration::from_secs(1);
    let mut usb_engine =
        AdaptiveStreamingEngine::new(SessionMode::CoreDeviceUsb, StreamingProfile::HighQuality, 1);
    let usb_targets = usb_engine.evaluate(
        AdaptiveTickInput {
            is_wifi: false,
            ..Default::default()
        },
        dt,
    );
    assert!(
        usb_targets.audio_target_buffer_ms >= 110.0,
        "USB HighQuality cushion must stay >= 110ms (got {})",
        usb_targets.audio_target_buffer_ms
    );

    let mut wifi_engine = AdaptiveStreamingEngine::new(
        SessionMode::CoreDeviceWifi,
        StreamingProfile::HighQuality,
        1,
    );
    let wifi_targets = wifi_engine.evaluate(
        AdaptiveTickInput {
            is_wifi: true,
            ..Default::default()
        },
        dt,
    );
    assert!(
        wifi_targets.audio_target_buffer_ms >= 130.0,
        "Wi-Fi HighQuality cushion must stay >= 130ms (got {})",
        wifi_targets.audio_target_buffer_ms
    );
}

#[test]
fn adaptive_engine_does_not_double_count_wasapi_underrun_bonus() {
    let dt = Duration::from_secs(1);
    let mut engine =
        AdaptiveStreamingEngine::new(SessionMode::CoreDeviceWifi, StreamingProfile::Balanced, 1);
    let clean = engine.evaluate(
        AdaptiveTickInput {
            is_wifi: true,
            ..Default::default()
        },
        dt,
    );
    assert_eq!(clean.audio_target_buffer_ms, 95.0);
    assert_eq!(clean.audio_reorder_wait_ms, 24);

    // Passing audio_underruns_delta must NOT inflate AdaptiveStreamingEngine's base target,
    // because AudioOutput (wasapi.rs) is the sole owner of reactive underrun_bonus_ms.
    let with_underruns = engine.evaluate(
        AdaptiveTickInput {
            is_wifi: true,
            audio_underruns_delta: 3,
            ..Default::default()
        },
        dt,
    );
    assert_eq!(with_underruns.audio_target_buffer_ms, 95.0);
}
