//! Automatic reconnect supervisor for Android mirror & control sessions (USB & Wi-Fi).
//!
//! Handles network drops, Android 11+ Wireless Debugging dynamic port rotation, or unexpected
//! `scrcpy-server` exit without closing the floating `PhoneWindow` or affecting any other
//! open iPhone / Android sessions:
//! - Advances `SessionGeneration` monotonically on every reconnect so stale video/input drops.
//! - Atomically swaps the control socket sender inside `AndroidScrcpyInputBackend`.
//! - Supports immediate manual wakeup via `retry_notify` (Control Hub "Retry Wi-Fi" button).
//! - Cleanly aborts with zero background leaks the moment `SessionLifecycle::cancel()` fires.

use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use crate::auto_fps::{
    resolve_android_stream_params, AndroidAutoFpsController, ResolvedAndroidStreamParams,
};
use crate::device::{discover_android_devices, query_android_display_modes, AndroidDisplayModes};
use crate::input::AndroidScrcpyInputBackend;
use crate::scrcpy_proto::VIDEO_CODEC_H265;
use crate::server_deploy::{
    generate_session_scid, ScrcpyAudioCodecArg, ScrcpyLaunchOptions, ScrcpyVideoCodecArg,
};
use crate::session::{
    connect_scrcpy_sockets, run_video_demux_loop, spawn_control_io_tasks, EstablishedScrcpySockets,
};
use crate::wireless::{connect_discovered_wireless_debugging, owned_wifi_endpoints};
use idock_core::{
    ClipboardLoopGuard, CompressedAccessUnit, ConnectionType, IdockConfig, LiveAudioController,
    SessionBudgetAllocation, SessionLifecycle, SessionState, TelemetryTracker, VideoFrame,
    VideoSource,
};
use idock_video::{AnnexBVideoConfig, WmfAnnexBVideoSource, WmfCodec};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch, Notify};
use tracing::{info, warn};

const MAX_RECONNECT_ATTEMPTS: u32 = 12;

