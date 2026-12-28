//! Optional Android ADB + pinned `scrcpy-server v3.2` diagnostic check.
//!
//! Strictly non-intrusive for iOS-only users:
//! - When ADB is not installed and no ADB server is listening, returns `CheckStatus::Skipped`
//!   so iOS-only users never see false warnings or failures.
//! - Never auto-downloads `scrcpy-server` or `platform-tools` without explicit user action.

use crate::model::{CheckLayer, CheckStatus, DiagnosticCheck, FixAction};
use idock_android::{
    discover_adb_binary, find_local_scrcpy_server_path, is_verified_server_at, AdbClient,
    AdbDeviceState, DEFAULT_ADB_ADDR, SCRCPY_SERVER_VERSION,
};
use idock_core::{CapabilityState, IdockConfig};
use std::time::Instant;

pub async fn check_android_adb(config: &IdockConfig) -> (DiagnosticCheck, CapabilityState) {
    let t0 = Instant::now();
    let adb_bin = discover_adb_binary(config.adb_path.as_deref());
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    let server_up = adb.is_server_running().await;

    if adb_bin.is_none() && !server_up {
        let check = DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB & scrcpy-server (Tùy chọn)".into(),
            status: CheckStatus::Skipped,
            summary: "Chưa cài ADB — bỏ qua (chỉ cần nếu muốn điều khiển thêm thiết bị Android; không ảnh hưởng iPhone).".into(),
            details: Some("Install Android Platform-Tools (adb.exe) if you want to control Android phones alongside iPhone.".into()),
            remediation: Some("Tải Android SDK Platform-Tools hoặc đặt đường dẫn `adb_path` trong config.json nếu bạn dùng Android.".into()),
            fix_action: None,
            duration_ms: t0.elapsed().as_millis() as u64,
        };
        return (check, CapabilityState::Unknown);
    }

    let server_ready = if server_up {
        true
    } else {
        adb.ensure_server_if_installed().await.unwrap_or(false)
    };

    let scrcpy_verified = find_local_scrcpy_server_path()
        .as_deref()
        .is_some_and(is_verified_server_at);

    if !server_ready {
        let check = DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB & scrcpy-server".into(),
            status: CheckStatus::Warn,
            summary: "Tìm thấy adb.exe nhưng ADB daemon (127.0.0.1:5037) chưa khởi chạy.".into(),
            details: adb_bin.map(|p| format!("ADB binary: {}", p.display())),
            remediation: Some(
                "Chạy `adb start-server` hoặc cắm thiết bị Android có bật USB Debugging.".into(),
            ),
            fix_action: None,
            duration_ms: t0.elapsed().as_millis() as u64,
        };
        return (check, CapabilityState::RequiresSetup);
    }

    let devices = adb.list_devices().await.unwrap_or_default();
    let ready_count = devices
        .iter()
        .filter(|d| d.state == AdbDeviceState::Device)
        .count();
    let unauth_count = devices
        .iter()
        .filter(|d| d.state == AdbDeviceState::Unauthorized)
        .count();

    if !scrcpy_verified {
        let check = DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB & scrcpy-server".into(),
            status: CheckStatus::Warn,
            summary: format!(
                "ADB sẵn sàng ({ready_count} Android sẵn sàng, {unauth_count} chờ cấp quyền), nhưng thiếu tệp scrcpy-server v{SCRCPY_SERVER_VERSION} đã xác minh SHA-256."
            ),
            details: adb_bin.map(|p| format!("ADB: {}", p.display())),
            remediation: Some(format!(
                "Bấm 'Sửa ngay' (hoặc `idock doctor --fix`) để tải & xác minh SHA-256 cho scrcpy-server v{SCRCPY_SERVER_VERSION}."
            )),
            fix_action: Some(FixAction {
                id: "install_scrcpy_server".into(),
                description: format!("Tải và xác minh SHA-256 cho scrcpy-server v{SCRCPY_SERVER_VERSION}"),
                requires_admin: false,
                command_preview: format!(
                    "Download official scrcpy-server-v{SCRCPY_SERVER_VERSION} (Apache-2.0) + verify SHA-256"
                ),
            }),
            duration_ms: t0.elapsed().as_millis() as u64,
        };
        return (check, CapabilityState::RequiresSetup);
    }

    if unauth_count > 0 {
        let check = DiagnosticCheck {
            code: "E901".into(),
            layer: CheckLayer::L2DiscoveryAndPairing,
            title: "Android ADB & scrcpy-server".into(),
            status: CheckStatus::Warn,
            summary: format!(
                "Phát hiện {unauth_count} thiết bị Android chưa bấm 'Cho phép gỡ lỗi USB' ({ready_count} sẵn sàng)."
            ),
            details: adb_bin.map(|p| format!("ADB: {} · scrcpy-server v{SCRCPY_SERVER_VERSION} OK", p.display())),
            remediation: Some("Mở khóa điện thoại Android và chạm 'Cho phép gỡ lỗi USB' (Allow USB debugging).".into()),
            fix_action: None,
            duration_ms: t0.elapsed().as_millis() as u64,
        };
        return (check, CapabilityState::Available);
    }

    let check = DiagnosticCheck {
        code: "E901".into(),
        layer: CheckLayer::L2DiscoveryAndPairing,
        title: "Android ADB & scrcpy-server".into(),
        status: CheckStatus::Pass,
        summary: format!(
            "ADB (127.0.0.1:5037) & scrcpy-server v{SCRCPY_SERVER_VERSION} sẵn sàng ({ready_count} thiết bị Android)."
        ),
        details: adb_bin.map(|p| format!("ADB: {}", p.display())),
        remediation: None,
        fix_action: None,
        duration_ms: t0.elapsed().as_millis() as u64,
    };
    (check, CapabilityState::Available)
}
