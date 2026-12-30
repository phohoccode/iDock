//! Android mirror & control session orchestrator (USB & Wi-Fi) with:
//! - Verified pinned `scrcpy-server v3.2` deployment
//! - Direct `localabstract:scrcpy_{scid:08x}` sockets (zero TCP port collision across N devices)
//! - Bounded compressed video queue with byte + frame backpressure
//! - Shared WMF D3D11VA hardware H.264/HEVC decoding (`WmfAnnexBVideoSource`)
//! - Generation-guarded automatic reconnect supervisor and clean per-session teardown.

use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use crate::auto_fps::resolve_android_stream_params;
use crate::device::{query_android_display_modes, AndroidDisplayModes};
use crate::input::AndroidScrcpyInputBackend;
use crate::reconnect::{build_launch_opts_from_resolved, spawn_android_reconnect_supervisor};
use crate::scrcpy_proto::{
    read_device_message, read_stream_packet, read_video_handshake, DeviceMessage, ACTION_MOVE,
    CTRL_TYPE_INJECT_TOUCH_EVENT,
};
use crate::server_deploy::{
    build_scrcpy_launch_cmd, deploy_scrcpy_server_if_needed, load_verified_scrcpy_server,
    scrcpy_socket_name, ScrcpyLaunchOptions,
};
use idock_core::{
    ClipboardLoopGuard, CompressedAccessUnit, DevicePlatform, IdockConfig, IdockError,
    InputBackend, LiveAudioController, PhysicalDeviceId, Result, ScreenSize,
    SessionBudgetAllocation, SessionId, SessionLifecycle, TelemetryTracker, VideoFrame,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch, Notify};
use tracing::{debug, info};

/// Active Android mirror session ready to plug straight into `PhoneWindow` / `ControlHubApp`.
pub struct AndroidMirrorSession {
    pub session_id: SessionId,
    pub lifecycle: SessionLifecycle,
    pub transport_serial: String,
    pub device_name: String,
    pub screen_size: ScreenSize,
    pub display_modes: AndroidDisplayModes,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub budget_tx: watch::Sender<SessionBudgetAllocation>,
    pub input: Arc<dyn InputBackend>,
    pub android_input: Arc<AndroidScrcpyInputBackend>,
    pub telemetry: TelemetryTracker,
    pub audio_ctrl: Option<LiveAudioController>,
    pub retry_notify: Arc<Notify>,
    pub audio_fallback_notice: Option<String>,
}

/// Low-level established scrcpy-server socket bundle (reused by auto-reconnect and audio).
pub(crate) struct EstablishedScrcpySockets {
    pub(crate) _server_shell: TcpStream,
    pub(crate) video_stream: TcpStream,
    pub(crate) audio_stream: Option<TcpStream>,
    pub(crate) control_stream: TcpStream,
    pub(crate) device_name: String,
    pub(crate) codec_id: u32,
    pub(crate) screen_size: ScreenSize,
}

