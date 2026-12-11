use super::{ErrorAction, LocalizedError};

pub(super) struct ErrorRule {
    pub(super) any_of: &'static [&'static str],
    pub(super) exclude_any: &'static [&'static str],
    pub(super) extra: Option<fn(trimmed: &str, lower: &str) -> bool>,
    pub(super) code: &'static str,
    pub(super) short_title: &'static str,
    pub(super) message_vi: &'static str,
    pub(super) action: ErrorAction,
}

impl ErrorRule {
    pub(super) fn matches(&self, trimmed: &str, lower: &str) -> bool {
        if self.exclude_any.iter().any(|needle| lower.contains(needle)) {
            return false;
        }
        self.any_of.iter().any(|needle| lower.contains(needle))
            || self.extra.is_some_and(|pred| pred(trimmed, lower))
    }

    pub(super) fn to_localized(&self) -> LocalizedError {
        LocalizedError {
            code: self.code,
            short_title: self.short_title,
            message_vi: self.message_vi.to_string(),
            action: self.action,
        }
    }
}

fn match_call_in_progress_9022(trimmed: &str, lower: &str) -> bool {
    trimmed.contains("Integer(9022)") || (lower.contains("coredevice") && trimmed.contains("9022"))
}

fn match_hevc_codec_issue(_trimmed: &str, lower: &str) -> bool {
    lower.contains("hevc")
        && [
            "codec_absent",
            "capability:",
            "preflight:",
            "no compatible",
            "mft",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
}

/// Ordered priority table for error localization (first match wins).
pub(super) const ERROR_RULES: &[ErrorRule] = &[
    // 1. iPhone busy: active phone / VoIP call (CoreDeviceError 9022)
    ErrorRule {
        any_of: &["call_in_progress", "phone or voip call", "cuộc gọi"],
        exclude_any: &[],
        extra: Some(match_call_in_progress_9022),
        code: "CD-9022",
        short_title: "iPhone đang có cuộc gọi / VoIP",
        message_vi: "iOS chặn chiếu CoreDevice khi đang có cuộc gọi hoặc app VoIP (Zalo, Messenger, Discord, FaceTime...) giữ micro/CallKit. Hãy kết thúc cuộc gọi rồi bấm Kết nối lại, hoặc dùng Chỉ xem (AirPlay).",
        action: ErrorAction::OpenAirPlay,
    },
    // 2. iPhone locked / passcode required
    ErrorRule {
        any_of: &[
            "device_busy:locked",
            "device is locked",
            "unlock the device",
            "passwordprotected",
            "passcode",
            "màn hình iphone đang khóa",
        ],
        exclude_any: &[],
        extra: None,
        code: "CD-LOCK",
        short_title: "Màn hình iPhone đang khóa",
        message_vi: "Hãy mở khóa màn hình iPhone (nhập mật mã/Face ID) rồi bấm Kết nối lại.",
        action: ErrorAction::None,
    },
    // 3. USB Trust / Pairing dialog pending or rejected
    ErrorRule {
        any_of: &[
            "pairingdialogresponsepending",
            "userdeniedpairing",
            "invalidhostid",
            "not paired",
            "untrusted",
            "trust this computer",
        ],
        exclude_any: &[],
        extra: None,
        code: "PAIR-01",
        short_title: "Chưa bấm Tin cậy trên iPhone",
        message_vi: "Hãy mở khóa iPhone, chọn 'Tin cậy máy tính này' khi hộp thoại xuất hiện (hoặc rút cắm lại cáp USB) rồi quét lại.",
        action: ErrorAction::RescanDevices,
    },
    // 4. Developer Mode disabled (AMFI)
    ErrorRule {
        any_of: &[
            "developer mode",
            "chế độ nhà phát triển",
            "gui::dev_mode",
            "devmode",
        ],
        exclude_any: &[],
        extra: None,
        code: "DEV-01",
        short_title: "Chưa bật Chế độ nhà phát triển",
        message_vi: "Điều khiển chuột/phím cần bật Chế độ nhà phát triển trên iPhone (Cài đặt → Quyền riêng tư & Bảo mật → Chế độ nhà phát triển). Nếu bị ẩn hãy bấm 'Hiện trên iPhone', hoặc dùng Chỉ xem (AirPlay).",
        action: ErrorAction::RevealDeveloperMode,
    },
    // 5. Developer Disk Image (DDI) missing / mount failure
    ErrorRule {
        any_of: &[
            "ddi",
            "developer disk image",
            "personalizedimage",
            "imagemounter",
            "cryptex",
        ],
        exclude_any: &[],
        extra: None,
        code: "DDI-01",
        short_title: "Lỗi Developer Disk Image (DDI)",
        message_vi: "Chưa mount được Developer Disk Image cho phiên bản iOS này. Hãy đảm bảo PC có mạng Internet, mở khóa iPhone qua cáp USB rồi bấm Mount DDI.",
        action: ErrorAction::MountDdi,
    },
    // 6. Media Foundation missing (Windows N / mfplat.dll)
    ErrorRule {
        any_of: &[
            "mfplat",
            "mediafoundationplatform",
            "media foundation",
            "media feature pack",
            "mfstartup",
        ],
        exclude_any: &[],
        extra: None,
        code: "WMF-01",
        short_title: "Windows thiếu Media Foundation",
        message_vi: "Máy Windows này chưa có Windows Media Foundation (mfplat.dll). Trên Windows N, hãy cài 'Media Feature Pack' trong Optional Features rồi khởi động lại máy.",
        action: ErrorAction::OpenDoctor,
    },
    // 7. HEVC codec missing / init failed
    ErrorRule {
        any_of: &["decoderhevc", "hevc video extensions", "codec_absent"],
        exclude_any: &[],
        extra: Some(match_hevc_codec_issue),
        code: "HEVC-01",
        short_title: "Thiếu bộ giải mã HEVC Windows",
        message_vi: "Máy tính chưa có bộ giải mã HEVC cho luồng CoreDevice. Hãy cài 'HEVC Video Extensions' từ Microsoft Store, hoặc dùng tạm Chỉ xem (AirPlay).",
        action: ErrorAction::OpenAirPlay,
    },
    // 8. H.264 / WMF MFT initialization or decode failure
    ErrorRule {
        any_of: &[
            "decoderh264",
            "async_only_unsupported",
            "mft_candidate_init_failed",
            "mft_enum_failed",
            "wmf_decode_failed",
            "mft processinput",
        ],
        exclude_any: &[],
        extra: None,
        code: "WMF-02",
        short_title: "Lỗi bộ giải mã video Windows",
        message_vi: "Khởi tạo hoặc giải mã video qua Windows Media Foundation thất bại. Hãy mở Chẩn đoán (Doctor) để kiểm tra driver GPU và bộ giải mã H.264/HEVC.",
        action: ErrorAction::OpenDoctor,
    },
    // 9. Invalid NV12 frame geometry
    ErrorRule {
        any_of: &["invalid_nv12_geometry", "annex-b input buffer"],
        exclude_any: &[],
        extra: None,
        code: "VID-01",
        short_title: "Dữ liệu khung hình NV12 không hợp lệ",
        message_vi: "Bộ giải mã trả về kích thước khung hình NV12 bất thường. Hãy ngắt và kết nối lại phiên chiếu.",
        action: ErrorAction::OpenDoctor,
    },
    // 10. GPU / wgpu / window creation failure
    ErrorRule {
        any_of: &[
            "gpurenderer",
            "no suitable gpu",
            "surface error",
            "create phone window",
            "lỗi cửa sổ gpu",
            "window/gpu error",
            "wgpu",
        ],
        exclude_any: &[],
        extra: None,
        code: "GPU-01",
        short_title: "Không khởi tạo được GPU hiển thị",
        message_vi: "Không mở được bộ kết xuất đồ họa DX12/Vulkan. Hãy cập nhật driver card màn hình rồi kiểm tra lại trong tab Chẩn đoán.",
        action: ErrorAction::OpenDoctor,
    },
    // 10b. Device not found (check BEFORE generic usbmuxd rule, while letting Wi-Fi mDNS errors map to WIFI-02)
    ErrorRule {
        any_of: &[
            "no usb iphone",
            "no iphone detected",
            "ios device not found",
            "không tìm thấy iphone",
            "no ios devices",
        ],
        exclude_any: &["_remotepairing", "trên wi-fi"],
        extra: None,
        code: "DEV-02",
        short_title: "Không tìm thấy iPhone",
        message_vi: "Chưa phát hiện iPhone qua cáp USB hoặc Wi-Fi. Hãy cắm cáp USB (bấm Tin cậy) hoặc đảm bảo iPhone mở sáng trên cùng mạng Wi-Fi rồi bấm Quét lại.",
        action: ErrorAction::RescanDevices,
    },
    // 11. usbmuxd / Apple Mobile Device Service unreachable
    ErrorRule {
        any_of: &["usbmuxd", "127.0.0.1:27015", "applemobiledevice"],
        exclude_any: &[],
        extra: None,
        code: "USB-01",
        short_title: "Dịch vụ USB Apple chưa chạy",
        message_vi: "Không kết nối được usbmuxd (Apple Devices / iTunes). Hãy mở Apple Devices trên Windows hoặc kiểm tra trong tab Chẩn đoán.",
        action: ErrorAction::OpenDoctor,
    },
    // 12. Wi-Fi pairing missing
    ErrorRule {
        any_of: &[
            "chưa có khóa ghép đôi wi-fi",
            "chưa ghép đôi wi-fi",
            "no saved wireless",
            "wifi-pair",
        ],
        exclude_any: &[],
        extra: None,
        code: "WIFI-01",
        short_title: "Chưa ghép đôi Wi-Fi không dây",
        message_vi: "Cắm cáp USB 1 lần duy nhất rồi bấm 'Ghép Wi-Fi' để lưu khóa kết nối không dây cho iPhone này.",
        action: ErrorAction::WifiPair,
    },
    // 13. Wi-Fi pairing revoked / expired / rejected / TLS-PSK auth failure
    ErrorRule {
        any_of: &[
            "wifi_pairing_revoked",
            "pairverifyfailed",
            "pairingrejected",
            "pair verification rejected",
            "validate_pairing",
            "khóa ghép wi-fi hết hạn",
            "hủy ghép đôi wi-fi",
            "tls-psk",
            "authentication failed",
            "handshake failed",
        ],
        exclude_any: &[],
        extra: None,
        code: "WIFI-03",
        short_title: "iPhone đã hủy ghép đôi Wi-Fi",
        message_vi: "Khóa ghép đôi Wi-Fi đã bị hủy hoặc hết hạn trên iPhone. Hãy cắm cáp USB, mở khóa iPhone rồi bấm 'Ghép Wi-Fi' lại 1 lần.",
        action: ErrorAction::WifiPair,
    },
    // 14. Wi-Fi iPhone not found on mDNS / LAN or asleep during unicast pair-verify
    ErrorRule {
        any_of: &[
            "_remotepairing",
            "không tìm thấy iphone trên wi-fi",
            "chưa thấy iphone phát wi-fi",
            "mdns",
            "wireless::",
            "device socket io failed",
        ],
        exclude_any: &[],
        extra: None,
        code: "WIFI-02",
        short_title: "Chưa thấy iPhone trên Wi-Fi",
        message_vi: "Chưa kết nối được iPhone qua Wi-Fi (màn hình iPhone có thể đang tắt/ngủ hoặc khác mạng Wi-Fi). Hãy mở sáng màn hình iPhone, đảm bảo chung mạng Wi-Fi rồi bấm Quét lại.",
        action: ErrorAction::RescanDevices,
    },
    // 15. AirPlay receiver / port conflict
    ErrorRule {
        any_of: &["airplay", "shairplay", "rtsp"],
        exclude_any: &[],
        extra: None,
        code: "AP-01",
        short_title: "Lỗi máy chủ nhận AirPlay",
        message_vi: "Không khởi chạy được dịch vụ AirPlay (cổng 7000/7100 có thể đang bị ứng dụng khác chiếm hoặc tường lửa chặn). Hãy kiểm tra trong Chẩn đoán.",
        action: ErrorAction::OpenDoctor,
    },
    // 16. CoreDevice RSD / Tunnel / Proxy errors
    ErrorRule {
        any_of: &["coredevice::", "rsd", "cdtunnel", "coredeviceproxy"],
        exclude_any: &[],
        extra: None,
        code: "CD-01",
        short_title: "Không mở được đường hầm CoreDevice",
        message_vi: "Thiết lập đường hầm CoreDevice/RSD tới iPhone thất bại. Hãy mở khóa iPhone, kiểm tra cáp USB hoặc cùng mạng Wi-Fi rồi thử lại.",
        action: ErrorAction::OpenDoctor,
    },
    // 17. CoreDevice DisplayService start/stream errors
    ErrorRule {
        any_of: &[
            "displayservice",
            "start_media_stream",
            "video offer",
            "audio offer",
            "bind video udp",
            "bind audio udp",
            "probestream decoded 0",
        ],
        exclude_any: &[],
        extra: None,
        code: "CD-02",
        short_title: "iPhone chưa mở luồng hiển thị",
        message_vi: "Dịch vụ hiển thị CoreDevice trên iPhone không khởi chạy được (phiên cũ đang đóng hoặc iPhone đang bận). Hãy chờ vài giây, mở sáng màn hình iPhone rồi bấm Kết nối lại.",
        action: ErrorAction::OpenAirPlay,
    },
    // 18. HID input errors
    ErrorRule {
        any_of: &[
            "universalhid",
            "indigohid",
            "coredevice hid",
            "live touch worker",
            "hid button",
        ],
        exclude_any: &[],
        extra: None,
        code: "HID-01",
        short_title: "Mất kênh điều khiển chuột/phím",
        message_vi: "Không gửi được tín hiệu điều khiển HID tới iPhone. Hãy kiểm tra kết nối USB/Wi-Fi và kết nối lại phiên chiếu.",
        action: ErrorAction::RescanDevices,
    },
    // 19. WDA / MJPEG errors
    ErrorRule {
        any_of: &["webdriveragent", "wda", "mjpeg", "jpeg decode"],
        exclude_any: &[],
        extra: None,
        code: "WDA-01",
        short_title: "Lỗi luồng tương thích WDA/MJPEG",
        message_vi: "Không kết nối hoặc giải mã được từ WebDriverAgent/MJPEG. Hãy đảm bảo WDA đang chạy trên iPhone hoặc chuyển sang chế độ CoreDevice Zero-WDA.",
        action: ErrorAction::OpenDoctor,
    },
    // 20. Audio errors
    ErrorRule {
        any_of: &["cpal", "wasapi", "audio output"],
        exclude_any: &[],
        extra: None,
        code: "AUD-01",
        short_title: "Lỗi thiết bị âm thanh Windows",
        message_vi: "Không mở được đầu ra âm thanh mặc định của Windows. Hãy kiểm tra loa/tai nghe trong cài đặt âm thanh hệ thống.",
        action: ErrorAction::OpenDoctor,
    },
    // 21. Clipboard errors
    ErrorRule {
        any_of: &["clipboard"],
        exclude_any: &[],
        extra: None,
        code: "CLIP-01",
        short_title: "Lỗi đồng bộ Clipboard",
        message_vi: "Không đọc hoặc ghi được bộ nhớ tạm (Clipboard) của Windows. Hãy thử sao chép lại.",
        action: ErrorAction::None,
    },
    // 22. Permission denied / admin required
    ErrorRule {
        any_of: &[
            "access is denied",
            "access_denied",
            "permissiondenied",
            "permission denied",
        ],
        exclude_any: &[],
        extra: None,
        code: "PERM-01",
        short_title: "Thiếu quyền truy cập hệ thống",
        message_vi: "Windows từ chối quyền thực thi thao tác này. Hãy chạy iDock với quyền Administrator hoặc xác nhận hộp thoại UAC.",
        action: ErrorAction::OpenDoctor,
    },
    // 23. Network / Timeout / Connection reset
    ErrorRule {
        any_of: &[
            "timed out",
            "timeout",
            "hết thời gian",
            "connection refused",
            "forcibly closed",
            "reset by peer",
            "broken pipe",
            "network unreachable",
            "host unreachable",
            "address already in use",
            "os error 100",
        ],
        exclude_any: &[],
        extra: None,
        code: "NET-01",
        short_title: "Hết thời gian hoặc đứt kết nối",
        message_vi: "Kết nối tới iPhone bị gián đoạn hoặc quá thời gian chờ. Hãy kiểm tra màn hình iPhone đang sáng, cùng Wi-Fi hoặc cáp USB ổn định rồi thử lại.",
        action: ErrorAction::OpenDoctor,
    },
    // 24. File / Disk I/O errors
    ErrorRule {
        any_of: &[
            "i/o error",
            "no such file",
            "cannot find the file",
            "disk full",
            "config.json",
        ],
        exclude_any: &[],
        extra: None,
        code: "IO-01",
        short_title: "Lỗi đọc/ghi tệp trên máy tính",
        message_vi: "Không thể đọc hoặc lưu tệp cấu hình/dữ liệu của iDock trên ổ đĩa. Hãy kiểm tra dung lượng ổ C và quyền thư mục AppData.",
        action: ErrorAction::None,
    },
];
