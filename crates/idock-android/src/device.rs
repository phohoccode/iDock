//! Android device discovery with strict separation of `PhysicalDeviceId` (`ro.serialno`)
//! and `TransportId` (USB serial vs Wi-Fi TCP/IP vs Wireless Debugging TLS) so a phone
//! attached over both USB and Wi-Fi never duplicates in the UI.

use crate::adb::{AdbClient, AdbDeviceEntry, AdbDeviceState};
use crate::wireless::{owned_wifi_endpoints, OwnedWifiEndpointRegistry};
use idock_core::{ConnectionType, DeviceInfo, DevicePlatform, DeviceState, IdockConfig};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use tracing::debug;

/// Parsed Android display refresh-rate capabilities from `dumpsys display`.
/// Explicitly distinguishes `active_refresh_hz` from `max_refresh_hz` so dynamic refresh rate
/// (LTPO / Battery Saver / ColorOS / OneUI / MIUI) is never misrepresented.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AndroidDisplayModes {
    pub active_refresh_hz: Option<u32>,
    pub max_refresh_hz: Option<u32>,
    pub min_refresh_hz: Option<u32>,
    pub is_dynamic_refresh: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidDeviceInfo {
    /// Transport-level ADB serial (`R58M123456A` or `192.168.1.42:5555` or `adb-..._adb-tls-connect._tcp`).
    pub transport_serial: String,
    /// Canonical physical hardware serial (`ro.serialno` / `ro.boot.serialno`) used to deduplicate
    /// USB + Wi-Fi transports belonging to the exact same physical phone.
    pub physical_serial: String,
    pub display_name: String,
    pub model: String,
    pub manufacturer: String,
    pub android_version: String,
    pub sdk_int: Option<u32>,
    pub battery_percent: Option<u8>,
    pub display_modes: AndroidDisplayModes,
    pub connection: ConnectionType,
    pub ip_address: Option<String>,
    pub state: DeviceState,
    pub unauthorized: bool,
}

impl AndroidDeviceInfo {
    pub fn into_core_device_info(self) -> DeviceInfo {
        DeviceInfo {
            udid: self.transport_serial,
            platform: DevicePlatform::Android,
            physical_id: Some(self.physical_serial),
            device_id: None,
            name: self.display_name,
            product_type: Some(self.model),
            ios_version: Some(self.android_version),
            connection: self.connection,
            ip_address: self.ip_address,
            state: self.state,
        }
    }
}

/// Discovers connected Android devices via local ADB server without ever blocking iOS-only users.
/// Returns an empty list cleanly if ADB is not installed or no Android devices are attached.
pub async fn discover_android_devices(config: &IdockConfig) -> Vec<AndroidDeviceInfo> {
    let adb = AdbClient::new(crate::adb::DEFAULT_ADB_ADDR, config.adb_path.clone());
    match adb.ensure_server_if_installed().await {
        Ok(true) => {}
        Ok(false) => {
            debug!("ADB not installed on host; skipping Android discovery cleanly");
            return Vec::new();
        }
        Err(e) => {
            debug!("ADB server startup skipped/failed: {e}");
            return Vec::new();
        }
    }

    // Attach already-paired Android 11+ Wireless Debugging devices advertised via mDNS
    // (`_adb-tls-connect._tcp.local.`). Never enables `adb tcpip` or mutates device settings.
    let _ = crate::wireless::connect_discovered_wireless_debugging(
        &adb,
        std::time::Duration::from_millis(450),
    )
    .await;

    let Ok(entries) = adb.list_devices().await else {
        return Vec::new();
    };

    let (active_entries, stale_owned_to_disconnect) =
        filter_adb_entries_with_ownership(entries, owned_wifi_endpoints(), Instant::now());

    // Prune ONLY debounced offline Wi-Fi endpoints explicitly owned by iDock (never touch
    // Android Studio or external ADB endpoints).
    for stale_ep in stale_owned_to_disconnect {
        let client = adb.clone();
        tokio::spawn(async move {
            match client.disconnect_wifi(&stale_ep).await {
                Ok(msg) => {
                    owned_wifi_endpoints().remove(&stale_ep);
                    debug!("Pruned stale iDock-owned offline ADB Wi-Fi endpoint {stale_ep}: {msg}");
                }
                Err(e) => {
                    debug!("Deferred cleanup of stale ADB Wi-Fi endpoint {stale_ep}: {e}");
                }
            }
        });
    }

    let mut handles = Vec::with_capacity(active_entries.len());
    for entry in active_entries {
        let client = adb.clone();
        handles.push(tokio::spawn(async move {
            enrich_android_entry(&client, entry).await
        }));
    }

    let mut raw_devices = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(Some(info)) = h.await {
            raw_devices.push(info);
        }
    }
    deduplicate_android_transports(raw_devices)
}

