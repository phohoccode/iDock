# 08 · Khôi phục hiển thị và sự cố

Đây là release prerequisite cho phương án panel-off nếu phát hiện được provider, chưa có trong iDock. `PhoneWindow::shutdown` hiện gửi bool, `RunningPump::stop_cleanly` dừng session/decoder rồi chờ ngắn, và iOS loop gọi stop media best effort. Không có restore panel acknowledgement hoặc quyền để làm việc đó. [Current lifecycle](01-current-architecture-audit.md).

## Hợp đồng khôi phục

- Gắn ownership vào operation ID + device + generation + provider lease. Ghi nhớ trạng thái trước thao tác và revision. Đổi **desired state** có điều kiện khi session còn quyền. Khi local user wake/đổi setting, cancel ownership. Không đưa màn hình đang On về Off vì state cũ.
- Mọi controlled exit ưu tiên restore trong control channel **trước** `stop_media_stream`. Stop ingest/dispatch user input trước restore nếu cần. Chỉ claim Restored sau readback fresh của đúng peer. Nếu hết timeout vẫn cho đóng, report unknown và hướng dẫn local recovery. Release code phải có typed teardown receipt và limit. Không biến chờ restore thành đóng cửa sổ vô hạn.
- Lỗi network không được làm trôi authority. Nếu có kênh khác của **cùng thiết bị** và iOS vẫn cho phép phục hồi lease, ưu tiên probe rồi restore có scope. Sự tồn tại phiên pairing không đủ. Không phát thêm power button/Home, gửi passcode, thay lock settings hoặc force dim lại.
- **Crash an toàn** cần OS/provider expiry liên kết với phiên (self-expiring lease hoặc lifecycle documented có bằng chứng) **và** đường thao tác vật lý hoạt động. Quan sát timeout, event disconnect, both transport loss và reboot trên hardware. Windows background helper và journal không thể bảo đảm khi host crash/S3/power off. Đừng biến helper thành daemon privileged chỉ để duy trì hidden control.

| Sự kiện | Policy cần triển khai nếu gate mở | Kết quả phải báo |
|---|---|---|
| User chọn Restore/tắt mode | Stop/request relative to owned current revision, verify On, giữ normal mirror nếu vẫn Ready. | Restored → normal. ACK/timeout riêng. |
| Đóng mirror window hoặc thoát iDock | Một teardown coordinator dùng cancellation deadline. Restore trước stop; GUI không block event loop. | Verified, user override, hoặc manual recovery reason. |
| Crash/PID kill | Đường host không chạy. Thiết bị tự hết hạn nếu đã chứng minh; không có lease guarantee thì feature gate fail. | Lần mở sau chỉ nhắc unaudited exit, read-only probe scope. |
| Rút cáp USB | Đang ở mode Off kiểm kênh Wi-Fi đã ghép cho đúng peer. Nếu mất cả link thì dựa vào expiry hoặc thao tác vật lý. | DisplayStateUnknown/RecoveryRequired, input paused. |
| Đứt Wi-Fi | Xử lý tương tự USB và exact identity, tránh retry loop vô hạn. Không đổi sang thiết bị USB bất kỳ. | Terminal recovery state khi quá budget. |
| Windows sleep/suspend/hibernate | Nếu nhận được event trước ngủ, best-effort restore trong policy deadline. Resume invalidate cache, không auto-off. Suspend cưỡng bức giống crash. | Unknown nếu thiếu readback, user phải chọn lại sau xác minh. |
| iPhone Auto-Lock hoặc user lock | Ngừng gửi input ứng dụng. Tôn trọng auth boundary, không restore nếu quyền hết. Có observation hỗ trợ thì chỉ report. | Cần mở khóa trên iPhone, không hiển thị “phục hồi thành công”. |
| Video mất/decoder lỗi | Giữ restore/control path riêng nếu iOS còn cấp quyền. Đánh dấu stale và phục hồi theo ownership trước teardown. | Không tiếp tục thông báo OffActive hoặc “đang điều khiển”. |
| HID bị gián đoạn | Tách lỗi transport ack/routing. Release gesture thuộc epoch cũ nếu thật sự được phép, không tiếp tục queue input bên kia. | User recovery hoặc trở lại normal sau restore. |
| Backend đổi AirPlay/WDA | Restore CoreDevice trước khi chuyển nếu còn đường. Chuỗi mới không kế thừa display lease. | Limit view-only/MJPEG đúng tên. |
| iPhone restart | Treat identity same và session/lease mới, trạng thái trước restart invalid. Không tự phát lại bất kỳ lần tắt nào. | Thiết bị phải auth thông thường; kiểm panel và capability mới. |
| User nhấn nút vật lý | Local takeover kết thúc/cancel mode. Khi không link display quay lại theo điều khiển iOS được kiểm thiết bị. | User override thắng remote. Không suppress local wake. |

**Hướng dẫn khi mất liên lạc** — Dừng phiên trên máy tính nếu cửa sổ còn mở. Dùng thao tác đánh thức bình thường trên iPhone và xác thực trực tiếp khi iOS yêu cầu. Nếu đã tự đổi độ sáng/Auto-Lock, dùng Control Center/Settings để trả lại. Cung cấp chỉ dẫn trước khi kích hoạt vì cửa sổ hoặc PC có thể biến mất. PoC phải xác minh recovery khi mạng hoàn toàn mất, kể cả khi panel vẫn tối. [P6/P7](11-proof-of-concept-plan.md#p6).
