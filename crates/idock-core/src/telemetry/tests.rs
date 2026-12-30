use super::*;
use crate::video::{MediaId, RenderOutcome, TimestampProvenance};
use std::sync::atomic::Ordering;

#[test]
fn separates_decode_and_present_counters_and_computes_quantiles_off_hot_path() {
    let tel = TelemetryTracker::new();
    for i in 1..=20 {
        tel.record_ingress();
        tel.record_frame(1179, 2556, 8000, i as f32);
    }
    tel.record_compressed_drop();
    tel.record_decoded_drop(2);
    tel.record_discontinuity();
    tel.record_reconnect();

    let snap1 = tel.snapshot();
    assert_eq!(snap1.frames_ingressed, 20);
    assert_eq!(snap1.frames_decoded, 20);
    assert_eq!(snap1.frames_presented, 0);
    assert_eq!(snap1.unique_frames_presented, 0);
    assert_eq!(snap1.compressed_drops, 1);
    assert_eq!(snap1.decoded_drops, 2);
    assert_eq!(snap1.frames_dropped, 3);
    assert_eq!(snap1.discontinuities, 1);
    assert_eq!(snap1.reconnect_count, 1);
    assert!(snap1.first_frame_ms.is_some());
    assert!((snap1.decode_p50_ms - 10.0).abs() < 0.01);
    assert!((snap1.decode_p95_ms - 19.0).abs() < 0.01);
    assert!((snap1.decode_p99_ms - 20.0).abs() < 0.01);
    assert!((snap1.decode_max_ms - 20.0).abs() < 0.01);
    assert_eq!(
        snap1.capture_to_display_confidence,
        MetricConfidence::Unavailable
    );
    assert_eq!(
        snap1.input_to_photon_confidence,
        MetricConfidence::Unavailable
    );

    tel.record_present(1.8);
    tel.record_present(2.2);
    let snap2 = tel.snapshot();
    assert_eq!(snap2.frames_presented, 2);
    assert_eq!(snap2.unique_frames_presented, 2);
    assert_eq!(snap2.frames_rendered, 2);
    assert!(snap2.present_ms > 0.0);
}

#[test]
fn surface_reconfigure_and_repeat_redraw_never_inflate_unique_presents() {
    let tel = TelemetryTracker::new();
    tel.record_render_outcome(RenderOutcome::NoFrame, 0.5);
    tel.record_render_outcome(RenderOutcome::SurfaceReconfigured, 1.2);
    tel.record_render_outcome(RenderOutcome::SurfaceReconfigured, 0.9);
    tel.record_render_outcome(RenderOutcome::NewFrameSubmitted(MediaId::new(1, 10)), 1.5);
    tel.record_render_outcome(RenderOutcome::RepeatedRedraw, 0.7);
    tel.record_render_outcome(RenderOutcome::RepeatedRedraw, 0.8);

    let snap = tel.snapshot();
    assert_eq!(snap.unique_frames_presented, 1);
    assert_eq!(snap.frames_presented, 1);
    assert_eq!(snap.frames_rendered, 1);
    assert_eq!(snap.duplicate_presents, 2);
    assert_eq!(snap.surface_reconfigures, 2);
    assert_eq!(snap.redraw_count, 4);
    assert_eq!(snap.last_presented_seq, 10);
}

#[test]
fn tracks_stage_latencies_and_timestamp_provenance() {
    let tel = TelemetryTracker::new();
    tel.set_session_epoch(7);
    tel.set_timestamp_provenance(TimestampProvenance::Synthetic);
    tel.record_gpu_upload(0.6);
    tel.record_gpu_upload(1.4);
    tel.record_queue_wait(2.5);
    tel.record_frame_age(6.0);
    tel.record_hid_queue_delay(0.4);

    let snap = tel.snapshot();
    assert_eq!(snap.session_epoch, 7);
    assert_eq!(tel.session_epoch(), 7);
    assert_eq!(snap.timestamp_provenance, TimestampProvenance::Synthetic);
    assert!(snap.gpu_upload_p95_ms >= 1.39);
    assert!(snap.queue_wait_p95_ms >= 2.49);
    assert!(snap.frame_age_p95_ms >= 5.99);
    assert!(snap.hid_queue_p95_ms >= 0.39);

    tel.record_audio_rtp_packet(101);
    tel.record_audio_rtp_packet(101);
    assert_eq!(tel.audio_rtp_packets(), 2);
    assert_eq!(tel.snapshot().audio_rtp_packets, 2);
}

