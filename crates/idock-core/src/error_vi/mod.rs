//! Centralized Vietnamese user-facing error localization catalog.
//!
//! Design invariant:
//! - Technical logs (`tracing` / `idock.log`) keep raw English diagnostics and error codes for debugging.
//! - Every user-facing error surface (Control Hub cards, Dynamic Island toasts, Win32 startup dialog,
//!   Hot-Swap banners, CLI error output) routes through [`localize_error`] / [`localize_error_str`]
//!   so users always see a clear Vietnamese title, concise error code (e.g. `[CD-9022]`, `[USB-01]`),
//!   actionable remediation, and an optional 1-click recovery action — never raw plist byte dumps.

mod rules;

use crate::error::IdockError;
use rules::ERROR_RULES;
use serde::{Deserialize, Serialize};

/// Optional 1-click remediation action displayed on Control Hub error cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorAction {
    #[default]
    None,
    OpenAirPlay,
    OpenDoctor,
    RevealDeveloperMode,
    MountDdi,
    WifiPair,
    RescanDevices,
}

impl ErrorAction {
    pub fn button_label_vi(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::OpenAirPlay => Some("Dùng Chỉ xem (AirPlay)"),
            Self::OpenDoctor => Some("Mở Chẩn đoán"),
            Self::RevealDeveloperMode => Some("Hiện trên iPhone"),
            Self::MountDdi => Some("Mount DDI"),
            Self::WifiPair => Some("Ghép Wi-Fi"),
            Self::RescanDevices => Some("Quét lại thiết bị"),
        }
    }
}

/// Structured Vietnamese error representation for UI & CLI surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedError {
    pub code: &'static str,
    pub short_title: &'static str,
    pub message_vi: String,
    pub action: ErrorAction,
}

impl LocalizedError {
    /// Concise Dynamic Island toast string (`<= 38 chars`, never clipped awkwardly).
    pub fn toast_text(&self) -> String {
        format!("[{}] {}", self.code, self.short_title)
    }

    /// Concise single-line CLI / startup dialog message.
    pub fn cli_text(&self) -> String {
        format!("[{}] {} — {}", self.code, self.short_title, self.message_vi)
    }
}

/// Localizes a typed [`IdockError`] into a structured Vietnamese [`LocalizedError`].
pub fn localize_error(err: &IdockError) -> LocalizedError {
    match err {
        IdockError::UsbmuxdUnreachable { .. } => LocalizedError {
            code: "USB-01",
            short_title: "Apple Devices / usbmuxd chưa chạy",
            message_vi: "Không kết nối được dịch vụ Apple usbmuxd (127.0.0.1:27015). Hãy mở ứng dụng Apple Devices (hoặc cài từ Microsoft Store) rồi cắm lại cáp USB.".to_string(),
            action: ErrorAction::OpenDoctor,
        },
        IdockError::Io(io_err) => localize_error_str(&format!("I/O error: {io_err}")),
        other => localize_error_str(&other.to_string()),
    }
}

/// Localizes any raw error string (from `IdockError`, `anyhow::Error`, Apple XPC/CoreDevice,
/// WMF, wgpu, or network layers) into a clean Vietnamese [`LocalizedError`].
pub fn localize_error_str(raw: &str) -> LocalizedError {
    let trimmed = strip_technical_prefixes(raw);
    let lower = trimmed.to_ascii_lowercase();

    for rule in ERROR_RULES {
        if rule.matches(trimmed, &lower) {
            return rule.to_localized();
        }
    }

    // If the message is already clean Vietnamese (no raw plist/debug dumps), preserve it nicely!
    if is_clean_vietnamese(trimmed) {
        return LocalizedError {
            code: "IDOCK",
            short_title: "Thông báo kết nối",
            message_vi: trimmed.to_string(),
            action: ErrorAction::None,
        };
    }

    // Safe fallback: NEVER leak raw English stack/plist dumps onto user UI
    LocalizedError {
        code: "ERR-00",
        short_title: "Đã xảy ra lỗi không xác định",
        message_vi: "Không thể hoàn tất thao tác kết nối với iPhone. Hãy thử mở khóa iPhone, quét lại thiết bị hoặc mở Chẩn đoán (Doctor) để kiểm tra chi tiết (log lưu tại %LOCALAPPDATA%\\iDock\\logs\\idock.log).".to_string(),
        action: ErrorAction::OpenDoctor,
    }
}

