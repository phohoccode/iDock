use super::auto_silence::{
    run_iphone_speaker_auto_silence, IPHONE_AUTO_SILENCE_INITIAL_DELAY,
    IPHONE_AUTO_SILENCE_STEP_GAP,
};
use super::pump::{
    find_usb_device, spawn_wifi_prewarmer, summarize_wifi_failover_error, update_telemetry_label,
    ActiveTransport, AdaptiveDeltaTracker, RunningPump,
};
use super::swappable_input::SwappableInputBackend;
use crate::session_recovery::{PumpExit, RecoveryBudget};
use idock_core::{
    AdaptiveStreamingEngine, FreezeAction, InputBackend, LiveAudioController, SessionMode,
    SessionState, StreamingProfile, TelemetryTracker, VideoFrame,
};
use idock_ios::{
    inspect_usb_device, is_wifi_pairing_revoked_error, list_saved_wireless_meta,
    start_coredevice_mirror_session_with_mode, start_wireless_coredevice_mirror_session,
    CoreDeviceMirrorSession, CoreDeviceNegotiatorMode, CoreDeviceNegotiatorPreference,
    UsbmuxdClient,
};
use idock_video::is_any_audio_decoder_available;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{watch, Notify};
use tracing::{info, warn};

/// Spawns the Seamless USB <-> Wi-Fi Hot-Swap supervisor task for a live CoreDevice window.
///
/// Behavior:
/// - **USB -> Wi-Fi**: If the USB cable is unplugged (or USB session drops), immediately switches
///   the active video + 120Hz HID input channels to Wi-Fi Zero-WDA without closing the window.
/// - **Wi-Fi -> USB**: If running on Wi-Fi and the USB cable is newly plugged in, cleanly hands
///   off video + HID to USB Zero-WDA for lowest latency and highest bitrate.
#[allow(clippy::too_many_arguments)]
pub fn spawn_hotswap_supervisor(
    rt_handle: &tokio::runtime::Handle,
    usbmuxd_addr: String,
    initial_transport: ActiveTransport,
    initial_session: CoreDeviceMirrorSession,
    swappable_input: Arc<SwappableInputBackend>,
    audio_ctrl: LiveAudioController,
    streaming_profile: StreamingProfile,
    frame_tx: watch::Sender<Option<VideoFrame>>,
    mut window_shutdown: watch::Receiver<bool>,
    retry_now: Option<Arc<Notify>>,
    telemetry: TelemetryTracker,
) {
    let rt_handle = rt_handle.clone();
    let _ = std::thread::Builder::new()
        .name("idock-hotswap".to_string())
        .stack_size(4 * 1024 * 1024)
        .spawn(move || {
            rt_handle.block_on(async move {
        let seq_counter = Arc::new(AtomicU64::new(0));
        let mux = UsbmuxdClient::new(&usbmuxd_addr);

        let mut transport = initial_transport;
        let mut generation: u64 = 1;
        let mut recovery_budget = RecoveryBudget::default();
        update_telemetry_label(&telemetry, &transport);

        spawn_wifi_prewarmer(&transport, &usbmuxd_addr, &window_shutdown);

        // Remember whether USB was already physically connected at startup so an explicit
        // `--wifi` launch while plugged in does not immediately bounce back to USB until re-plugged.
        let mut usb_was_present = match &transport {
            ActiveTransport::Usb { .. } => true,
            ActiveTransport::Wifi { udid } => find_usb_device(mux.clone(), udid.clone()).await.is_some(),
        };

        let has_coredevice_audio = initial_session.audio_rx.is_some();
        let shared_av_sync = initial_session.av_sync.clone();

        let mut pump = Some(RunningPump::spawn(
            initial_session,
            frame_tx.clone(),
            Arc::clone(&seq_counter),
            audio_ctrl.clone(),
            shared_av_sync.clone(),
            streaming_profile,
            matches!(transport, ActiveTransport::Wifi { .. }),
            telemetry.clone(),
            generation,
        ));

        if has_coredevice_audio {
            let auto_silence_input: Arc<dyn InputBackend> = swappable_input.clone();
            let auto_silence_audio_ctrl = audio_ctrl.clone();
            let auto_silence_shutdown = window_shutdown.clone();
            let decoder_available = is_any_audio_decoder_available();
            tokio::spawn(async move {
                run_iphone_speaker_auto_silence(
                    auto_silence_input,
                    auto_silence_audio_ctrl,
                    auto_silence_shutdown,
                    decoder_available,
                    IPHONE_AUTO_SILENCE_INITIAL_DELAY,
                    IPHONE_AUTO_SILENCE_STEP_GAP,
                )
                .await;
            });
        }

        let mut poll_tick = tokio::time::interval(Duration::from_millis(450));
        poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Consume the immediate initial tick
        poll_tick.tick().await;

        let mut adaptive_tick = tokio::time::interval(Duration::from_secs(1));
        adaptive_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        adaptive_tick.tick().await;

        let initial_session_mode = if matches!(transport, ActiveTransport::Wifi { .. }) {
            SessionMode::CoreDeviceWifi
        } else {
            SessionMode::CoreDeviceUsb
        };
        let mut adaptive_engine =
            AdaptiveStreamingEngine::new(initial_session_mode, streaming_profile, generation);
        let mut usb_mode_stepdown_active = false;
        let mut delta_tracker = AdaptiveDeltaTracker::default();

        loop {
            if *window_shutdown.borrow() {
                break;
            }

            let mut need_reconnect = false;
            let mut terminal_error: Option<String> = None;
            let mut want_usb_upgrade: Option<(String, u32)> = None;

            if let Some(active_pump) = pump.as_mut() {
                tokio::select! {
                    res = window_shutdown.changed() => {
                        if res.is_err() || *window_shutdown.borrow() {
                            break;
                        }
                    }
                    exit_res = &mut active_pump.ended_rx => {
                        active_pump.ended = true;
                        match exit_res {
                            Ok(PumpExit::Fault(fault)) if !fault.class.is_retryable() => {
                                warn!(
                                    "Permanent {:?} fault in gen {} -> stopping recovery immediately (F06): {}",
                                    fault.class, fault.generation, fault.detail
                                );
                                terminal_error = Some(fault.detail);
                            }
                            Ok(PumpExit::Fault(fault)) => {
                                warn!(
                                    "Active {:?} CoreDevice stream fault ({:?}, gen={}) -> initiating bounded hot-swap recovery",
                                    transport, fault.class, fault.generation
                                );
                                need_reconnect = true;
                            }
                            Ok(PumpExit::Stopped) | Err(_) => {
                                warn!(
                                    "Active {:?} CoreDevice stream ended unexpectedly -> initiating bounded hot-swap recovery",
                                    transport
                                );
                                need_reconnect = true;
                            }
                        }
                    }
                    _ = adaptive_tick.tick() => {
                        let is_wifi_now = matches!(transport, ActiveTransport::Wifi { .. });
                        let tick_input = delta_tracker.sample(&telemetry, active_pump, is_wifi_now);

                        let targets = adaptive_engine.evaluate(tick_input, Duration::from_secs(1));
                        if let Some(ref ah) = active_pump.audio_handle {
                            ah.update_adaptive_buffer(
                                targets.audio_target_buffer_ms,
                                targets.audio_reorder_wait_ms,
                            );
                        }
                        telemetry.set_adaptive_state_bilingual(
                            targets.workload.as_str(),
                            targets.status_label_vi,
                            targets.status_label_en,
                            targets.hud_summary,
                            targets.audio_target_buffer_ms,
                        );
                        if targets.prefer_software_decode {
                            active_pump
                                .prefer_software_decode
                                .store(true, Ordering::Release);
                        }
                        match targets.freeze_action {
                            FreezeAction::None => {}
                            FreezeAction::SendFirBurst => {
                                warn!("Adaptive FreezeDetector L1: requesting immediate FIR keyframe burst");
                                active_pump.force_fir.store(true, Ordering::Release);
                                telemetry.record_freeze_recovery();
                            }
                            FreezeAction::FlushAndResetDecoder => {
                                warn!("Adaptive FreezeDetector L2: resetting local HEVC decoder in-place");
                                active_pump
                                    .force_decoder_reset
                                    .store(true, Ordering::Release);
                                active_pump.force_fir.store(true, Ordering::Release);
                            }
                            FreezeAction::EscalateSessionRecovery => {
                                warn!("Adaptive FreezeDetector L3: escalating to seamless CoreDevice session recovery");
                                telemetry.record_freeze_recovery();
                                need_reconnect = true;
                            }
                        }
                        if targets.request_mode_stepdown && !is_wifi_now {
                            warn!(
                                "Adaptive Engine: sustained severe congestion on USB high-bitrate mode -> stepping down to Mode 5"
                            );
                            usb_mode_stepdown_active = true;
                            need_reconnect = true;
                        }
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

            if let Some(err_msg) = terminal_error {
                telemetry.reset_live_metrics();
                telemetry.record_error(err_msg);
                telemetry.set_state(SessionState::Error);
                if let Some(old_pump) = pump.take() {
                    old_pump.stop_cleanly(Duration::from_millis(450)).await;
                }
                // Wait cleanly until the user closes the mirror window
                while !*window_shutdown.borrow() {
                    if window_shutdown.changed().await.is_err() {
                        break;
                    }
                }
                break;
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
                    telemetry.reset_live_metrics();
                    telemetry.set_state(SessionState::Recovering);
                    telemetry.set_backends("Switching Wi-Fi -> USB...", "CoreDevice HID 120Hz");
                    swappable_input.begin_recovery();
                    if let Some(old_pump) = pump.take() {
                        old_pump.stop_cleanly(Duration::from_millis(450)).await;
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    let usb_mode =
                        CoreDeviceNegotiatorPreference::Auto.resolve(streaming_profile, false);
                    usb_mode_stepdown_active = false;
                    match start_coredevice_mirror_session_with_mode(
                        &usbmuxd_addr,
                        &usb_udid,
                        dev_id,
                        telemetry.clone(),
                        usb_mode,
                    )
                    .await
                    {
                        Ok(usb_session) => {
                            generation = generation.saturating_add(1);
                            recovery_budget.reset();
                            adaptive_engine.reset_for_epoch(generation, SessionMode::CoreDeviceUsb);
                            swappable_input.swap(usb_session.input.clone());
                            telemetry.set_session_epoch(generation);
                            transport = ActiveTransport::Usb { udid: usb_udid };
                            update_telemetry_label(&telemetry, &transport);
                            pump = Some(RunningPump::spawn(
                                usb_session,
                                frame_tx.clone(),
                                Arc::clone(&seq_counter),
                                audio_ctrl.clone(),
                                shared_av_sync.clone(),
                                streaming_profile,
                                false,
                                telemetry.clone(),
                                generation,
                            ));
                            info!("HOT-SWAP COMPLETE (gen={generation}): Now streaming & controlling over USB Zero-WDA!");
                            continue;
                        }
                        Err(e) => {
                            warn!("USB upgrade handoff failed ({e}); reconnecting automatically...");
                            need_reconnect = true;
                        }
                    }
                }
            }

            // 2. Seamless USB -> Wi-Fi Failover (Fast-Path TCP cache + bounded burst + passive standby + manual retry — F06/F07/ADR-08)
            if need_reconnect {
                let was_usb_unplug = matches!(transport, ActiveTransport::Usb { .. }) && !usb_was_present;
                telemetry.reset_live_metrics();
                telemetry.set_state(SessionState::Recovering);
                let lang = idock_core::IdockConfig::load_or_default().language.resolve();
                telemetry.set_backends(
                    if was_usb_unplug {
                        lang.pick("Đang chuyển sang Wi-Fi...", "Switching to Wi-Fi...")
                    } else {
                        lang.pick("Đang kết nối lại...", "Reconnecting...")
                    },
                    "CoreDevice HID 120Hz",
                );
                // Immediately cancel any in-flight HID calls wedged on the dead USB socket
                swappable_input.begin_recovery();
                if let Some(old_pump) = pump.take() {
                    // When the USB cable is physically unplugged, waiting 450ms for stop_media_stream()
                    // on the dead USB socket only adds latency — signal stop and move to Wi-Fi immediately.
                    let wait = if was_usb_unplug {
                        Duration::from_millis(80)
                    } else {
                        Duration::from_millis(450)
                    };
                    old_pump.stop_cleanly(wait).await;
                }

                let target_udid = match &transport {
                    ActiveTransport::Usb { udid } | ActiveTransport::Wifi { udid } => udid.clone(),
                };
                recovery_budget.reset();
                let mut recovered = false;
                let mut in_standby = false;
                let mut wifi_revoked = false;
                let mut standby_ticks: u32 = 0;
                let mut last_wifi_err: Option<String> = None;

                loop {
                    if *window_shutdown.borrow() {
                        break;
                    }

                    if !in_standby {
                        telemetry.record_reconnect();
                    }

                    // Always prefer USB if the EXACT bound device is present & ready (F07)
                    if let Some((usb_udid, dev_id)) =
                        find_usb_device(mux.clone(), target_udid.clone()).await
                    {
                        if let Ok(p) = inspect_usb_device(&usbmuxd_addr, &usb_udid, dev_id).await {
                            if p.coredevice_has_display_stream && p.coredevice_has_hid {
                                let usb_mode = if usb_mode_stepdown_active {
                                    CoreDeviceNegotiatorMode::Mode5Default
                                } else {
                                    CoreDeviceNegotiatorPreference::Auto
                                        .resolve(streaming_profile, false)
                                };
                                if let Ok(usb_session) = start_coredevice_mirror_session_with_mode(
                                    &usbmuxd_addr,
                                    &usb_udid,
                                    dev_id,
                                    telemetry.clone(),
                                    usb_mode,
                                )
                                .await
                                {
                                    generation = generation.saturating_add(1);
                                    usb_was_present = true;
                                    adaptive_engine
                                        .reset_for_epoch(generation, SessionMode::CoreDeviceUsb);
                                    swappable_input.swap(usb_session.input.clone());
                                    telemetry.set_session_epoch(generation);
                                    transport = ActiveTransport::Usb { udid: usb_udid };
                                    update_telemetry_label(&telemetry, &transport);
                                    pump = Some(RunningPump::spawn(
                                        usb_session,
                                        frame_tx.clone(),
                                        Arc::clone(&seq_counter),
                                        audio_ctrl.clone(),
                                        shared_av_sync.clone(),
                                        streaming_profile,
                                        false,
                                        telemetry.clone(),
                                        generation,
                                    ));
                                    info!("HOT-SWAP COMPLETE (gen={generation}): Reconnected over USB Zero-WDA!");
                                    recovered = true;
                                    break;
                                }
                            }
                        }
                    }

                    // Otherwise seamlessly fail over to Wireless Zero-WDA for the EXACT same paired UDID.
                    // In low-power standby, probe Wi-Fi on every 2nd tick (~6s) to avoid mDNS spam.
                    let try_wifi_now = !wifi_revoked && (!in_standby || (standby_ticks % 2 == 0));
                    let has_wifi_pair = !wifi_revoked && !list_saved_wireless_meta().is_empty();
                    if try_wifi_now && has_wifi_pair {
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
                                generation = generation.saturating_add(1);
                                usb_was_present = false;
                                usb_mode_stepdown_active = false;
                                adaptive_engine
                                    .reset_for_epoch(generation, SessionMode::CoreDeviceWifi);
                                swappable_input.swap(w.session.input.clone());
                                telemetry.set_session_epoch(generation);
                                transport = ActiveTransport::Wifi { udid: w.udid };
                                update_telemetry_label(&telemetry, &transport);
                                pump = Some(RunningPump::spawn(
                                    w.session,
                                    frame_tx.clone(),
                                    Arc::clone(&seq_counter),
                                    audio_ctrl.clone(),
                                    shared_av_sync.clone(),
                                    streaming_profile,
                                    true,
                                    telemetry.clone(),
                                    generation,
                                ));
                                info!(
                                    "HOT-SWAP COMPLETE (gen={generation}): Seamlessly switched to Wi-Fi Zero-WDA ({} @ {})!",
                                    w.device_name, w.ip
                                );
                                recovered = true;
                                break;
                            }
                            Err(e) => {
                                let raw_err = e.to_string();
                                let concise = summarize_wifi_failover_error(&raw_err);
                                warn!("Wi-Fi failover attempt failed: {e}");
                                last_wifi_err = Some(concise.clone());
                                if is_wifi_pairing_revoked_error(&raw_err) {
                                    warn!(
                                        "Wi-Fi RemotePairing was revoked by iPhone; stopping Wi-Fi retries until re-paired via USB"
                                    );
                                    wifi_revoked = true;
                                    in_standby = true;
                                    standby_ticks = 0;
                                    telemetry.record_error(concise);
                                    telemetry.set_state(SessionState::Error);
                                    telemetry.set_backends(
                                        lang.pick(
                                            "Wi-Fi đã bị hủy ghép đôi — Cắm USB để ghép lại",
                                            "Wi-Fi pairing revoked — Plug USB to re-pair",
                                        ),
                                        "CoreDevice HID 120Hz",
                                    );
                                }
                            }
                        }
                    } else if !in_standby && !has_wifi_pair {
                        warn!("No saved Wi-Fi pairing found (run `idock wifi-pair` once via USB for automatic Wi-Fi failover). Waiting for USB...");
                        last_wifi_err = Some(
                            lang.pick(
                                "Chưa ghép đôi Wi-Fi — cắm cáp USB và bấm 'Ghép Wi-Fi' 1 lần.",
                                "Wi-Fi not paired — connect USB and click 'Pair Wi-Fi' once.",
                            )
                            .into(),
                        );
                    }

                    let sleep_delay = if !in_standby {
                        if let Some(delay) = recovery_budget.next_delay() {
                            if recovery_budget.attempts >= 2 {
                                if let Some(ref reason) = last_wifi_err {
                                    telemetry.record_error(reason.clone());
                                }
                            }
                            warn!(
                                "Recovery attempt {}/{} pending; retrying in {}ms...",
                                recovery_budget.attempts,
                                recovery_budget.max_attempts,
                                delay.as_millis()
                            );
                            delay
                        } else {
                            in_standby = true;
                            standby_ticks = 0;
                            let msg = last_wifi_err.clone().unwrap_or_else(|| {
                                lang.pick(
                                    "Chưa thấy iPhone trên Wi-Fi — mở khóa iPhone hoặc cắm lại cáp USB.",
                                    "iPhone not found on Wi-Fi — unlock iPhone or reconnect USB.",
                                )
                                .to_string()
                            });
                            warn!("Fast recovery burst exhausted; entering standby: {msg}");
                            telemetry.record_error(msg);
                            telemetry.set_state(SessionState::Recovering);
                            telemetry.set_backends(
                                lang.pick(
                                    "Mất tín hiệu — Đang chờ Wi-Fi/USB...",
                                    "Signal lost — Waiting for Wi-Fi/USB...",
                                ),
                                "CoreDevice HID 120Hz",
                            );
                            RecoveryBudget::standby_poll_interval()
                        }
                    } else {
                        standby_ticks = standby_ticks.wrapping_add(1);
                        RecoveryBudget::standby_poll_interval()
                    };

                    if let Some(ref notify) = retry_now {
                        tokio::select! {
                            res = window_shutdown.changed() => {
                                if res.is_err() || *window_shutdown.borrow() {
                                    break;
                                }
                            }
                            _ = notify.notified() => {
                                info!("Manual 'Retry Wi-Fi' requested -> running immediate recovery burst");
                                in_standby = false;
                                wifi_revoked = false;
                                standby_ticks = 0;
                                recovery_budget.reset();
                                telemetry.set_state(SessionState::Recovering);
                                telemetry.set_backends(
                                    lang.pick("Đang thử lại Wi-Fi...", "Retrying Wi-Fi..."),
                                    "CoreDevice HID 120Hz",
                                );
                            }
                            _ = tokio::time::sleep(sleep_delay) => {}
                        }
                    } else {
                        tokio::select! {
                            res = window_shutdown.changed() => {
                                if res.is_err() || *window_shutdown.borrow() {
                                    break;
                                }
                            }
                            _ = tokio::time::sleep(sleep_delay) => {}
                        }
                    }
                }

                if !recovered {
                    break;
                }
            }
        }

        if let Some(old_pump) = pump.take() {
            old_pump.stop_cleanly(Duration::from_millis(450)).await;
        }
            });
        });
}