/// Filters raw `adb devices -l` entries to eliminate stale `offline` ghost cards (e.g. rotated
/// Android 11+ Wireless Debugging ports) and computes the ownership-verified cleanup list.
pub(crate) fn filter_adb_entries_with_ownership(
    entries: Vec<AdbDeviceEntry>,
    registry: &OwnedWifiEndpointRegistry,
    now: Instant,
) -> (Vec<AdbDeviceEntry>, Vec<String>) {
    let online_wifi_ips: HashSet<String> = entries
        .iter()
        .filter(|e| e.state == AdbDeviceState::Device && e.connection == ConnectionType::Wifi)
        .filter_map(|e| extract_ip_from_serial(&e.serial))
        .collect();

    let mut keep = Vec::with_capacity(entries.len());
    let mut to_disconnect = Vec::new();

    for entry in entries {
        match entry.state {
            AdbDeviceState::Device => {
                if entry.connection == ConnectionType::Wifi {
                    registry.mark_online(&entry.serial);
                }
                keep.push(entry);
            }
            AdbDeviceState::Offline | AdbDeviceState::Other => {
                // Never show stale offline ghost cards (`CPH2251 · Android ?`).
                // Only prune via `host:disconnect` if iDock itself owns this Wi-Fi endpoint
                // and it has remained offline across the debounce window.
                if entry.connection == ConnectionType::Wifi
                    && registry.record_offline_and_should_cleanup(&entry.serial, now)
                {
                    to_disconnect.push(entry.serial);
                }
            }
            AdbDeviceState::Unauthorized => {
                // Suppress stale unauthorized Wi-Fi ghosts if the same IP already has a ready
                // online session (e.g. rotated port). Always surface USB unauthorized devices so
                // the user sees the "Allow USB Debugging" prompt.
                if entry.connection == ConnectionType::Wifi {
                    if let Some(ip) = extract_ip_from_serial(&entry.serial) {
                        if online_wifi_ips.contains(&ip) {
                            continue;
                        }
                    }
                }
                keep.push(entry);
            }
        }
    }

    (keep, to_disconnect)
}

/// Deduplicates multiple online Wi-Fi aliases pointing to the exact same physical Android phone
/// (e.g. mDNS `adb-<serial>-..._adb-tls-connect._tcp` alongside `192.168.x.y:<port>`), while
/// preserving distinct USB + Wi-Fi transports of the same phone and keeping multiple distinct
/// Android phones on the same LAN completely separate.
pub(crate) fn deduplicate_android_transports(
    devices: Vec<AndroidDeviceInfo>,
) -> Vec<AndroidDeviceInfo> {
    let mut best_by_key: HashMap<(String, ConnectionType), AndroidDeviceInfo> = HashMap::new();
    for dev in devices {
        let key = (dev.physical_serial.clone(), dev.connection);
        match best_by_key.get(&key) {
            None => {
                best_by_key.insert(key, dev);
            }
            Some(existing) => {
                let new_score = transport_preference_score(&dev);
                let old_score = transport_preference_score(existing);
                if new_score > old_score {
                    best_by_key.insert(key, dev);
                }
            }
        }
    }
    let mut out: Vec<AndroidDeviceInfo> = best_by_key.into_values().collect();
    out.sort_by(|a, b| {
        a.physical_serial
            .cmp(&b.physical_serial)
            .then_with(|| match (a.connection, b.connection) {
                (ConnectionType::Usb, ConnectionType::Wifi) => std::cmp::Ordering::Less,
                (ConnectionType::Wifi, ConnectionType::Usb) => std::cmp::Ordering::Greater,
                _ => a.transport_serial.cmp(&b.transport_serial),
            })
    });
    out
}

fn transport_preference_score(dev: &AndroidDeviceInfo) -> u8 {
    let mut score = 0u8;
    if dev.state == DeviceState::Ready && !dev.unauthorized {
        score += 10;
    }
    if extract_ip_from_serial(&dev.transport_serial).is_some() {
        // Prefer direct `ip:port` over `_adb-tls-connect._tcp` mDNS alias
        score += 4;
    }
    if dev.battery_percent.is_some() {
        score += 2;
    }
    if dev.android_version != "?" {
        score += 1;
    }
    score
}

