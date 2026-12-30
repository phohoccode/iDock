//! Read-only Windows USB PnP OEM detection for Android troubleshooting.
//!
//! When ADB reports 0 USB Android devices, this module runs `pnputil.exe /enum-devices /connected`
//! (built into Windows 10/11, no Administrator privileges required, `CREATE_NO_WINDOW`) and parses
//! `USB\VID_XXXX` device blocks independently of Windows display language to detect Android phones
//! that are physically connected over USB yet missing their ADB driver or stuck in Charge-only mode.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Structured hint describing a physically connected Android OEM phone seen by Windows USB PnP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidUsbOemHint {
    /// Canonical OEM key matching the UI guide tabs (`samsung`, `xiaomi`, `oppo`, `vivo`, `google`, `other`).
    pub oem_key: String,
    /// Human-readable brand label (e.g. `"Samsung"`, `"Xiaomi / Redmi / POCO"`).
    pub oem_name: String,
    /// 4-character uppercase USB Vendor ID (e.g. `"04E8"`).
    pub vid: String,
    /// True if Windows PnP reports a missing/failed driver (`Problem` / `CM_PROB_FAILED_INSTALL` / `0x1C`).
    pub has_driver_problem: bool,
    /// True if an active ADB / AndroidUsbDeviceClass interface was spotted alongside this VID.
    pub has_adb_interface: bool,
    /// Optional official vendor USB driver URL (only vetted first-party links).
    pub driver_url: Option<String>,
    /// Vetted FixAction ID (`open_oem_usb_driver:samsung`, `open_oem_usb_driver:google`, or `open_windows_optional_updates`).
    pub fix_action_id: String,
}

struct OemSpec {
    vid: &'static str,
    oem_key: &'static str,
    oem_name: &'static str,
    driver_url: Option<&'static str>,
    fix_action_id: &'static str,
}