#[test]
fn phase05_tracks_requested_negotiated_fallback_overruns_drift_and_p50() {
    let tel = TelemetryTracker::new();
    tel.set_requested_fps(90);
    tel.set_negotiated_fps(
        Some(60),
        Some("iOS CoreDevice capped source stream at 60 FPS".to_string()),
    );
    tel.set_audio_overruns(3);
    tel.set_av_sync_full("locked", Some(-4.5), Some(12.3));
    tel.set_monitor_refresh_hz(Some(144.0));

    let snap = tel.snapshot();
    assert_eq!(snap.requested_fps, 90);
    assert_eq!(snap.negotiated_fps, Some(60));
    assert!(snap
        .fps_fallback_reason
        .as_deref()
        .unwrap_or("")
        .contains("60 FPS"));
    assert_eq!(snap.audio_overruns, 3);
    assert_eq!(snap.av_sync_state, "locked");
    assert_eq!(snap.av_offset_ms, Some(-4.5));
    assert_eq!(snap.av_drift_ppm, Some(12.3));
    assert_eq!(snap.monitor_refresh_hz, Some(144.0));
}

#[test]
fn active_cadence_frame_time_ignores_source_idle_pauses_but_captures_real_pc_stutters() {
    let tel = TelemetryTracker::new();
    // Seed first unique frame
    tel.record_render_outcome_with_source_dt(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, 1)),
        0.8,
        Some(16.67),
    );
    // Simulate an intentional iOS idle pause (source_dt = 50 ms) -> must NOT enter frame_time ring
    std::thread::sleep(std::time::Duration::from_millis(35));
    tel.record_render_outcome_with_source_dt(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, 2)),
        0.8,
        Some(50.0),
    );
    let snap_after_idle = tel.snapshot();
    assert_eq!(
        snap_after_idle.frame_time_p95_ms, 0.0,
        "source idle pause (source_dt > 24ms) must not pollute source-adjusted frame_time_p95_ms"
    );
    assert!(
        snap_after_idle.raw_frame_time_p95_ms >= 30.0,
        "unfiltered raw_frame_time_p95_ms must still honestly record idle pause, got {} ms",
        snap_after_idle.raw_frame_time_p95_ms
    );

    // Simulate a REAL PC stall (~30 ms) while source is actively sending at 60 FPS (source_dt = 16.67 ms)
    std::thread::sleep(std::time::Duration::from_millis(30));
    tel.record_render_outcome_with_source_dt(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, 3)),
        0.8,
        Some(16.67),
    );
    let snap_after_stutter = tel.snapshot();
    assert!(
        snap_after_stutter.frame_time_p95_ms >= 25.0,
        "real PC stutter during active 60 FPS source must be recorded, got {} ms",
        snap_after_stutter.frame_time_p95_ms
    );
    assert!(snap_after_stutter.raw_fps_1pct_low > 0.0);
}

#[test]
fn tracks_hid_control_quantiles_http2_stalls_reopens_retransmits_and_input_to_photon_est() {
    let tel = TelemetryTracker::new();
    for i in 1..=20 {
        tel.record_hid_queue_delay(0.5);
        tel.record_hid_worker_queue_delay(1.0);
        tel.record_hid_send(i as f32, i % 2 == 0);
        tel.record_frame_age(10.0);
    }
    tel.record_hid_http2_stall(14_500);
    tel.record_hid_reopen();
    tel.record_tunnel_retransmit();
    tel.tunnel_retransmits_counter()
        .fetch_add(2, Ordering::Relaxed);

    let snap = tel.snapshot();
    assert!((snap.hid_send_p50_ms - 10.0).abs() < 0.01);
    assert!((snap.hid_send_p95_ms - 19.0).abs() < 0.01);
    assert!((snap.hid_send_p99_ms - 20.0).abs() < 0.01);
    assert!((snap.hid_move_send_p50_ms - 10.0).abs() < 0.01);
    assert!((snap.hid_move_send_p95_ms - 20.0).abs() < 0.01);
    assert!((snap.hid_worker_queue_p95_ms - 1.0).abs() < 0.01);
    assert!((snap.frame_age_p50_ms - 10.0).abs() < 0.01);
    assert!((snap.frame_age_p99_ms - 10.0).abs() < 0.01);
    assert_eq!(snap.hid_http2_stalls, 1);
    assert!((snap.hid_http2_stall_ms_total - 14.5).abs() < 0.01);
    assert_eq!(snap.hid_reopen_count, 1);
    assert_eq!(snap.tunnel_retransmits, 3);
    assert_eq!(snap.input_to_photon_confidence, MetricConfidence::Estimated);
    // 0.5 + 1.0 + 10.0 + 10.0 = 21.5 ms
    assert!((snap.input_to_photon_est_ms.unwrap_or(0.0) - 21.5).abs() < 0.05);
}