async fn enrich_android_entry(adb: &AdbClient, entry: AdbDeviceEntry) -> Option<AndroidDeviceInfo> {
    let fallback_model = entry
        .model
        .clone()
        .unwrap_or_else(|| "Android Device".to_string());
    let ip_guess = extract_ip_from_serial(&entry.serial);

    if entry.state != AdbDeviceState::Device {
        if entry.state != AdbDeviceState::Unauthorized {
            return None;
        }
        return Some(AndroidDeviceInfo {
            // For USB unauthorized, the USB serial IS the hardware serial.
            physical_serial: entry.serial.clone(),
            transport_serial: entry.serial,
            display_name: fallback_model.clone(),
            model: fallback_model,
            manufacturer: String::new(),
            android_version: "?".to_string(),
            sdk_int: None,
            battery_percent: None,
            display_modes: AndroidDisplayModes::default(),
            connection: entry.connection,
            ip_address: ip_guess,
            state: DeviceState::Unauthorized,
            unauthorized: true,
        });
    }

    // Single fast shell invocation fetching all immutable props + battery + display modes in 1 round trip!
    let probe_cmd = concat!(
        "echo SERIAL=$(getprop ro.serialno);",
        "echo BOOTSER=$(getprop ro.boot.serialno);",
        "echo MODEL=$(getprop ro.product.model);",
        "echo MKT=$(getprop ro.product.marketname);",
        "echo MFR=$(getprop ro.product.manufacturer);",
        "echo REL=$(getprop ro.build.version.release);",
        "echo SDK=$(getprop ro.build.version.sdk);",
        "dumpsys battery 2>/dev/null | grep -m1 'level:';",
        "dumpsys display 2>/dev/null | grep -E 'mActiveModeId|mActiveSfDisplayMode|DisplayModeRecord|supportedModes|DisplayDeviceInfo' | head -n 16"
    );
    let raw = match adb.shell(&entry.serial, probe_cmd).await {
        Ok(out) => out,
        Err(e) => {
            // If a Wi-Fi endpoint died mid-scan (e.g. rotated port went offline right after
            // `host:devices-l`), drop it cleanly instead of emitting a ghost `Android ?` card!
            if entry.connection == ConnectionType::Wifi {
                debug!(
                    "Dropping unresponsive Android Wi-Fi endpoint {} during probe: {e}",
                    entry.serial
                );
                return None;
            }
            String::new()
        }
    };
    let parsed = parse_android_probe(&raw);

    // Never fall back to a transient `ip:port` as long-term PhysicalDeviceId if the shell probe
    // returned no real identity on Wi-Fi.
    let hardware_serial = parsed
        .serial
        .or(parsed.boot_serial)
        .filter(|s| !s.is_empty() && s != "unknown")
        .or_else(|| extract_mdns_hardware_serial(&entry.serial));

    let physical_serial = match hardware_serial {
        Some(hw) => hw,
        None if entry.connection == ConnectionType::Usb => entry.serial.clone(),
        None => {
            debug!(
                "Skipping Android Wi-Fi endpoint {} because hardware ro.serialno could not be read",
                entry.serial
            );
            return None;
        }
    };

    let model = parsed
        .market_name
        .or(parsed.model)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_model);
    let manufacturer = parsed.manufacturer.unwrap_or_default();
    let display_name = if !manufacturer.is_empty()
        && !model
            .to_ascii_lowercase()
            .starts_with(&manufacturer.to_ascii_lowercase())
    {
        format!("{manufacturer} {model}")
    } else {
        model.clone()
    };

    Some(AndroidDeviceInfo {
        transport_serial: entry.serial,
        physical_serial,
        display_name,
        model,
        manufacturer,
        android_version: parsed.release.unwrap_or_else(|| "?".to_string()),
        sdk_int: parsed.sdk,
        battery_percent: parsed.battery,
        display_modes: parsed.display_modes,
        connection: entry.connection,
        ip_address: ip_guess,
        state: DeviceState::Ready,
        unauthorized: false,
    })
}

