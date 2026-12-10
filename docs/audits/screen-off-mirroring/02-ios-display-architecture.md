# 02 · Kiến trúc hiển thị iOS và mô hình trạng thái

Ứng dụng cập nhật scene/layer. Hệ thống tổng hợp nội dung trong một không gian hiển thị logic rồi có thể cấp output cho scanout hoặc capture theo chính sách của iOS. Đây là mô hình chức năng dùng trong thiết kế, không suy ra stage nội bộ, process name, loại framebuffer hay việc Apple dùng framebuffer riêng cho iPhone Mirroring. Tài liệu công khai về UIKit scenes, external display và ReplayKit xác nhận các lớp API khác nhau. Chúng không cấp quyền host Windows để chỉnh nguồn panel. [R05–R08](17-evidence-and-references.md#r05).

| Trạng thái | Nghĩa vận hành | Bằng chứng quan sát và giới hạn |
|---|---|---|
| **Physical Display Off** | Tấm nền tích hợp ở power state Off do OS/provider có thẩm quyền xác nhận. | Readback rõ ở đúng panel và kiểm chứng lab. Tối quang học là bằng chứng bổ trợ. Ảnh đen hoặc biến mất khỏi stream không đủ. |
| **Display Sleep** | Hệ thống giảm hoặc dừng hiển thị/refresh theo power policy. Term iOS docs khác tùy ngữ cảnh. | Chuẩn hóa theo evidence cụ thể được provider định nghĩa. Không ép sleep = off hoặc lock. |
| **Device Sleep** | Trạng thái tiết kiệm năng lượng cho thiết bị/SoC, có thể ảnh hưởng scheduling/network. | Chỉ report khi có evidence hợp lệ. Stream timeout không xác định được SoC sleep. |
| **Device Locked** | Ranh giới xác thực được iOS áp dụng. Screen có thể sáng Lock Screen hoặc AOD. | Quan sát thao tác khóa và auth UI trong lab hoặc nguồn hệ thống được phép. Không dùng brightness/stream state để suy lock. |
| **Screen Dimmed** | Vẫn hiện nội dung với luminance thấp hơn. | Slider hoặc brightness value trong phạm vi API thiết bị. Không đo được trạng thái IC/tấm nền từ slider. |
| **LCD Backlight Off** | Đèn nền không phát sáng trong khi LCD hoặc display controller có thể còn cấp điện/scanout. | Gate vật lý cho LCD cần phân biệt backlight state với full panel power state. Một màn tối trong video không giúp phân biệt. |
| **OLED Display Power Off** | Power state Off của panel, khác việc từng pixel OLED không phát sáng khi nhận khung đen. | iPhone 14 Pro OLED không có backlight LCD. Readback và optical+control checks riêng. [Thông số Apple](https://support.apple.com/en-us/111849) |
| **Always-On Display** | Lock Screen mờ trên thiết bị hỗ trợ, có thể tự tối hẳn theo ngữ cảnh hệ thống. | Apple mô tả tự tối ví dụ khi úp máy hoặc trong túi. AOD có thể làm plate dark hoặc light ngay khi máy khóa. Không phải display-off session. [Apple](https://support.apple.com/en-gu/109351) |
| **Display Pipeline Active** | Compositor/logical surface vẫn có nội dung tiến triển cho scene được phép. | Xác minh bằng app test có counter/chuyển động và quan sát frame mới, tránh frozen/snapshot. Không đồng nhất với refresh rate phần cứng. |
| **Screen Capture Active** | Capture pipeline còn phát frame mới thuộc đúng nguồn và session. | Capture timestamp/counter, RTP access unit, decode/present và content progress. Không chỉ socket alive. |
| **Remote Interaction Session** | Phiên tương tác được iOS xác thực và cấp quyền, có input routing được phép trong ngữ cảnh. | Cần scope/session và kiểm tác động thật của thao tác trong app được phép. Pairing authorizes một số services riêng, không thay việc mở khóa. |

## Logic kết hợp

```text
Evidence = panel power + device lock + app foreground/progress
         + capture & presented frame + accepted input + session authorization
```

Các thuộc tính có thể chuyển độc lập hoặc bị iOS ràng buộc theo mode. `Off ∧ Awake ∧ ForegroundApp ∧ CaptureFresh ∧ InputApplied` vẫn chưa được kiểm chứng cho CoreDevice. Apple iPhone Mirroring chứng minh iOS có thể hiển thị và tương tác qua **phiên từ xa được ủy quyền trong khi iPhone khóa tại chỗ**. Không có bằng chứng công khai về trạng thái cấp nguồn tấm nền trong mọi tình huống hoặc về việc phiên CoreDevice chia sẻ quyền đó. [R01](17-evidence-and-references.md#r01).

## API công khai và phạm vi

- **Auto-Lock và idle timer.** iOS dim/lock theo người dùng và policy. `UIApplication.isIdleTimerDisabled` chỉ tồn tại trong app iOS đang chạy trong ngữ cảnh phù hợp, giúp app tránh idle sleep khi cần hiển thị. Không phải công tắc global cho host. Có thể bị giới hạn bởi app lifecycle/system policy. Background task hữu hạn không bảo đảm duy trì arbitrary foreground app. [R03/R06](17-evidence-and-references.md#r03).
- **Brightness.** Apple công bố `UIScreen.brightness` trên main screen với thang 0–1, 0 là minimum. Thay đổi từ API còn hiệu lực tới khi lock, sau unlock hệ thống phục hồi thiết lập gốc. Không có cam kết 0 đồng nghĩa tắt panel. iDock Windows không có app process UIKit để truy cập property. [R05](17-evidence-and-references.md#r05).
- **ReplayKit.** Recorder ghi audio/video của app trong phạm vi Apple cấp. Broadcast extension cần một app/broadcast session do người dùng điều khiển. Không có contract tắt panel, ghi nguồn bị bảo vệ hoặc giữ input systemwide qua lock. [R06](17-evidence-and-references.md#r06).
- **External display.** UIKit có scene cho output ngoại vi và Apple hỗ trợ cable/AirPlay tùy thiết bị. External scene app-specific và có lifecycle; không chứng minh tạo được virtual interactive system screen tùy ý từ Windows. Refresh của panel, cadence capture điện thoại, decode và present Windows là bốn phép đo riêng. [R07](17-evidence-and-references.md#r07).
