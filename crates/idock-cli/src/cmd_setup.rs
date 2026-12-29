use anyhow::Result;
use idock_android::discover_android_devices;
use idock_core::{ConnectionType, IdockConfig};
use idock_ios::{
    discover_all_devices, discover_wireless_coredevices, forget_wireless_pairing, mount_ddi_auto,
    pair_wireless_over_usb, wireless_store_dir, UsbmuxdClient,
};
use std::time::Duration;

pub(crate) fn run_devices(
    rt: &tokio::runtime::Runtime,
    config: &IdockConfig,
    json: bool,
) -> Result<()> {
    let (mut devices, android_devs) = rt.block_on(async {
        tokio::join!(
            discover_all_devices(&config.usbmuxd_addr, Duration::from_millis(600)),
            discover_android_devices(config),
        )
    });
    devices.extend(android_devs.into_iter().map(|a| a.into_core_device_info()));

    if json {
        println!("{}", serde_json::to_string_pretty(&devices)?);
    } else if devices.is_empty() {
        println!("No iOS or Android devices found via USB or Wi-Fi.");
        println!("Tip: Run `idock doctor` to diagnose USB/Wi-Fi/ADB readiness, or `idock demo` to test the GPU mirror window.");
    } else {
        println!(
            "{:<9} {:<22} {:<24} {:<8} {:<18} {:<12}",
            "PLATFORM", "NAME", "ID", "LINK", "ADDRESS", "STATE"
        );
        println!("{}", "-".repeat(98));
        for d in devices {
            println!(
                "{:<9} {:<22} {:<24} {:<8} {:<18} {:<12}",
                d.platform.label(),
                d.name,
                d.short_udid(),
                d.connection.to_string(),
                d.ip_address.unwrap_or_else(|| "USB".into()),
                d.state.to_string()
            );
        }
    }
    Ok(())
}

pub(crate) fn run_ddi_mount(rt: &tokio::runtime::Runtime, config: &IdockConfig) -> Result<()> {
    let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
    let devs = rt.block_on(mux.list_devices())?;
    let usb_dev = devs
        .into_iter()
        .find(|d| d.connection_type == ConnectionType::Usb)
        .ok_or_else(|| {
            anyhow::anyhow!("No USB iPhone detected via usbmuxd. Connect via USB cable first.")
        })?;

    println!("Mounting Developer Disk Image for UDID {}...", usb_dev.udid);
    let outcome = rt.block_on(mount_ddi_auto(
        &config.usbmuxd_addr,
        &usb_dev.udid,
        usb_dev.device_id,
    ))?;
    println!(
        "DDI Mount Success! method={} | already_mounted={} | cache={}",
        outcome.method,
        outcome.already_mounted,
        outcome.cache_dir.display()
    );
    Ok(())
}

pub(crate) fn run_wifi_pair(rt: &tokio::runtime::Runtime, config: &IdockConfig) -> Result<()> {
    let mux = UsbmuxdClient::new(&config.usbmuxd_addr);
    let devs = rt.block_on(mux.list_devices())?;
    let usb_dev = devs
        .into_iter()
        .find(|d| d.connection_type == ConnectionType::Usb)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No USB iPhone detected via usbmuxd. Plug in the USB cable once to run `idock wifi-pair`."
            )
        })?;

    println!(
        "Starting one-time Wireless RemotePairing over USB (UDID {})...",
        usb_dev.udid
    );
    println!("-> Unlock your iPhone screen; if prompted to Allow/Trust, tap Allow.");
    let meta = rt.block_on(pair_wireless_over_usb(
        &config.usbmuxd_addr,
        &usb_dev.udid,
        usb_dev.device_id,
    ))?;
    println!();
    println!("Wireless Zero-WDA Pairing Ready!");
    println!(
        "  Device      : {} ({}, iOS {})",
        meta.device_name, meta.model, meta.ios_version
    );
    println!("  Host ID     : {}", meta.host_name);
    println!("  Key Storage : {}", wireless_store_dir().display());
    println!("Scanning Wi-Fi LAN for `_remotepairing._tcp`...");
    let found = rt.block_on(discover_wireless_coredevices(Duration::from_secs(2)));
    if let Some(w) = found.iter().find(|d| {
        d.matched_meta
            .as_ref()
            .map(|m| m.udid == meta.udid)
            .unwrap_or(false)
    }) {
        println!(
            "  Wi-Fi Status: ONLINE at {}:{} (cryptographic authTag verified!)",
            w.ip, w.port
        );
    } else {
        println!(
            "  Wi-Fi Status: Found {} `_remotepairing._tcp` endpoint(s) on LAN (make sure PC & iPhone are on the same Wi-Fi).",
            found.len()
        );
    }
    println!();
    println!("You can now unplug the USB cable and run:");
    println!("  idock connect --wifi");
    Ok(())
}

pub(crate) fn run_wifi_forget(udid: &str) -> Result<()> {
    if forget_wireless_pairing(udid)? {
        println!("Removed saved wireless pairing record for UDID {udid}.");
    } else {
        println!("No saved wireless pairing record found for UDID {udid}.");
    }
    Ok(())
}

pub(crate) fn run_android_wifi_pair(
    rt: &tokio::runtime::Runtime,
    config: &IdockConfig,
    serial_override: Option<&str>,
) -> Result<()> {
    let target_serial = if let Some(s) = serial_override {
        s.to_string()
    } else {
        let devs = rt.block_on(discover_android_devices(config));
        devs.into_iter()
            .find(|d| d.connection == ConnectionType::Usb && !d.unauthorized)
            .map(|d| d.transport_serial)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No ready USB Android device found via ADB. Connect USB Debugging first."
                )
            })?
    };

    let msg = rt.block_on(idock_android::enable_android_wifi_tcpip(
        &target_serial,
        config,
    ))?;
    println!("{msg}");
    Ok(())
}

pub(crate) fn run_android_wireless_pair(
    rt: &tokio::runtime::Runtime,
    config: &IdockConfig,
    endpoint: &str,
    code: &str,
) -> Result<()> {
    let msg = rt.block_on(idock_android::pair_android_wireless_debugging(
        endpoint, code, config,
    ))?;
    println!("{msg}");
    Ok(())
}