/// Pure deterministic exponential backoff schedule (ms) capped at 4000ms.
pub fn reconnect_backoff_delay(attempt: u32) -> Duration {
    let ms = match attempt {
        0 => 600,
        1 => 1200,
        2 => 2400,
        _ => 4000,
    };
    Duration::from_millis(ms)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_android_reconnect_supervisor(
    lifecycle: SessionLifecycle,
    initial_transport_serial: String,
    physical_serial: String,
    initial_is_wifi: bool,
    config: IdockConfig,
    budget_rx: watch::Receiver<SessionBudgetAllocation>,
    mut display_modes: AndroidDisplayModes,
    initial_resolved: ResolvedAndroidStreamParams,
    initial_low_latency_codec_opts: bool,
    initial_audio_enabled: bool,
    server_bytes: Arc<Vec<u8>>,
    initial_established: EstablishedScrcpySockets,
    android_input: Arc<AndroidScrcpyInputBackend>,
    last_device_clipboard: Arc<Mutex<String>>,
    clipboard_notify: Arc<Notify>,
    clipboard_guard: Option<ClipboardLoopGuard>,
    on_device_clipboard: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    audio_ctrl: Option<LiveAudioController>,
    frame_tx: watch::Sender<Option<VideoFrame>>,
    retry_notify: Arc<Notify>,
    telemetry: TelemetryTracker,
) {
    tokio::spawn(async move {
        let session_id = lifecycle.session_id;
        let seq_counter = Arc::new(AtomicU64::new(0));
        let mut current_established = Some(initial_established);
        let mut current_serial = initial_transport_serial;
        let mut current_is_wifi = initial_is_wifi;
        let mut current_resolved = initial_resolved;
        let mut use_low_latency_codec_opts = initial_low_latency_codec_opts;
        let mut allow_audio = initial_audio_enabled;
        let mut auto_override_fps: Option<u32> = if config.android_target_fps.is_auto() {
            Some(current_resolved.configured_fps)
        } else {
            None
        };
        let auto_ctrl = Arc::new(Mutex::new(AndroidAutoFpsController::new(
            config.android_target_fps.is_auto(),
            current_resolved.configured_fps,
            current_resolved.bitrate_mbps,
            current_resolved.effective_fps_cap,
            Instant::now(),
        )));
        let mut immediate_reconfigure = false;
        let mut attempts: u32 = 0;

        loop {
            if lifecycle.is_cancelled() {
                break;
            }

            let established = if let Some(est) = current_established.take() {
                est
            } else {
                // Intentional budget/Auto-FPS reconfigure skips backoff delay for fast seamless swap.
                if !immediate_reconfigure {
                    let delay = reconnect_backoff_delay(attempts);
                    let mut cancel_rx = lifecycle.subscribe_cancel();
                    tokio::select! {
                        res = cancel_rx.changed() => {
                            if res.is_err() || *cancel_rx.borrow() {
                                break;
                            }
                        }
                        _ = retry_notify.notified() => {
                            info!("Android session {session_id}: manual reconnect triggered");
                        }
                        _ = tokio::time::sleep(delay) => {}
                    }
                    if lifecycle.is_cancelled() {
                        break;
                    }

                    attempts = attempts.saturating_add(1);
                    if attempts > MAX_RECONNECT_ATTEMPTS {
                        telemetry.set_state(SessionState::Error);
                        telemetry.record_error(
                            "Không thể tự kết nối lại Android sau nhiều lần thử. Kiểm tra cáp USB hoặc Wi-Fi."
                                .to_string(),
                        );
                        break;
                    }
                } else {
                    immediate_reconfigure = false;
                    // Give Android ~180ms to release VirtualDisplay, MediaCodec, and AudioRecord
                    // after closing the previous scrcpy-server generation so audio & video restart cleanly.
                    let mut cancel_rx = lifecycle.subscribe_cancel();
                    tokio::select! {
                        res = cancel_rx.changed() => {
                            if res.is_err() || *cancel_rx.borrow() {
                                break;
                            }
                        }
                        _ = tokio::time::sleep(Duration::from_millis(180)) => {}
                    }
                    if lifecycle.is_cancelled() {
                        break;
                    }
                }

                let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
                if adb.ensure_server_if_installed().await.unwrap_or(false) {
                    // For Wi-Fi sessions, check if Android 11+ Wireless Debugging rotated port.
                    if current_is_wifi {
                        let _ =
                            connect_discovered_wireless_debugging(&adb, Duration::from_millis(550))
                                .await;
                    }
                    // Locate best available transport for the EXACT SAME physical Android device
                    // (strict PhysicalDeviceId match — never jump to a different device on DHCP reuse).
                    let devs = discover_android_devices(&config).await;
                    if let Some(matched) = devs
                        .iter()
                        .find(|d| {
                            !d.unauthorized
                                && d.physical_serial == physical_serial
                                && d.connection == ConnectionType::Usb
                        })
                        .or_else(|| {
                            devs.iter()
                                .find(|d| !d.unauthorized && d.physical_serial == physical_serial)
                        })
                    {
                        current_serial = matched.transport_serial.clone();
                        current_is_wifi = matched.connection == ConnectionType::Wifi;
                        if matched.display_modes.max_refresh_hz.is_some() {
                            display_modes = matched.display_modes;
                        }
                    } else if display_modes.max_refresh_hz.is_none() {
                        display_modes = query_android_display_modes(&adb, &current_serial).await;
                    }

                    let live_budget = *budget_rx.borrow();
                    let next_resolved = resolve_android_stream_params(
                        &config,
                        &live_budget,
                        display_modes,
                        current_is_wifi,
                        auto_override_fps,
                        telemetry.snapshot().monitor_refresh_hz,
                    );
                    let launch_opts = build_launch_opts_from_resolved(
                        &config,
                        &next_resolved,
                        display_modes,
                        current_is_wifi,
                        use_low_latency_codec_opts,
                        allow_audio,
                    );
                    let connect_res = match connect_scrcpy_sockets(
                        &adb,
                        &current_serial,
                        &server_bytes,
                        &launch_opts,
                    )
                    .await
                    {
                        Ok(est) => Ok(est),
                        Err(err) => {
                            let mut last_err = err;
                            let mut recovered = None;
                            if use_low_latency_codec_opts {
                                warn!(
                                    "Android reconnect with low-latency codec opts failed on {current_serial} ({last_err}); falling back to baseline codec options"
                                );
                                use_low_latency_codec_opts = false;
                                let fallback_opts = build_launch_opts_from_resolved(
                                    &config,
                                    &next_resolved,
                                    display_modes,
                                    current_is_wifi,
                                    false,
                                    allow_audio,
                                );
                                match connect_scrcpy_sockets(
                                    &adb,
                                    &current_serial,
                                    &server_bytes,
                                    &fallback_opts,
                                )
                                .await
                                {
                                    Ok(est) => recovered = Some(est),
                                    Err(e2) => last_err = e2,
                                }
                            }
                            if recovered.is_none() && allow_audio {
                                warn!(
                                    "Android reconnect with audio=true failed on {current_serial} ({last_err}); falling back to audio=false"
                                );
                                allow_audio = false;
                                let no_audio_opts = build_launch_opts_from_resolved(
                                    &config,
                                    &next_resolved,
                                    display_modes,
                                    current_is_wifi,
                                    false,
                                    false,
                                );
                                match connect_scrcpy_sockets(
                                    &adb,
                                    &current_serial,
                                    &server_bytes,
                                    &no_audio_opts,
                                )
                                .await
                                {
                                    Ok(est) => recovered = Some(est),
                                    Err(e3) => last_err = e3,
                                }
                            }
                            recovered.ok_or(last_err)
                        }
                    };
                    match connect_res {
                        Ok(est) => {
                            attempts = 0;
                            current_resolved = next_resolved;
                            let next_gen = lifecycle.bump_generation();
                            telemetry.set_session_epoch(next_gen.as_u64());
                            info!(
                                "Android session {session_id} reconnected on {current_serial} (gen={}, {}x{}, cfg={}fps br={}Mbps)",
                                next_gen,
                                est.screen_size.width,
                                est.screen_size.height,
                                current_resolved.configured_fps,
                                current_resolved.bitrate_mbps
                            );
                            est
                        }
                        Err(e) => {
                            let err_str = e.to_string();
                            // If this was an iDock-owned Wi-Fi endpoint that rotated/went offline,
                            // prune it cleanly so the next attempt picks up the fresh port.
                            if current_is_wifi
                                && err_str.to_ascii_lowercase().contains("offline")
                                && owned_wifi_endpoints().is_owned(&current_serial)
                            {
                                let _ = adb.disconnect_wifi(&current_serial).await;
                                owned_wifi_endpoints().remove(&current_serial);
                            }
                            warn!(
                                "Android reconnect attempt {attempts}/{MAX_RECONNECT_ATTEMPTS} failed on {current_serial}: {err_str}"
                            );
                            telemetry.record_error(format!(
                                "Đang kết nối lại Android ({attempts}/{MAX_RECONNECT_ATTEMPTS})..."
                            ));
                            continue;
                        }
                    }
                } else {
                    continue;
                }
            };

            // Per-generation cancellation scope so tearing down one generation cleans up its
            // decoder, control writer/reader, and audio stream before starting the next!
            let (gen_stop_tx, gen_stop_rx) = watch::channel(false);
            let gen_epoch = lifecycle.generation().as_u64();

            // Forward outer session cancel into this generation's stop channel
            let mut outer_cancel = lifecycle.subscribe_cancel();
            let fwd_stop = gen_stop_tx.clone();
            let cancel_bridge = tokio::spawn(async move {
                while outer_cancel.changed().await.is_ok() {
                    if *outer_cancel.borrow() {
                        let _ = fwd_stop.send_replace(true);
                        break;
                    }
                }
            });

            let wmf_codec = if established.codec_id == VIDEO_CODEC_H265 {
                WmfCodec::Hevc
            } else {
                WmfCodec::H264
            };
            let backend_label = match (current_is_wifi, wmf_codec) {
                (false, WmfCodec::H264) => "Android USB H.264 (WMF NV12)",
                (false, WmfCodec::Hevc) => "Android USB HEVC (WMF NV12)",
                (true, WmfCodec::H264) => "Android Wi-Fi H.264 (WMF NV12)",
                (true, WmfCodec::Hevc) => "Android Wi-Fi HEVC (WMF NV12)",
            };
            telemetry.set_requested_fps(current_resolved.requested_fps);
            telemetry.set_configured_fps(current_resolved.configured_fps);
            telemetry.set_effective_fps_cap(Some(current_resolved.effective_fps_cap));
            telemetry.set_negotiated_fps(
                Some(current_resolved.configured_fps),
                current_resolved.fallback_reason.clone(),
            );
            telemetry.set_backends(backend_label, "Android scrcpy v3.3.4 Control");
            telemetry.set_state(SessionState::Streaming);

            let live_budget = *budget_rx.borrow();
            let max_queued_bytes_live =
                Arc::new(AtomicUsize::new(live_budget.compressed_queue_bytes));
            let max_pending_aus_live =
                Arc::new(AtomicUsize::new(live_budget.compressed_queue_frames));

            // Rebind control socket atomically into AndroidScrcpyInputBackend
            let (ctrl_tx, ctrl_rx) =
                mpsc::channel::<Vec<u8>>(live_budget.input_queue_soft_cap.clamp(64, 512));
            android_input.swap_control_sender(ctrl_tx, established.screen_size);
            spawn_control_io_tasks(
                established.control_stream,
                ctrl_rx,
                session_id,
                Arc::clone(&last_device_clipboard),
                Arc::clone(&clipboard_notify),
                clipboard_guard.clone(),
                on_device_clipboard.clone(),
                telemetry.clone(),
                gen_stop_rx.clone(),
            );

            if config.android_turn_screen_off {
                let _ = idock_core::InputBackend::set_display_power(&*android_input, false).await;
            }

            // Phase 4: Android 11+ AAC / RAW PCM 48 kHz stereo audio -> shared WASAPI AudioOutput
            if let (Some(audio_stream), Some(ref actrl)) = (established.audio_stream, &audio_ctrl) {
                crate::audio::spawn_android_raw_audio_task(
                    audio_stream,
                    actrl.clone(),
                    telemetry.clone(),
                    gen_stop_rx.clone(),
                    session_id,
                    current_is_wifi,
                    config.streaming_profile,
                );
            }

            // Live budget & Auto-FPS supervisor task: updates demux + decoder limits immediately,
            // and triggers cooldown-guarded encoder reconfigure when sustained tier/Auto-FPS shifts occur.
            let reconfig_requested = Arc::new(AtomicBool::new(false));
            let next_auto_fps_slot = Arc::new(Mutex::new(auto_override_fps));
            let watch_budget_handle = {
                let mut b_rx = budget_rx.clone();
                let mut stop_rx = gen_stop_rx.clone();
                let stop_tx = gen_stop_tx.clone();
                let bytes_cap = Arc::clone(&max_queued_bytes_live);
                let aus_cap = Arc::clone(&max_pending_aus_live);
                let tel = telemetry.clone();
                let ctrl = Arc::clone(&auto_ctrl);
                let reconf_flag = Arc::clone(&reconfig_requested);
                let next_auto_slot = Arc::clone(&next_auto_fps_slot);
                let auto_enabled = config.android_target_fps.is_auto();
                let hw_cap_fps = display_modes.max_refresh_hz.unwrap_or(120).clamp(30, 120);
                // Keep Wi-Fi Auto stably capped at <= 60 FPS so runtime step-up never creeps back
                // to 90/120 FPS; explicit Fixed(90)/Fixed(120) keeps full hardware panel ceiling.
                let dev_cap_fps = if auto_enabled && current_is_wifi {
                    hw_cap_fps.min(60)
                } else {
                    hw_cap_fps
                };
                tokio::spawn(async move {
                    let mut tick = tokio::time::interval(Duration::from_secs(1));
                    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    loop {
                        tokio::select! {
                            res = stop_rx.changed() => {
                                if res.is_err() || *stop_rx.borrow() {
                                    break;
                                }
                            }
                            res = b_rx.changed() => {
                                if res.is_ok() {
                                    let alloc = *b_rx.borrow();
                                    bytes_cap.store(alloc.compressed_queue_bytes, Ordering::Relaxed);
                                    aus_cap.store(alloc.compressed_queue_frames, Ordering::Relaxed);
                                }
                            }
                            _ = tick.tick() => {
                                let alloc = *b_rx.borrow();
                                bytes_cap.store(alloc.compressed_queue_bytes, Ordering::Relaxed);
                                aus_cap.store(alloc.compressed_queue_frames, Ordering::Relaxed);
                                let snap = tel.snapshot();
                                let decision = ctrl.lock().ok().and_then(|mut c| {
                                    c.evaluate_tick(
                                        &snap,
                                        alloc.target_fps,
                                        alloc.android_bitrate_mbps,
                                        dev_cap_fps,
                                        Instant::now(),
                                    )
                                });
                                if let Some((next_fps, reason)) = decision {
                                    info!(
                                        "Android session {session_id} encoder reconfigure -> {} FPS ({:?})",
                                        next_fps, reason
                                    );
                                    if auto_enabled {
                                        if let Ok(mut slot) = next_auto_slot.lock() {
                                            *slot = Some(next_fps);
                                        }
                                    }
                                    reconf_flag.store(true, Ordering::Release);
                                    let _ = stop_tx.send_replace(true);
                                    break;
                                }
                            }
                        }
                    }
                })
            };

            let (au_tx, au_rx) = mpsc::channel::<CompressedAccessUnit>(
                live_budget.compressed_queue_frames.clamp(3, 8),
            );
            let queued_bytes = Arc::new(AtomicUsize::new(0));
            let decoder_src = Box::new(
                WmfAnnexBVideoSource::new(
                    au_rx,
                    telemetry.clone(),
                    AnnexBVideoConfig {
                        codec: wmf_codec,
                        initial_width: established.screen_size.width,
                        initial_height: established.screen_size.height,
                        source_clock_hz: 1_000_000,
                        backend_label,
                        max_pending_aus: live_budget.compressed_queue_frames,
                    },
                )
                .with_queued_bytes(Arc::clone(&queued_bytes))
                .with_live_pending_cap(Arc::clone(&max_pending_aus_live))
                .with_seq_counter(Arc::clone(&seq_counter))
                .with_session_epoch(gen_epoch),
            );

            let dec_frame_tx = frame_tx.clone();
            let dec_stop = gen_stop_rx.clone();
            let dec_handle = tokio::spawn(async move {
                if let Err(e) = decoder_src.run(dec_frame_tx, dec_stop).await {
                    warn!("Android WMF video decoder exited ({session_id}): {e}");
                }
            });

            // Keep `_server_shell` alive for the exact lifetime of this video demux generation!
            let _keep_shell_alive = established._server_shell;
            let frames_before_gen = telemetry.snapshot().frames_decoded;
            let demux_res = run_video_demux_loop(
                established.video_stream,
                au_tx,
                queued_bytes,
                Arc::clone(&max_queued_bytes_live),
                telemetry.clone(),
                gen_stop_rx.clone(),
            )
            .await;

            // Release any active touch BEFORE closing control socket, and advance SessionGeneration
            // immediately so OrderedInputDispatcher drops stale queued events across generation swap!
            android_input.release_active_touch_and_detach().await;
            let _ = gen_stop_tx.send_replace(true);
            cancel_bridge.abort();
            watch_budget_handle.abort();
            let _ = dec_handle.await;
            drop(_keep_shell_alive);

            if lifecycle.is_cancelled() {
                info!("Android session {session_id} shut down cleanly");
                break;
            }

            // If an OEM MediaCodec accepted handshake but exited before emitting any frame under
            // extended low-latency codec options, latch them off and immediately retry cleanly.
            let frames_after_gen = telemetry.snapshot().frames_decoded;
            if use_low_latency_codec_opts && frames_after_gen == frames_before_gen {
                warn!(
                    "Android session {session_id} exited with 0 decoded frames under low-latency codec options; latching baseline codec options and retrying immediately"
                );
                use_low_latency_codec_opts = false;
                let barrier_gen = lifecycle.bump_generation();
                telemetry.set_session_epoch(barrier_gen.as_u64());
                immediate_reconfigure = true;
                continue;
            }

            if reconfig_requested.load(Ordering::Acquire) {
                let barrier_gen = lifecycle.bump_generation();
                telemetry.set_session_epoch(barrier_gen.as_u64());
                immediate_reconfigure = true;
                if let Ok(slot) = next_auto_fps_slot.lock() {
                    auto_override_fps = *slot;
                }
                telemetry.record_reconnect();
                continue;
            }

            let barrier_gen = lifecycle.bump_generation();
            telemetry.set_session_epoch(barrier_gen.as_u64());
            telemetry.set_state(SessionState::Recovering);
            telemetry.set_backends("Reconnecting Android...", "Android scrcpy v3.3.4 Control");
            if let Err(e) = demux_res {
                warn!("Android stream interrupted ({session_id}): {e}; entering auto-reconnect");
                telemetry.record_error(format!("Mất kết nối Android ({e}) — đang tự kết nối lại"));
            }
        }
    });
}

pub(crate) fn build_launch_opts_from_resolved(
    config: &IdockConfig,
    resolved: &ResolvedAndroidStreamParams,
    display_modes: AndroidDisplayModes,
    is_wifi: bool,
    low_latency_codec_opts: bool,
    allow_audio: bool,
) -> ScrcpyLaunchOptions {
    let codec = if config.android_prefer_hevc {
        ScrcpyVideoCodecArg::H265
    } else {
        ScrcpyVideoCodecArg::H264
    };
    let audio_codec = if is_wifi && idock_video::is_experimental_libavcodec_available() {
        ScrcpyAudioCodecArg::Aac
    } else {
        ScrcpyAudioCodecArg::Raw
    };
    let uncapped_at_panel_hz = display_modes.max_refresh_hz.is_some_and(|panel_hz| {
        let clamped_panel = panel_hz.clamp(30, 120);
        resolved.configured_fps >= clamped_panel
            && resolved.configured_fps == resolved.effective_fps_cap
    });
    ScrcpyLaunchOptions {
        scid: generate_session_scid(),
        codec,
        max_fps: resolved.configured_fps.clamp(15, 120),
        uncapped_at_panel_hz,
        low_latency_codec_opts,
        bitrate_bps: resolved.bitrate_mbps.max(2) * 1_000_000,
        max_size: resolved.effective_max_size,
        enable_audio: allow_audio && config.android_enable_audio && config.enable_audio,
        audio_codec,
        is_wifi,
        turn_screen_off: config.android_turn_screen_off,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnect_backoff_grows_exponentially_and_caps_at_4s() {
        assert_eq!(reconnect_backoff_delay(0), Duration::from_millis(600));
        assert_eq!(reconnect_backoff_delay(1), Duration::from_millis(1200));
        assert_eq!(reconnect_backoff_delay(2), Duration::from_millis(2400));
        assert_eq!(reconnect_backoff_delay(3), Duration::from_millis(4000));
        assert_eq!(reconnect_backoff_delay(10), Duration::from_millis(4000));
    }

    #[test]
    fn uncapped_at_panel_hz_triggers_only_when_matching_known_panel_cap() {
        let cfg = IdockConfig::default();
        let panel_90 = AndroidDisplayModes {
            max_refresh_hz: Some(90),
            min_refresh_hz: Some(60),
            active_refresh_hz: Some(90),
            is_dynamic_refresh: true,
        };
        let resolved_90 = ResolvedAndroidStreamParams {
            requested_fps: 90,
            configured_fps: 90,
            effective_fps_cap: 90,
            bitrate_mbps: 12,
            effective_max_size: None,
            fallback_reason: None,
        };
        let opts_90 =
            build_launch_opts_from_resolved(&cfg, &resolved_90, panel_90, false, true, true);
        assert!(opts_90.uncapped_at_panel_hz);
        assert!(opts_90.low_latency_codec_opts);
        assert!(opts_90.enable_audio);

        let opts_no_audio =
            build_launch_opts_from_resolved(&cfg, &resolved_90, panel_90, false, false, false);
        assert!(!opts_no_audio.enable_audio);

        // Explicitly capping to 60 FPS on a 90 Hz panel MUST still send max_fps=60
        let resolved_60 = ResolvedAndroidStreamParams {
            requested_fps: 60,
            configured_fps: 60,
            effective_fps_cap: 90,
            bitrate_mbps: 8,
            effective_max_size: None,
            fallback_reason: None,
        };
        let opts_60 =
            build_launch_opts_from_resolved(&cfg, &resolved_60, panel_90, false, true, true);
        assert!(!opts_60.uncapped_at_panel_hz);

        // Multi-device unfocused budget capping 90 -> 60 MUST still send max_fps=60
        let resolved_budget_60 = ResolvedAndroidStreamParams {
            requested_fps: 90,
            configured_fps: 60,
            effective_fps_cap: 60,
            bitrate_mbps: 8,
            effective_max_size: None,
            fallback_reason: None,
        };
        let opts_bg =
            build_launch_opts_from_resolved(&cfg, &resolved_budget_60, panel_90, false, true, true);
        assert!(!opts_bg.uncapped_at_panel_hz);

        // Unknown panel Hz MUST keep explicit max_fps
        let unknown_panel = AndroidDisplayModes::default();
        let opts_unknown =
            build_launch_opts_from_resolved(&cfg, &resolved_90, unknown_panel, false, true, true);
        assert!(!opts_unknown.uncapped_at_panel_hz);
    }
}