/// Extracts hardware serial from Android 11+ ADB mDNS serials such as
/// `adb-MZ4D8TSGCQ6LKFLR-aBcDeF._adb-tls-connect._tcp`.
pub(crate) fn extract_mdns_hardware_serial(serial: &str) -> Option<String> {
    let rest = serial.strip_prefix("adb-")?;
    let (hw, _) = rest.split_once('-')?;
    if !hw.is_empty() && !hw.contains(':') {
        Some(hw.to_string())
    } else {
        None
    }
}

#[derive(Default)]
struct AndroidProbeProps {
    serial: Option<String>,
    boot_serial: Option<String>,
    model: Option<String>,
    market_name: Option<String>,
    manufacturer: Option<String>,
    release: Option<String>,
    sdk: Option<u32>,
    battery: Option<u8>,
    display_modes: AndroidDisplayModes,
}

/// Queries the Android device's active & supported display refresh rates via `dumpsys display`.
pub async fn query_android_display_modes(adb: &AdbClient, serial: &str) -> AndroidDisplayModes {
    let cmd = "dumpsys display 2>/dev/null | grep -E 'mActiveModeId|mActiveSfDisplayMode|DisplayModeRecord|supportedModes|DisplayDeviceInfo' | head -n 16";
    let raw = adb.shell(serial, cmd).await.unwrap_or_default();
    parse_display_modes_from_dumpsys(&raw)
}

/// Parses active, min, max, and dynamic refresh rates across AOSP 11–15, ColorOS/OPPO,
/// Samsung OneUI, Pixel, and MIUI/HyperOS `dumpsys display` formats.
pub fn parse_display_modes_from_dumpsys(raw: &str) -> AndroidDisplayModes {
    let mut mode_fps_by_id: Vec<(u32, u32)> = Vec::new();
    let mut all_rates: Vec<u32> = Vec::new();
    let mut active_mode_id: Option<u32> = None;
    let mut active_sf_hz: Option<u32> = None;

    for line in raw.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("mActiveModeId=") {
            if let Some(id) = parse_leading_u32(rest) {
                active_mode_id = Some(id);
            }
        }
        if active_mode_id.is_none() {
            if let Some(idx) = trimmed.find("modeId ") {
                if let Some(id) = parse_leading_u32(&trimmed[idx + "modeId ".len()..]) {
                    active_mode_id = Some(id);
                }
            }
        }

        if trimmed.contains("mActiveSfDisplayMode=") {
            if let Some(hz) = extract_f32_after(trimmed, "refreshRate=").and_then(valid_hz) {
                active_sf_hz = Some(hz);
                all_rates.push(hz);
            }
        }

        // Parse every `{id=N, ..., fps=X` mode block (covers DisplayModeRecord & supportedModes)
        let mut cursor = trimmed;
        while let Some(id_pos) = cursor.find("id=") {
            let after_id = &cursor[id_pos + 3..];
            if let Some(id) = parse_leading_u32(after_id) {
                let window_end = after_id.find('}').unwrap_or(after_id.len()).min(180);
                let block = &after_id[..window_end];
                if let Some(hz) = extract_f32_after(block, "fps=").and_then(valid_hz) {
                    if !mode_fps_by_id.iter().any(|&(mid, _)| mid == id) {
                        mode_fps_by_id.push((id, hz));
                    }
                    all_rates.push(hz);
                } else if let Some(hz) = extract_f32_after(block, "refreshRate=").and_then(valid_hz)
                {
                    all_rates.push(hz);
                }
                if let Some(alt_idx) = block.find("alternativeRefreshRates=[") {
                    let alt_rest = &block[alt_idx + "alternativeRefreshRates=[".len()..];
                    if let Some(close) = alt_rest.find(']') {
                        for tok in alt_rest[..close].split(',') {
                            if let Ok(v) = tok.trim().parse::<f32>() {
                                if let Some(hz) = valid_hz(v) {
                                    all_rates.push(hz);
                                }
                            }
                        }
                    }
                }
            }
            cursor = after_id;
        }
    }

    all_rates.sort_unstable();
    all_rates.dedup();

    let active_from_id = active_mode_id
        .and_then(|id| mode_fps_by_id.iter().find(|&&(mid, _)| mid == id))
        .map(|&(_, hz)| hz);
    let active_refresh_hz = active_sf_hz.or(active_from_id);
    let max_refresh_hz = all_rates.iter().copied().max().or(active_refresh_hz);
    let min_refresh_hz = all_rates.iter().copied().min().or(active_refresh_hz);
    let is_dynamic_refresh = all_rates.len() > 1;

    AndroidDisplayModes {
        active_refresh_hz,
        max_refresh_hz,
        min_refresh_hz,
        is_dynamic_refresh,
    }
}

