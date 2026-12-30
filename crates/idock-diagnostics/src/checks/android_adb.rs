//! Multi-layer Android ADB + pinned `scrcpy-server v3.3.4` + device readiness diagnostic checks.
//!
//! Strictly non-intrusive for iOS-only users:
//! - When ADB is not installed and no ADB server is listening, returns `CheckStatus::Skipped`
//!   so iOS-only users never see false warnings or failures.
//! - Never auto-downloads `scrcpy-server` or `platform-tools` without explicit user action.

use super::android_usb_pnp::{detect_connected_android_usb_oems, AndroidUsbOemHint};
use crate::model::{CheckLayer, CheckStatus, DiagnosticCheck, FixAction};
use idock_android::{
    discover_adb_binary, discover_android_devices, find_local_scrcpy_server_path,
    is_verified_server_at, AdbClient, AndroidDeviceInfo, DEFAULT_ADB_ADDR, SCRCPY_SERVER_VERSION,
};
use idock_core::{CapabilityState, ConnectionType, IdockConfig};
use std::time::Instant;

fn oem_control_hint(manufacturer: &str) -> Option<&'static str> {
    let m = manufacturer.trim().to_ascii_lowercase();
    if m.contains("oppo") || m.contains("realme") || m.contains("oneplus") {
        Some(
            "Máy OPPO / Realme / OnePlus: bật thêm 'Tắt giám sát quyền' (Disable permission monitoring) trong Tùy chọn nhà phát triển để điều khiển và tắt màn hình hoạt động đầy đủ.",
        )
    } else if m.contains("xiaomi") || m.contains("redmi") || m.contains("poco") {
        Some(
            "Máy Xiaomi / Redmi / POCO: bật thêm 'Gỡ lỗi USB (Cài đặt bảo mật)' trong Tùy chọn nhà phát triển để điều khiển bằng chuột & bàn phím.",
        )
    } else if m.contains("vivo") || m.contains("iqoo") {
        Some(
            "Máy Vivo / iQOO: bật thêm 'Gỡ lỗi USB (Cài đặt bảo mật)' trong Tùy chọn nhà phát triển nếu cảm ứng từ PC bị chặn.",
        )
    } else if m.contains("samsung") {
        Some(
            "Máy Samsung: nếu mất kết nối cáp USB hoặc không hiện máy trên Windows khác, cần cài Samsung Android USB Driver for Windows và chọn chế độ Truyền tệp (MTP).",
        )
    } else {
        None
    }
}

fn build_oem_usb_missing_driver_fix(hint: &AndroidUsbOemHint) -> FixAction {
    match hint.fix_action_id.as_str() {
        "open_oem_usb_driver:samsung" => FixAction {
            id: "open_oem_usb_driver:samsung".into(),
            description: "Mở trang tải Samsung Android USB Driver for Windows chính hãng".into(),
            requires_admin: false,
            command_preview: "Open https://developer.samsung.com/android-usb-driver".into(),
        },
        "open_oem_usb_driver:google" => FixAction {
            id: "open_oem_usb_driver:google".into(),
            description: "Mở trang tải Google USB Driver chính hãng cho Windows".into(),
            requires_admin: false,
            command_preview: "Open https://developer.android.com/studio/run/win-usb".into(),
        },
        _ => FixAction {
            id: "open_windows_optional_updates".into(),
            description: "Mở Windows Update → Bản cập nhật tùy chọn để cài Android ADB Driver"
                .into(),
            requires_admin: false,
            command_preview: "Open ms-settings:windowsupdate-optionalupdates".into(),
        },
    }
}

