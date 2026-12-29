use super::*;
use idock_core::{ConnectionType, DevicePlatform, FileBridgeTransportMode};
use std::time::Duration;

#[test]
fn merges_android_usb_and_wifi_by_physical_id_while_keeping_multiple_phones_separate() {
    let entries = vec![
        HubDeviceEntry {
            udid: "00008120-IPHONE1".into(),
            platform: DevicePlatform::Ios,
            physical_id: "00008120-IPHONE1".into(),
            transport_id: "00008120-IPHONE1".into(),
            device_id: Some(1),
            name: "iPhone 15 Pro".into(),
            model: "iPhone 15 Pro".into(),
            ios_version: "18.3".into(),
            battery_percent: Some(88),
            connection: ConnectionType::Usb,
            address: "127.0.0.1 (USB)".into(),
            developer_mode: Some(true),
            ddi_mounted: true,
            wifi_paired: true,
            ready_zero_wda: true,
            android_unauthorized: false,
        },
        HubDeviceEntry {
            udid: "R58M123456A".into(),
            platform: DevicePlatform::Android,
            physical_id: "R58M123456A".into(),
            transport_id: "R58M123456A".into(),
            device_id: None,
            name: "Pixel 9 Pro".into(),
            model: "Pixel 9 Pro".into(),
            ios_version: "15".into(),
            battery_percent: Some(74),
            connection: ConnectionType::Usb,
            address: "ADB USB".into(),
            developer_mode: Some(true),
            ddi_mounted: true,
            wifi_paired: false,
            ready_zero_wda: true,
            android_unauthorized: false,
        },
        // Same physical Android phone simultaneously connected over Wireless Debugging!
        HubDeviceEntry {
            udid: "192.168.1.42:37219".into(),
            platform: DevicePlatform::Android,
            physical_id: "R58M123456A".into(),
            transport_id: "192.168.1.42:37219".into(),
            device_id: None,
            name: "Pixel 9 Pro".into(),
            model: "Pixel 9 Pro".into(),
            ios_version: "15".into(),
            battery_percent: Some(74),
            connection: ConnectionType::Wifi,
            address: "192.168.1.42:37219".into(),
            developer_mode: Some(true),
            ddi_mounted: true,
            wifi_paired: true,
            ready_zero_wda: true,
            android_unauthorized: false,
        },
        // Second distinct Android phone
        HubDeviceEntry {
            udid: "RFCW999999B".into(),
            platform: DevicePlatform::Android,
            physical_id: "RFCW999999B".into(),
            transport_id: "RFCW999999B".into(),
            device_id: None,
            name: "Galaxy S24".into(),
            model: "SM-S921B".into(),
            ios_version: "14".into(),
            battery_percent: Some(55),
            connection: ConnectionType::Usb,
            address: "ADB USB".into(),
            developer_mode: Some(true),
            ddi_mounted: true,
            wifi_paired: false,
            ready_zero_wda: true,
            android_unauthorized: false,
        },
    ];

    let merged = merge_devices_by_udid(&entries);
    assert_eq!(merged.len(), 3, "Expected 1 iPhone + 2 distinct Androids");

    let pixel = merged
        .iter()
        .find(|d| d.physical_id == "R58M123456A")
        .unwrap();
    assert_eq!(pixel.platform, DevicePlatform::Android);
    assert!(pixel.has_usb && pixel.has_wifi);
    assert_eq!(pixel.usb_transport_id.as_deref(), Some("R58M123456A"));
    assert_eq!(
        pixel.wifi_transport_id.as_deref(),
        Some("192.168.1.42:37219")
    );
    assert_eq!(pixel.os_subtitle(), "Pixel 9 Pro · Android 15");

    // Strict transport selection on dual USB+Wi-Fi Android
    assert_eq!(
        pixel.file_bridge_transport_id(FileBridgeTransportMode::Auto),
        Ok(("R58M123456A".into(), false))
    );
    assert_eq!(
        pixel.file_bridge_transport_id(FileBridgeTransportMode::Usb),
        Ok(("R58M123456A".into(), false))
    );
    assert_eq!(
        pixel.file_bridge_transport_id(FileBridgeTransportMode::Wifi),
        Ok(("192.168.1.42:37219".into(), true))
    );

    // USB-only Android must reject explicit Wi-Fi mode instead of silently using USB
    let galaxy = merged
        .iter()
        .find(|d| d.physical_id == "RFCW999999B")
        .unwrap();
    assert_eq!(
        galaxy.file_bridge_transport_id(FileBridgeTransportMode::Wifi),
        Err(FileBridgeTransportMismatch::NeedWifi)
    );
    assert_eq!(
        galaxy.file_bridge_transport_id(FileBridgeTransportMode::Auto),
        Ok(("RFCW999999B".into(), false))
    );

    // Wi-Fi-only Android must reject explicit USB mode instead of silently using Wi-Fi
    let wifi_only_android = merge_devices_by_udid(&[HubDeviceEntry {
        udid: "192.168.2.194:34005".into(),
        platform: DevicePlatform::Android,
        physical_id: "MZ4D8TSGCQ6LKFLR".into(),
        transport_id: "192.168.2.194:34005".into(),
        device_id: None,
        name: "OPPO CPH2251".into(),
        model: "CPH2251".into(),
        ios_version: "13".into(),
        battery_percent: Some(90),
        connection: ConnectionType::Wifi,
        address: "192.168.2.194:34005".into(),
        developer_mode: Some(true),
        ddi_mounted: true,
        wifi_paired: true,
        ready_zero_wda: true,
        android_unauthorized: false,
    }]);
    assert_eq!(
        wifi_only_android[0].file_bridge_transport_id(FileBridgeTransportMode::Usb),
        Err(FileBridgeTransportMismatch::NeedUsb)
    );
    assert_eq!(
        wifi_only_android[0].file_bridge_transport_id(FileBridgeTransportMode::Auto),
        Ok(("192.168.2.194:34005".into(), true))
    );

    // Wi-Fi thumbnail throttling policy
    assert_eq!(
        thumbnail_batch_policy(false, false),
        (16, Duration::from_millis(100))
    );
    assert_eq!(
        thumbnail_batch_policy(false, true),
        (16, Duration::from_millis(100))
    );
    assert_eq!(
        thumbnail_batch_policy(true, false),
        (6, Duration::from_millis(160))
    );
    assert_eq!(
        thumbnail_batch_policy(true, true),
        (3, Duration::from_millis(240))
    );
}
