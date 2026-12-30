use super::CliHubCallbacks;
use crate::hotswap::{spawn_hotswap_supervisor, ActiveTransport, SwappableInputBackend};
use crate::session_plan::ensure_host_preflight;
use idock_android::start_android_mirror_session_with_clipboard_sink;
use idock_core::{
    ClipboardLoopGuard, ConnectionType, DevicePlatform, IdockConfig, IdockError, InputBackend,
    LiveAudioController, MultiDeviceResourceBudget, Point, Result, ScreenSize, SessionId,
    SessionMode, TelemetryTracker,
};
use idock_input::{DesktopClipboard, MockInputBackend};
use idock_ios::{
    inspect_usb_device, mount_ddi_auto, start_coredevice_mirror_session_with_mode,
    start_wireless_coredevice_mirror_session, CoreDeviceNegotiatorPreference, UsbmuxdClient,
};
use idock_video::{AirPlayConfig, AirPlayReceiver};
use idock_window::{
    scheduler::PresentModePolicy, HubMirrorLaunch, HubMirrorRequest, MirrorWindowOptions,
};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
use tracing::{info, warn};

impl CliHubCallbacks {
    pub(super) fn start_mirror_with_context_impl(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        active_sessions: usize,
        clipboard_guard: Option<ClipboardLoopGuard>,
    ) -> Result<HubMirrorLaunch> {
        match req {
            HubMirrorRequest::AirPlayViewOnly => self.start_airplay_mirror(config),
            HubMirrorRequest::AutoBest => {
                // Prefer USB if plugged in, otherwise Wi-Fi Zero-WDA
                let usb = self.rt_handle.block_on(async {
                    let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
                    mux.list_devices().await.ok().and_then(|list| {
                        list.into_iter()
                            .find(|d| d.connection_type == ConnectionType::Usb)
                    })
                });
                if let Some(d) = usb {
                    self.start_usb_mirror(&d.udid, d.device_id, config)
                } else {
                    self.start_wifi_mirror(None, None, config)
                }
            }
            HubMirrorRequest::Device {
                udid,
                platform,
                physical_id,
                transport_id,
                connection,
                ip,
            } => {
                if platform == DevicePlatform::Android {
                    let serial = transport_id.unwrap_or_else(|| udid.clone());
                    let phys = if physical_id.is_empty() {
                        udid.clone()
                    } else {
                        physical_id
                    };
                    return self.start_android_mirror(
                        &serial,
                        &phys,
                        connection == ConnectionType::Wifi,
                        active_sessions.max(1),
                        clipboard_guard,
                        config,
                    );
                }
                match connection {
                    ConnectionType::Usb => {
                        let dev = self.rt_handle.block_on(async {
                            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
                            mux.list_devices().await.ok().and_then(|list| {
                                list.into_iter().find(|d| {
                                    d.connection_type == ConnectionType::Usb && d.udid == udid
                                })
                            })
                        });
                        if let Some(d) = dev {
                            self.start_usb_mirror(&d.udid, d.device_id, config)
                        } else {
                            self.start_wifi_mirror(None, Some(&udid), config)
                        }
                    }
                    ConnectionType::Wifi => {
                        self.start_wifi_mirror(ip.as_deref(), Some(&udid), config)
                    }
                    ConnectionType::Mock => self.start_airplay_mirror(config),
                }
            }
        }
    }

