# 17 · Evidence và references

Ngày truy cập 2026-12-10, múi giờ Asia/Saigon. VERIFIED CODE/UPSTREAM là bằng chứng về hành vi của client hoặc sự mô tả upstream, không tương đương VERIFIED DEVICE. VERIFIED VENDOR áp dụng theo phạm vi hãng công bố. UNKNOWN là thông tin chưa có, UNSUPPORTED là thiếu đường có quyền trong phạm vi đã kiểm. BLOCKED là chưa được phép hoặc thiếu prerequisite kỹ thuật cho bài thử. Không có kết quả đo/PoC vật lý.

## E01
### Snapshot iDock
`git rev-parse HEAD` → `c7cb068dd86273c15f833cf821f55faf7e0a2ae4`, branch `main`, workspace 0.2.0. Đọc `git status --porcelain`, `git diff HEAD`, per-file SHA-256 vào đầu và cuối, Cargo manifests/lock, grep call graph bằng `rg`. Đầu phiên có WMF test/schema/fixture thay đổi từ công việc production readiness. Trong phiên, có thêm cập nhật ngoài phạm vi audit ở lock, toolchain, CI/scripts, manifests và build resources. HEAD giữ nguyên tại lần đối chiếu. Kiểm riêng source Capture/HID/Session không có thay đổi tracked quan sát được, phiên bản idevice đối chiếu tại lần đọc. Audit chỉ ghi file Markdown ở thư mục này. [Baseline](01-current-architecture-audit.md).

