//! Android mirror & control session orchestrator (USB & Wi-Fi) with:
//! - Verified pinned `scrcpy-server v3.2` deployment
//! - Direct `localabstract:scrcpy_{scid:08x}` sockets (zero TCP port collision across N devices)
//! - Bounded compressed video queue with byte + frame backpressure
//! - Shared WMF D3D11VA hardware H.264/HEVC decoding (`WmfAnnexBVideoSource`)
//! - Independent per-session lifecycle, cancellation, and cleanup on drop.

use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use crate::input::AndroidScrcpyInputBackend;
use crate::scrcpy_proto::{
    read_device_message, read_stream_packet, read_video_handshake, DeviceMessage, VIDEO_CODEC_H265,
};
use crate::server_deploy::{
    build_scrcpy_launch_cmd, deploy_scrcpy_server_if_needed, generate_session_scid,
    load_verified_scrcpy_server, scrcpy_socket_name, ScrcpyLaunchOptions, ScrcpyVideoCodecArg,
};
use idock_core::{
    ClipboardLoopGuard, CompressedAccessUnit, DevicePlatform, IdockConfig, IdockError,
    InputBackend, LiveAudioController, PhysicalDeviceId, Result, ScreenSize,
    SessionBudgetAllocation, SessionId, SessionLifecycle, SessionState, TelemetryTracker,
    VideoFrame, VideoSource,
};
use idock_video::{AnnexBVideoConfig, WmfAnnexBVideoSource, WmfCodec};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tracing::{debug, info, warn};

/// Active Android mirror session ready to plug straight into `PhoneWindow` / `ControlHubApp`.
pub struct AndroidMirrorSession {
    pub session_id: SessionId,
    pub lifecycle: SessionLifecycle,
    pub transport_serial: String,
    pub device_name: String,
    pub screen_size: ScreenSize,
    pub frame_rx: watch::Receiver<Option<VideoFrame>>,
    pub shutdown_tx: watch::Sender<bool>,
    pub input: Arc<dyn InputBackend>,
    pub android_input: Arc<AndroidScrcpyInputBackend>,
    pub telemetry: TelemetryTracker,
    pub audio_ctrl: Option<LiveAudioController>,
}