fn build_oem_usb_remediation(hint: &AndroidUsbOemHint) -> String {
    match hint.oem_key.as_str() {
        "samsung" => "Máy Samsung trên Windows cần cài thêm 'Samsung Android USB Driver for Windows' (bấm Tự động sửa để mở trang tải chính hãng), sau đó chọn chế độ USB 'Truyền tệp (MTP)', bật Gỡ lỗi USB và cắm lại cáp.".to_string(),
        "xiaomi" => "Máy Xiaomi / Redmi / POCO: đổi USB sang 'Truyền tệp', bật cả 'Gỡ lỗi USB' và 'Gỡ lỗi USB (Cài đặt bảo mật)'. Nếu vẫn chưa nhận, mở Windows Optional Updates để cài driver Android ADB.".to_string(),
        "oppo" => "Máy OPPO / Realme / OnePlus: đổi USB từ 'Chỉ sạc' sang 'Truyền tệp' (máy thường tự reset sau khi rút cáp), bật Gỡ lỗi USB và 'Tắt giám sát quyền'. Nếu vẫn chưa hiện, mở Windows Optional Updates để cài driver ADB.".to_string(),
        "vivo" => "Máy Vivo / iQOO: đổi USB sang 'Truyền tệp', bật 'Gỡ lỗi USB' và 'Gỡ lỗi USB (Cài đặt bảo mật)'. Nếu Windows thiếu driver, mở Windows Optional Updates để cài driver ADB.".to_string(),
        "google" => "Máy Google Pixel: đổi USB sang 'Truyền tệp', bật Gỡ lỗi USB và cài Google USB Driver (bấm Tự động sửa để mở trang chính hãng) hoặc cập nhật driver trong Windows Optional Updates.".to_string(),
        _ => format!(
            "Phát hiện máy {} qua USB nhưng thiếu kết nối ADB: hãy đổi USB sang 'Truyền tệp', bật Gỡ lỗi USB và bấm Tự động sửa để mở Windows Optional Updates cài driver ADB của hãng.",
            hint.oem_name
        ),
    }
}

fn format_android_device_brief(d: &AndroidDeviceInfo) -> String {
    let link = match d.connection {
        ConnectionType::Usb => "USB",
        ConnectionType::Wifi => "Wi-Fi",
        ConnectionType::Mock => "Mock",
    };
    let hz = d
        .display_modes
        .active_refresh_hz
        .or(d.display_modes.max_refresh_hz)
        .map(|v| format!(" · {v}Hz"))
        .unwrap_or_default();
    if d.android_version.is_empty() || d.android_version == "?" {
        format!("{} ({link}{hz})", d.display_name)
    } else {
        format!(
            "{} (Android {} · {link}{hz})",
            d.display_name, d.android_version
        )
    }
}

