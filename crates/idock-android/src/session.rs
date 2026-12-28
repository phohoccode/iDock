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
    read_device_message, read_stream_packet, read_video_handshake, DeviceMessage,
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
use tokio::io::AsyncWriteExt;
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
    debug!("Launching scrcpy-server v3.2 on {serial}: {launch_cmd}");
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
        Some(adb.connect_localabstract(serial, &sock_name).await?)
    } else {
        None
    };
    let control_stream = adb.connect_localabstract(serial, &sock_name).await?;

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
/// compressed AU channel while merging `PACKET_FLAG_CONFIG` (SPS/PPS/VPS) ahead of keyframes
/// and enforcing strict IDR/reference-frame-safe byte + frame backpressure so a stalled decoder
/// never corrupts DPB reference frames or grows RAM.
pub(crate) async fn run_video_demux_loop(
    mut video_stream: TcpStream,
    au_tx: mpsc::Sender<CompressedAccessUnit>,
    queued_bytes: Arc<AtomicUsize>,
    max_queued_bytes_live: Arc<AtomicUsize>,
    telemetry: TelemetryTracker,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<()> {
    let mut latest_config: Option<Vec<u8>> = None;
    let mut discontinuity_pending = false;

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
            res = read_stream_packet(&mut video_stream) => res?,
        };

        if pkt.is_config {
            latest_config = Some(pkt.payload);
            continue;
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

        match au_tx.try_send(au) {
            Ok(()) => {
                queued_bytes.fetch_add(au_len, Ordering::AcqRel);
                discontinuity_pending = false;
            }
            Err(mpsc::error::TrySendError::Full(au_back)) => {
                if pkt.is_keyframe {
                    // Briefly await 1 slot for an IDR recovery frame so 90/120 FPS bursts don't
                    // needlessly discard the keyframe needed to clear a discontinuity.
                    match tokio::time::timeout(Duration::from_millis(20), au_tx.send(au_back)).await
                    {
                        Ok(Ok(())) => {
                            queued_bytes.fetch_add(au_len, Ordering::AcqRel);
                            discontinuity_pending = false;
                        }
                        Ok(Err(_)) => return Ok(()),
                        Err(_) => {
                            telemetry.record_compressed_drop();
                            discontinuity_pending = true;
                        }
                    }
                } else {
                    telemetry.record_compressed_drop();
                    discontinuity_pending = true;
                }
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                return Ok(());
            }
        }
    }
}

/// Spawns control writer + device message reader tasks for one established control socket.
pub(crate) fn spawn_control_io_tasks(
    control_stream: TcpStream,
    mut ctrl_rx: mpsc::Receiver<Vec<u8>>,
    session_id: SessionId,
    last_device_clipboard: Arc<Mutex<String>>,
    clipboard_guard: Option<ClipboardLoopGuard>,
    shutdown_rx: watch::Receiver<bool>,
) {
    let (mut reader, mut writer) = control_stream.into_split();
    let mut write_shutdown = shutdown_rx.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                res = write_shutdown.changed() => {
                    if res.is_err() || *write_shutdown.borrow() {
                        break;
                    }
                }
                maybe = ctrl_rx.recv() => {
                    let Some(pkt) = maybe else { break };
                    if let Err(e) = writer.write_all(&pkt).await {
                        debug!("Android control writer closed ({session_id}): {e}");
                        break;
                    }
                }
            }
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
                                    *slot = text;
                                }
                            }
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
    let launch_opts = build_launch_opts_from_resolved(config, &resolved);

    let established =
        connect_scrcpy_sockets(&adb, transport_serial, &server_bytes, &launch_opts).await?;

    let phys = PhysicalDeviceId::new(DevicePlatform::Android, physical_serial);
    let lifecycle = SessionLifecycle::new(phys, DevicePlatform::Android);
    let session_id = lifecycle.session_id;
    let shutdown_tx = lifecycle.cancellation().sender();
    let (budget_tx, budget_rx) = watch::channel(budget);

    let device_name = established.device_name.clone();
    let screen_size = established.screen_size;

    let (init_ctrl_tx, _init_ctrl_rx) = mpsc::channel::<Vec<u8>>(1);
    let last_device_clipboard = Arc::new(Mutex::new(String::new()));
    let android_input = Arc::new(AndroidScrcpyInputBackend::new(
        session_id,
        screen_size,
        init_ctrl_tx,
        Arc::clone(&last_device_clipboard),
        clipboard_guard.clone(),
    ));

    let (frame_tx, frame_rx) = watch::channel(None);
    let retry_notify = Arc::new(Notify::new());
    let audio_ctrl = if launch_opts.enable_audio {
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
        server_bytes,
        established,
        Arc::clone(&android_input),
        last_device_clipboard,
        clipboard_guard,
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
    })
}