fn valid_hz(v: f32) -> Option<u32> {
    if !v.is_finite() {
        return None;
    }
    let rounded = v.round() as u32;
    if (24..=240).contains(&rounded) {
        Some(rounded)
    } else {
        None
    }
}

fn parse_leading_u32(s: &str) -> Option<u32> {
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}

fn extract_f32_after(s: &str, key: &str) -> Option<f32> {
    let pos = s.find(key)?;
    let rest = &s[pos + key.len()..];
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if num.is_empty() {
        None
    } else {
        num.parse::<f32>().ok()
    }
}

fn parse_android_probe(raw: &str) -> AndroidProbeProps {
    let mut p = AndroidProbeProps::default();
    for line in raw.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("SERIAL=") {
            if !v.trim().is_empty() {
                p.serial = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("BOOTSER=") {
            if !v.trim().is_empty() {
                p.boot_serial = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("MODEL=") {
            if !v.trim().is_empty() {
                p.model = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("MKT=") {
            if !v.trim().is_empty() {
                p.market_name = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("MFR=") {
            if !v.trim().is_empty() {
                p.manufacturer = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("REL=") {
            if !v.trim().is_empty() {
                p.release = Some(v.trim().to_string());
            }
        } else if let Some(v) = line.strip_prefix("SDK=") {
            p.sdk = v.trim().parse::<u32>().ok();
        } else if let Some(v) = line.strip_prefix("level:") {
            p.battery = v.trim().parse::<u8>().ok().map(|b| b.min(100));
        }
    }
    p.display_modes = parse_display_modes_from_dumpsys(raw);
    p
}

pub fn extract_ip_from_serial(serial: &str) -> Option<String> {
    let (host, port) = serial.rsplit_once(':')?;
    if port.parse::<u16>().is_ok() && host.parse::<std::net::IpAddr>().is_ok() {
        Some(host.to_string())
    } else {
        None
    }
}

/// Queries the Android device's current Wi-Fi IPv4 address, prioritizing `wlan0`/`wlan1`
/// ahead of `ip route get` (so VPN/4G interfaces never shadow Wi-Fi) and preferring an IPv4
/// on the same `/24` subnet as this PC when multiple Wi-Fi addresses exist.
pub async fn query_device_wifi_ip(adb: &AdbClient, serial: &str) -> Option<String> {
    let out = adb
        .shell(
            serial,
            "ip -4 addr show wlan0 2>/dev/null; ip -4 addr show wlan1 2>/dev/null; ip -4 route get 1.1.1.1 2>/dev/null",
        )
        .await
        .ok()?;
    let candidates = parse_all_ipv4s_from_ip_output(&out);
    let host_ip = crate::wireless::detect_host_lan_ipv4_for(None);
    pick_best_wifi_ipv4(&candidates, host_ip).map(|ip| ip.to_string())
}

/// Parses all unique non-loopback, non-link-local IPv4 addresses from `ip addr` / `ip route`
/// output while preserving interface priority order (`wlan0` -> `wlan1` -> default route).
pub fn parse_all_ipv4s_from_ip_output(raw: &str) -> Vec<std::net::Ipv4Addr> {
    let mut out = Vec::new();
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    for pair in tokens.windows(2) {
        let candidate = if pair[0] == "inet" {
            pair[1].split('/').next().unwrap_or("")
        } else if pair[0] == "src" {
            pair[1]
        } else {
            continue;
        };
        if let Ok(ip) = candidate.parse::<std::net::Ipv4Addr>() {
            if !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_unspecified()
                && !out.contains(&ip)
            {
                out.push(ip);
            }
        }
    }
    out
}

/// Picks the best Wi-Fi IPv4 candidate: prefers one sharing the PC's `/24` subnet when known,
/// otherwise falls back to the highest-priority Wi-Fi interface IP (`wlan0`).
pub fn pick_best_wifi_ipv4(
    candidates: &[std::net::Ipv4Addr],
    host_ip: Option<std::net::Ipv4Addr>,
) -> Option<std::net::Ipv4Addr> {
    if let Some(host) = host_ip {
        if let Some(&matched) = candidates
            .iter()
            .find(|&&ip| crate::wireless::is_same_ipv4_slash24(ip, host))
        {
            return Some(matched);
        }
    }
    candidates.first().copied()
}

pub fn parse_ipv4_from_ip_output(raw: &str) -> Option<String> {
    parse_all_ipv4s_from_ip_output(raw)
        .into_iter()
        .next()
        .map(|ip| ip.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_android_probe_and_ipv4_route_accurately() {
        let probe = "\
SERIAL=R58M123456A
BOOTSER=R58M123456A
MODEL=Pixel 9 Pro
MKT=
MFR=Google
REL=15
SDK=35
  level: 82
";
        let p = parse_android_probe(probe);
        assert_eq!(p.serial.as_deref(), Some("R58M123456A"));
        assert_eq!(p.model.as_deref(), Some("Pixel 9 Pro"));
        assert_eq!(p.release.as_deref(), Some("15"));
        assert_eq!(p.sdk, Some(35));
        assert_eq!(p.battery, Some(82));

        assert_eq!(
            parse_ipv4_from_ip_output(
                "1.1.1.1 via 192.168.1.1 dev wlan0 src 192.168.1.42 uid 2000"
            ),
            Some("192.168.1.42".to_string())
        );
        assert_eq!(
            parse_ipv4_from_ip_output("    inet 10.0.0.23/24 brd 10.0.0.255 scope global wlan0"),
            Some("10.0.0.23".to_string())
        );
        assert_eq!(
            extract_ip_from_serial("192.168.1.42:37219"),
            Some("192.168.1.42".to_string())
        );

        // Multi-interface output (wlan0 + wlan1 + default route): prefer matching PC /24 subnet
        let multi = "\
    inet 192.168.1.82/24 brd 192.168.1.255 scope global wlan0
    inet 192.168.2.194/24 brd 192.168.2.255 scope global wlan1
1.1.1.1 via 10.0.0.1 dev rmnet0 src 10.0.0.5 uid 2000
";
        let cands = parse_all_ipv4s_from_ip_output(multi);
        assert_eq!(
            pick_best_wifi_ipv4(&cands, Some(std::net::Ipv4Addr::new(192, 168, 2, 152))),
            Some(std::net::Ipv4Addr::new(192, 168, 2, 194))
        );
        assert_eq!(
            pick_best_wifi_ipv4(&cands, Some(std::net::Ipv4Addr::new(192, 168, 99, 10))),
            Some(std::net::Ipv4Addr::new(192, 168, 1, 82))
        );
    }

    #[test]
    fn parses_oppo_coloros_90hz_and_samsung_ltpo_120hz_dumpsys_variants() {
        // Real dumpsys display snippet from OPPO Reno 6 5G (CPH2251, Android 13)
        let oppo = r#"
  DisplayDeviceInfo{"Màn hình tích hợp": uniqueId="local:0", 1080 x 2400, modeId 2, defaultModeId 1, supportedModes [{id=1, width=1080, height=2400, fps=60.0, alternativeRefreshRates=[90.0]}, {id=2, width=1080, height=2400, fps=90.0, alternativeRefreshRates=[60.0]}]}
    mActiveModeId=2
    mActiveSfDisplayMode=DisplayMode{id=1, width=1080, height=2400, refreshRate=90.0}
      DisplayModeRecord{mMode={id=1, width=1080, height=2400, fps=60.0, alternativeRefreshRates=[90.0]}}
      DisplayModeRecord{mMode={id=2, width=1080, height=2400, fps=90.0, alternativeRefreshRates=[60.0]}}
"#;
        let m_oppo = parse_display_modes_from_dumpsys(oppo);
        assert_eq!(m_oppo.active_refresh_hz, Some(90));
        assert_eq!(m_oppo.max_refresh_hz, Some(90));
        assert_eq!(m_oppo.min_refresh_hz, Some(60));
        assert!(m_oppo.is_dynamic_refresh);

        // Samsung OneUI 120 Hz panel running in 60 Hz Battery Saver mode: active != max!
        let samsung_power_save = r#"
    mActiveModeId=2
      DisplayModeRecord{mMode={id=1, width=1440, height=3088, fps=120.00001, alternativeRefreshRates=[24.0, 60.0]}}
      DisplayModeRecord{mMode={id=2, width=1440, height=3088, fps=60.000004}}
"#;
        let m_sam = parse_display_modes_from_dumpsys(samsung_power_save);
        assert_eq!(m_sam.active_refresh_hz, Some(60));
        assert_eq!(m_sam.max_refresh_hz, Some(120));
        assert_eq!(m_sam.min_refresh_hz, Some(24));
        assert!(m_sam.is_dynamic_refresh);
    }

    #[test]
    fn filters_offline_wifi_ghosts_protects_external_adb_and_deduplicates_mdns_aliases() {
        let reg = OwnedWifiEndpointRegistry::new();
        let t0 = Instant::now();
        // iDock owns rotated port 34699; Android Studio owns external port 5555!
        reg.register("192.168.2.194:34699");

        let make_entry =
            |serial: &str, state: AdbDeviceState, conn: ConnectionType| AdbDeviceEntry {
                serial: serial.to_string(),
                state,
                connection: conn,
                model: Some("CPH2251".to_string()),
                device_codename: None,
                product: None,
                transport_id: None,
            };

        let raw_entries = vec![
            make_entry(
                "192.168.2.194:5555",
                AdbDeviceState::Offline,
                ConnectionType::Wifi,
            ),
            make_entry(
                "192.168.2.194:34699",
                AdbDeviceState::Offline,
                ConnectionType::Wifi,
            ),
            make_entry(
                "192.168.2.194:39383",
                AdbDeviceState::Device,
                ConnectionType::Wifi,
            ),
        ];

        // Scan 1: hides BOTH offline ghosts, does NOT disconnect yet (debounce)
        let (kept1, clean1) = filter_adb_entries_with_ownership(raw_entries.clone(), &reg, t0);
        assert_eq!(kept1.len(), 1);
        assert_eq!(kept1[0].serial, "192.168.2.194:39383");
        assert!(clean1.is_empty());

        // Scan 2 after 6s: prunes ONLY iDock-owned 34699, NEVER touches external 5555!
        let (kept2, clean2) = filter_adb_entries_with_ownership(
            raw_entries,
            &reg,
            t0 + std::time::Duration::from_secs(6),
        );
        assert_eq!(kept2.len(), 1);
        assert_eq!(clean2, vec!["192.168.2.194:34699".to_string()]);

        // Deduplicate mDNS alias + ip:port for same physical phone while preserving USB + second phone
        let make_dev = |phys: &str, transport: &str, conn: ConnectionType| AndroidDeviceInfo {
            transport_serial: transport.to_string(),
            physical_serial: phys.to_string(),
            display_name: "OPPO CPH2251".into(),
            model: "CPH2251".into(),
            manufacturer: "OPPO".into(),
            android_version: "13".into(),
            sdk_int: Some(33),
            battery_percent: Some(100),
            display_modes: AndroidDisplayModes::default(),
            connection: conn,
            ip_address: extract_ip_from_serial(transport),
            state: DeviceState::Ready,
            unauthorized: false,
        };

        let deduped = deduplicate_android_transports(vec![
            make_dev(
                "MZ4D8TSGCQ6LKFLR",
                "adb-MZ4D8TSGCQ6LKFLR-xyz._adb-tls-connect._tcp",
                ConnectionType::Wifi,
            ),
            make_dev(
                "MZ4D8TSGCQ6LKFLR",
                "192.168.2.194:39383",
                ConnectionType::Wifi,
            ),
            make_dev("MZ4D8TSGCQ6LKFLR", "MZ4D8TSGCQ6LKFLR", ConnectionType::Usb),
            make_dev("R58M999999B", "192.168.2.210:41234", ConnectionType::Wifi),
        ]);
        assert_eq!(deduped.len(), 3); // OPPO USB + OPPO Wi-Fi (ip:port preferred) + Samsung Wi-Fi
        assert!(deduped
            .iter()
            .any(|d| d.physical_serial == "MZ4D8TSGCQ6LKFLR"
                && d.connection == ConnectionType::Wifi
                && d.transport_serial == "192.168.2.194:39383"));
        assert!(deduped.iter().any(
            |d| d.physical_serial == "MZ4D8TSGCQ6LKFLR" && d.connection == ConnectionType::Usb
        ));
        assert!(deduped
            .iter()
            .any(|d| d.physical_serial == "R58M999999B" && d.connection == ConnectionType::Wifi));
        assert_eq!(
            extract_mdns_hardware_serial("adb-MZ4D8TSGCQ6LKFLR-aBcDeF._adb-tls-connect._tcp"),
            Some("MZ4D8TSGCQ6LKFLR".to_string())
        );
    }
}