#[test]
fn active_cadence_accurately_tracks_24_30_60_90_120_fps_without_false_filtering() {
    use std::time::Duration;

    for target_fps in [24.0_f32, 30.0, 60.0, 90.0, 120.0] {
        let tel = TelemetryTracker::new();
        let dt_ms = 1000.0 / target_fps;
        let step = Duration::from_secs_f64(1.0 / target_fps as f64);
        let mut t = Instant::now();
        let clock_hz = 1_000_000u32;
        let mut src_ts = 0u32;

        // Simulate 1.2s of frames so the 0.5s unique_presented_fps window always completes cleanly
        let frame_count = (target_fps * 1.2).ceil() as u64;
        for seq in 1..=frame_count {
            tel.record_source_timestamp(src_ts, clock_hz);
            tel.record_render_outcome_with_source_dt_at(
                RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
                0.4,
                Some(dt_ms),
                t,
            );
            src_ts = src_ts.wrapping_add((dt_ms * 1000.0).round() as u32);
            t += step;
        }

        let snap = tel.snapshot_at(t);
        assert!(
            (snap.source_fps - target_fps).abs() < 1.0,
            "source_fps mismatch at {target_fps} FPS: got {}",
            snap.source_fps
        );
        assert!(
            (snap.unique_presented_fps - target_fps).abs() < 2.5,
            "unique_presented_fps mismatch at {target_fps} FPS: got {}",
            snap.unique_presented_fps
        );
        assert!(
            (snap.frame_time_p50_ms - dt_ms).abs() < 1.5,
            "ft_act p50 mismatch at {target_fps} FPS: expected ~{dt_ms:.2}ms, got {:.2}ms",
            snap.frame_time_p50_ms
        );
        assert!(
            (snap.fps_1pct_low - target_fps).abs() < 2.0,
            "1% low mismatch at {target_fps} FPS (must not stick at bogus 340 FPS!): got {:.1}",
            snap.fps_1pct_low
        );
        assert!(
            (snap.raw_frame_time_p50_ms - dt_ms).abs() < 1.5,
            "ft_raw p50 mismatch at {target_fps} FPS: got {:.2}ms",
            snap.raw_frame_time_p50_ms
        );
    }
}

