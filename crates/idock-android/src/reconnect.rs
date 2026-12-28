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
use crate::device::discover_android_devices;
use crate::input::AndroidScrcpyInputBackend;
use crate::scrcpy_proto::VIDEO_CODEC_H265;
use crate::server_deploy::{generate_session_scid, ScrcpyLaunchOptions, ScrcpyVideoCodecArg};
use crate::session::{
    connect_scrcpy_sockets, run_video_demux_loop, spawn_control_io_tasks, EstablishedScrcpySockets,
};
use crate::wireless::connect_discovered_wireless_debugging;
use idock_core::{
    ClipboardLoopGuard, CompressedAccessUnit, ConnectionType, IdockConfig, LiveAudioController,
    SessionBudgetAllocation, SessionLifecycle, SessionState, TelemetryTracker, VideoFrame,
    VideoSource,
};
use idock_video::{AnnexBVideoConfig, WmfAnnexBVideoSource, WmfCodec};
use std::sync::atomic::{AtomicU64, AtomicUsize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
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
    budget: SessionBudgetAllocation,
    server_bytes: Arc<Vec<u8>>,
    initial_established: EstablishedScrcpySockets,
    android_input: Arc<AndroidScrcpyInputBackend>,
    last_device_clipboard: Arc<Mutex<String>>,
    clipboard_guard: Option<ClipboardLoopGuard>,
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
        let mut attempts: u32 = 0;

        loop {
            if lifecycle.is_cancelled() {
                break;
            }

            let established = if let Some(est) = current_established.take() {
                est
            } else {
                // Wait with exponential backoff or instant manual retry wakeup, honoring cancel.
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

                let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
                if adb.ensure_server_if_installed().await.unwrap_or(false) {
                    // For Wi-Fi sessions, check if Android 11+ Wireless Debugging rotated port.
                    if current_is_wifi {
                        let _ =
                            connect_discovered_wireless_debugging(&adb, Duration::from_millis(550))
                                .await;
                    }
                    // Locate best available transport for the SAME physical Android device.
                    let devs = discover_android_devices(&config).await;
                    if let Some(matched) = devs
                        .iter()
                        .find(|d| {
                            !d.unauthorized
                                && (d.physical_serial == physical_serial
                                    || d.transport_serial == current_serial)
                                && d.connection == ConnectionType::Usb
                        })
                        .or_else(|| {
                            devs.iter().find(|d| {
                                !d.unauthorized
                                    && (d.physical_serial == physical_serial
                                        || d.transport_serial == current_serial)
                            })
                        })
                    {
                        current_serial = matched.transport_serial.clone();
                        current_is_wifi = matched.connection == ConnectionType::Wifi;
                    }

                    let launch_opts = build_launch_opts(&config, &budget);
                    match connect_scrcpy_sockets(&adb, &current_serial, &server_bytes, &launch_opts)
                        .await
                    {
                        Ok(est) => {
                            attempts = 0;
                            let next_gen = lifecycle.bump_generation();
                            telemetry.set_session_epoch(next_gen.as_u64());
                            info!(
                                "Android session {session_id} reconnected on {current_serial} (gen={}, {}x{})",
                                next_gen, est.screen_size.width, est.screen_size.height
                            );
                            est
                        }
                        Err(e) => {
                            warn!(
                                "Android reconnect attempt {attempts}/{MAX_RECONNECT_ATTEMPTS} failed on {current_serial}: {e}"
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
            let target_fps = config.target_fps.min(budget.target_fps).clamp(15, 60);
            telemetry.set_requested_fps(target_fps);
            telemetry.set_negotiated_fps(Some(target_fps), None);
            telemetry.set_backends(backend_label, "Android scrcpy v3.2 Control");
            telemetry.set_state(SessionState::Streaming);

            // Rebind control socket atomically into AndroidScrcpyInputBackend
            let (ctrl_tx, ctrl_rx) =
                mpsc::channel::<Vec<u8>>(budget.input_queue_soft_cap.clamp(64, 512));
            android_input.swap_control_sender(ctrl_tx, established.screen_size);
            spawn_control_io_tasks(
                established.control_stream,
                ctrl_rx,
                session_id,
                Arc::clone(&last_device_clipboard),
                clipboard_guard.clone(),
                gen_stop_rx.clone(),
            );

            if config.android_turn_screen_off {
                let _ = idock_core::InputBackend::set_display_power(&*android_input, false).await;
            }

            // Phase 4: Android 11+ RAW PCM 48 kHz stereo audio -> shared WASAPI AudioOutput
            if let (Some(audio_stream), Some(ref actrl)) = (established.audio_stream, &audio_ctrl) {
                crate::audio::spawn_android_raw_audio_task(
                    audio_stream,
                    actrl.clone(),
                    telemetry.clone(),
                    gen_stop_rx.clone(),
                    session_id,
                    current_is_wifi,
                );
            }

            let (au_tx, au_rx) =
                mpsc::channel::<CompressedAccessUnit>(budget.compressed_queue_frames.clamp(3, 12));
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
                        max_pending_aus: budget.compressed_queue_frames,
                    },
                )
                .with_queued_bytes(Arc::clone(&queued_bytes))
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
            let demux_res = run_video_demux_loop(
                established.video_stream,
                au_tx,
                queued_bytes,
                budget.compressed_queue_bytes,
                telemetry.clone(),
                gen_stop_rx.clone(),
            )
            .await;

            // Tear down this generation cleanly before either exiting or reconnecting
            let _ = gen_stop_tx.send_replace(true);
            cancel_bridge.abort();
            let _ = dec_handle.await;
            drop(_keep_shell_alive);

            if lifecycle.is_cancelled() {
                android_input.mark_disconnected();
                info!("Android session {session_id} shut down cleanly");
                break;
            }

            android_input.mark_disconnected();
            telemetry.set_state(SessionState::Recovering);
            telemetry.set_backends("Reconnecting Android...", "Android scrcpy v3.2 Control");
            if let Err(e) = demux_res {
                warn!("Android stream interrupted ({session_id}): {e}; entering auto-reconnect");
                telemetry.record_error(format!("Mất kết nối Android ({e}) — đang tự kết nối lại"));
            }
        }
    });
}

pub(crate) fn build_launch_opts(
    config: &IdockConfig,
    budget: &SessionBudgetAllocation,
) -> ScrcpyLaunchOptions {
    let codec = if config.android_prefer_hevc {
        ScrcpyVideoCodecArg::H265
    } else {
        ScrcpyVideoCodecArg::H264
    };
    let bitrate_mbps = config
        .android_bitrate_mbps
        .min(budget.android_bitrate_mbps)
        .max(2);
    let target_fps = config.target_fps.min(budget.target_fps).clamp(15, 60);
    ScrcpyLaunchOptions {
        scid: generate_session_scid(),
        codec,
        max_fps: target_fps,
        bitrate_bps: bitrate_mbps * 1_000_000,
        max_size: config.android_max_size,
        enable_audio: config.android_enable_audio && config.enable_audio,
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
}