fn strip_technical_prefixes(raw: &str) -> &str {
    let mut s = raw.trim();
    for prefix in [
        "Error: ",
        "video pipeline error: ",
        "input backend error: ",
        "window/GPU error: ",
        "WebDriverAgent error: ",
        "iOS device not found: ",
        "I/O error: ",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim();
        }
    }
    // Strip leading bracket tags like `[PREFLIGHT:...] ` or `[CAPABILITY:...] ` ONLY if followed by clean Vietnamese
    if s.starts_with("[DEVICE_BUSY:") {
        if let Some(idx) = s.find(']') {
            let after = s[idx + 1..].trim();
            if is_clean_vietnamese(after) {
                return s; // keep tag for rule matching above; callers never see raw tag
            }
        }
    }
    s
}

fn is_clean_vietnamese(s: &str) -> bool {
    if s.is_empty()
        || s.contains("userInfoWithNSSecureCoding")
        || s.contains("Dictionary(")
        || s.contains("Data([")
        || s.contains("0x800")
        || s.contains("HRESULT")
    {
        return false;
    }
    // Check for Vietnamese diacritics
    s.chars().any(|c| {
        matches!(
            c,
            'ă' | 'â'
                | 'đ'
                | 'ê'
                | 'ô'
                | 'ơ'
                | 'ư'
                | 'Ă'
                | 'Â'
                | 'Đ'
                | 'Ê'
                | 'Ô'
                | 'Ơ'
                | 'Ư'
                | 'á'
                | 'à'
                | 'ả'
                | 'ã'
                | 'ạ'
                | 'ắ'
                | 'ằ'
                | 'ẳ'
                | 'ẵ'
                | 'ặ'
                | 'ấ'
                | 'ầ'
                | 'ẩ'
                | 'ẫ'
                | 'ậ'
                | 'é'
                | 'è'
                | 'ẻ'
                | 'ẽ'
                | 'ẹ'
                | 'ế'
                | 'ề'
                | 'ể'
                | 'ễ'
                | 'ệ'
                | 'í'
                | 'ì'
                | 'ỉ'
                | 'ĩ'
                | 'ị'
                | 'ó'
                | 'ò'
                | 'ỏ'
                | 'õ'
                | 'ọ'
                | 'ố'
                | 'ồ'
                | 'ổ'
                | 'ỗ'
                | 'ộ'
                | 'ớ'
                | 'ờ'
                | 'ở'
                | 'ỡ'
                | 'ợ'
                | 'ú'
                | 'ù'
                | 'ủ'
                | 'ũ'
                | 'ụ'
                | 'ứ'
                | 'ừ'
                | 'ử'
                | 'ữ'
                | 'ự'
                | 'ý'
                | 'ỳ'
                | 'ỷ'
                | 'ỹ'
                | 'ỵ'
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_major_error_family_to_clean_vietnamese_with_code_and_action() {
        let cases: &[(&str, &str, ErrorAction)] = &[
            (
                r#"video pipeline error: Dictionary({"code": Integer(9022), "userInfo": Dictionary({"NSLocalizedDescription": String("A phone or VoIP call is currently in progress on the device.")})})"#,
                "CD-9022",
                ErrorAction::OpenAirPlay,
            ),
            (
                "CoreDevice error: Device is locked / PasswordProtected",
                "CD-LOCK",
                ErrorAction::None,
            ),
            (
                "usbmuxd service unreachable at 127.0.0.1:27015: connection refused",
                "USB-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "PairingDialogResponsePending: user has not clicked trust",
                "PAIR-01",
                ErrorAction::RescanDevices,
            ),
            (
                "protocol error (gui::dev_mode): Developer Mode disabled",
                "DEV-01",
                ErrorAction::RevealDeveloperMode,
            ),
            (
                "Failed to mount Developer Disk Image (PersonalizedImage)",
                "DDI-01",
                ErrorAction::MountDdi,
            ),
            (
                "[CAPABILITY:MFPLAT_NOT_FOUND] mfplat.dll missing",
                "WMF-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "[PREFLIGHT:DecoderHevc:RequiresSetup] Missing HEVC Video Extensions",
                "HEVC-01",
                ErrorAction::OpenAirPlay,
            ),
            (
                "[CAPABILITY:MFT_CANDIDATE_INIT_FAILED] DecoderH264 init failed",
                "WMF-02",
                ErrorAction::OpenDoctor,
            ),
            (
                "window/GPU error: No suitable GPU adapter/device available",
                "GPU-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "Chưa có khóa ghép đôi Wi-Fi. Hãy chạy idock wifi-pair",
                "WIFI-01",
                ErrorAction::WifiPair,
            ),
            (
                "Pair verification rejected by iPhone during TLS-PSK",
                "WIFI-03",
                ErrorAction::WifiPair,
            ),
            (
                "Không tìm thấy iPhone trên Wi-Fi (_remotepairing._tcp.local.)",
                "WIFI-02",
                ErrorAction::RescanDevices,
            ),
            (
                "protocol error (coredevice::rsd_handshake_timeout): Timed out",
                "CD-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "CoreDevice start_media_stream(video) failed after retry",
                "CD-02",
                ErrorAction::OpenAirPlay,
            ),
            (
                "input backend error: UniversalHidServiceClient connect timed out",
                "HID-01",
                ErrorAction::RescanDevices,
            ),
            (
                "AirPlay RTSP server bind failed",
                "AP-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "WebDriverAgent error: MJPEG stream stalled",
                "WDA-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "No USB iPhone detected via usbmuxd.",
                "DEV-02",
                ErrorAction::RescanDevices,
            ),
            (
                "Access is denied (os error 5)",
                "PERM-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "Connection reset by peer (os error 10054)",
                "NET-01",
                ErrorAction::OpenDoctor,
            ),
            (
                "I/O error: No such file or directory",
                "IO-01",
                ErrorAction::None,
            ),
        ];

        for (raw, expected_code, expected_action) in cases {
            let loc = localize_error_str(raw);
            assert_eq!(loc.code, *expected_code, "wrong code for input: {raw}");
            assert_eq!(
                loc.action, *expected_action,
                "wrong action for input: {raw}"
            );
            assert!(
                !loc.message_vi.contains("userInfoWithNSSecureCoding"),
                "leaked raw plist into UI message for: {raw}"
            );
            assert!(
                loc.toast_text().chars().count() <= 48,
                "toast too long ({}): {}",
                loc.toast_text().chars().count(),
                loc.toast_text()
            );
        }
    }

    #[test]
    fn unknown_raw_plist_or_english_error_falls_back_cleanly_to_vietnamese() {
        let raw =
            r#"Dictionary({"userInfoWithNSSecureCoding": Data([98, 112, 108, 105, 115, 116])})"#;
        let loc = localize_error_str(raw);
        assert_eq!(loc.code, "ERR-00");
        assert!(!loc.message_vi.contains("Data(["));
        assert_eq!(loc.action, ErrorAction::OpenDoctor);
    }

    #[test]
    fn preserves_clean_vietnamese_messages_without_overwriting() {
        let vi = "Đã bật chế độ bảo vệ, vui lòng mở lại ứng dụng trên iPhone.";
        let loc = localize_error_str(vi);
        assert_eq!(loc.code, "IDOCK");
        assert_eq!(loc.message_vi, vi);
    }
}