pub async fn check_android_suite(config: &IdockConfig) -> (Vec<DiagnosticCheck>, CapabilityState) {
    let t0 = Instant::now();
    let adb_bin = discover_adb_binary(config.adb_path.as_deref());
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    let server_up = adb.is_server_running().await;
    let scrcpy_path = find_local_scrcpy_server_path();
    let scrcpy_verified = scrcpy_path.as_deref().is_some_and(is_verified_server_at);

    // Case 1: ADB not installed & server not running (strictly Skipped for iOS-only users)
    if adb_bin.is_none() && !server_up {
        let elapsed = t0.elapsed().as_millis() as u64;
        let checks = vec![
            DiagnosticCheck {
                code: "E901".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android ADB Service (Optional)".into(),
                status: CheckStatus::Skipped,
                summary: "Chưa cài đặt Android Platform-Tools (adb.exe) — chỉ cần nếu bạn dùng điện thoại Android.".into(),
                details: Some("Install Android Platform-Tools (adb.exe) or set adb_path in config.json to enable Android support.".into()),
                remediation: Some("Tải Android Platform-Tools và thêm vào PATH nếu bạn muốn chiếu & điều khiển điện thoại Android.".into()),
                fix_action: None,
                duration_ms: elapsed,
            },
            DiagnosticCheck {
                code: "E902".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Streaming Engine (scrcpy-server)".into(),
                status: if scrcpy_verified {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Skipped
                },
                summary: if scrcpy_verified {
                    format!("Bộ truyền hình ảnh Android (v{SCRCPY_SERVER_VERSION}) đã sẵn sàng.")
                } else {
                    "Chưa tải bộ truyền hình ảnh Android (chỉ cần khi dùng Android).".into()
                },
                details: scrcpy_path.map(|p| format!("Path: {}", p.display())),
                remediation: None,
                fix_action: if scrcpy_verified {
                    None
                } else {
                    Some(FixAction {
                        id: "install_scrcpy_server".into(),
                        description: format!(
                            "Tải và xác minh SHA-256 cho scrcpy-server v{SCRCPY_SERVER_VERSION}"
                        ),
                        requires_admin: false,
                        command_preview: format!(
                            "Download official scrcpy-server-v{SCRCPY_SERVER_VERSION} (Apache-2.0) + verify SHA-256"
                        ),
                    })
                },
                duration_ms: 0,
            },
            DiagnosticCheck {
                code: "E903".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Device & USB Debugging".into(),
                status: CheckStatus::Skipped,
                summary: "Cần cài ADB trước khi quét điện thoại Android.".into(),
                details: None,
                remediation: None,
                fix_action: None,
                duration_ms: 0,
            },
            DiagnosticCheck {
                code: "E904".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Audio & Control Permissions".into(),
                status: CheckStatus::Skipped,
                summary: "Sẽ kiểm tra tự động khi có điện thoại Android kết nối.".into(),
                details: None,
                remediation: None,
                fix_action: None,
                duration_ms: 0,
            },
        ];
        return (checks, CapabilityState::Unknown);
    }

    let server_ready = if server_up {
        true
    } else {
        adb.ensure_server_if_installed().await.unwrap_or(false)
    };

    // E901: ADB binary & local daemon check
    let e901 = if server_ready {
        DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB Service".into(),
            status: CheckStatus::Pass,
            summary: "Dịch vụ kết nối Android (ADB) đang chạy ổn định.".into(),
            details: Some(match &adb_bin {
                Some(p) => format!("ADB binary: {} · endpoint {DEFAULT_ADB_ADDR}", p.display()),
                None => format!("ADB daemon active at {DEFAULT_ADB_ADDR}"),
            }),
            remediation: None,
            fix_action: None,
            duration_ms: t0.elapsed().as_millis() as u64,
        }
    } else {
        DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB Service".into(),
            status: CheckStatus::Fail,
            summary: "Tìm thấy adb.exe nhưng dịch vụ kết nối Android chưa khởi chạy.".into(),
            details: adb_bin
                .as_ref()
                .map(|p| format!("ADB binary: {}", p.display())),
            remediation: Some("Bấm Tự động sửa để khởi chạy dịch vụ kết nối Android ngay.".into()),
            fix_action: Some(FixAction {
                id: "start_adb_server".into(),
                description: "Khởi chạy dịch vụ kết nối Android (ADB server)".into(),
                requires_admin: false,
                command_preview: "adb start-server".into(),
            }),
            duration_ms: t0.elapsed().as_millis() as u64,
        }
    };

    // E902: Verified scrcpy-server v3.3.4 check
    let e902 = if scrcpy_verified {
        DiagnosticCheck {
            code: "E902".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Streaming Engine (scrcpy-server)".into(),
            status: CheckStatus::Pass,
            summary: format!(
                "Bộ truyền hình ảnh Android v{SCRCPY_SERVER_VERSION} đã sẵn sàng và khớp mã kiểm tra toàn vẹn."
            ),
            details: scrcpy_path.map(|p| format!("Verified SHA-256 at {}", p.display())),
            remediation: None,
            fix_action: None,
            duration_ms: 0,
        }
    } else {
        DiagnosticCheck {
            code: "E902".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Streaming Engine (scrcpy-server)".into(),
            status: CheckStatus::Warn,
            summary: format!(
                "Chưa có bộ truyền hình ảnh Android v{SCRCPY_SERVER_VERSION} trên máy."
            ),
            details: Some("Missing verified scrcpy-server binary in local app data.".into()),
            remediation: Some(
                "Bấm Tự động sửa để tải và xác minh tự động trong vài giây.".into(),
            ),
            fix_action: Some(FixAction {
                id: "install_scrcpy_server".into(),
                description: format!(
                    "Tải và xác minh SHA-256 cho scrcpy-server v{SCRCPY_SERVER_VERSION}"
                ),
                requires_admin: false,
                command_preview: format!(
                    "Download official scrcpy-server-v{SCRCPY_SERVER_VERSION} (Apache-2.0) + verify SHA-256"
                ),
            }),
            duration_ms: 0,
        }
    };

    // Discover connected Android devices (USB + Wireless Debugging)
    let t_dev = Instant::now();
    let discovered = if server_ready {
        discover_android_devices(config).await
    } else {
        Vec::new()
    };

    let ready_devs: Vec<&AndroidDeviceInfo> =
        discovered.iter().filter(|d| !d.unauthorized).collect();
    let unauth_devs: Vec<&AndroidDeviceInfo> =
        discovered.iter().filter(|d| d.unauthorized).collect();

    // E903: Android device discovery & USB Debugging authorization
    let e903 = if !server_ready {
        DiagnosticCheck {
            code: "E903".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Device & USB Debugging".into(),
            status: CheckStatus::Skipped,
            summary: "Cần khởi chạy dịch vụ ADB trước khi quét điện thoại Android.".into(),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: t_dev.elapsed().as_millis() as u64,
        }
    } else if !unauth_devs.is_empty() {
        let names = unauth_devs
            .iter()
            .map(|d| d.display_name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        DiagnosticCheck {
            code: "E903".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Device & USB Debugging".into(),
            status: CheckStatus::Warn,
            summary: format!(
                "Phát hiện {} máy Android chưa cấp quyền Gỡ lỗi USB ({names}).",
                unauth_devs.len()
            ),
            details: Some(format!(
                "Authorized: {}, Unauthorized: {}",
                ready_devs.len(),
                unauth_devs.len()
            )),
            remediation: Some(
                "Mở khóa điện thoại Android, chọn 'Luôn cho phép từ máy tính này' rồi bấm Cho phép."
                    .into(),
            ),
            fix_action: None,
            duration_ms: t_dev.elapsed().as_millis() as u64,
        }
    } else if !ready_devs.is_empty() {
        let briefs = ready_devs
            .iter()
            .map(|d| format_android_device_brief(d))
            .collect::<Vec<_>>()
            .join(" · ");
        DiagnosticCheck {
            code: "E903".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Device & USB Debugging".into(),
            status: CheckStatus::Pass,
            summary: format!("Đã sẵn sàng: {briefs}."),
            details: Some(format!(
                "Connected Android transports: {}",
                ready_devs
                    .iter()
                    .map(|d| d.transport_serial.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            remediation: None,
            fix_action: None,
            duration_ms: t_dev.elapsed().as_millis() as u64,
        }
    } else {
        let usb_oem_hints = detect_connected_android_usb_oems();
        if let Some(first_oem) = usb_oem_hints.first() {
            let status_detail = if first_oem.has_driver_problem {
                format!(
                    "Phát hiện điện thoại {} đang cắm USB nhưng Windows báo thiếu/lỗi driver ADB.",
                    first_oem.oem_name
                )
            } else {
                format!(
                    "Phát hiện điện thoại {} qua cáp USB nhưng Windows chưa nhận giao diện ADB.",
                    first_oem.oem_name
                )
            };
            let tech_details = usb_oem_hints
                .iter()
                .map(|h| {
                    format!(
                        "{} (VID_{}, driver_problem={}, adb_if={})",
                        h.oem_name, h.vid, h.has_driver_problem, h.has_adb_interface
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            DiagnosticCheck {
                code: "E903".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Device & USB Debugging".into(),
                status: CheckStatus::Warn,
                summary: status_detail,
                details: Some(format!(
                    "0 Android devices listed by ADB; Windows USB PnP spotted: {tech_details}"
                )),
                remediation: Some(build_oem_usb_remediation(first_oem)),
                fix_action: Some(build_oem_usb_missing_driver_fix(first_oem)),
                duration_ms: t_dev.elapsed().as_millis() as u64,
            }
        } else {
            DiagnosticCheck {
                code: "E903".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Device & USB Debugging".into(),
                status: CheckStatus::Warn,
                summary: "Chưa phát hiện điện thoại Android nào qua USB hoặc Wi-Fi.".into(),
                details: Some("0 Android devices listed by ADB.".into()),
                remediation: Some(
                    "Bật Gỡ lỗi USB, chọn chế độ Truyền tệp (MTP) và dùng cáp truyền dữ liệu. Riêng máy Samsung cần cài thêm Samsung USB Driver for Windows."
                        .into(),
                ),
                fix_action: None,
                duration_ms: t_dev.elapsed().as_millis() as u64,
            }
        }
    };

    // E904: Android 11+ Audio & OEM permission readiness
    let e904 = if ready_devs.is_empty() {
        DiagnosticCheck {
            code: "E904".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android Audio & Control Permissions".into(),
            status: CheckStatus::Skipped,
            summary: "Kết nối điện thoại Android để kiểm tra hỗ trợ âm thanh & quyền điều khiển."
                .into(),
            details: None,
            remediation: None,
            fix_action: None,
            duration_ms: 0,
        }
    } else {
        let low_sdk_names: Vec<String> = ready_devs
            .iter()
            .filter(|d| d.sdk_int.is_some_and(|sdk| sdk < 30))
            .map(|d| format!("{} (Android {})", d.display_name, d.android_version))
            .collect();
        let oem_hints: Vec<&'static str> = {
            let mut v = Vec::new();
            for d in &ready_devs {
                if let Some(h) = oem_control_hint(&d.manufacturer) {
                    if !v.contains(&h) {
                        v.push(h);
                    }
                }
            }
            v
        };
        let details = Some(
            ready_devs
                .iter()
                .map(|d| {
                    format!(
                        "{} (brand={}, sdk={})",
                        d.display_name,
                        d.manufacturer,
                        d.sdk_int
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "?".into())
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
        );

        if !low_sdk_names.is_empty() {
            DiagnosticCheck {
                code: "E904".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Audio & Control Permissions".into(),
                status: CheckStatus::Warn,
                summary: format!(
                    "Thiết bị {} dùng Android cũ hơn 11 nên chỉ hỗ trợ chiếu hình & điều khiển (không hỗ trợ truyền âm thanh sang PC).",
                    low_sdk_names.join(", ")
                ),
                details,
                remediation: oem_hints.first().map(|s| (*s).to_string()),
                fix_action: None,
                duration_ms: 0,
            }
        } else {
            let summary = if oem_hints.is_empty() {
                "Hỗ trợ đầy đủ âm thanh Android (Android 11+) và điều khiển bằng chuột, bàn phím."
                    .into()
            } else {
                "Hỗ trợ đầy đủ âm thanh Android (Android 11+) và điều khiển từ PC.".into()
            };
            DiagnosticCheck {
                code: "E904".into(),
                layer: CheckLayer::L2DiscoveryAndPairing,
                title: "Android Audio & Control Permissions".into(),
                status: CheckStatus::Pass,
                summary,
                details,
                remediation: if oem_hints.is_empty() {
                    None
                } else {
                    Some(oem_hints.join(" "))
                },
                fix_action: None,
                duration_ms: 0,
            }
        }
    };

    let cap = if !server_ready || !scrcpy_verified {
        CapabilityState::RequiresSetup
    } else {
        CapabilityState::Available
    };

    (vec![e901, e902, e903, e904], cap)
}
