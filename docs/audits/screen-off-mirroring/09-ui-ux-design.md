# 09 · UX tích hợp trong Mirroring Window

Dùng Control Center/mini bar của Hub và controls trên `PhoneWindow`, giữ palette, typography và bộ icon Lucide. Hiện cửa sổ mirror không có thanh công cụ chuẩn riêng. Một action compact trong Hub khi live và lệnh action của cửa sổ standalone phù hợp hơn vẽ lại khung. Trạng thái hiện tại NO-GO nên chỉ có thể mô tả giới hạn và hướng dẫn manual. [Hub controls](../../../crates/idock-window/src/hub.rs#L1180) · [ADR-05](06-architecture-decisions.md#adr-05).

```text
[ iDock  •  iPhone  •  USB ]                  [ ⋯ ]
  Home   Đa nhiệm   Xoay   Chụp   Ghim
  ⋯  Trợ giúp hiển thị
     Giảm độ sáng trên iPhone     [Xem hướng dẫn]
     Tắt màn hình vật lý         Chưa hỗ trợ
```

```text
Sau feasibility gate, trên profile đủ điều kiện

  Hiển thị iPhone   [Tắt màn hình vật lý]
  Đang kiểm tra trạng thái…      [Hủy]
  Màn hình vật lý đã tắt         [Khôi phục hiển thị]
  Chưa xác minh hiển thị         [Kiểm tra lại] [Cách khôi phục trên iPhone]
```

| State | Copy/interaction đề xuất |
|---|---|
| Unsupported / Unknown | Không bày nút action khả dụng. Help “Thiết bị hoặc chế độ kết nối này chưa xác nhận hỗ trợ tắt màn hình vật lý.” Unknown hiển thị “Chưa xác minh trạng thái” khi provider có nhưng thiếu readback; có recheck theo scope. |
| DisplayOn + support | Nút icon display-off + tooltip/label, access key và focus ring. Thao tác đầu nêu tắt panel trong phiên đang được phép, cách phục hồi ngay trên điện thoại. |
| Entering | Nhãn kiểm tra và Cancel. Button no double-click request, không chuyển badge Off khi chỉ có ACK. |
| OffActive | Indicator nhỏ, “Màn hình vật lý đã tắt”, “Khôi phục hiển thị” luôn thấy được, không dùng icon Lock. Hiển thị warning độc lập nếu stream stale/control đang phục hồi. Khi evidence stale, chuyển ngay state unknown. |
| Restore / RecoveryRequired | “Đang xác minh khôi phục” → “Đã xác nhận màn hình hoạt động” hoặc “Chưa xác nhận. Hãy đánh thức iPhone trực tiếp.” User exit vẫn hoạt động trong deadline. |
| Manual dim | “Giảm độ sáng trên iPhone”, minh họa slider Control Center. Có thể giải thích Auto-Lock lâu hơn theo policy và đề nghị trả lại sau phiên. Không có badge Off hay auto restore nếu app không thay đổi setting. |

## Shortcut và settings nếu feature đủ điều kiện

- Hành động `TogglePhysicalDisplayOffIntent` dựa state UI và user intent, gửi exact request sang coordinator. Backend chỉ nhận desired state có guard. Cho cấu hình phím khi cửa sổ focus, default unset hoặc candidate riêng sau kiểm xung đột với `Ctrl+Shift+L` và các phím hiện có. Không re-use press Lock. Shortcut Restore có thể cùng action khi state Off đã xác minh hoặc separate command; Unknown chỉ recheck/restore lease có quyền, không toggle theo đoán.
- **Auto Display Off khi bắt đầu mirror** sau explicit per-device opt-in, mặc định tắt, chỉ khi capability đủ, có first usable frame, authority và validated restoration. Không tự bật sau resume, đầu phiên pairing, đổi peer hoặc downgrade WDA. Profile cache invalidated theo iOS build/provider; preference không là quyền tự động thao tác.
- **Restore Display on Disconnect** mô tả “Khôi phục khi kết thúc phiên nếu còn kết nối” và cơ chế expiry của provider nếu đã chứng minh. Clean exit restore là mặc định bắt buộc cho feature này. Không có tùy chọn để giữ iPhone tối ngoài session đã cấp nếu thiết kế chưa xác minh quyền và an toàn. Label copy không hứa remote restore khi cable và Wi-Fi mất.
- Icon dùng semantic `Display` / `DisplayOff` map sang glyph có sẵn của phiên bản Lucide khi triển khai, không tự giả định tên enum hiện tại. Keep mini-mode một action nhìn rõ, desktop DPI/hotkeys, mô tả bằng chữ thay vì chỉ màu. [T06](14-implementation-task-specs.md#t06).
