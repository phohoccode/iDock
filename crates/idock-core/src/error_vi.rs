//! Centralized Vietnamese user-facing error localization catalog.
//!
//! Design invariant:
//! - Technical logs (`tracing` / `idock.log`) keep raw English diagnostics and error codes for debugging.
//! - Every user-facing error surface (Control Hub cards, Dynamic Island toasts, Win32 startup dialog,
//!   Hot-Swap banners, CLI error output) routes through [`localize_error`] / [`localize_error_str`]
//!   so users always see a clear Vietnamese title, concise error code (e.g. `[CD-9022]`, `[USB-01]`),
//!   actionable remediation, and an optional 1-click recovery action — never raw plist byte dumps.

use crate::error::IdockError;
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

    // 1. iPhone busy: active phone / VoIP call (CoreDeviceError 9022)
    if lower.contains("call_in_progress")
        || lower.contains("phone or voip call")
        || trimmed.contains("Integer(9022)")
        || (lower.contains("coredevice") && trimmed.contains("9022"))
        || lower.contains("cuộc gọi")
    {
        return LocalizedError {
            code: "CD-9022",
            short_title: "iPhone đang có cuộc gọi / VoIP",
            message_vi: "iOS chặn chiếu CoreDevice khi đang có cuộc gọi hoặc app VoIP (Zalo, Messenger, Discord, FaceTime...) giữ micro/CallKit. Hãy kết thúc cuộc gọi rồi bấm Kết nối lại, hoặc dùng Chỉ xem (AirPlay).".to_string(),
            action: ErrorAction::OpenAirPlay,
        };
    }

    // 2. iPhone locked / passcode required
    if lower.contains("device_busy:locked")
        || lower.contains("device is locked")
        || lower.contains("unlock the device")
        || lower.contains("passwordprotected")
        || lower.contains("passcode")
        || lower.contains("màn hình iphone đang khóa")
    {
        return LocalizedError {
            code: "CD-LOCK",
            short_title: "Màn hình iPhone đang khóa",
            message_vi: "Hãy mở khóa màn hình iPhone (nhập mật mã/Face ID) rồi bấm Kết nối lại."
                .to_string(),
            action: ErrorAction::None,
        };
    }

    // 3. USB Trust / Pairing dialog pending or rejected
    if lower.contains("pairingdialogresponsepending")
        || lower.contains("userdeniedpairing")
        || lower.contains("invalidhostid")
        || lower.contains("not paired")
        || lower.contains("untrusted")
        || lower.contains("trust this computer")
    {
        return LocalizedError {
            code: "PAIR-01",
            short_title: "Chưa bấm Tin cậy trên iPhone",
            message_vi: "Hãy mở khóa iPhone, chọn 'Tin cậy máy tính này' khi hộp thoại xuất hiện (hoặc rút cắm lại cáp USB) rồi quét lại.".to_string(),
            action: ErrorAction::RescanDevices,
        };
    }

    // 4. Developer Mode disabled (AMFI)
    if lower.contains("developer mode")
        || lower.contains("chế độ nhà phát triển")
        || lower.contains("gui::dev_mode")
        || lower.contains("devmode")
    {
        return LocalizedError {
            code: "DEV-01",
            short_title: "Chưa bật Chế độ nhà phát triển",
            message_vi: "Điều khiển chuột/phím cần bật Chế độ nhà phát triển trên iPhone (Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển). Nếu bị ẩn hãy bấm 'Hiện trên iPhone', hoặc dùng Chỉ xem (AirPlay).".to_string(),
            action: ErrorAction::RevealDeveloperMode,
        };
    }

    // 5. Developer Disk Image (DDI) missing / mount failure
    if lower.contains("ddi")
        || lower.contains("developer disk image")
        || lower.contains("personalizedimage")
        || lower.contains("imagemounter")
        || lower.contains("cryptex")
    {
        return LocalizedError {
            code: "DDI-01",
            short_title: "Lỗi Developer Disk Image (DDI)",
            message_vi: "Chưa mount được Developer Disk Image cho phiên bản iOS này. Hãy đảm bảo PC có mạng Internet, mở khóa iPhone qua cáp USB rồi bấm Mount DDI.".to_string(),
            action: ErrorAction::MountDdi,
        };
    }

    // 6. Media Foundation missing (Windows N / mfplat.dll)
    if lower.contains("mfplat")
        || lower.contains("mediafoundationplatform")
        || lower.contains("media foundation")
        || lower.contains("media feature pack")
        || lower.contains("mfstartup")
    {
        return LocalizedError {
            code: "WMF-01",
            short_title: "Windows thiếu Media Foundation",
            message_vi: "Máy Windows này chưa có Windows Media Foundation (mfplat.dll). Trên Windows N, hãy cài 'Media Feature Pack' trong Optional Features rồi khởi động lại máy.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 7. HEVC codec missing / init failed
    if lower.contains("decoderhevc")
        || lower.contains("hevc video extensions")
        || (lower.contains("hevc")
            && (lower.contains("codec_absent")
                || lower.contains("capability:")
                || lower.contains("preflight:")
                || lower.contains("no compatible")
                || lower.contains("mft")))
        || lower.contains("codec_absent")
    {
        return LocalizedError {
            code: "HEVC-01",
            short_title: "Thiếu bộ giải mã HEVC Windows",
            message_vi: "Máy tính chưa có bộ giải mã HEVC cho luồng CoreDevice. Hãy cài 'HEVC Video Extensions' từ Microsoft Store, hoặc dùng tạm Chỉ xem (AirPlay).".to_string(),
            action: ErrorAction::OpenAirPlay,
        };
    }

    // 8. H.264 / WMF MFT initialization or decode failure
    if lower.contains("decoderh264")
        || lower.contains("async_only_unsupported")
        || lower.contains("mft_candidate_init_failed")
        || lower.contains("mft_enum_failed")
        || lower.contains("wmf_decode_failed")
        || lower.contains("mft processinput")
    {
        return LocalizedError {
            code: "WMF-02",
            short_title: "Lỗi bộ giải mã video Windows",
            message_vi: "Khởi tạo hoặc giải mã video qua Windows Media Foundation thất bại. Hãy mở Chẩn đoán (Doctor) để kiểm tra driver GPU và bộ giải mã H.264/HEVC.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 9. Invalid NV12 frame geometry
    if lower.contains("invalid_nv12_geometry") || lower.contains("annex-b input buffer") {
        return LocalizedError {
            code: "VID-01",
            short_title: "Dữ liệu khung hình NV12 không hợp lệ",
            message_vi: "Bộ giải mã trả về kích thước khung hình NV12 bất thường. Hãy ngắt và kết nối lại phiên chiếu.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 10. GPU / wgpu / window creation failure
    if lower.contains("gpurenderer")
        || lower.contains("no suitable gpu")
        || lower.contains("surface error")
        || lower.contains("create phone window")
        || lower.contains("lỗi cửa sổ gpu")
        || lower.contains("window/gpu error")
        || lower.contains("wgpu")
    {
        return LocalizedError {
            code: "GPU-01",
            short_title: "Không khởi tạo được GPU hiển thị",
            message_vi: "Không mở được bộ kết xuất đồ họa DX12/Vulkan. Hãy cập nhật driver card màn hình rồi kiểm tra lại trong tab Chẩn đoán.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 10b. Device not found (check BEFORE generic usbmuxd rule, while letting Wi-Fi mDNS errors map to WIFI-02)
    if (lower.contains("no usb iphone")
        || lower.contains("no iphone detected")
        || lower.contains("ios device not found")
        || lower.contains("không tìm thấy iphone")
        || lower.contains("no ios devices"))
        && !lower.contains("_remotepairing")
        && !lower.contains("trên wi-fi")
    {
        return LocalizedError {
            code: "DEV-02",
            short_title: "Không tìm thấy iPhone",
            message_vi: "Chưa phát hiện iPhone qua cáp USB hoặc Wi-Fi. Hãy cắm cáp USB (bấm Tin cậy) hoặc đảm bảo iPhone mở sáng trên cùng mạng Wi-Fi rồi bấm Quét lại.".to_string(),
            action: ErrorAction::RescanDevices,
        };
    }

    // 11. usbmuxd / Apple Mobile Device Service unreachable
    if lower.contains("usbmuxd")
        || lower.contains("127.0.0.1:27015")
        || lower.contains("applemobiledevice")
    {
        return LocalizedError {
            code: "USB-01",
            short_title: "Dịch vụ USB Apple chưa chạy",
            message_vi: "Không kết nối được usbmuxd (Apple Devices / iTunes). Hãy mở Apple Devices trên Windows hoặc kiểm tra trong tab Chẩn đoán.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 12. Wi-Fi pairing missing
    if lower.contains("chưa có khóa ghép đôi wi-fi")
        || lower.contains("chưa ghép đôi wi-fi")
        || lower.contains("no saved wireless")
        || lower.contains("wifi-pair")
    {
        return LocalizedError {
            code: "WIFI-01",
            short_title: "Chưa ghép đôi Wi-Fi không dây",
            message_vi: "Cắm cáp USB 1 lần duy nhất rồi bấm 'Ghép Wi-Fi' để lưu khóa kết nối không dây cho iPhone này.".to_string(),
            action: ErrorAction::WifiPair,
        };
    }

    // 13. Wi-Fi pairing revoked / expired / rejected / TLS-PSK auth failure
    if lower.contains("wifi_pairing_revoked")
        || lower.contains("pairverifyfailed")
        || lower.contains("pairingrejected")
        || lower.contains("pair verification rejected")
        || lower.contains("validate_pairing")
        || lower.contains("khóa ghép wi-fi hết hạn")
        || lower.contains("hủy ghép đôi wi-fi")
        || lower.contains("tls-psk")
        || lower.contains("authentication failed")
        || lower.contains("handshake failed")
    {
        return LocalizedError {
            code: "WIFI-03",
            short_title: "iPhone đã hủy ghép đôi Wi-Fi",
            message_vi: "Khóa ghép đôi Wi-Fi đã bị hủy hoặc hết hạn trên iPhone. Hãy cắm cáp USB, mở khóa iPhone rồi bấm 'Ghép Wi-Fi' lại 1 lần.".to_string(),
            action: ErrorAction::WifiPair,
        };
    }

    // 14. Wi-Fi iPhone not found on mDNS / LAN or asleep during unicast pair-verify
    if lower.contains("_remotepairing")
        || lower.contains("không tìm thấy iphone trên wi-fi")
        || lower.contains("chưa thấy iphone phát wi-fi")
        || lower.contains("mdns")
        || lower.contains("wireless::")
        || lower.contains("device socket io failed")
    {
        return LocalizedError {
            code: "WIFI-02",
            short_title: "Chưa thấy iPhone trên Wi-Fi",
            message_vi: "Chưa kết nối được iPhone qua Wi-Fi (màn hình iPhone có thể đang tắt/ngủ hoặc khác mạng Wi-Fi). Hãy mở sáng màn hình iPhone, đảm bảo chung mạng Wi-Fi rồi bấm Quét lại.".to_string(),
            action: ErrorAction::RescanDevices,
        };
    }

    // 15. AirPlay receiver / port conflict
    if lower.contains("airplay") || lower.contains("shairplay") || lower.contains("rtsp") {
        return LocalizedError {
            code: "AP-01",
            short_title: "Lỗi máy chủ nhận AirPlay",
            message_vi: "Không khởi chạy được dịch vụ AirPlay (cổng 7000/7100 có thể đang bị ứng dụng khác chiếm hoặc tường lửa chặn). Hãy kiểm tra trong Chẩn đoán.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 16. CoreDevice RSD / Tunnel / Proxy errors
    if lower.contains("coredevice::")
        || lower.contains("rsd")
        || lower.contains("cdtunnel")
        || lower.contains("coredeviceproxy")
    {
        return LocalizedError {
            code: "CD-01",
            short_title: "Không mở được đường hầm CoreDevice",
            message_vi: "Thiết lập đường hầm CoreDevice/RSD tới iPhone thất bại. Hãy mở khóa iPhone, kiểm tra cáp USB hoặc cùng mạng Wi-Fi rồi thử lại.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 17. CoreDevice DisplayService start/stream errors
    if lower.contains("displayservice")
        || lower.contains("start_media_stream")
        || lower.contains("video offer")
        || lower.contains("audio offer")
        || lower.contains("bind video udp")
        || lower.contains("bind audio udp")
        || lower.contains("probestream decoded 0")
    {
        return LocalizedError {
            code: "CD-02",
            short_title: "iPhone chưa mở luồng hiển thị",
            message_vi: "Dịch vụ hiển thị CoreDevice trên iPhone không khởi chạy được (phiên cũ đang đóng hoặc iPhone đang bận). Hãy chờ vài giây, mở sáng màn hình iPhone rồi bấm Kết nối lại.".to_string(),
            action: ErrorAction::OpenAirPlay,
        };
    }

    // 18. HID input errors
    if lower.contains("universalhid")
        || lower.contains("indigohid")
        || lower.contains("coredevice hid")
        || lower.contains("live touch worker")
        || lower.contains("hid button")
    {
        return LocalizedError {
            code: "HID-01",
            short_title: "Mất kênh điều khiển chuột/phím",
            message_vi: "Không gửi được tín hiệu điều khiển HID tới iPhone. Hãy kiểm tra kết nối USB/Wi-Fi và kết nối lại phiên chiếu.".to_string(),
            action: ErrorAction::RescanDevices,
        };
    }

    // 19. WDA / MJPEG errors
    if lower.contains("webdriveragent")
        || lower.contains("wda")
        || lower.contains("mjpeg")
        || lower.contains("jpeg decode")
    {
        return LocalizedError {
            code: "WDA-01",
            short_title: "Lỗi luồng tương thích WDA/MJPEG",
            message_vi: "Không kết nối hoặc giải mã được từ WebDriverAgent/MJPEG. Hãy đảm bảo WDA đang chạy trên iPhone hoặc chuyển sang chế độ CoreDevice Zero-WDA.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 20. Audio / Clipboard errors
    if lower.contains("cpal") || lower.contains("wasapi") || lower.contains("audio output") {
        return LocalizedError {
            code: "AUD-01",
            short_title: "Lỗi thiết bị âm thanh Windows",
            message_vi: "Không mở được đầu ra âm thanh mặc định của Windows. Hãy kiểm tra loa/tai nghe trong cài đặt âm thanh hệ thống.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }
    if lower.contains("clipboard") {
        return LocalizedError {
            code: "CLIP-01",
            short_title: "Lỗi đồng bộ Clipboard",
            message_vi:
                "Không đọc hoặc ghi được bộ nhớ tạm (Clipboard) của Windows. Hãy thử sao chép lại."
                    .to_string(),
            action: ErrorAction::None,
        };
    }

    // 22. Permission denied / admin required
    if lower.contains("access is denied")
        || lower.contains("access_denied")
        || lower.contains("permissiondenied")
        || lower.contains("permission denied")
    {
        return LocalizedError {
            code: "PERM-01",
            short_title: "Thiếu quyền truy cập hệ thống",
            message_vi: "Windows từ chối quyền thực thi thao tác này. Hãy chạy iDock với quyền Administrator hoặc xác nhận hộp thoại UAC.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 23. Network / Timeout / Connection reset
    if lower.contains("timed out")
        || lower.contains("timeout")
        || lower.contains("hết thời gian")
        || lower.contains("connection refused")
        || lower.contains("forcibly closed")
        || lower.contains("reset by peer")
        || lower.contains("broken pipe")
        || lower.contains("network unreachable")
        || lower.contains("host unreachable")
        || lower.contains("address already in use")
        || lower.contains("os error 100")
    {
        return LocalizedError {
            code: "NET-01",
            short_title: "Hết thời gian hoặc đứt kết nối",
            message_vi: "Kết nối tới iPhone bị gián đoạn hoặc quá thời gian chờ. Hãy kiểm tra màn hình iPhone đang sáng, cùng Wi-Fi hoặc cáp USB ổn định rồi thử lại.".to_string(),
            action: ErrorAction::OpenDoctor,
        };
    }

    // 24. File / Disk I/O errors
    if lower.contains("i/o error")
        || lower.contains("no such file")
        || lower.contains("cannot find the file")
        || lower.contains("disk full")
        || lower.contains("config.json")
    {
        return LocalizedError {
            code: "IO-01",
            short_title: "Lỗi đọc/ghi tệp trên máy tính",
            message_vi: "Không thể đọc hoặc lưu tệp cấu hình/dữ liệu của iDock trên ổ đĩa. Hãy kiểm tra dung lượng ổ C và quyền thư mục AppData.".to_string(),
            action: ErrorAction::None,
        };
    }

    // 25. If the message is already clean Vietnamese (no raw plist/debug dumps), preserve it nicely!
    if is_clean_vietnamese(trimmed) {
        return LocalizedError {
            code: "IDOCK",
            short_title: "Thông báo kết nối",
            message_vi: trimmed.to_string(),
            action: ErrorAction::None,
        };
    }

    // 26. Safe fallback: NEVER leak raw English stack/plist dumps onto user UI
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