## E02
### Code iDock và upstream pin
- `idevice 0.1.68`, git SHA `d32c8189c51c2789496b0768039419c3705498c3` từ `.cargo_vcs_info.json`. Đối chiếu Cargo.lock, local registry và pinned upstream source. [DisplayService client](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/display_stream/client.rs) · [HEVC negotiation](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/display_stream/negotiation.rs).
- `get_media_support_info`, `get_media_stream_server_status`, start video/media, stop media đều là tên wrapper thật. Semantics media source/status theo source, không gán field lạ cho power. [CoreDevice lifecycle](../../../crates/idock-ios/src/coredevice_stream.rs#L321).
- Screen Capture upstream nhận ảnh PNG/JPEG, `OrientationServiceClient` rotate, `ConfigurationServiceClient` public wrappers về UI style, Liquid Glass opacity, color filters, text size và accessibility. Những thao tác đó không có panel dim/off/idle semantics. [Screenshot service](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/screencaptureservices.rs) · [Configuration](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/configuration_service.rs).
- `shairplay 0.13.0` receiver qua route iDock, default builder/video handler. Cùng version nền ở thời điểm đọc. [Pinned upstream](https://github.com/metaneutrons/shairplay-rust/blob/6a5aa82fb9dad8a5c5e4b5a1277e676c0283f8b2/README.md) · [AirPlay source](../../../crates/idock-video/src/airplay.rs#L188).

## E03
### Những gì chưa kiểm chứng
Không bắt đầu session stream, ghép đôi, đổi Developer Mode/DDI, khảo sát live RSD, thử Power/Lock hoặc thay cài đặt. Không có iPhone 14 Pro device evidence, Windows runtime smoke mới, panel instrument, measurements hay sample trace. Apple privacy/feature behavior đọc từ support, UIKit signatures/semantics kiểm qua Apple DocC JSON công khai khi HTML chỉ có JS shell. Không đủ evidence về private panel API trong firmware, độ bền iOS/DDI, wake behavior và authorization khi locked. Cần phê duyệt lab người dùng theo từng thử nghiệm. 

## E04
### Kiểm tra bản bàn giao
Xác nhận 20 Markdown đúng danh sách, 153 liên kết nội bộ hợp lệ, 6 ADR, 8 PoC đủ trường bắt buộc, 7 task có acceptance, 10 validation cases và 12 risks. Không có PoC được ghi PASS. Đối chiếu ref, file hashes và working tree. Các thay đổi song song ở tài liệu phát hành, toolchain và WMF đã ghi tại E01. Không thấy thay đổi các file source CoreDevice, HID, Hub, Window hoặc supervisor ngoài baseline. Ghi chỉ các file của bộ audit, không ghi thông tin định danh thiết bị trong tài liệu.

## R01
### Apple Support iPhone Mirroring
[Use your iPhone from your Mac](https://support.apple.com/en-ca/120421). iOS 18/macOS Sequoia 15 trở lên trong yêu cầu, Apple silicon/T2, 2FA same Apple Account, Wi-Fi/Bluetooth, passcode/proximity/lock và lifetime. Tài liệu không đặc tả transport layer, codec, panel power state hoặc entitlement dành cho bên thứ ba. 

## R02
### Công bố Apple về Continuity
[macOS Sequoia, 2024-09-16](https://www.apple.com/newsroom/2024/09/macos-sequoia-is-available-today/). Tính năng tương tác từ Mac khi iPhone khóa, có thể dùng StandBy. Apple công bố context privacy và các giới hạn trong R01. Quyền truy cập Apple-specific cần xem contract riêng, không infer từ việc thấy service. 

## R03
### Display, lock và Auto-Lock
[Wake, unlock, and lock iPhone, iOS 26](https://support.apple.com/en-gb/guide/iphone/iph5a0b5b9c5/26/ios/26), [Keep the iPhone display on longer](https://support.apple.com/en-mt/guide/iphone/iph7117338a8/ios) và [Adjust brightness and color temperature](https://support.apple.com/en-gu/109351). Xác minh side button lock, cài đặt Auto-Lock, dim AOD. Không dùng thời lượng mặc định hướng dẫn cho mọi build.

## R04
### Hardware display
[iPhone 14 Pro Technical Specifications](https://support.apple.com/en-us/111849) OLED, AOD, ProMotion tới 120 Hz. [iPhone SE 3rd gen Technical Specifications](https://support.apple.com/en-us/111866) LCD. Hai spec không tuyên bố CoreDevice capture cadence hoặc power mode.

## R05
### UIKit brightness và idle timer
[UIScreen.brightness](https://developer.apple.com/documentation/uikit/uiscreen/brightness) và [UIApplication.isIdleTimerDisabled](https://developer.apple.com/documentation/uikit/uiapplication/isidletimerdisabled). Xác nhận text qua [brightness DocC JSON](https://developer.apple.com/tutorials/data/documentation/uikit/uiscreen/brightness.json) và [idle DocC JSON](https://developer.apple.com/tutorials/data/documentation/uikit/uiapplication/isidletimerdisabled.json). App-context, minimum brightness, application idle rules. Không báo khả năng global power.

## R06
### App lifecycle và capture
[Preparing UI for background](https://developer.apple.com/documentation/uikit/preparing-your-ui-to-run-in-the-background), [Extending background execution](https://developer.apple.com/documentation/uikit/extending-your-app-s-background-execution-time), [RPScreenRecorder](https://developer.apple.com/documentation/replaykit/rpscreenrecorder). Scenes có lifecycle riêng, app nền có thể suspend, recording scope và restrictions. Không bảo đảm render app bất kỳ khi iOS khóa.

## R07
### External display
[Apple TN3187](https://developer.apple.com/documentation/technotes/tn3187-migrating-to-the-uikit-scene-based-life-cycle) và [windowExternalDisplayNonInteractive](https://developer.apple.com/documentation/uikit/uiscenesession/role-swift.struct/windowexternaldisplaynoninteractive). OS cấp scene ngoại vi cho app trong điều kiện phù hợp; behavior liên quan scene accessory thay đổi tùy iOS. Capability ngoại vi không là API tắt nguồn tích hợp.

## R08
### AirPlay và Developer Mode
[Use AirPlay to stream or mirror](https://support.apple.com/en-us/102661) và [Enabling Developer Mode on a device](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device). Các đường khác với iPhone Mirroring Apple và phải tôn trọng trust/pairing. Dev Mode không chứng minh quyền quản lý panel.

## R09
### idevice HID upstream
[hid.rs](https://github.com/jkcoxson/idevice/blob/d32c8189c51c2789496b0768039419c3705498c3/idevice/src/services/core_device/hid.rs). Chú thích đầu file mô tả gating khi DisplayService media stream đang active, phân biệt event được daemon nhận với iOS input effect. Dùng như scope hypothesis cho model/build lab, không phải Apple API guarantee.

## R10
### scrcpy
[Device documentation](https://github.com/Genymobile/scrcpy/blob/master/doc/device.md#turn-screen-off), nhánh master quan sát ngày truy cập. Android-specific separate screen power, stay awake and manual wake. Chỉ tham khảo interaction patterns.