const ANDROID_USB_OEMS: &[OemSpec] = &[
    OemSpec {
        vid: "04E8",
        oem_key: "samsung",
        oem_name: "Samsung",
        driver_url: Some("https://developer.samsung.com/android-usb-driver"),
        fix_action_id: "open_oem_usb_driver:samsung",
    },
    OemSpec {
        vid: "2717",
        oem_key: "xiaomi",
        oem_name: "Xiaomi / Redmi / POCO",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "22D9",
        oem_key: "oppo",
        oem_name: "OPPO / Realme",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "2A70",
        oem_key: "oppo",
        oem_name: "OnePlus",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "2D95",
        oem_key: "vivo",
        oem_name: "Vivo / iQOO",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "18D1",
        oem_key: "google",
        oem_name: "Google Pixel",
        driver_url: Some("https://developer.android.com/studio/run/win-usb"),
        fix_action_id: "open_oem_usb_driver:google",
    },
    OemSpec {
        vid: "22B8",
        oem_key: "other",
        oem_name: "Motorola",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "12D1",
        oem_key: "other",
        oem_name: "Huawei / Honor",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "0FCE",
        oem_key: "other",
        oem_name: "Sony Xperia",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
    OemSpec {
        vid: "0B05",
        oem_key: "other",
        oem_name: "ASUS",
        driver_url: None,
        fix_action_id: "open_windows_optional_updates",
    },
];

/// Classes belonging to non-phone peripherals (e.g., Samsung T7 SSDs, monitors, keyboards, webcams)
/// so we never falsely claim a Samsung SSD or monitor is an Android phone missing ADB drivers.
const EXCLUDED_NON_PHONE_MARKERS: &[&str] = &[
    "diskdrive",
    "scsia",
    "scsiadapter",
    "usb mass storage",
    "portable ssd",
    "t7 shield",
    "t5 ",
    "monitor",
    "printer",
    "hidclass",
    "keyboard",
    "mouse",
    "audioendpoint",
    "bluetooth",
    "camera",
    "image",
    "biometric",
    "net",
    "nvme",
    "cdrom",
    "{4d36e967-", // DiskDrive GUID
    "{4d36e96e-", // Monitor GUID
    "{4d36e979-", // Printer GUID
    "{745a17a0-", // HIDClass GUID
    "{4d36e96b-", // Keyboard GUID
    "{4d36e96f-", // Mouse GUID
    "{e0cbf06c-", // Bluetooth GUID
    "{ca3e7ab9-", // Camera GUID
];

/// Positive mobile / ADB / MTP / composite / unknown-driver indicators.
const MOBILE_OR_ADB_MARKERS: &[&str] = &[
    "wpd",
    "androidusbdeviceclass",
    "adb interface",
    "android adb",
    "android composite",
    "android phone",
    "samsung mobile",
    "galaxy",
    "mtp",
    "usb composite device",
    "usbdevice",
    "modem",
    "ports",
    "unknown",
    "{eec5ad98-", // WPD (MTP) GUID
    "{3f966bd9-", // AndroidUsbDeviceClass GUID
    "{88bae032-", // USBDevice (WinUSB) GUID
    "{36fc9e60-", // USB controller/composite GUID
    "{4d36e96d-", // Modem GUID (Samsung Mobile USB Modem)
    "{4d36e978-", // Ports GUID
];

/// Queries Windows PnP (`pnputil.exe /enum-devices /connected`) for physically attached Android OEM
/// USB devices. Returns an empty vector on non-Windows platforms or if `pnputil` is unavailable.
pub fn detect_connected_android_usb_oems() -> Vec<AndroidUsbOemHint> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let Ok(out) = Command::new("pnputil.exe")
            .args(["/enum-devices", "/connected"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            return Vec::new();
        };
        if !out.status.success() {
            return Vec::new();
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        parse_pnputil_connected_android_oems(&stdout)
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

/// Extracts a 4-hex-char USB Vendor ID from a `USB\VID_XXXX` instance line (case-insensitive).
/// Deliberately ignores `HID\VID_...`, `BTH\...`, `USBSTOR\...`, etc.
fn extract_usb_vid(block_upper: &str) -> Option<String> {
    for line in block_upper.lines() {
        let Some(pos) = line.find("USB\\VID_") else {
            continue;
        };
        // Reject USBSTOR\ or HID\ prefixes immediately before "USB\VID_"
        if pos > 0 {
            let prev = line.as_bytes()[pos - 1];
            if prev.is_ascii_alphanumeric() || prev == b'_' {
                continue;
            }
        }
        let vid_start = pos + "USB\\VID_".len();
        if line.len() >= vid_start + 4 {
            let candidate = &line[vid_start..vid_start + 4];
            if candidate.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

fn block_is_problem(block_lower: &str) -> bool {
    // Locale-independent signals: CM_PROB_*, hex 0x1c (Code 28: driver not installed),
    // or English `Status: Problem` / `Problem Code:`.
    block_lower.contains("cm_prob_")
        || block_lower.contains("status:") && block_lower.contains("problem")
        || block_lower.contains("problem code:")
        || block_lower.contains("0x0000001c")
        || block_lower.contains("0x1c")
}

fn block_is_adb_interface(block_lower: &str) -> bool {
    block_lower.contains("androidusbdeviceclass")
        || block_lower.contains("adb interface")
        || block_lower.contains("android adb")
        || block_lower.contains("{3f966bd9-")
        || block_lower.contains("ssudbus")
}

fn block_looks_like_mobile_device(block_lower: &str, has_problem: bool) -> bool {
    if EXCLUDED_NON_PHONE_MARKERS
        .iter()
        .any(|m| block_lower.contains(m))
    {
        return false;
    }
    // A USB device with a known Android OEM VID and an active Windows driver problem (e.g. Code 28
    // on an unrecognized interface with no Class Name yet) is a primary target for this detector.
    if has_problem {
        return true;
    }
    MOBILE_OR_ADB_MARKERS
        .iter()
        .any(|m| block_lower.contains(m))
}

/// Pure, testable parser for `pnputil.exe /enum-devices /connected` stdout.
pub fn parse_pnputil_connected_android_oems(stdout: &str) -> Vec<AndroidUsbOemHint> {
    let normalized = stdout.replace("\r\n", "\n");
    let mut by_vid: BTreeMap<String, AndroidUsbOemHint> = BTreeMap::new();

    for raw_block in normalized.split("\n\n") {
        let block = raw_block.trim();
        if block.is_empty() {
            continue;
        }
        let block_upper = block.to_ascii_uppercase();
        let Some(vid) = extract_usb_vid(&block_upper) else {
            continue;
        };
        let Some(spec) = ANDROID_USB_OEMS.iter().find(|s| s.vid == vid) else {
            continue;
        };
        let block_lower = block.to_ascii_lowercase();
        let has_problem = block_is_problem(&block_lower);
        let has_adb = block_is_adb_interface(&block_lower);
        if !has_adb && !block_looks_like_mobile_device(&block_lower, has_problem) {
            continue;
        }

        let entry = by_vid
            .entry(vid.clone())
            .or_insert_with(|| AndroidUsbOemHint {
                oem_key: spec.oem_key.to_string(),
                oem_name: spec.oem_name.to_string(),
                vid: vid.clone(),
                has_driver_problem: false,
                has_adb_interface: false,
                driver_url: spec.driver_url.map(str::to_string),
                fix_action_id: spec.fix_action_id.to_string(),
            });
        entry.has_driver_problem |= has_problem;
        entry.has_adb_interface |= has_adb;
    }

    by_vid.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_samsung_phone_missing_adb_driver_and_ignores_samsung_ssd() {
        let sample = "\
Microsoft PnP Utility

Instance ID:                USB\\VID_04E8&PID_6860\\R5CTC23ETXX
Device Description:         SAMSUNG Mobile USB Composite Device
Class Name:                 USB
Class GUID:                 {36fc9e60-c465-11cf-8056-444553540000}
Status:                     Started

Instance ID:                USB\\VID_04E8&PID_6860&MI_00\\7&12345&0&0000
Device Description:         MTP USB Device
Class Name:                 WPD
Class GUID:                 {eec5ad98-e800-4854-9f88-589f1b61d0f0}
Status:                     Started

Instance ID:                USB\\VID_04E8&PID_6860&MI_01\\7&12345&0&0001
Device Description:         SAMSUNG_Android
Status:                     Problem
Problem Code:               28 (0x0000001C) [CM_PROB_FAILED_INSTALL]

Instance ID:                USB\\VID_04E8&PID_61F5\\S5T712345678
Device Description:         Samsung Portable SSD T7
Class Name:                 DiskDrive
Class GUID:                 {4d36e967-e325-11ce-bfc1-08002be10318}
Status:                     Started
";
        let hints = parse_pnputil_connected_android_oems(sample);
        assert_eq!(hints.len(), 1);
        let s = &hints[0];
        assert_eq!(s.oem_key, "samsung");
        assert_eq!(s.oem_name, "Samsung");
        assert_eq!(s.vid, "04E8");
        assert!(s.has_driver_problem);
        assert!(!s.has_adb_interface);
        assert_eq!(
            s.driver_url.as_deref(),
            Some("https://developer.samsung.com/android-usb-driver")
        );
        assert_eq!(s.fix_action_id, "open_oem_usb_driver:samsung");
    }

    #[test]
    fn ignores_samsung_ssd_or_monitor_when_no_phone_present() {
        let sample = "\
Instance ID:                USB\\VID_04E8&PID_61F5\\S5T712345678
Device Description:         Samsung Portable SSD T7
Class Name:                 DiskDrive
Class GUID:                 {4d36e967-e325-11ce-bfc1-08002be10318}
Status:                     Started

Instance ID:                HID\\VID_04E8&PID_1234\\6&abc
Device Description:         Samsung HID Input
Class Name:                 HIDClass
Status:                     Started
";
        let hints = parse_pnputil_connected_android_oems(sample);
        assert!(hints.is_empty());
    }

    #[test]
    fn detects_xiaomi_and_oppo_in_non_english_pnputil_output() {
        let sample = "\
ID d'instance :             USB\\VID_2717&PID_FF48\\abcd1234
Description :               MTP
GUID de classe :            {eec5ad98-e800-4854-9f88-589f1b61d0f0}

ID d'instance :             USB\\VID_22D9&PID_2765\\efgh5678
Description :               OPPO Mobile
GUID de classe :            {eec5ad98-e800-4854-9f88-589f1b61d0f0}
";
        let hints = parse_pnputil_connected_android_oems(sample);
        assert_eq!(hints.len(), 2);
        assert!(hints
            .iter()
            .any(|h| h.oem_key == "xiaomi" && h.vid == "2717"));
        assert!(hints.iter().any(|h| h.oem_key == "oppo" && h.vid == "22D9"));
    }

    #[test]
    fn detects_google_pixel_driver_url() {
        let sample = "\
Instance ID:                USB\\VID_18D1&PID_4EE7\\28111FDH20001
Device Description:         Pixel 8
Class Name:                 WPD
Class GUID:                 {eec5ad98-e800-4854-9f88-589f1b61d0f0}
Status:                     Started
";
        let hints = parse_pnputil_connected_android_oems(sample);
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0].oem_key, "google");
        assert_eq!(
            hints[0].driver_url.as_deref(),
            Some("https://developer.android.com/studio/run/win-usb")
        );
        assert_eq!(hints[0].fix_action_id, "open_oem_usb_driver:google");
    }
}
