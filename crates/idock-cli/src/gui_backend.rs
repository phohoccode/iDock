use crate::hotswap::{spawn_hotswap_supervisor, ActiveTransport, SwappableInputBackend};
use crate::session_plan::ensure_host_preflight;
use idock_android::{
    create_android_folder, delete_android_entry, discover_android_devices, download_android_file,
    download_android_media_to_temp, enable_android_wifi_tcpip, export_android_dcim_media,
    fetch_android_media_preview_bytes, fetch_android_media_thumbnails_batch,
    list_android_documents, load_android_file_bridge_overview,
    start_android_mirror_session_with_clipboard_sink, upload_files_to_android,
};
use idock_core::{
    ClipboardLoopGuard, ConnectionType, DevicePlatform, FileBridgeOverview, IdockConfig,
    IdockError, InputBackend, LiveAudioController, MediaItem, MultiDeviceResourceBudget, Point,
    RemoteFileEntry, Result, ScreenSize, SessionId, SessionMode, TelemetryTracker,
    TransferProgress, TransferSummary,
};
use idock_diagnostics::{apply_fix, run_diagnostics_with_registry, CapabilityRegistry, FixAction};
use idock_input::{DesktopClipboard, MockInputBackend};
use idock_ios::{
    create_app_folder, delete_app_entry, discover_wireless_coredevices, download_app_file,
    download_media_to_temp, export_dcim_media, fetch_media_preview_bytes,
    fetch_media_thumbnails_batch, inspect_usb_device, invalidate_file_bridge_cache,
    list_app_documents, list_saved_wireless_meta, load_file_bridge_overview, mount_ddi_auto,
    pair_wireless_over_usb, reveal_developer_mode_ui, start_coredevice_mirror_session_with_mode,
    start_wireless_coredevice_mirror_session, upload_files_to_app,
    verify_wireless_pairing_over_usb, CoreDeviceNegotiatorPreference, UsbmuxdClient,
    WirelessPairingStatus,
};
use idock_video::{
    is_any_audio_decoder_available, list_audio_output_devices, AirPlayConfig, AirPlayReceiver,
};
use idock_window::{
    scheduler::PresentModePolicy, HubBackendCallbacks, HubDeviceEntry, HubDoctorSummary,
    HubMirrorLaunch, HubMirrorRequest, MirrorWindowOptions,
};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use tracing::{info, warn};

pub struct CliHubCallbacks {
    rt_handle: tokio::runtime::Handle,
    registry: Arc<CapabilityRegistry>,
}

impl CliHubCallbacks {
    pub fn new(rt_handle: tokio::runtime::Handle) -> Self {
        Self {
            rt_handle,
            registry: Arc::new(CapabilityRegistry::default()),
        }
    }
}

