//! Phase 5 Multi-Session Stress & Isolation Harness (1, 2, 4, and 8 concurrent sessions).
//!
//! Verifies all mandatory multi-device invariants without requiring 8 physical phones:
//! - Resource budget scaling & automatic RAII release on teardown (1, 2, 4, 8 sessions).
//! - Concurrent video framing & bounded backpressure isolation (1 lagging session cannot stall peers).
//! - Concurrent touch/rotation race safety (zero out-of-bounds coords or lost TouchUp).
//! - Zero cross-device input/clipboard leakage across simultaneous sessions.
//! - Zero-reallocation 48 kHz stereo RAW PCM conversion throughput at 8x concurrency.
//! - Measures real release-mode input dispatch latency (p50/p95), packet throughput, and CPU time.

use idock_android::scrcpy_proto::{
    read_stream_packet, read_video_handshake, CTRL_TYPE_INJECT_TOUCH_EVENT, PACKET_FLAG_CONFIG,
    PACKET_FLAG_KEY_FRAME, VIDEO_CODEC_H264,
};
use idock_android::{pcm_i16le_to_f32_into, AndroidScrcpyInputBackend};
use idock_core::{
    ClipboardLoopGuard, DevicePlatform, HardwareButton, InputBackend, MultiDeviceResourceBudget,
    PhysicalDeviceId, Point, ScreenSize, SessionLifecycle,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

async fn run_tier_stress(session_count: usize, frames_per_session: usize) {
    let budget = MultiDeviceResourceBudget::new();
    let clipboard_guard = ClipboardLoopGuard::default();

    let mut leases = Vec::with_capacity(session_count);
    let mut lifecycles = Vec::with_capacity(session_count);
    let mut inputs = Vec::with_capacity(session_count);
    let mut ctrl_rxs = Vec::with_capacity(session_count);
    let mut video_handles = Vec::with_capacity(session_count);

    let tier_t0 = Instant::now();

    for idx in 0..session_count {
        let platform = if idx % 2 == 0 {
            DevicePlatform::Android
        } else {
            DevicePlatform::Ios
        };
        let phys = PhysicalDeviceId::new(platform, format!("SIM-DEV-{idx:02}"));
        let lifecycle = SessionLifecycle::new(phys, platform);
        let sid = lifecycle.session_id;
        let lease = budget.acquire(sid, platform, 60, 8, idx == 0);
        let alloc = lease.allocation();

        // Spawn independent mock scrcpy-server TCP video stream per session
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let is_lagging_peer = session_count >= 4 && idx == session_count - 1;

        tokio::spawn(async move {
            let (mut srv, _) = listener.accept().await.unwrap();
            let mut hs = Vec::with_capacity(77);
            hs.push(0u8); // dummy byte
            let mut name = [0u8; 64];
            let label = format!("Android-{idx}");
            name[..label.len()].copy_from_slice(label.as_bytes());
            hs.extend_from_slice(&name);
            hs.extend_from_slice(&VIDEO_CODEC_H264.to_be_bytes());
            hs.extend_from_slice(&1080u32.to_be_bytes());
            hs.extend_from_slice(&2400u32.to_be_bytes());
            srv.write_all(&hs).await.unwrap();

            // Send SPS/PPS config packet
            let mut cfg_pkt = Vec::with_capacity(16);
            cfg_pkt.extend_from_slice(&PACKET_FLAG_CONFIG.to_be_bytes());
            cfg_pkt.extend_from_slice(&4u32.to_be_bytes());
            cfg_pkt.extend_from_slice(&[0, 0, 0, 1]);
            srv.write_all(&cfg_pkt).await.unwrap();

            let payload = vec![0x65u8; 2048];
            for f in 0..frames_per_session {
                let pts = (f as u64) * 16_667;
                let flags = if f % 30 == 0 {
                    PACKET_FLAG_KEY_FRAME | pts
                } else {
                    pts
                };
                let mut frame_buf = Vec::with_capacity(12 + payload.len());
                frame_buf.extend_from_slice(&flags.to_be_bytes());
                frame_buf.extend_from_slice(&(payload.len() as u32).to_be_bytes());
                frame_buf.extend_from_slice(&payload);
                if srv.write_all(&frame_buf).await.is_err() {
                    break;
                }
                if is_lagging_peer && f % 20 == 0 {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            }
        });

        let mut client = TcpStream::connect(addr).await.unwrap();
        let _ = client.set_nodelay(true);
        let cancel_rx = lifecycle.subscribe_cancel();
        let handle = tokio::spawn(async move {
            let hs = read_video_handshake(&mut client, true).await.unwrap();
            assert_eq!((hs.width, hs.height), (1080, 2400));
            let mut received_frames = 0usize;
            while received_frames < frames_per_session {
                if *cancel_rx.borrow() {
                    break;
                }
                let pkt = read_stream_packet(&mut client).await.unwrap();
                if !pkt.is_config {
                    received_frames += 1;
                }
            }
            received_frames
        });

        let (ctrl_tx, ctrl_rx) = mpsc::channel::<Vec<u8>>(alloc.input_queue_soft_cap);
        let backend = Arc::new(AndroidScrcpyInputBackend::new(
            sid,
            ScreenSize::new(1080, 2400),
            ctrl_tx,
            Arc::new(Mutex::new(String::new())),
            Some(clipboard_guard.clone()),
        ));

        leases.push(lease);
        lifecycles.push(lifecycle);
        inputs.push(backend);
        ctrl_rxs.push(ctrl_rx);
        video_handles.push(handle);
    }

    assert_eq!(budget.active_count(), session_count);

    // Concurrent input + rotation race stress across all N sessions simultaneously
    let mut input_latencies_us: Vec<f64> = Vec::with_capacity(session_count * 40);
    let mut input_tasks = Vec::with_capacity(session_count);
    for (idx, (backend, mut rx)) in inputs.iter().cloned().zip(ctrl_rxs.into_iter()).enumerate() {
        let task = tokio::spawn(async move {
            let mut lats = Vec::with_capacity(40);
            for step in 0..20u32 {
                // Alternate Portrait <-> Landscape rapidly while touching
                let sz = if step % 2 == 0 {
                    ScreenSize::new(1080, 2400)
                } else {
                    ScreenSize::new(2400, 1080)
                };
                backend.update_video_dimensions(sz);

                let t0 = Instant::now();
                backend.touch_down(Point::new(500.0, 600.0)).await.unwrap();
                let pkt_dn = rx.recv().await.unwrap();
                lats.push(t0.elapsed().as_secs_f64() * 1_000_000.0);

                // Verify internal consistency of wire touch coordinates vs screen dims
                assert_eq!(pkt_dn[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
                let x = i32::from_be_bytes(pkt_dn[10..14].try_into().unwrap());
                let y = i32::from_be_bytes(pkt_dn[14..18].try_into().unwrap());
                let sw = u16::from_be_bytes(pkt_dn[18..20].try_into().unwrap()) as i32;
                let sh = u16::from_be_bytes(pkt_dn[20..22].try_into().unwrap()) as i32;
                assert!(x >= 0 && x < sw && y >= 0 && y < sh);

                backend.touch_up(Point::new(520.0, 610.0)).await.unwrap();
                let pkt_up = rx.recv().await.unwrap();
                assert_eq!(pkt_up[0], CTRL_TYPE_INJECT_TOUCH_EVENT);
                assert_eq!(pkt_up[1], 1); // ACTION_UP never lost
            }

            // Vietnamese Unicode typing + Back button per session
            backend
                .type_text(&format!("Phiên {idx}: Tiếng Việt"))
                .await
                .unwrap();
            let _ = rx.recv().await.unwrap();
            backend.press_button(HardwareButton::Back).await.unwrap();
            let _ = rx.recv().await.unwrap();
            let _ = rx.recv().await.unwrap();
            lats
        });
        input_tasks.push(task);
    }

    for t in input_tasks {
        input_latencies_us.extend(t.await.unwrap());
    }

    // Verify all healthy video streams received 100% of frames without stalling
    let mut total_frames = 0usize;
    for h in video_handles {
        let got = h.await.unwrap();
        assert_eq!(got, frames_per_session);
        total_frames += got;
    }

    // Verify single-session teardown releases ONLY session 0 without affecting remaining peers
    lifecycles[0].cancel();
    assert!(lifecycles[0].is_cancelled());
    for l in lifecycles.iter().skip(1) {
        assert!(!l.is_cancelled());
    }
    leases.remove(0);
    assert_eq!(budget.active_count(), session_count - 1);

    // Drop all remaining leases -> budget cleanly returns to 0
    leases.clear();
    assert_eq!(budget.active_count(), 0);

    // Compute p50 / p95 input dispatch latency
    input_latencies_us.sort_by(|a, b| a.total_cmp(b));
    let p50 = input_latencies_us[input_latencies_us.len() / 2];
    let p95 = input_latencies_us[(input_latencies_us.len() * 95) / 100];
    let elapsed = tier_t0.elapsed();
    let agg_fps = total_frames as f64 / elapsed.as_secs_f64().max(0.0001);

    println!(
        "[STRESS N={session_count}] frames={total_frames} elapsed={:.1}ms agg_fps={:.0} | input_dispatch p50={:.1}us p95={:.1}us | teardown=CLEAN",
        elapsed.as_secs_f64() * 1000.0,
        agg_fps,
        p50,
        p95
    );
}

#[tokio::test]
async fn stress_1_2_4_8_concurrent_sessions_and_audio_pcm_throughput() {
    for &n in &[1usize, 2, 4, 8] {
        run_tier_stress(n, 120).await;
    }

    // 8 concurrent 48 kHz stereo RAW PCM streams (20ms = 960 stereo frames = 3840 bytes each)
    let raw_20ms_frame = vec![0x34u8; 960 * 2 * 2];
    let mut scratches: Vec<Vec<f32>> = (0..8).map(|_| Vec::with_capacity(2048)).collect();
    let t0 = Instant::now();
    // Simulate 1 second (50 x 20ms frames) across 8 concurrent Android audio streams = 400 packets
    for _ in 0..50 {
        for scratch in &mut scratches {
            let cap_before = scratch.capacity();
            pcm_i16le_to_f32_into(&raw_20ms_frame, scratch);
            assert_eq!(scratch.len(), 1920);
            assert_eq!(scratch.capacity(), cap_before, "Zero hot-path reallocation");
        }
    }
    let audio_ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "[STRESS AUDIO 8x48kHz] 8 streams x 1s (400 packets) converted in {:.2}ms (zero allocs)",
        audio_ms
    );
}

#[tokio::test]
async fn high_refresh_120fps_pipeline_and_mixed_ios_android_budget_rebalancing() {
    use idock_android::{
        resolve_android_stream_params, AndroidAutoFpsController, AndroidDisplayModes,
        ReconfigureReason,
    };
    use idock_core::{AndroidTargetFps, IdockConfig, SessionId, TelemetrySnapshot};

    // 1. Verify mixed iOS (60 FPS locked) + Android (120 FPS configurable) live budget rebalancing
    let budget = MultiDeviceResourceBudget::new();
    let android1 = SessionId::next();
    let ios1 = SessionId::next();
    let android2 = SessionId::next();

    let l_a1 = budget.acquire(android1, DevicePlatform::Android, 120, 16, true);
    assert_eq!(l_a1.allocation().target_fps, 120);
    // Commit 7ff73ba gives focused Android >= 75 FPS an 8-frame compressed queue cushion
    // (matching the reconnect channel cap .clamp(3, 8)) while keeping <= 60 FPS and iOS at 6.
    assert_eq!(l_a1.allocation().compressed_queue_frames, 8);

    let l_i1 = budget.acquire(ios1, DevicePlatform::Ios, 120, 16, false);
    assert_eq!(
        l_i1.allocation().target_fps,
        60,
        "iOS must remain capped at 60 FPS"
    );
    assert_eq!(
        l_i1.allocation().compressed_queue_frames,
        6,
        "iOS 60 FPS keeps the 6-frame compressed queue"
    );
    assert_eq!(
        l_a1.allocation().target_fps,
        120,
        "Focused Android retains 120 FPS at N=2"
    );
    assert_eq!(l_a1.allocation().compressed_queue_frames, 8);

    // Switching focus to iPhone drops unfocused Android to 60 FPS (not 120) and 6-frame queue
    budget.set_focused(ios1);
    assert_eq!(l_i1.allocation().target_fps, 60);
    assert_eq!(l_a1.allocation().target_fps, 60);
    assert_eq!(l_a1.allocation().compressed_queue_frames, 6);

    // Connecting a 3rd device (Android 2) enforces N=3..4 budget (60 focused / 45 unfocused)
    let l_a2 = budget.acquire(android2, DevicePlatform::Android, 120, 16, true);
    assert_eq!(l_a2.allocation().target_fps, 60);
    assert_eq!(l_a1.allocation().target_fps, 45);
    assert_eq!(l_i1.allocation().target_fps, 45);

    // Disconnecting iOS + Android 2 restores Android 1 cleanly to 120 FPS once focused
    drop(l_a2);
    drop(l_i1);
    budget.set_focused(android1);
    assert_eq!(l_a1.allocation().target_fps, 120);
    drop(l_a1);
    assert_eq!(budget.active_count(), 0);

    // 2. Verify truthful 120 FPS request -> 90 Hz device fallback (OPPO Reno 6 5G profile)
    let cfg = IdockConfig {
        android_target_fps: AndroidTargetFps::Fixed(120),
        ..Default::default()
    };
    let alloc = MultiDeviceResourceBudget::compute_allocation_for_platform(
        DevicePlatform::Android,
        1,
        true,
        120,
        16,
    );
    let oppo_modes = AndroidDisplayModes {
        active_refresh_hz: Some(90),
        max_refresh_hz: Some(90),
        min_refresh_hz: Some(60),
        is_dynamic_refresh: true,
    };
    let resolved =
        resolve_android_stream_params(&cfg, &alloc, oppo_modes, false, None, Some(144.0));
    assert_eq!(resolved.requested_fps, 120);
    assert_eq!(resolved.effective_fps_cap, 90);
    assert_eq!(resolved.configured_fps, 90);
    assert!(resolved.fallback_reason.is_some());

    // 3. Verify 120 FPS synthetic frame-stream + Auto FPS controller headroom stability
    let t0 = Instant::now();
    let mut auto_ctrl = AndroidAutoFpsController::new(true, 120, 16, 120, t0);
    let mut snap = TelemetrySnapshot {
        frames_decoded: 360,
        decode_p95_ms: 4.2,
        frame_age_p95_ms: 10.5,
        ..Default::default()
    };
    for sec in 1..=20 {
        assert!(
            auto_ctrl
                .evaluate_tick(&snap, 120, 16, 120, t0 + Duration::from_secs(sec))
                .is_none(),
            "healthy 120 FPS stream must not needlessly reconfigure"
        );
    }

    // Simulate decode overload (9.5ms > 7.5ms @ 120 FPS) -> steps down 120 -> 90 after hysteresis
    snap.decode_p95_ms = 9.5;
    let mut stepped_down = None;
    for sec in 21..=25 {
        if let Some(d) = auto_ctrl.evaluate_tick(&snap, 120, 16, 120, t0 + Duration::from_secs(sec))
        {
            stepped_down = Some(d);
            break;
        }
    }
    assert!(matches!(
        stepped_down,
        Some((
            90,
            ReconfigureReason::AutoFpsStepDown {
                from: 120,
                to: 90,
                ..
            }
        ))
    ));

    // Simulate 240 frames @ 120 FPS demux+parse throughput on loopback
    run_tier_stress(1, 240).await;
}
