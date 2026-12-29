use super::CliHubCallbacks;
use idock_android::discover_android_devices;
use idock_core::{ConnectionType, DevicePlatform, IdockConfig};
use idock_ios::{
    discover_wireless_coredevices, inspect_usb_device, list_saved_wireless_meta,
    verify_wireless_pairing_over_usb, UsbmuxdClient, WirelessPairingStatus,
};
use idock_window::HubDeviceEntry;
use std::collections::HashSet;
use std::time::Duration;

impl CliHubCallbacks {
    pub(super) fn scan_devices_impl(&self, config: &IdockConfig) -> Vec<HubDeviceEntry> {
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
}