    fn start_usb_mirror(
        &self,
        udid: &str,
        device_id: u32,
        config: &IdockConfig,
    ) -> Result<HubMirrorLaunch> {
        ensure_host_preflight(&self.registry, SessionMode::CoreDeviceUsb)?;
        let telemetry = TelemetryTracker::new();
        telemetry.set_requested_fps(config.target_fps);
        let profile =
            self.rt_handle
                .block_on(inspect_usb_device(&config.usbmuxd_addr, udid, device_id))?;

        if profile.developer_mode_enabled == Some(false) {
            return Err(IdockError::Protocol {
                stage: "gui::dev_mode".into(),
                message: "Chưa bật Chế độ nhà phát triển (chỉ cần khi điều khiển từ PC). Nếu bị ẩn, bấm 'Hiện trên iPhone' hoặc dùng 'Chỉ xem (AirPlay)'.".into(),
            });
        }

        // Auto-mount DDI seamlessly if not yet mounted!
        if !profile.ddi_mounted {
            info!("DDI not mounted yet; auto-mounting before starting Zero-WDA mirror...");
            let _ =
                self.rt_handle
                    .block_on(mount_ddi_auto(&config.usbmuxd_addr, udid, device_id))?;
        }

        let usb_mode =
            CoreDeviceNegotiatorPreference::Auto.resolve(config.streaming_profile, false);
        let session = self
            .rt_handle
            .block_on(start_coredevice_mirror_session_with_mode(
                &config.usbmuxd_addr,
                udid,
                device_id,
                telemetry.clone(),
                usb_mode,
            ))?;

        let logical_size = session.screen_size;
        let shared_av_sync = session.av_sync.clone();
        let swappable_input = Arc::new(SwappableInputBackend::new(session.input.clone()));
        swappable_input.set_vietnamese_input_mode(config.vietnamese_input_mode);
        let input: Arc<dyn InputBackend> = swappable_input.clone();
        let audio_ctrl = LiveAudioController::from_config(config);

        let (frame_tx, frame_rx) = watch::channel(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let retry_wifi_notify = Arc::new(tokio::sync::Notify::new());

        spawn_hotswap_supervisor(
            &self.rt_handle,
            config.usbmuxd_addr.clone(),
            ActiveTransport::Usb {
                udid: udid.to_string(),
            },
            session,
            swappable_input,
            audio_ctrl.clone(),
            config.streaming_profile,
            frame_tx,
            shutdown_rx,
            Some(Arc::clone(&retry_wifi_notify)),
            telemetry.clone(),
        );

        let session_id = SessionId::next();
        Ok(HubMirrorLaunch {
            session_id,
            udid: udid.to_string(),
            physical_id: udid.to_string(),
            platform: DevicePlatform::Ios,
            options: MirrorWindowOptions {
                session_id,
                udid: udid.to_string(),
                platform: DevicePlatform::Ios,
                title: format!("iDock — {} [Auto USB/Wi-Fi]", profile.device_name),
                ios_logical_size: logical_size,
                right_click_action: config.right_click_action,
                enable_clipboard_sync: config.enable_clipboard_sync,
                default_height: config.default_phone_height,
                always_on_top: config.default_always_on_top,
                present_policy: PresentModePolicy::from_profile(config.streaming_profile),
                streaming_profile: config.streaming_profile,
                av_sync: Some(shared_av_sync),
                ..Default::default()
            },
            frame_rx,
            shutdown_tx,
            input,
            telemetry,
            retry_wifi_notify: Some(retry_wifi_notify),
            audio_ctrl: Some(audio_ctrl),
            budget_tx: None,
            resource_lease: None,
            startup_notice: None,
        })
    }

    fn start_wifi_mirror(
        &self,
        ip: Option<&str>,
        udid: Option<&str>,
        config: &IdockConfig,
    ) -> Result<HubMirrorLaunch> {
        ensure_host_preflight(&self.registry, SessionMode::CoreDeviceWifi)?;
        let telemetry = TelemetryTracker::new();
        telemetry.set_requested_fps(config.target_fps);
        let w = self
            .rt_handle
            .block_on(start_wireless_coredevice_mirror_session(
                ip,
                udid,
                telemetry.clone(),
            ))?;

        let logical_size = w.session.screen_size;
        let shared_av_sync = w.session.av_sync.clone();
        let swappable_input = Arc::new(SwappableInputBackend::new(w.session.input.clone()));
        swappable_input.set_vietnamese_input_mode(config.vietnamese_input_mode);
        let input: Arc<dyn InputBackend> = swappable_input.clone();
        let audio_ctrl = LiveAudioController::from_config(config);

        let (frame_tx, frame_rx) = watch::channel(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let retry_wifi_notify = Arc::new(tokio::sync::Notify::new());

        let wifi_udid = w.udid.clone();
        spawn_hotswap_supervisor(
            &self.rt_handle,
            config.usbmuxd_addr.clone(),
            ActiveTransport::Wifi { udid: w.udid },
            w.session,
            swappable_input,
            audio_ctrl.clone(),
            config.streaming_profile,
            frame_tx,
            shutdown_rx,
            Some(Arc::clone(&retry_wifi_notify)),
            telemetry.clone(),
        );

        let session_id = SessionId::next();
        Ok(HubMirrorLaunch {
            session_id,
            udid: wifi_udid.clone(),
            physical_id: wifi_udid.clone(),
            platform: DevicePlatform::Ios,
            options: MirrorWindowOptions {
                session_id,
                udid: wifi_udid,
                platform: DevicePlatform::Ios,
                title: format!("iDock — {} [Auto USB/Wi-Fi]", w.device_name),
                ios_logical_size: logical_size,
                right_click_action: config.right_click_action,
                enable_clipboard_sync: config.enable_clipboard_sync,
                default_height: config.default_phone_height,
                always_on_top: config.default_always_on_top,
                present_policy: PresentModePolicy::from_profile(config.streaming_profile),
                streaming_profile: config.streaming_profile,
                av_sync: Some(shared_av_sync),
                ..Default::default()
            },
            frame_rx,
            shutdown_tx,
            input,
            telemetry,
            retry_wifi_notify: Some(retry_wifi_notify),
            audio_ctrl: Some(audio_ctrl),
            budget_tx: None,
            resource_lease: None,
            startup_notice: None,
        })
    }

    fn start_airplay_mirror(&self, config: &IdockConfig) -> Result<HubMirrorLaunch> {
        ensure_host_preflight(&self.registry, SessionMode::AirPlayViewOnly)?;
        let telemetry = TelemetryTracker::new();
        telemetry.set_requested_fps(config.target_fps);
        let last_touch: Arc<Mutex<Option<Point>>> = Arc::new(Mutex::new(None));
        let logical_size = ScreenSize::new(393, 852);
        let input: Arc<dyn InputBackend> = Arc::new(MockInputBackend::new(
            logical_size,
            Arc::clone(&last_touch),
            telemetry.clone(),
        ));
        telemetry.set_backends("AirPlay (Chỉ xem)", "View-Only");

        let (frame_tx, frame_rx) = watch::channel(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let audio_ctrl = LiveAudioController::from_config(config);
        let airplay_cfg = AirPlayConfig {
            display_name: config.airplay_name.clone(),
            rtsp_port: config.airplay_rtsp_port,
            mirror_port: config.airplay_mirror_port,
            target_fps: config.target_fps,
            enable_audio: true,
            ..Default::default()
        };
        let receiver = AirPlayReceiver::new(airplay_cfg)
            .with_video_sink(frame_tx, telemetry.clone())
            .with_audio_controller(audio_ctrl.clone());
        self.rt_handle.spawn(async move {
            if let Err(e) = receiver.run(shutdown_rx).await {
                warn!("AirPlay View-Only receiver stopped: {e}");
            }
        });

        let session_id = SessionId::next();
        Ok(HubMirrorLaunch {
            session_id,
            udid: "__airplay__".to_string(),
            physical_id: "__airplay__".to_string(),
            platform: DevicePlatform::Ios,
            options: MirrorWindowOptions {
                session_id,
                udid: "__airplay__".to_string(),
                platform: DevicePlatform::Ios,
                title: config
                    .language
                    .resolve()
                    .pick(
                        "iDock — AirPlay (Chỉ xem · Không cần Developer Mode)",
                        "iDock — AirPlay (View Only · No Developer Mode Required)",
                    )
                    .to_string(),
                ios_logical_size: logical_size,
                right_click_action: config.right_click_action,
                enable_clipboard_sync: false,
                default_height: config.default_phone_height,
                always_on_top: config.default_always_on_top,
                present_policy: PresentModePolicy::from_profile(config.streaming_profile),
                streaming_profile: config.streaming_profile,
                av_sync: None,
                ..Default::default()
            },
            frame_rx,
            shutdown_tx,
            input,
            telemetry,
            retry_wifi_notify: None,
            audio_ctrl: Some(audio_ctrl),
            budget_tx: None,
            resource_lease: None,
            startup_notice: None,
        })
    }

    fn start_android_mirror(
        &self,
        transport_serial: &str,
        physical_serial: &str,
        is_wifi: bool,
        active_sessions: usize,
        clipboard_guard: Option<ClipboardLoopGuard>,
        config: &IdockConfig,
    ) -> Result<HubMirrorLaunch> {
        let mode = if is_wifi {
            SessionMode::AndroidWifi
        } else {
            SessionMode::AndroidUsb
        };
        ensure_host_preflight(&self.registry, mode)?;
        let telemetry = TelemetryTracker::new();
        let effective_sessions = active_sessions.max(1);
        let budget = MultiDeviceResourceBudget::compute_allocation_for_platform(
            DevicePlatform::Android,
            effective_sessions,
            true,
            config.android_target_fps.budget_request_fps(),
            config.android_budget_bitrate_ceiling_mbps(),
        );
        let clipboard_active = Arc::new(std::sync::atomic::AtomicBool::new(true));
        type ClipboardSink = Arc<dyn Fn(&str) + Send + Sync>;
        let on_device_clipboard: Option<ClipboardSink> = if config.enable_clipboard_sync {
            let active_flag = Arc::clone(&clipboard_active);
            Some(Arc::new(move |text: &str| {
                if !text.is_empty() && active_flag.load(std::sync::atomic::Ordering::Acquire) {
                    let _ = DesktopClipboard::set_text(text);
                }
            }))
        } else {
            None
        };
        let sess = self
            .rt_handle
            .block_on(start_android_mirror_session_with_clipboard_sink(
                transport_serial,
                physical_serial,
                is_wifi,
                config,
                budget,
                clipboard_guard,
                on_device_clipboard,
                telemetry.clone(),
            ))?;
        {
            let mut stop_rx = sess.shutdown_tx.subscribe();
            let active_flag = Arc::clone(&clipboard_active);
            self.rt_handle.spawn(async move {
                while !*stop_rx.borrow() {
                    if stop_rx.changed().await.is_err() {
                        break;
                    }
                }
                active_flag.store(false, std::sync::atomic::Ordering::Release);
            });
        }

        let conn_lbl = if is_wifi { "Wi-Fi" } else { "USB" };
        let title = format!("iDock — {} [Android {conn_lbl}]", sess.device_name);
        Ok(HubMirrorLaunch {
            session_id: sess.session_id,
            udid: transport_serial.to_string(),
            physical_id: physical_serial.to_string(),
            platform: DevicePlatform::Android,
            options: MirrorWindowOptions {
                session_id: sess.session_id,
                udid: transport_serial.to_string(),
                platform: DevicePlatform::Android,
                is_wifi,
                touch_space: sess.input.touch_coordinate_space(),
                title,
                ios_logical_size: sess.screen_size,
                right_click_action: config.right_click_action,
                enable_clipboard_sync: config.enable_clipboard_sync,
                default_height: config.default_phone_height,
                always_on_top: config.default_always_on_top,
                initial_display_power_on: !config.android_turn_screen_off,
                present_policy: PresentModePolicy::from_profile(config.streaming_profile),
                streaming_profile: config.streaming_profile,
                av_sync: None,
                ..Default::default()
            },
            frame_rx: sess.frame_rx,
            shutdown_tx: sess.shutdown_tx,
            input: sess.input,
            telemetry: sess.telemetry,
            retry_wifi_notify: Some(sess.retry_notify),
            audio_ctrl: sess.audio_ctrl,
            budget_tx: Some(sess.budget_tx),
            resource_lease: None,
            startup_notice: sess.audio_fallback_notice,
        })
    }
}