impl HubBackendCallbacks for CliHubCallbacks {
    fn scan_devices(&self, config: &IdockConfig) -> Vec<HubDeviceEntry> {
        self.rt_handle.block_on(async {
            let mut entries = Vec::new();
            let saved_wifi = list_saved_wireless_meta();
            let wifi_paired_udids: HashSet<String> =
                saved_wifi.iter().map(|m| m.udid.clone()).collect();

            // 1. USB devices via Apple usbmuxd
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            if let Ok(devs) = mux.list_devices().await {
                for d in devs
                    .into_iter()
                    .filter(|d| d.connection_type == ConnectionType::Usb)
                {
                    let mut wifi_paired = wifi_paired_udids.contains(&d.udid);
                    match inspect_usb_device(&config.usbmuxd_addr, &d.udid, d.device_id).await {
                        Ok(p) => {
                            // Verify saved Wi-Fi pairing over healthy USB link so a pairing revoked
                            // on the iPhone is detected immediately, cleared from disk, and the GUI
                            // switches back to showing the "Ghép đôi" button.
                            if wifi_paired
                                && verify_wireless_pairing_over_usb(
                                    &config.usbmuxd_addr,
                                    &d.udid,
                                    d.device_id,
                                )
                                .await
                                    == WirelessPairingStatus::Revoked
                            {
                                wifi_paired = false;
                            }
                            entries.push(HubDeviceEntry {
                                udid: d.udid.clone(),
                                platform: DevicePlatform::Ios,
                                physical_id: d.udid.clone(),
                                transport_id: d.udid.clone(),
                                device_id: Some(d.device_id),
                                name: p.device_name,
                                model: p.marketing_model,
                                ios_version: p.ios_version,
                                battery_percent: p.battery_percent,
                                connection: ConnectionType::Usb,
                                address: "127.0.0.1 (USB)".to_string(),
                                developer_mode: p.developer_mode_enabled,
                                ddi_mounted: p.ddi_mounted,
                                wifi_paired,
                                ready_zero_wda: p.coredevice_has_display_stream
                                    && p.coredevice_has_hid,
                                android_unauthorized: false,
                            });
                        }
                        Err(_) => {
                            let lang = config.language.resolve();
                            entries.push(HubDeviceEntry {
                                udid: d.udid.clone(),
                                platform: DevicePlatform::Ios,
                                physical_id: d.udid.clone(),
                                transport_id: d.udid.clone(),
                                device_id: Some(d.device_id),
                                name: "iPhone (USB)".to_string(),
                                model: lang
                                    .pick("Chưa mở khóa / chưa Tin cậy", "Locked / Not Trusted")
                                    .to_string(),
                                ios_version: "?".to_string(),
                                battery_percent: None,
                                connection: ConnectionType::Usb,
                                address: "127.0.0.1 (USB)".to_string(),
                                developer_mode: None,
                                ddi_mounted: false,
                                wifi_paired,
                                ready_zero_wda: false,
                                android_unauthorized: false,
                            });
                        }
                    }
                }
            }

            // 2. Wireless Zero-WDA CoreDevices via `_remotepairing._tcp.local.` + Android ADB devices in parallel
            let (rp_devs, android_devs) = tokio::join!(
                discover_wireless_coredevices(Duration::from_millis(1200)),
                discover_android_devices(config),
            );
            for rp in rp_devs {
                if let Some(meta) = rp.matched_meta {
                    entries.push(HubDeviceEntry {
                        udid: meta.udid.clone(),
                        platform: DevicePlatform::Ios,
                        physical_id: meta.udid,
                        transport_id: rp.ip.to_string(),
                        device_id: None,
                        name: meta.device_name,
                        model: meta.model,
                        ios_version: meta.ios_version,
                        battery_percent: None,
                        connection: ConnectionType::Wifi,
                        address: rp.ip.to_string(),
                        developer_mode: Some(true),
                        ddi_mounted: true,
                        wifi_paired: true,
                        ready_zero_wda: true,
                        android_unauthorized: false,
                    });
                }
            }
            for and in android_devs {
                let addr = and.ip_address.clone().unwrap_or_else(|| {
                    if and.connection == ConnectionType::Wifi {
                        and.transport_serial.clone()
                    } else {
                        "ADB USB".to_string()
                    }
                });
                entries.push(HubDeviceEntry {
                    udid: and.transport_serial.clone(),
                    platform: DevicePlatform::Android,
                    physical_id: and.physical_serial,
                    transport_id: and.transport_serial,
                    device_id: None,
                    name: and.display_name,
                    model: and.model,
                    ios_version: and.android_version,
                    battery_percent: and.battery_percent,
                    connection: and.connection,
                    address: addr,
                    developer_mode: Some(!and.unauthorized),
                    ddi_mounted: true,
                    wifi_paired: and.connection == ConnectionType::Wifi,
                    ready_zero_wda: !and.unauthorized,
                    android_unauthorized: and.unauthorized,
                });
            }

            entries
        })
    }