#[test]
fn cadence_shift_resets_active_frame_time_stats_cleanly_between_24_60_30_fps() {
    use std::time::Duration;

    let tel = TelemetryTracker::new();
    let mut t = Instant::now();
    let mut seq = 1u64;

    // 1. Start with a 2.9 ms burst followed by steady 24 FPS YouTube video (41.67 ms/frame)
    tel.record_render_outcome_with_source_dt_at(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
        0.3,
        Some(16.67),
        t,
    );
    seq += 1;
    t += Duration::from_micros(2900);
    tel.record_render_outcome_with_source_dt_at(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
        0.3,
        Some(16.67),
        t,
    );
    seq += 1;

    // Switch to 24 FPS for 20 frames -> cadence shift MUST flush the old 2.9 ms sample!
    let step_24 = Duration::from_secs_f64(1.0 / 24.0);
    for _ in 0..20 {
        t += step_24;
        tel.record_render_outcome_with_source_dt_at(
            RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
            0.3,
            Some(41.667),
            t,
        );
        seq += 1;
    }
    let snap24 = tel.snapshot_at(t);
    assert!(
        (snap24.fps_1pct_low - 24.0).abs() < 1.5,
        "24 FPS cadence shift must flush stale 2.9ms burst, got 1%low={:.1}",
        snap24.fps_1pct_low
    );
    assert!((snap24.frame_time_p50_ms - 41.67).abs() < 1.5);

    // 2. Switch from 24 FPS -> 60 FPS UI scroll for 25 frames -> must reset old 41.7 ms samples!
    let step_60 = Duration::from_secs_f64(1.0 / 60.0);
    for _ in 0..25 {
        t += step_60;
        tel.record_render_outcome_with_source_dt_at(
            RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
            0.3,
            Some(16.667),
            t,
        );
        seq += 1;
    }
    let snap60 = tel.snapshot_at(t);
    assert!(
        (snap60.fps_1pct_low - 60.0).abs() < 2.0,
        "60 FPS cadence shift must reset old 24 FPS samples, got 1%low={:.1} ft_act_p99={:.1}ms",
        snap60.fps_1pct_low,
        snap60.frame_time_p99_ms
    );

    // 3. Switch from 60 FPS -> 30 FPS video for 20 frames -> must settle at ~30 FPS!
    let step_30 = Duration::from_secs_f64(1.0 / 30.0);
    for _ in 0..20 {
        t += step_30;
        tel.record_render_outcome_with_source_dt_at(
            RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
            0.3,
            Some(33.333),
            t,
        );
        seq += 1;
    }
    let snap30 = tel.snapshot_at(t);
    assert!(
        (snap30.fps_1pct_low - 30.0).abs() < 1.5,
        "30 FPS cadence shift must settle at ~30 FPS, got 1%low={:.1}",
        snap30.fps_1pct_low
    );
}

#[test]
fn telemetry_filter_never_hides_network_stalls_or_dropped_frames() {
    use std::time::Duration;

    let tel = TelemetryTracker::new();
    let mut t = Instant::now();
    let step_60 = Duration::from_secs_f64(1.0 / 60.0);
    let mut seq = 1u64;

    // 15 clean 60 FPS frames
    for _ in 0..15 {
        tel.record_render_outcome_with_source_dt_at(
            RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
            0.3,
            Some(16.667),
            t,
        );
        seq += 1;
        t += step_60;
    }

    // Inject a 250 ms Wi-Fi network stall (source_dt=16.67ms, wall dt=250ms) -> MUST be captured!
    t += Duration::from_millis(250);
    tel.record_render_outcome_with_source_dt_at(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, seq)),
        0.3,
        Some(16.667),
        t,
    );

    let snap_stall = tel.snapshot_at(t);
    assert!(
        snap_stall.frame_time_p99_ms >= 240.0,
        "250 ms network stall must NOT be hidden from ft_act p99 (got {:.1}ms)",
        snap_stall.frame_time_p99_ms
    );
    assert!(
        snap_stall.raw_frame_time_p99_ms >= 240.0,
        "250 ms network stall must appear in ft_raw p99 (got {:.1}ms)",
        snap_stall.raw_frame_time_p99_ms
    );
    assert!(
        snap_stall.fps_1pct_low < 5.0,
        "1% low must honestly drop during 250ms stall (got {:.1})",
        snap_stall.fps_1pct_low
    );

    // Also test a pipeline-dropped gap where source_dt = 83.3 ms (> 45 ms idle threshold)
    // paired with a recorded compressed drop -> MUST NOT be hidden as an idle pause!
    let tel2 = TelemetryTracker::new();
    let mut t2 = Instant::now();
    for s in 1..=10u64 {
        tel2.record_render_outcome_with_source_dt_at(
            RenderOutcome::NewFrameSubmitted(MediaId::new(1, s)),
            0.3,
            Some(16.667),
            t2,
        );
        t2 += step_60;
    }
    tel2.record_compressed_drop();
    t2 += Duration::from_millis(83);
    tel2.record_render_outcome_with_source_dt_at(
        RenderOutcome::NewFrameSubmitted(MediaId::new(1, 11)),
        0.3,
        Some(83.3),
        t2,
    );
    let snap_drop = tel2.snapshot_at(t2);
    assert!(
        snap_drop.frame_time_p99_ms >= 80.0,
        "dropped-frame gap must NEVER be hidden as an idle pause (got {:.1}ms)",
        snap_drop.frame_time_p99_ms
    );
}
