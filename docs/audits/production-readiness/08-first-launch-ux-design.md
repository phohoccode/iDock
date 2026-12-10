# 08 · First launch trong Control Hub

Status Quick Setup đã có Dev Mode, AirPlay, DDI, Wi-Fi pair và cảnh báo Device. Hub event async và toast tái sử dụng được. Startup GPU failure có thể exit trước cửa sổ, nút Connect hiện thử khởi chạy và message kỹ thuật chủ yếu theo toast. Settings dùng palette egui/font hệ thống, icon Lucide working tree, VN copy. Giữ tabs Thiết bị, Chẩn đoán, Cài đặt và cơ chế điều khiển hiện hành. [Hub](../../../crates/idock-window/src/hub.rs#L845) · [F32](22-risk-register.md#f32).

```text
┌ iDock                                    Quét lại   ┐
│ Thiết bị   Phát hiện iPhone hoặc cắm cáp USB          │
│ [Kết nối để điều khiển]       [Chỉ xem qua AirPlay]  │
│                                                      │
│ Điều khiển qua USB · Cần thiết lập                    │
│ Windows chưa có bộ giải mã HEVC phù hợp              │
│ [Xem hướng dẫn] [Kiểm tra lại]                        │
│ Chế độ tương thích WDA · [Xem yêu cầu]                │
│                                                      │
│ Thiết bị chưa kết nối · cắm cáp và chọn Tin cậy        │
│ [Mở chẩn đoán nâng cao]                              │
└ Thiết bị          Chẩn đoán          Cài đặt         ┘
```

| Trạng thái UX | Điều kiện, thông báo và chuyển tiếp |
|---|---|
| Ready | Mode preflight Available; nút Connect. „Đang kết nối” tới first frame và input ack rồi „Đang chiếu” |
| Setup required | Capability negative có action, show top blocker theo chain. Nút official help/Settings, Recheck, trạng thái restart nếu verified |
| Partially available | Video view-only hoặc mode tương thích, nêu cụ thể clipboard/audio/vận hành giới hạn. Chỉ hiện action có prerequisites hoặc “Xem yêu cầu”; user tiếp tục mà không cài mọi thứ |
| Unsupported environment | Host/arch ngoài support policy hoặc mọi render paths không ổn. Nếu Hub không tạo được, modal native Windows lỗi ngắn + copy support code/doctor. Không thông báo unsupported khi probe Unknown |
| Device not connected | Host status biết được, switch giữa chờ thiết bị và AirPlay trên cùng LAN. Nếu Wi-Fi chưa pair, hướng dẫn USB lần đầu, không tự quét không giới hạn |
| Recovery required | Status inline duy trì khung hình cũ có label khi retry. Cho phép Hủy/Thử lại/Chọn chế độ khác. Kết thúc ở Idle hoặc NeedsAction khi hết budget |

## Interaction contract

- Fast phase chỉ host check nhỏ và scan có deadline. Hiện placeholder loading vùng status, không toàn màn hình modal. Scope kết quả theo device và selection generation. Dòng status chưa probe dùng “Đang kiểm tra” hoặc “Chưa xác định”; controls vẫn khả dụng theo feature.
- Nút “Hiện mục bị ẩn” chỉ khi USB và phù hợp. “Ghép đôi” cho user unlock/Trust. “Mount DDI” nói rõ network/on-device step, cancellation outcome. Không tự đổi thiết bị, codec hay tạo rule firewall.
- Doctor tab giữ 8 lớp làm nhóm. Link chi tiết, code, scope và deadline, báo report local. Export mặc định redacted. Hiện phiên bản, support matrix, setup required state, lỗi gần đây được allowlist. [Diagnostic UX](14-diagnostics-design.md).
- Học từ usability lab: 5 tác vụ cắm USB sạch, mở AirPlay, thiếu HEVC, driver fail, chọn retry/cancel. Kiểm narrow/mini mode, keyboard focus, DPI 100/150/200, Vietnamese glyph, sáng/tối, dark contrast và người dùng screen magnifier. Không gọi setup action khi click help. [T11](20-implementation-task-specs.md#t11).