    fn start_mirror(&self, req: HubMirrorRequest, config: &IdockConfig) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_active_count(req, config, 1)
    }

    fn start_mirror_with_active_count(
        &self,
        req: HubMirrorRequest,
        config: &IdockConfig,
        active_sessions: usize,
    ) -> Result<HubMirrorLaunch> {
        self.start_mirror_with_context(req, config, active_sessions, None)
    }

    fn start_mirror_with_context(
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

    fn mount_ddi(&self, config: &IdockConfig) -> Result<String> {
        let lang = config.language.resolve();
        self.rt_handle.block_on(async {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = mux.list_devices().await?;
            let usb = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    IdockError::DeviceNotFound(
                        lang.pick(
                            "Không tìm thấy iPhone qua USB. Hãy cắm cáp USB trước khi Mount DDI.",
                            "No USB iPhone detected. Plug in your USB cable before enabling connection.",
                        )
                        .into(),
                    )
                })?;
            let outcome = mount_ddi_auto(&config.usbmuxd_addr, &usb.udid, usb.device_id).await?;
            Ok(match (lang, outcome.already_mounted) {
                (idock_core::ResolvedLanguage::Vi, true) => {
                    format!("Developer Disk Image đã được mount sẵn ({}).", outcome.method)
                }
                (idock_core::ResolvedLanguage::Vi, false) => {
                    format!("Mount Developer Disk Image thành công ({})!", outcome.method)
                }
                (idock_core::ResolvedLanguage::En, true) => {
                    format!("Developer Disk Image already mounted ({}).", outcome.method)
                }
                (idock_core::ResolvedLanguage::En, false) => {
                    format!("Mounted Developer Disk Image successfully ({})!", outcome.method)
                }
            })
        })
    }

    fn wifi_pair(&self, config: &IdockConfig) -> Result<String> {
        let lang = config.language.resolve();
        self.rt_handle.block_on(async {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = mux.list_devices().await?;
            let usb = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    IdockError::DeviceNotFound(
                        lang.pick(
                            "Hãy cắm cáp USB 1 lần duy nhất để ghép đôi Wi-Fi Zero-WDA.",
                            "Plug in your USB cable once to pair Wi-Fi.",
                        )
                        .into(),
                    )
                })?;
            let meta =
                pair_wireless_over_usb(&config.usbmuxd_addr, &usb.udid, usb.device_id).await?;
            Ok(match lang {
                idock_core::ResolvedLanguage::Vi => format!(
                    "Ghép đôi Wi-Fi thành công cho {} (iOS {})! Bây giờ bạn có thể rút cáp ra và kết nối qua Wi-Fi.",
                    meta.device_name, meta.ios_version
                ),
                idock_core::ResolvedLanguage::En => format!(
                    "Wi-Fi paired for {} (iOS {})! You can now unplug USB and connect wirelessly.",
                    meta.device_name, meta.ios_version
                ),
            })
        })
    }

    fn reveal_developer_mode(&self, config: &IdockConfig) -> Result<String> {
        let lang = config.language.resolve();
        self.rt_handle.block_on(async {
            let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
            let devs = mux.list_devices().await?;
            let usb = devs
                .into_iter()
                .find(|d| d.connection_type == ConnectionType::Usb)
                .ok_or_else(|| {
                    IdockError::DeviceNotFound(
                        lang.pick(
                            "Hãy cắm cáp USB để hiện mục Chế độ nhà phát triển trên iPhone.",
                            "Plug in your USB cable to reveal Developer Mode on iPhone.",
                        )
                        .into(),
                    )
                })?;
            reveal_developer_mode_ui(&config.usbmuxd_addr, &usb.udid, usb.device_id).await?;
            Ok(lang
                .pick(
                    "Đã hiện mục Chế độ nhà phát triển trong Cài đặt iPhone!",
                    "Developer Mode is now visible in iPhone Settings!",
                )
                .to_string())
        })
    }

    fn android_enable_wifi(&self, serial: &str, config: &IdockConfig) -> Result<String> {
        self.rt_handle
            .block_on(enable_android_wifi_tcpip(serial, config))
    }

    fn run_doctor(&self, config: &IdockConfig) -> HubDoctorSummary {
        let report =
            self.rt_handle
                .block_on(run_diagnostics_with_registry(config, &self.registry, true));
        HubDoctorSummary { report }
    }

    fn apply_doctor_fix(&self, action: &FixAction) -> Result<String> {
        let res = apply_fix(action);
        if res.succeeded {
            Ok(res.message)
        } else {
            Err(IdockError::Other(res.message))
        }
    }

    fn list_audio_devices(&self) -> Vec<String> {
        list_audio_output_devices()
    }

    fn ffmpeg_available(&self) -> bool {
        is_any_audio_decoder_available()
    }

    fn invalidate_file_bridge_cache(&self) {
        self.rt_handle.block_on(invalidate_file_bridge_cache());
    }

    fn load_file_bridge_overview(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
    ) -> Result<FileBridgeOverview> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(load_android_file_bridge_overview(config, serial));
        }
        self.rt_handle.block_on(load_file_bridge_overview(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
        ))
    }

    fn list_app_documents(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        rel_dir: &str,
    ) -> Result<Vec<RemoteFileEntry>> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(list_android_documents(config, serial, bundle_id, rel_dir));
        }
        self.rt_handle.block_on(list_app_documents(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            rel_dir,
        ))
    }

    fn export_dcim_media(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        items: Vec<MediaItem>,
        dest_dir: std::path::PathBuf,
        skip_existing: bool,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(export_android_dcim_media(
                config,
                serial,
                &items,
                &dest_dir,
                skip_existing,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(export_dcim_media(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &items,
            &dest_dir,
            skip_existing,
            cancel,
            move |p| on_progress(p),
        ))
    }

    fn download_app_file(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: String,
        remote_path: String,
        size_bytes: u64,
        dest_dir: std::path::PathBuf,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(download_android_file(
                config,
                serial,
                &bundle_id,
                &remote_path,
                size_bytes,
                &dest_dir,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(download_app_file(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &bundle_id,
            &remote_path,
            size_bytes,
            &dest_dir,
            cancel,
            move |p| on_progress(p),
        ))
    }

    fn upload_files_to_app(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: String,
        app_display_name: String,
        remote_dir: String,
        local_paths: Vec<std::path::PathBuf>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_progress: Arc<dyn Fn(TransferProgress) + Send + Sync>,
    ) -> Result<TransferSummary> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(upload_files_to_android(
                config,
                serial,
                &bundle_id,
                &app_display_name,
                &remote_dir,
                &local_paths,
                cancel,
                move |p| on_progress(p),
            ));
        }
        self.rt_handle.block_on(upload_files_to_app(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &bundle_id,
            &app_display_name,
            &remote_dir,
            &local_paths,
            cancel,
            move |p| on_progress(p),
        ))
    }

    fn create_app_folder(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        parent_dir: &str,
        folder_name: &str,
    ) -> Result<String> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(create_android_folder(
                config,
                serial,
                bundle_id,
                parent_dir,
                folder_name,
            ));
        }
        self.rt_handle.block_on(create_app_folder(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            parent_dir,
            folder_name,
        ))
    }

    fn delete_app_entry(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        bundle_id: &str,
        remote_path: &str,
        is_dir: bool,
    ) -> Result<()> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(delete_android_entry(
                config,
                serial,
                bundle_id,
                remote_path,
                is_dir,
            ));
        }
        self.rt_handle.block_on(delete_app_entry(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            bundle_id,
            remote_path,
            is_dir,
        ))
    }

    fn fetch_media_preview_bytes(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_path: &str,
    ) -> Result<Vec<u8>> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self.rt_handle.block_on(fetch_android_media_preview_bytes(
                config,
                serial,
                remote_path,
            ));
        }
        self.rt_handle.block_on(fetch_media_preview_bytes(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            remote_path,
        ))
    }

    fn fetch_media_thumbnails_batch(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        remote_paths: Vec<String>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        on_thumb: Arc<dyn Fn(String, Option<Vec<u8>>) + Send + Sync>,
    ) -> Result<()> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(fetch_android_media_thumbnails_batch(
                    config,
                    serial,
                    &remote_paths,
                    cancel,
                    move |path, bytes| on_thumb(path, bytes),
                ));
        }
        self.rt_handle.block_on(fetch_media_thumbnails_batch(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            &remote_paths,
            cancel,
            move |path, bytes| on_thumb(path, bytes),
        ))
    }

    fn download_media_to_temp(
        &self,
        config: &IdockConfig,
        platform: DevicePlatform,
        udid: Option<&str>,
        item: &MediaItem,
    ) -> Result<std::path::PathBuf> {
        if platform == DevicePlatform::Android {
            let serial = udid.ok_or_else(|| {
                IdockError::DeviceNotFound("Không tìm thấy thiết bị Android đang kết nối.".into())
            })?;
            return self
                .rt_handle
                .block_on(download_android_media_to_temp(config, serial, item));
        }
        self.rt_handle.block_on(download_media_to_temp(
            &config.usbmuxd_addr,
            udid,
            config.file_bridge_transport,
            item,
        ))
    }
}

impl CliHubCallbacks {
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
        })
    }
}