/// Low-level established scrcpy-server socket bundle (reused by Phase 3 auto-reconnect and Phase 4 audio).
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
    // Server takes ~80-350ms to bind its LocalServerSocket after app_process starts.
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
/// and enforcing strict byte + frame backpressure so a stalled decoder never grows RAM.
pub(crate) async fn run_video_demux_loop(
    mut video_stream: TcpStream,
    au_tx: mpsc::Sender<CompressedAccessUnit>,
    queued_bytes: Arc<AtomicUsize>,
    max_queued_bytes: usize,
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
            Err(mpsc::error::TrySendError::Full(_)) => {
                telemetry.record_compressed_drop();
                discontinuity_pending = true;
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

/// Starts a full Android USB or Wi-Fi mirror + control session.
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
    let codec_arg = if config.android_prefer_hevc {
        ScrcpyVideoCodecArg::H265
    } else {
        ScrcpyVideoCodecArg::H264
    };
    let bitrate_mbps = config
        .android_bitrate_mbps
        .min(budget.android_bitrate_mbps)
        .max(2);
    let target_fps = config.target_fps.min(budget.target_fps).clamp(15, 60);
    let launch_opts = ScrcpyLaunchOptions {
        scid: generate_session_scid(),
        codec: codec_arg,
        max_fps: target_fps,
        bitrate_bps: bitrate_mbps * 1_000_000,
        max_size: config.android_max_size,
        enable_audio: false, // Phase 4 enables RAW PCM 48kHz audio socket
        turn_screen_off: config.android_turn_screen_off,
    };

    let established =
        connect_scrcpy_sockets(&adb, transport_serial, &server_bytes, &launch_opts).await?;

    let phys = PhysicalDeviceId::new(DevicePlatform::Android, physical_serial);
    let lifecycle = SessionLifecycle::new(phys, DevicePlatform::Android);
    let session_id = lifecycle.session_id;
    let shutdown_tx = lifecycle.cancellation().sender();
    let shutdown_rx = lifecycle.subscribe_cancel();

    let wmf_codec = if established.codec_id == VIDEO_CODEC_H265 {
        WmfCodec::Hevc
    } else {
        WmfCodec::H264
    };
    let backend_label = match (is_wifi, wmf_codec) {
        (false, WmfCodec::H264) => "Android USB H.264 (WMF NV12)",
        (false, WmfCodec::Hevc) => "Android USB HEVC (WMF NV12)",
        (true, WmfCodec::H264) => "Android Wi-Fi H.264 (WMF NV12)",
        (true, WmfCodec::Hevc) => "Android Wi-Fi HEVC (WMF NV12)",
    };

    telemetry.set_requested_fps(target_fps);
    telemetry.set_negotiated_fps(Some(target_fps), None);
    telemetry.set_backends(backend_label, "Android scrcpy v3.2 Control");
    telemetry.set_state(SessionState::Streaming);

    let (ctrl_tx, ctrl_rx) = mpsc::channel::<Vec<u8>>(budget.input_queue_soft_cap.clamp(64, 512));
    let last_device_clipboard = Arc::new(Mutex::new(String::new()));
    let android_input = Arc::new(AndroidScrcpyInputBackend::new(
        session_id,
        established.screen_size,
        ctrl_tx,
        Arc::clone(&last_device_clipboard),
        clipboard_guard.clone(),
    ));

    spawn_control_io_tasks(
        established.control_stream,
        ctrl_rx,
        session_id,
        last_device_clipboard,
        clipboard_guard,
        shutdown_rx.clone(),
    );

    if config.android_turn_screen_off {
        let _ = android_input.set_display_power(false).await;
    }

    let (frame_tx, frame_rx) = watch::channel(None);
    let (au_tx, au_rx) =
        mpsc::channel::<CompressedAccessUnit>(budget.compressed_queue_frames.clamp(3, 12));
    let queued_bytes = Arc::new(AtomicUsize::new(0));
    let seq_counter = Arc::new(AtomicU64::new(0));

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
        .with_seq_counter(seq_counter)
        .with_session_epoch(lifecycle.generation().as_u64()),
    );

    let dec_shutdown = shutdown_rx.clone();
    tokio::spawn(async move {
        if let Err(e) = decoder_src.run(frame_tx, dec_shutdown).await {
            warn!("Android WMF video decoder exited ({session_id}): {e}");
        }
    });

    let demux_tel = telemetry.clone();
    let demux_shutdown = shutdown_rx.clone();
    let max_bytes = budget.compressed_queue_bytes;
    let shell_guard = established._server_shell;
    tokio::spawn(async move {
        let _keep_shell_alive = shell_guard;
        if let Err(e) = run_video_demux_loop(
            established.video_stream,
            au_tx,
            queued_bytes,
            max_bytes,
            demux_tel.clone(),
            demux_shutdown,
        )
        .await
        {
            warn!("Android video demux ended ({session_id}): {e}");
            demux_tel.record_error(e.to_string());
        }
    });

    info!(
        "Android session {} started on {} ({}x{}, {:?}, {} Mbps, {} FPS)",
        session_id,
        transport_serial,
        established.screen_size.width,
        established.screen_size.height,
        wmf_codec,
        bitrate_mbps,
        target_fps
    );

    let input: Arc<dyn InputBackend> = android_input.clone();
    Ok(AndroidMirrorSession {
        session_id,
        lifecycle,
        transport_serial: transport_serial.to_string(),
        device_name: established.device_name,
        screen_size: established.screen_size,
        frame_rx,
        shutdown_tx,
        input,
        android_input,
        telemetry,
        audio_ctrl: None,
    })
}
