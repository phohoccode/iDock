use crate::session_recovery::{
    classify_pump_error, select_matching_usb_device, PumpExit, SessionFault,
};
use idock_core::{
    AdaptiveTickInput, AvSyncTracker, ConnectionType, FreezeSignals, LiveAudioController,
    RollingPressureSignals, StreamingProfile, TelemetryTracker, VideoFrame, VideoSource,
    WorkloadSignals,
};
use idock_ios::{
    list_saved_wireless_meta, probe_cached_wireless_endpoint, wake_ios_remote_pairing_over_usb,
    CoreDeviceMirrorSession, UsbmuxdClient,
};
use idock_video::{
    spawn_coredevice_audio_engine_for_transport, CoreDeviceAudioEngineHandle,
    CoreDeviceHevcVideoSource,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{oneshot, watch};
use tracing::warn;

#[derive(Debug, Clone)]
pub enum ActiveTransport {
    Usb { udid: String },
    Wifi { udid: String },
}

pub(super) struct RunningPump {
    session_stop_tx: watch::Sender<bool>,
    decoder_stop_tx: watch::Sender<bool>,
    pub(super) ended_rx: oneshot::Receiver<PumpExit>,
    pub(super) ended: bool,
    pub(super) audio_handle: Option<CoreDeviceAudioEngineHandle>,
    pub(super) awaiting_keyframe: Arc<AtomicBool>,
    pub(super) force_fir: Arc<AtomicBool>,
    pub(super) force_decoder_reset: Arc<AtomicBool>,
    pub(super) prefer_software_decode: Arc<AtomicBool>,
    pub(super) is_high_bitrate_mode: bool,
}

impl RunningPump {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn(
        session: CoreDeviceMirrorSession,
        frame_tx: watch::Sender<Option<VideoFrame>>,
        seq_counter: Arc<AtomicU64>,
        audio_ctrl: LiveAudioController,
        shared_av_sync: AvSyncTracker,
        streaming_profile: StreamingProfile,
        is_wifi: bool,
        telemetry: TelemetryTracker,
        generation: u64,
    ) -> Self {
        let session_stop_tx = session.stop_tx;
        let awaiting_keyframe = Arc::clone(&session.awaiting_keyframe);
        let force_fir = Arc::clone(&session.force_fir);
        let force_decoder_reset = Arc::new(AtomicBool::new(false));
        let prefer_software_decode = Arc::new(AtomicBool::new(false));
        let is_high_bitrate_mode = matches!(session.negotiated_stream.effective_mode, 2 | 7 | 9);
        // Suppress RTP-ingress video clock updates on this session because PhoneWindow drives
        // `shared_av_sync` directly at the true GPU presentation boundary across hot-swaps.
        session.av_sync.set_present_video_clock_active(true);
        shared_av_sync.reset_for_epoch(generation);

        let (decoder_stop_tx, decoder_stop_rx) = watch::channel(false);
        let (ended_tx, ended_rx) = oneshot::channel();

        let source: Box<dyn VideoSource> = Box::new(
            CoreDeviceHevcVideoSource::new(session.hevc_rx, telemetry.clone())
                .with_queued_bytes(session.hevc_queued_bytes)
                .with_keyframe_wait_flag(session.awaiting_keyframe)
                .with_decoder_reset_flag(Arc::clone(&force_decoder_reset))
                .with_prefer_software_decode_flag(Arc::clone(&prefer_software_decode))
                .with_seq_counter(seq_counter)
                .with_session_epoch(generation),
        );
        telemetry.set_session_epoch(generation);

        // Spawn generation-scoped Production CoreDevice Native Audio Engine (Phase 3)
        // when `audio_rx` has not already been consumed by an explicit CLI `--poc-audio` hook.
        let audio_handle = session.audio_rx.map(|audio_rx| {
            spawn_coredevice_audio_engine_for_transport(
                audio_rx,
                decoder_stop_rx.clone(),
                audio_ctrl,
                shared_av_sync,
                generation,
                streaming_profile,
                is_wifi,
                telemetry.clone(),
            )
        });

        tokio::spawn(async move {
            let exit = match source.run(frame_tx, decoder_stop_rx).await {
                Ok(()) => PumpExit::Stopped,
                Err(e) => {
                    let detail = e.to_string();
                    let class = classify_pump_error(&detail);
                    warn!(
                        "CoreDevice HEVC decoder pump exited (gen={}, class={:?}): {}",
                        generation, class, detail
                    );
                    PumpExit::Fault(SessionFault {
                        class,
                        stage: "decoder_pump".to_string(),
                        generation,
                        detail,
                    })
                }
            };
            let _ = ended_tx.send(exit);
        });

        Self {
            session_stop_tx,
            decoder_stop_tx,
            ended_rx,
            ended: false,
            audio_handle,
            awaiting_keyframe,
            force_fir,
            force_decoder_reset,
            prefer_software_decode,
            is_high_bitrate_mode,
        }
    }

    pub(super) async fn stop_cleanly(self, wait_limit: Duration) {
        let _ = self.session_stop_tx.send(true);
        let _ = self.decoder_stop_tx.send(true);
        if !self.ended && !wait_limit.is_zero() {
            // Wait briefly for DisplayService stop_media_stream() & decoder teardown
            let _ = tokio::time::timeout(wait_limit, self.ended_rx).await;
        }
    }
}

/// Tracks per-second telemetry counter deltas for `AdaptiveStreamingEngine`.
#[derive(Default)]
pub(super) struct AdaptiveDeltaTracker {
    prev_c_drops: u64,
    prev_d_drops: u64,
    prev_disc: u64,
    prev_aud_underruns: u64,
    prev_ptr_events: u64,
    prev_typing_events: u64,
    prev_aud_active: u64,
    prev_ingressed: u64,
    prev_decoded: u64,
}

impl AdaptiveDeltaTracker {
    pub(super) fn sample(
        &mut self,
        telemetry: &TelemetryTracker,
        active_pump: &RunningPump,
        is_wifi_now: bool,
    ) -> AdaptiveTickInput {
        let snap = telemetry.snapshot();
        let c_drops_delta = snap.compressed_drops.saturating_sub(self.prev_c_drops);
        let d_drops_delta = snap.decoded_drops.saturating_sub(self.prev_d_drops);
        let disc_delta = snap.discontinuities.saturating_sub(self.prev_disc);
        let underruns_delta = snap.audio_underruns.saturating_sub(self.prev_aud_underruns);
        let ptr_delta = snap
            .input_pointer_events
            .saturating_sub(self.prev_ptr_events);
        let typing_delta = snap
            .input_typing_events
            .saturating_sub(self.prev_typing_events);
        let aud_active_delta = snap
            .audio_active_packets
            .saturating_sub(self.prev_aud_active);
        let ingressed_delta = snap.frames_ingressed.saturating_sub(self.prev_ingressed);
        let decoded_delta = snap.frames_decoded.saturating_sub(self.prev_decoded);

        self.prev_c_drops = snap.compressed_drops;
        self.prev_d_drops = snap.decoded_drops;
        self.prev_disc = snap.discontinuities;
        self.prev_aud_underruns = snap.audio_underruns;
        self.prev_ptr_events = snap.input_pointer_events;
        self.prev_typing_events = snap.input_typing_events;
        self.prev_aud_active = snap.audio_active_packets;
        self.prev_ingressed = snap.frames_ingressed;
        self.prev_decoded = snap.frames_decoded;

        let secs_ptr = telemetry.secs_since_last_pointer();
        let secs_type = telemetry.secs_since_last_typing();
        AdaptiveTickInput {
            pressure: RollingPressureSignals {
                decode_p95_ms: snap.decode_p95_ms,
                queue_wait_p95_ms: snap.queue_wait_p95_ms,
                frame_age_p95_ms: snap.frame_age_p95_ms,
                compressed_drops_delta: c_drops_delta,
                decoded_drops_delta: d_drops_delta,
                fps: snap.fps,
            },
            workload: WorkloadSignals {
                pointer_events_delta: ptr_delta,
                typing_events_delta: typing_delta,
                audio_active_packets_delta: aud_active_delta,
                fps: snap.fps,
                bitrate_kbps: snap.bitrate_kbps,
                is_landscape: snap.is_landscape,
                secs_since_last_typing: secs_type,
                secs_since_last_pointer: secs_ptr,
            },
            freeze: FreezeSignals {
                awaiting_keyframe: active_pump.awaiting_keyframe.load(Ordering::Acquire),
                video_rtp_frames_delta: ingressed_delta,
                decoded_frames_delta: decoded_delta,
                audio_active_packets_delta: aud_active_delta,
                recent_input_active: secs_ptr < 2.0 || secs_type < 2.0,
                channel_silent_secs: telemetry.secs_since_video_channel_rx(),
                has_received_first_frame: snap.first_frame_ms.is_some(),
            },
            network_jitter_ms: snap.network_jitter_ms,
            packet_loss_pct: snap.packet_loss_pct,
            discontinuities_delta: disc_delta,
            audio_underruns_delta: underruns_delta,
            is_wifi: is_wifi_now,
            is_high_bitrate_mode: active_pump.is_high_bitrate_mode,
        }
    }
}

/// Background Wi-Fi endpoint pre-warmer: while streaming over USB, quietly wake iOS's
/// `remotepairingdeviced` Wi-Fi listener via USB (using existing keys, zero popup) and
/// refresh `last_known_ip:last_known_port` in `meta.json` so unplugging USB connects
/// over direct TCP fast-path (<500ms) even after overnight iPhone sleep.
pub(super) fn spawn_wifi_prewarmer(
    transport: &ActiveTransport,
    usbmuxd_addr: &str,
    window_shutdown: &watch::Receiver<bool>,
) {
    if let ActiveTransport::Usb { ref udid } = transport {
        if !udid.is_empty() && !list_saved_wireless_meta().is_empty() {
            let prewarm_udid = udid.clone();
            let prewarm_mux_addr = usbmuxd_addr.to_string();
            let mut prewarm_shutdown = window_shutdown.clone();
            tokio::spawn(async move {
                let prewarm_mux = UsbmuxdClient::new(&prewarm_mux_addr);
                let mut woke_remote_pairing = false;
                let mut delay = Duration::from_millis(800);
                loop {
                    tokio::select! {
                        res = prewarm_shutdown.changed() => {
                            if res.is_err() || *prewarm_shutdown.borrow() {
                                break;
                            }
                        }
                        _ = tokio::time::sleep(delay) => {
                            if !woke_remote_pairing {
                                if let Some((_, dev_id)) =
                                    find_usb_device(prewarm_mux.clone(), prewarm_udid.clone()).await
                                {
                                    woke_remote_pairing = wake_ios_remote_pairing_over_usb(
                                        &prewarm_mux_addr,
                                        &prewarm_udid,
                                        dev_id,
                                    )
                                    .await;
                                }
                            }
                            let _ = probe_cached_wireless_endpoint(
                                &prewarm_udid,
                                Duration::from_millis(1800),
                            )
                            .await;
                            delay = Duration::from_secs(45);
                        }
                    }
                }
            });
        }
    }
}

pub(super) fn summarize_wifi_failover_error(raw: &str) -> String {
    let lang = idock_core::IdockConfig::load_or_default()
        .language
        .resolve();
    let loc = idock_core::localize_error_str(raw);
    format!("[{}] {}", loc.code, loc.message(lang))
}

pub(super) async fn find_usb_device(
    mux: UsbmuxdClient,
    bound_udid: String,
) -> Option<(String, u32)> {
    let devs = mux.list_devices().await.ok()?;
    let usb_devs: Vec<(String, u32)> = devs
        .into_iter()
        .filter(|d| d.connection_type == ConnectionType::Usb)
        .map(|d| (d.udid, d.device_id))
        .collect();
    select_matching_usb_device(&usb_devs, &bound_udid).map(|(u, id)| (u.to_string(), id))
}

pub(super) fn update_telemetry_label(telemetry: &TelemetryTracker, transport: &ActiveTransport) {
    match transport {
        ActiveTransport::Usb { .. } => {
            telemetry.set_backends("USB Zero-WDA HEVC", "CoreDevice HID 120Hz [USB]");
        }
        ActiveTransport::Wifi { .. } => {
            telemetry.set_backends("Wi-Fi Zero-WDA HEVC", "CoreDevice HID 120Hz [Wi-Fi]");
        }
    }
}