/// Connects to an Android device over ADB, deploys verified `scrcpy-server v3.2`, opens the
/// video + optional audio + control sockets, and completes the initial handshake.
pub(crate) async fn connect_scrcpy_sockets(
    adb: &AdbClient,
    serial: &str,
    server_bytes: &[u8],
    launch_opts: &ScrcpyLaunchOptions,
) -> Result<EstablishedScrcpySockets> {
    deploy_scrcpy_server_if_needed(adb, serial, server_bytes).await?;
    let launch_cmd = build_scrcpy_launch_cmd(launch_opts);
    debug!("Launching scrcpy-server v3.3.4 on {serial}: {launch_cmd}");
    let server_shell = adb.spawn_shell(serial, &launch_cmd).await?;

    let sock_name = scrcpy_socket_name(launch_opts.scid);
    let deadline = Instant::now() + Duration::from_secs(6);
    let mut video_stream = loop {
        match adb.connect_localabstract(serial, &sock_name).await {
            Ok(s) => break s,
            Err(e) => {
                if Instant::now() >= deadline {
                    return Err(IdockError::Other(format!(
                        "Timed out waiting for scrcpy-server socket '{sock_name}' on {serial}: {e}"
                    )));
                }
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
        }
    };

    // With tunnel_forward=true, DesktopConnection accepts sockets strictly in order:
    // 1. video (receives dummy byte immediately) -> 2. audio (if audio=true) -> 3. control
    let audio_stream = if launch_opts.enable_audio {
        let s = adb.connect_localabstract(serial, &sock_name).await?;
        let _ = s.set_nodelay(true);
        Some(s)
    } else {
        None
    };
    let control_stream = adb.connect_localabstract(serial, &sock_name).await?;
    let _ = video_stream.set_nodelay(true);
    let _ = control_stream.set_nodelay(true);

    let hs = tokio::time::timeout(
        Duration::from_secs(6),
        read_video_handshake(&mut video_stream, true),
    )
    .await
    .map_err(|_| IdockError::Video("Timed out waiting for scrcpy video handshake".into()))??;

    Ok(EstablishedScrcpySockets {
        _server_shell: server_shell,
        video_stream,
        audio_stream,
        control_stream,
        device_name: hs.device_name,
        codec_id: hs.codec_id,
        screen_size: ScreenSize::new(hs.width, hs.height),
    })
}

/// Pumps framed `scrcpy-server v3.2` video packets from `video_stream` into a bounded WMF
/// compressed AU channel while:
/// - Reading through a 64 KiB `BufReader` to cut per-packet TCP read syscalls in half.
/// - Merging `PACKET_FLAG_CONFIG` (SPS/PPS/VPS) ahead of every IDR keyframe.
/// - Using bounded backpressure (`60ms` soft wait) instead of aggressive `try_send` drops on
///   lossless TCP so momentary 10–15ms decode jitter never artificially corrupts a GOP.
/// - Enforcing strict IDR/reference-frame-safe shedding if the decoder genuinely stalls (> 60ms)
///   or exceeds the live byte ceiling, logging actual measured IDR cadence & recovery time.
pub(crate) async fn run_video_demux_loop(
    video_stream: TcpStream,
    au_tx: mpsc::Sender<CompressedAccessUnit>,
    queued_bytes: Arc<AtomicUsize>,
    max_queued_bytes_live: Arc<AtomicUsize>,
    telemetry: TelemetryTracker,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<()> {
    let mut reader = BufReader::with_capacity(64 * 1024, video_stream);
    let mut latest_config: Option<Vec<u8>> = None;
    let mut discontinuity_pending = false;
    let mut discontinuity_started_at: Option<Instant> = None;
    let mut last_idr_at: Option<Instant> = None;
    let mut idr_count: u64 = 0;

    loop {
        if *shutdown_rx.borrow() {
            return Ok(());
        }
        let pkt = tokio::select! {
            res = shutdown_rx.changed() => {
                if res.is_err() || *shutdown_rx.borrow() {
                    return Ok(());
                }
                continue;
            }
            res = read_stream_packet(&mut reader) => res?,
        };

        if pkt.is_config {
            latest_config = Some(pkt.payload);
            continue;
        }

        if pkt.is_keyframe {
            let now = Instant::now();
            idr_count = idr_count.saturating_add(1);
            if let Some(prev_idr) = last_idr_at {
                let idr_dt_ms = now.saturating_duration_since(prev_idr).as_secs_f32() * 1000.0;
                if idr_count <= 5 || idr_count.is_multiple_of(15) {
                    info!(
                        "Android IDR #{} observed (actual_idr_interval={:.0}ms, size={}B)",
                        idr_count,
                        idr_dt_ms,
                        pkt.payload.len()
                    );
                }
            }
            last_idr_at = Some(now);
        }

        // Codec-safe reference-frame guard: after any dropped P-frame, drop subsequent P-frames
        // right at demux until the next self-contained IDR keyframe arrives so broken inter-frame
        // references never consume channel slots or corrupt the WMF H.264/H.265 DPB.
        if discontinuity_pending && !pkt.is_keyframe {
            telemetry.record_compressed_drop();
            continue;
        }

        let (au_data, has_param_sets) = if pkt.is_keyframe {
            if let Some(ref cfg) = latest_config {
                let mut merged = Vec::with_capacity(cfg.len() + pkt.payload.len());
                merged.extend_from_slice(cfg);
                merged.extend_from_slice(&pkt.payload);
                (merged, true)
            } else {
                (pkt.payload, false)
            }
        } else {
            (pkt.payload, false)
        };

        let au_len = au_data.len();
        let max_queued_bytes = max_queued_bytes_live
            .load(Ordering::Relaxed)
            .max(512 * 1024);
        let cur_bytes = queued_bytes.load(Ordering::Acquire);
        if cur_bytes.saturating_add(au_len) > max_queued_bytes && !pkt.is_keyframe {
            telemetry.record_compressed_drop();
            if !discontinuity_pending {
                discontinuity_started_at = Some(Instant::now());
            }
            discontinuity_pending = true;
            continue;
        }

        let au = CompressedAccessUnit {
            data: au_data,
            rtp_timestamp: Some((pkt.pts_us & 0xFFFF_FFFF) as u32),
            ntp_media_time_us: None,
            ingress_at: Instant::now(),
            is_keyframe: pkt.is_keyframe,
            has_param_sets,
            discontinuity: discontinuity_pending,
        };

        // Bounded backpressure on lossless TCP: wait up to 60ms (80ms for IDR) for a decoder slot
        // instead of immediately corrupting the GOP on transient 10-15ms decode jitter.
        let send_timeout = if pkt.is_keyframe {
            Duration::from_millis(80)
        } else {
            Duration::from_millis(60)
        };
        let send_res = tokio::select! {
            res = shutdown_rx.changed() => {
                if res.is_err() || *shutdown_rx.borrow() {
                    return Ok(());
                }
                continue;
            }
            res = tokio::time::timeout(send_timeout, au_tx.send(au)) => res,
        };

        match send_res {
            Ok(Ok(())) => {
                queued_bytes.fetch_add(au_len, Ordering::AcqRel);
                if discontinuity_pending {
                    if let Some(started) = discontinuity_started_at.take() {
                        info!(
                            "Android IDR discontinuity recovered in {:.1}ms",
                            started.elapsed().as_secs_f32() * 1000.0
                        );
                    }
                    discontinuity_pending = false;
                }
            }
            Ok(Err(_)) => {
                return Ok(());
            }
            Err(_) => {
                telemetry.record_compressed_drop();
                if !discontinuity_pending {
                    discontinuity_started_at = Some(Instant::now());
                }
                discontinuity_pending = true;
            }
        }
    }
}

const MAX_CONTROL_BATCH_PACKETS: usize = 32;
const SCRCPY_TOUCH_PACKET_LEN: usize = 32;

/// Coalesces consecutive `CTRL_TYPE_INJECT_TOUCH_EVENT(ACTION_MOVE)` packets sharing the EXACT
/// same `pointer_id` AND screen dimensions (rotation epoch) inside an already-queued batch, while
/// strictly preserving every `ACTION_DOWN`, `ACTION_UP`, `ACTION_CANCEL`, multi-touch pointer,
/// rotation boundary, scroll, keyboard, and clipboard packet in exact FIFO order.
pub(crate) fn coalesce_control_batch(packets: &[Vec<u8>]) -> (Vec<u8>, bool) {
    let mut kept: Vec<&[u8]> = Vec::with_capacity(packets.len());
    let mut has_move = false;

    for pkt in packets {
        let is_touch_move = pkt.len() == SCRCPY_TOUCH_PACKET_LEN
            && pkt[0] == CTRL_TYPE_INJECT_TOUCH_EVENT
            && pkt[1] == ACTION_MOVE;
        if is_touch_move {
            has_move = true;
            if let Some(prev) = kept.last_mut() {
                let prev_is_same_move = prev.len() == SCRCPY_TOUCH_PACKET_LEN
                    && prev[0] == CTRL_TYPE_INJECT_TOUCH_EVENT
                    && prev[1] == ACTION_MOVE
                    // Same pointer_id (8 bytes) AND same screen width/height (4 bytes = rotation epoch)
                    && prev[2..10] == pkt[2..10]
                    && prev[18..22] == pkt[18..22];
                if prev_is_same_move {
                    *prev = pkt.as_slice();
                    continue;
                }
            }
        }
        kept.push(pkt.as_slice());
    }

    let total_bytes: usize = kept.iter().map(|s| s.len()).sum();
    let mut out = Vec::with_capacity(total_bytes);
    for s in kept {
        out.extend_from_slice(s);
    }
    (out, has_move)
}

/// Spawns zero-wait batched control writer + device message reader tasks for one control socket.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_control_io_tasks(
    control_stream: TcpStream,
    mut ctrl_rx: mpsc::Receiver<Vec<u8>>,
    session_id: SessionId,
    last_device_clipboard: Arc<Mutex<String>>,
    clipboard_notify: Arc<Notify>,
    clipboard_guard: Option<ClipboardLoopGuard>,
    on_device_clipboard: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    telemetry: TelemetryTracker,
    shutdown_rx: watch::Receiver<bool>,
) {
    let (mut reader, mut writer) = control_stream.into_split();
    let mut write_shutdown = shutdown_rx.clone();
    tokio::spawn(async move {
        let mut batch: Vec<Vec<u8>> = Vec::with_capacity(MAX_CONTROL_BATCH_PACKETS);
        loop {
            batch.clear();
            let first = tokio::select! {
                res = write_shutdown.changed() => {
                    if res.is_err() || *write_shutdown.borrow() {
                        break;
                    }
                    continue;
                }
                maybe = ctrl_rx.recv() => {
                    match maybe {
                        Some(pkt) => pkt,
                        None => break,
                    }
                }
            };
            batch.push(first);
            // Zero-wait drain: coalesce any already-queued packets without adding artificial delay.
            while batch.len() < MAX_CONTROL_BATCH_PACKETS {
                match ctrl_rx.try_recv() {
                    Ok(next) => batch.push(next),
                    Err(_) => break,
                }
            }
            let (wire_bytes, has_move) = coalesce_control_batch(&batch);
            let t0 = Instant::now();
            if let Err(e) = writer.write_all(&wire_bytes).await {
                debug!("Android control writer closed ({session_id}): {e}");
                break;
            }
            telemetry.record_hid_send(t0.elapsed().as_secs_f32() * 1000.0, has_move);
        }
    });

    let mut read_shutdown = shutdown_rx;
    tokio::spawn(async move {
        loop {
            tokio::select! {
                res = read_shutdown.changed() => {
                    if res.is_err() || *read_shutdown.borrow() {
                        break;
                    }
                }
                res = read_device_message(&mut reader) => {
                    match res {
                        Ok(DeviceMessage::Clipboard(text)) => {
                            let accepted = clipboard_guard
                                .as_ref()
                                .map(|g| g.accept_device_to_host(session_id, &text))
                                .unwrap_or(true);
                            if accepted {
                                if let Ok(mut slot) = last_device_clipboard.lock() {
                                    *slot = text.clone();
                                }
                                if let Some(ref cb) = on_device_clipboard {
                                    cb(&text);
                                }
                            }
                            clipboard_notify.notify_waiters();
                        }
                        Ok(DeviceMessage::AckClipboard(_)) | Ok(DeviceMessage::UhidOutput { .. }) => {}
                        Err(_) => break,
                    }
                }
            }
        }
    });
}

/// Starts a full Android USB or Wi-Fi mirror + control session with automatic reconnect supervision.
#[allow(clippy::too_many_arguments)]
pub async fn start_android_mirror_session(
    transport_serial: &str,
    physical_serial: &str,
    is_wifi: bool,
    config: &IdockConfig,
    budget: SessionBudgetAllocation,
    clipboard_guard: Option<ClipboardLoopGuard>,
    telemetry: TelemetryTracker,
) -> Result<AndroidMirrorSession> {
    start_android_mirror_session_with_clipboard_sink(
        transport_serial,
        physical_serial,
        is_wifi,
        config,
        budget,
        clipboard_guard,
        None,
        telemetry,
    )
    .await
}

/// Starts a full Android mirror + control session with an optional host clipboard callback
/// (invoked only when `ClipboardLoopGuard` accepts a genuine Android -> Host clipboard update).
#[allow(clippy::too_many_arguments)]
pub async fn start_android_mirror_session_with_clipboard_sink(
    transport_serial: &str,
    physical_serial: &str,
    is_wifi: bool,
    config: &IdockConfig,
    budget: SessionBudgetAllocation,
    clipboard_guard: Option<ClipboardLoopGuard>,
    on_device_clipboard: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    telemetry: TelemetryTracker,
) -> Result<AndroidMirrorSession> {
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    if !adb.ensure_server_if_installed().await? {
        return Err(IdockError::Other(
            "Không tìm thấy ADB (Android Platform Tools). Cài ADB hoặc chạy `idock doctor --fix`."
                .into(),
        ));
    }

    let (_server_path, server_bytes) = load_verified_scrcpy_server()?;
    let server_bytes = Arc::new(server_bytes);
    let display_modes = query_android_display_modes(&adb, transport_serial).await;
    let resolved = resolve_android_stream_params(
        config,
        &budget,
        display_modes,
        is_wifi,
        None,
        telemetry.snapshot().monitor_refresh_hz,
    );
    let mut use_low_latency_codec_opts = true;
    let mut audio_enabled_for_session = config.android_enable_audio && config.enable_audio;
    let mut audio_fallback_notice: Option<String> = None;
    let launch_opts = build_launch_opts_from_resolved(
        config,
        &resolved,
        display_modes,
        is_wifi,
        use_low_latency_codec_opts,
        audio_enabled_for_session,
    );

    let established = match connect_scrcpy_sockets(
        &adb,
        transport_serial,
        &server_bytes,
        &launch_opts,
    )
    .await
    {
        Ok(est) => est,
        Err(first_err) => {
            tracing::warn!(
                "scrcpy launch with low-latency codec opts failed on {transport_serial} ({first_err}); retrying with baseline codec options"
            );
            use_low_latency_codec_opts = false;
            let fallback_opts = build_launch_opts_from_resolved(
                config,
                &resolved,
                display_modes,
                is_wifi,
                false,
                audio_enabled_for_session,
            );
            match connect_scrcpy_sockets(&adb, transport_serial, &server_bytes, &fallback_opts)
                .await
            {
                Ok(est) => est,
                Err(second_err) if audio_enabled_for_session => {
                    tracing::warn!(
                        "scrcpy launch with audio=true still failed on {transport_serial} ({second_err}); retrying with audio=false fallback"
                    );
                    audio_enabled_for_session = false;
                    let no_audio_opts = build_launch_opts_from_resolved(
                        config,
                        &resolved,
                        display_modes,
                        is_wifi,
                        false,
                        false,
                    );
                    let est = connect_scrcpy_sockets(
                        &adb,
                        transport_serial,
                        &server_bytes,
                        &no_audio_opts,
                    )
                    .await?;
                    audio_fallback_notice = Some(
                        config
                            .language
                            .resolve()
                            .pick(
                                "Thiết bị Android không hỗ trợ thu âm thanh — đang chiếu hình ảnh (không âm thanh).",
                                "Android device blocked audio capture — mirroring video without audio.",
                            )
                            .to_string(),
                    );
                    est
                }
                Err(second_err) => return Err(second_err),
            }
        }
    };

    let phys = PhysicalDeviceId::new(DevicePlatform::Android, physical_serial);
    let lifecycle = SessionLifecycle::new(phys, DevicePlatform::Android);
    let session_id = lifecycle.session_id;
    let shutdown_tx = lifecycle.cancellation().sender();
    let (budget_tx, budget_rx) = watch::channel(budget);

    let device_name = established.device_name.clone();
    let screen_size = established.screen_size;

    let (init_ctrl_tx, _init_ctrl_rx) = mpsc::channel::<Vec<u8>>(1);
    let last_device_clipboard = Arc::new(Mutex::new(String::new()));
    let clipboard_notify = Arc::new(Notify::new());
    let android_input = Arc::new(AndroidScrcpyInputBackend::new_with_notify(
        session_id,
        screen_size,
        init_ctrl_tx,
        Arc::clone(&last_device_clipboard),
        Arc::clone(&clipboard_notify),
        clipboard_guard.clone(),
    ));

    let (frame_tx, frame_rx) = watch::channel(None);
    let retry_notify = Arc::new(Notify::new());
    let audio_ctrl = if audio_enabled_for_session {
        Some(LiveAudioController::from_config(config))
    } else {
        None
    };

    spawn_android_reconnect_supervisor(
        lifecycle.clone(),
        transport_serial.to_string(),
        physical_serial.to_string(),
        is_wifi,
        config.clone(),
        budget_rx,
        display_modes,
        resolved.clone(),
        use_low_latency_codec_opts,
        audio_enabled_for_session,
        server_bytes,
        established,
        Arc::clone(&android_input),
        last_device_clipboard,
        clipboard_notify,
        clipboard_guard,
        on_device_clipboard,
        audio_ctrl.clone(),
        frame_tx,
        Arc::clone(&retry_notify),
        telemetry.clone(),
    );

    info!(
        "Android session {} supervised on {} ({}x{}, wifi={}, req={}fps cfg={}fps cap={}fps br={}Mbps, panel={:?}Hz active={:?}Hz)",
        session_id,
        transport_serial,
        screen_size.width,
        screen_size.height,
        is_wifi,
        resolved.requested_fps,
        resolved.configured_fps,
        resolved.effective_fps_cap,
        resolved.bitrate_mbps,
        display_modes.max_refresh_hz,
        display_modes.active_refresh_hz
    );

    let input: Arc<dyn InputBackend> = android_input.clone();
    Ok(AndroidMirrorSession {
        session_id,
        lifecycle,
        transport_serial: transport_serial.to_string(),
        device_name,
        screen_size,
        display_modes,
        frame_rx,
        shutdown_tx,
        budget_tx,
        input,
        android_input,
        telemetry,
        audio_ctrl,
        retry_notify,
        audio_fallback_notice,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scrcpy_proto::{
        encode_inject_keycode, encode_inject_touch_event, ACTION_DOWN, ACTION_UP, AKEYCODE_BACK,
    };

    #[test]
    fn coalesce_control_batch_merges_same_pointer_moves_and_preserves_edges_pinch_and_rotation() {
        let down =
            encode_inject_touch_event(ACTION_DOWN, 1, 100, 200, 1080, 2400, 1.0, 0, 0).to_vec();
        let mv1 =
            encode_inject_touch_event(ACTION_MOVE, 1, 120, 220, 1080, 2400, 1.0, 0, 0).to_vec();
        let mv2 =
            encode_inject_touch_event(ACTION_MOVE, 1, 140, 240, 1080, 2400, 1.0, 0, 0).to_vec();
        let mv3 =
            encode_inject_touch_event(ACTION_MOVE, 1, 160, 260, 1080, 2400, 1.0, 0, 0).to_vec();
        // Rotation boundary (landscape 2400x1080) MUST NOT coalesce with portrait move
        let mv_rot =
            encode_inject_touch_event(ACTION_MOVE, 1, 500, 400, 2400, 1080, 1.0, 0, 0).to_vec();
        // Second finger (pinch pointer_id=102) MUST NOT coalesce with pointer_id=1
        let mv_p2 =
            encode_inject_touch_event(ACTION_MOVE, 102, 700, 400, 2400, 1080, 1.0, 0, 0).to_vec();
        let up = encode_inject_touch_event(ACTION_UP, 1, 500, 400, 2400, 1080, 0.0, 0, 0).to_vec();
        let key = encode_inject_keycode(ACTION_DOWN, AKEYCODE_BACK, 0, 0).to_vec();

        let (wire, has_move) = coalesce_control_batch(&[
            down.clone(),
            mv1,
            mv2,
            mv3.clone(),
            mv_rot.clone(),
            mv_p2.clone(),
            up.clone(),
            key.clone(),
        ]);
        assert!(has_move);
        // Expected kept: down (32) + mv3 (32) + mv_rot (32) + mv_p2 (32) + up (32) + key (14) = 174 bytes
        assert_eq!(wire.len(), 32 * 5 + 14);
        assert_eq!(&wire[0..32], down.as_slice());
        assert_eq!(&wire[32..64], mv3.as_slice());
        assert_eq!(&wire[64..96], mv_rot.as_slice());
        assert_eq!(&wire[96..128], mv_p2.as_slice());
        assert_eq!(&wire[128..160], up.as_slice());
        assert_eq!(&wire[160..174], key.as_slice());
    }
}
