# 03 · CoreDevice DisplayService và HID

## Phạm vi chứng cứ

Đã đọc iDock, crate `idevice 0.1.68` tại SHA `d32c8189c51c2789496b0768039419c3705498c3`, các module `display_stream`, `hid`, `screencaptureservices`, `orientation_service`, `configuration_service`, và tìm call site power/brightness/idle. Đây là source của client công khai do cộng đồng triển khai, không phải specification đầy đủ của iOS server. Không có transcript response từ thiết bị trong audit. Giới hạn kết luận theo phiên bản iOS, RSD scope, permission và transport. [E02](17-evidence-and-references.md#e02).

| Điều được thấy | Evidence | Kết luận |
|---|---|---|
| RSD enumerate service, RemoteXPC connect và invocation | `RsdHandshake`, `RsdService`, `DisplayServiceClient` | VERIFIED trong mã. Service hiện diện là hint, cần quyền và session thực. RSD không cấp quyền systemwide. |
| Media capabilities và server status | `get_media_support_info`, `get_media_stream_server_status` | VERIFIED method tồn tại upstream. iDock gọi support info để lấy kích thước, không gọi status hiện tại. Status ghi cấu hình stream, chưa có schema đáng tin chứa physical panel/lock. Response thực **NOT TESTED**. |
| Start/stop stream | `start_media_stream`, `start_video_output` và `stop_media_stream` | VERIFIED upstream. iDock dùng start_media_stream audio rồi video và stop gọi best effort. `start_video_output` có wrapper nhưng không dùng tuyến hiện tại. Upstream stop đặt `stopAll`. Chỉ thử trên thiết bị lab không có session khác. |
| Option chọn display | `build_start_video_parameters` dùng `CoreDeviceVideoDisplayMode=DisplayByID`, `VideoStreamForDisplayID` | VERIFIED lựa chọn nguồn theo ID. Code hiện truyền 1. Các option đã quan sát không có API tạo display hoặc set physical power. ID cũng không là panel hardware-power ID đã xác minh. |
| HEVC negotiation | `build_screen_video_offer`, HEVC depacketizer, RTP/RTCP | VERIFIED code nhận HEVC. Media stream và transport UUID giúp quy nguồn frame, không mô tả scanout/panel policy. Không kiểm format sẵn sàng bằng một RTCP packet. |
| HID gating | `hid.rs` header: upstream ghi nhận device chỉ định tuyến input khi DisplayService media session active. `start_coredevice_mirror_over_tunnel` giải quyết order bằng start media rồi connect HID. | VERIFIED lời mô tả upstream và thứ tự client, runtime chưa tái hiện. Stream tồn tại là điều kiện được ghi nhận, panel có cần bật thêm và input có đánh thức nó không vẫn UNKNOWN. Bằng chứng không thể suy HID thành công chỉ vì XPC trả hoặc send thành công. |
| Screenshot/orientation | `ScreenCaptureServiceClient::take_screenshot` và `OrientationServiceClient::rotate` upstream | Screenshot là ảnh PNG/JPEG riêng, orientation wrapper gửi yêu cầu xoay. Không chứng minh render tiếp khi off, no wake hay panel readback. iDock chụp PNG từ frame Windows hiện có. |
| SetPanelPower, brightness, wake prevention, event | Scope các client gọi và các module upstream đã liệt kê | UNSUPPORTED trong giao diện đã xác minh của iDock. Sự tồn tại khả năng tương đương trong firmware là UNKNOWN. Không suy từ tên `devicecontrol`, mask `clientSupportedFeatures` hay từ một blob có field chưa giải nghĩa. |

## Thiết kế kiểm chứng có quyền

- Dùng pair/Developer Mode/DDI đã có và user có mặt. Nếu chỉ muốn survey, dùng RSD/service inventory đã được phép và các method **read-only** đã có semantics. Phân biệt PermissionDenied, NotAdvertised, timeout và MediaReady. Không mount DDI, thay pair hoặc start/stop stream trong inventory khi chưa có phê duyệt cho thao tác đó.
- Đọc tài liệu chính thức/upstream cho exact iOS build, connection, quyền và shared session ownership. Một field chưa hiểu chỉ ghi presence/type đã khử dữ liệu trong lab. Không dùng nó làm giả thuyết hết quyền rồi gửi lệnh. Không gửi opcodes giả, thay option bits or HID vendor-defined payload, brute force service names, sửa entitlement, đọc secrets, ép lock hoặc khóa rồi thử nhập mật mã.
- Các giá trị mô tả client trong `CallInfoBlob`, gồm loại `Mac` ở luồng thương lượng media hiện có, là metadata mà iDock gửi. Chúng không chứng minh Apple chấp nhận iDock làm Mac Continuity đã xác thực. [CallInfoBlob usage](../../../crates/idock-ios/src/coredevice_stream.rs#L373).
- Nếu có tài liệu đáng tin chỉ ra API được cấp quyền, yêu cầu contract **set desired state**, readback panel có định danh nguồn rõ, same authorized auth context, không wake khi tương tác hoặc hợp đồng rõ về behavior, restore/expiry an toàn. Không có contract thì dừng tại P1. [PoC](11-proof-of-concept-plan.md).
- Phân biệt `stop_media_stream` với restore. Current method stopAll có phạm vi rộng. Native HID phụ thuộc media, vì vậy teardown trước restore có thể loại mất đường điều khiển. Không dùng nút Lock để bù một trạng thái UNKNOWN. [Recovery](08-display-restoration-recovery.md).
