use super::CliHubCallbacks;
use idock_android::enable_android_wifi_tcpip;
use idock_core::{ConnectionType, IdockConfig, IdockError, Result};
use idock_diagnostics::{apply_fix, run_diagnostics_with_registry, FixAction};
use idock_ios::{mount_ddi_auto, pair_wireless_over_usb, reveal_developer_mode_ui, UsbmuxdClient};
use idock_window::HubDoctorSummary;

impl CliHubCallbacks {
    pub(super) fn mount_ddi_impl(&self, config: &IdockConfig) -> Result<String> {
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

    pub(super) fn wifi_pair_impl(&self, config: &IdockConfig) -> Result<String> {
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

    pub(super) fn reveal_developer_mode_impl(&self, config: &IdockConfig) -> Result<String> {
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

    pub(super) fn android_enable_wifi_impl(
        &self,
        serial: &str,
        config: &IdockConfig,
    ) -> Result<String> {
        self.rt_handle
            .block_on(enable_android_wifi_tcpip(serial, config))
    }

    pub(super) fn run_doctor_impl(&self, config: &IdockConfig) -> HubDoctorSummary {
        let report =
            self.rt_handle
                .block_on(run_diagnostics_with_registry(config, &self.registry, true));
        HubDoctorSummary { report }
    }

    pub(super) fn apply_doctor_fix_impl(&self, action: &FixAction) -> Result<String> {
        let res = apply_fix(action);
        if res.succeeded {
            Ok(res.message)
        } else {
            Err(IdockError::Other(res.message))
        }
    }
}
