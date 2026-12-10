# 01 · Audit kiến trúc iDock hiện tại

Mốc đọc `main` tại `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`, workspace `0.2.0`, ngày 2026-12-10. Working tree đang có công việc production readiness về test native media, toolchain, distribution và việc nạp Media Foundation trên Windows. Các delta này được ghi nhận riêng. Chúng không bổ sung API quản lý tấm nền iPhone. Audit đọc working tree, không lấy kết quả kiểm tra WMF làm bằng chứng thiết bị. [E01](17-evidence-and-references.md#e01).

```mermaid
flowchart LR
  GUI["Control Hub"] --> CLI["Session orchestration"]
  TERM["CLI / TUI"] --> CLI
  CLI --> USB["USB CoreDeviceProxy"]
  CLI --> WIFI["Paired Wi-Fi RemotePairing & TLS-PSK"]
  USB --> RSD["Userspace tunnel / RSD"]
  WIFI --> RSD
  RSD --> DS["DisplayService / RemoteXPC"]
  RSD --> HID["Universal HID + Indigo"]
  DS --> RTP["iOS screen-share RTP / HEVC"]
  RTP --> WMF["Windows WMF decode / NV12"]
  WMF --> LATEST["watch latest frame"]
  LATEST --> WIN["wgpu mirror window"]
  WIN --> HID
  CLI --> WDA["WDA HTTP + MJPEG"]
  CLI --> AP["AirPlay chỉ xem"]
  AP --> WMF
  WDA --> LATEST
  WIN --> WDA
```

| Thành phần | File, symbol và thực thi | Điều đã xác minh cho đề tài |
|---|---|---|
| Chuẩn bị CoreDevice Zero-WDA | [gui_backend.rs](../../../crates/idock-cli/src/gui_backend.rs#L233) `start_usb_mirror`; [inspect.rs](../../../crates/idock-ios/src/inspect.rs#L63) `inspect_usb_device` | GUI đọc pairing/profile, kiểm Developer Mode, có thể gọi mount DDI trước khởi tạo. Probe RSD ghi cờ theo tên service, không đọc power hay lock. |
| USB/Wi-Fi, RemoteXPC | [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L294) `start_coredevice_mirror_session`; [wireless.rs](../../../crates/idock-ios/src/wireless.rs#L356) `start_wireless_coredevice_mirror_session` | USB từ CoreDeviceProxy, Wi-Fi từ ghép thiết bị và TLS-PSK, cùng `start_coredevice_mirror_over_tunnel`. RSD tìm endpoint, RemoteXPC xử lý media control. Đây là ranh giới thông tin transport/media, không cấp capability panel. |
| Capture, HEVC | [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L321) | `get_media_support_info` chủ yếu lấy kích thước logic, ID 1 dùng để chọn nội dung video. Mở audio rồi video với session UUID, nhận RTP HEVC từ iPhone. Địa chỉ là trong tunnel, không phải stream phát công khai trên LAN. Module không query nguồn màn hình hay tạo logical display mới. |
| Video transport và refresh | [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L701) | Depacketizer gộp access unit theo RTP marker, queue có giới hạn, RTCP ACK/liveness/keyframe request. Watchdog 7 giây nhìn traffic chung, audio cũng cập nhật mốc. Traffic sống vẫn có thể đi cùng video đứng. |
| WMF và Renderer | [coredevice.rs](../../../crates/idock-video/src/coredevice.rs#L39), [wmf.rs](../../../crates/idock-video/src/wmf.rs#L188), [window lib.rs](../../../crates/idock-window/src/lib.rs#L372), [gpu.rs](../../../crates/idock-window/src/gpu.rs#L695) | Worker WMF giải mã HEVC sang NV12. Working tree mới chọn loader WMF lúc khởi tạo decoder. `watch` lấy frame mới, render ở Windows. Lưu frame cuối trên cửa sổ và redraw có thể trông vẫn hoạt động. Seq tăng chỉ chứng minh decode mới, chưa chứng minh nội dung/thao tác mới. WMF không điều khiển iPhone. |
| Native HID | [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L426), [InputBackend](../../../crates/idock-core/src/input.rs#L40), [window events](../../../crates/idock-window/src/lib.rs#L488) | Universal HID cho touch, Indigo cho edge/touch và phím/nút. Indigo là optional lúc connect. `health_check` trả true, queue Down/Move/Up trả enqueue result. Một số lỗi phím bị bỏ. Chuột scroll map thành thao tác kéo/pinch, chưa chứng minh scroll trên panel off. |
| Nút nguồn và khóa | [CoreDevice press_button](../../../crates/idock-ios/src/coredevice_stream.rs#L219), [WDA press_button](../../../crates/idock-input/src/wda.rs#L278), [PhoneWindow](../../../crates/idock-window/src/lib.rs#L488) | Nút sườn và `Ctrl+Shift+L` gọi `HardwareButton::Lock`. CoreDevice phát Indigo Consumer Power/Lock down/up. WDA gọi `/wda/lock`. Result gửi event không xác minh display On/Off hay unlock. Hub tiles gọi cùng thao tác. |
| AirPlay | [gui_backend.rs](../../../crates/idock-cli/src/gui_backend.rs#L351), [airplay.rs](../../../crates/idock-video/src/airplay.rs#L188) | Receiver shairplay, H.264 hoặc HEVC theo stream, chế độ GUI dùng mock input và không phát audio. Không có API panel, HID native hay kết nối tương đương Apple iPhone Mirroring. |
| WDA | [main.rs](../../../crates/idock-cli/src/main.rs#L668), [wda_launcher.rs](../../../crates/idock-ios/src/wda_launcher.rs#L37), [mjpeg.rs](../../../crates/idock-video/src/mjpeg.rs#L29) | CLI fallback qua signed runner hoặc endpoint có sẵn, input W3C và stream MJPEG, không giữ HEVC/native HID. API iDock đang gọi không có brightness/panel control. |
| Supervisor và lifecycle | [hotswap.rs](../../../crates/idock-cli/src/hotswap.rs#L166), [shutdown CLI](../../../crates/idock-cli/src/main.rs#L964), [Hub event](../../../crates/idock-window/src/hub.rs#L638) | Đổi pump/input giữ cửa sổ và monotonic frame seq. USB upgrade dừng pump cũ, khởi tạo phiên mới. Pump exit mang `()`. Shutdown hiện signal watch và chờ ngắn, chưa có ack khôi phục panel. |
| GUI, hotkeys, settings | [hub.rs](../../../crates/idock-window/src/hub.rs#L1180), [ios_ui.rs](../../../crates/idock-window/src/ios_ui.rs#L81), [config.rs](../../../crates/idock-core/src/config.rs#L30) | Hub có action tiles, mini bar và Lucide. PhoneWindow có nút khung, phím tắt. Không có toggle/flag display power hay brightness. |
| Diagnostics | [checks.rs](../../../crates/idock-diagnostics/src/checks.rs#L422), [telemetry.rs](../../../crates/idock-core/src/telemetry.rs#L97) | Doctor có CoreDevice readiness và DLL check, telemetry có decode/RTT. Không có physical panel, system lock, application liveness, input effect hoặc wake-policy status. |

## Điều xảy ra khi trạng thái iPhone thay đổi

| Can thiệp | iOS chính thức | iDock quan sát được và giới hạn |
|---|---|---|
| Nhấn nút sườn trên iPhone đang mở khóa | iPhone khóa. Màn hình có thể vẫn hiển thị Lock Screen mờ trên máy AOD. [Apple](https://support.apple.com/en-gb/guide/iphone/iph5a0b5b9c5/26/ios/26) | Có thể thấy lock frame, frame dừng hoặc tunnel vẫn sống tùy iOS. **NOT TESTED**. Không replay nút nguồn để cố “restore”, vì input cần phiên đang được iOS cho phép. |
| Timed Auto-Lock | iOS áp dụng cài đặt và policy; lock và dim là các trạng thái phân biệt. [Apple](https://support.apple.com/en-mt/guide/iphone/iph7117338a8/ios) | Không có lock observer hay mã giữ iPhone awake. Host có thể tiếp tục giữ frame cũ. Không kết luận kết quả media/HID khi auto-lock nếu chưa đo. |
| Hạ độ sáng hoặc auto brightness | Thay đổi mức phát sáng khi màn hình vẫn có thể hoạt động. [Apple](https://support.apple.com/en-gu/109351) | Chuỗi HEVC không có sensor đo độ sáng/tấm nền. Tiếp tục có frame và HID là giả thuyết hợp lý khi logical session không đổi, **NOT TESTED** theo model/build. |
| Thiết bị sleep hoặc giao tiếp bị ngắt | Phân biệt với lock. Device có thể tiếp tục một số tác vụ nền theo chính sách. | Timeout hiện phụ thuộc RTP/RTCP, có thể reconnect vô hạn. Không có quyền đảm bảo app đang foreground hoặc mở khóa thay người dùng. |
| Windows sleep/mất decoder | Là lỗi host độc lập panel iPhone. | Đã đọc mismatch watchdog/GUI. Không có kết quả iPhone 14 Pro hoặc đo trạng thái sleep/wake trong audit. |

**Kết luận từ code** — iDock tạo được yêu cầu stream và chuyển input theo route đã ghép. Ranh giới phát hiện power state và điều khiển panel chưa tồn tại. Tình trạng foreground, lock, capture cadence và chấp nhận HID khi tấm nền thực sự tắt đều cần evidence riêng. [Protocol](03-coredevice-protocol-research.md) · [Risks](16-risk-register.md).
