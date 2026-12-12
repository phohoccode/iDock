# Changelog

Tất cả các thay đổi quan trọng của **iDock** đều được ghi nhận tại đây.

## [v0.4.1] - 2026-12-12

### Cải thiện hiệu suất
- **Chiếu màn hình qua cáp USB mượt chuẩn 60 FPS**: Bỏ cơ chế giữ khung hình `WaitUntil` bị ảnh hưởng bởi độ phân giải hẹn giờ 15.6 ms của Windows trong vòng lặp hiển thị, giúp khung hình 60 FPS từ CoreDevice hiển thị tức thì ở mọi Streaming Profile.
- **Đường truyền NV12 zero-repack**: Khung hình NV12 từ D3D11/DXVA có `stride` đã căn biên 256 byte được nạp thẳng lên GPU mà không sao chép lại từng dòng trên CPU.
- **Hiển thị SmoothMailbox không xé hình**: Chuyển cấu hình *High Quality* sang `SmoothMailbox` phối hợp cùng Windows DWM thay vì `Fifo`, giữ 60 FPS mượt mà không nghẽn swapchain.
- **Tối ưu luồng xử lý hình & tiếng**: Nâng ưu tiên luồng âm thanh động qua `avrt.dll` (Windows MMCSS), tái sử dụng bộ nhớ đệm trong resampler/jitter buffer và tách nhịp cập nhật giao diện khỏi nhịp render video.

### Cải thiện trải nghiệm & Âm thanh
- **Bù trôi đồng bộ mượt & chống tiếng lách tách**: Áp dụng nội suy Cubic Catmull-Rom trong WASAPI audio output cùng chuyển tiếp mềm (crossfade) khi xảy ra underrun.
- **Tự phục hồi thiết bị loa Windows WASAPI**: Tự phát hiện rút/cắm tai nghe, đổi loa mặc định hoặc reset driver âm thanh và tự khôi phục luồng phát cho cả chế độ Điều khiển đầy đủ lẫn AirPlay.

### Sửa lỗi
- **Khắc phục tụt FPS & lag khi cắm cáp USB**: Giải quyết triệt để tình trạng rớt từ 60 FPS xuống ~25–30 FPS ở cấu hình *High Quality* do giữ khung theo timer Windows trên kênh 1-slot.
- **Ổn định luồng âm thanh CoreDevice & AirPlay**: Cải thiện hấp thụ jitter RTP, xả gói cũ và giám sát sức khỏe đầu ra khi sử dụng kéo dài.

## [v0.4.0] - 2026-12-11

### Tính năng mới
- **Phát âm thanh AirPlay trên máy tính Windows**: Chế độ Chỉ xem (AirPlay) nay giải mã trực tiếp âm thanh AAC-ELD và ALAC ra loa hoặc tai nghe Windows, dùng chung thanh âm lượng, nút tắt tiếng và bộ chọn loa đầu ra trong Control Hub.
- **Tự động giảm âm loa iPhone khi kết nối**: Ở chế độ Điều khiển đầy đủ, iDock tự hạ âm lượng loa vật lý trên iPhone khi phát âm thanh ra PC để tránh tiếng vọng và phát song song hai thiết bị, đồng thời tự khôi phục âm lượng iPhone khi tắt âm thanh PC (có công tắc bật/tắt trong Cài đặt).
- **Gõ tiếng Việt trực tiếp ở chế độ Điều khiển đầy đủ**: Hỗ trợ gõ đủ 134 ký tự tiếng Việt có dấu qua HID với chế độ VNI (mặc định) hoặc Telex, tương thích mượt với UniKey, EVKey và Windows IME kèm đầy đủ phím tắt soạn thảo (`Ctrl+A/C/V/X/Z/Shift+Z`, phím mũi tên, Delete, Tab).
- **Đồng bộ Clipboard 2 chiều ở chế độ Điều khiển đầy đủ**: Sao chép và dán văn bản trực tiếp giữa Windows và iPhone qua dịch vụ `PasteboardService` của CoreDevice bằng phím tắt `Ctrl+C`, `Ctrl+V` và `Ctrl+X`.

### Cải thiện trải nghiệm & Mã nguồn
- **Tái cấu trúc Clean Code 14 module lớn trong `crates/`**: Chia tách các file nghiệp vụ nặng thành các submodule chuyên trách, giữ nguyên 100% hành vi & public API (`80/80` unit test pass).
- **Hướng dẫn ghép lại Wi-Fi trực quan hơn**: Control Hub hiển thị rõ trạng thái khi khóa ghép đôi Wi-Fi bị hủy kèm nút **Ghép lại** 1 chạm.

### Sửa lỗi
- **Khắc phục lỗi không kết nối lại được Wi-Fi sau khi hủy phiên trên iPhone**: Xác thực khóa ghép đôi qua USB, tạo khóa mới sạch khi ghép lại và dừng ngay vòng lặp thử Wi-Fi khi khóa đã bị hủy.
- **Giữ nguyên âm lượng trên PC khi tắt loa iPhone**: Hạ âm lượng loa iPhone theo cơ chế pre-fader (`VolumeDown`) thay vì gửi `Mute` làm tắt cả luồng âm thanh PC.

## [v0.3.0] - 2026-12-11

### Tính năng mới
- **Âm thanh hệ thống CoreDevice Native Audio + Đồng bộ hình–tiếng RTCP-SR**: Thu luồng RTP AAC-ELD (`48 kHz` stereo) qua USB & Wi-Fi và phát độ trễ thấp qua Windows WASAPI Shared (lock-free SPSC ring), đồng bộ clock thật RFC 3550, hỗ trợ nhúng Minimal LGPL `libavcodec` tĩnh hoặc `ffmpeg.exe`.
- **Phục hồi HID Hot-Swap USB ↔ Wi-Fi**: Hủy tức thì lệnh HID treo khi rút cáp và tự động chuyển nóng cả Video, Audio lẫn HID sang Wi-Fi không tắt cửa sổ.
- **Tăng tốc giải mã phần cứng D3D11/DXVA & Streaming Profiles**: Thêm 4 cấu hình *Auto / Low Latency / Balanced / High Quality* cùng Control Hub gọn gàng hơn (điều khiển âm lượng, tắt tiếng và chọn loa Windows trực tiếp).

## [v0.2.0] - 2026-12-10

### Tính năng mới
- feat: add Dev Mode onboarding, auto/manual 90deg landscape rotation & automated Windows release pipeline (`f31d63f`)

### Tài liệu & Hệ thống
- docs(readme): update HiDPI screenshots of final iOS Control Hub, 3D titanium iPhone Pro & About phohoccode (`4c553bb`)

## [v0.1.0] - 2026-12-10

### Tính năng nổi bật
- **iDock Control Hub GUI phong cách iOS**: Giao diện desktop không viền bo tròn, Dynamic Island hiển thị FPS trực tiếp, thẻ Hero gộp USB + Wi-Fi, lưới Control Center 4×2 và chế độ Sáng/Tối.
- **Khung iPhone Pro nổi trong suốt 60fps Retina**: Viền Titanium 3D, 4 nút cứng bấm được bên hông, màu BT.709 Full-Range chuẩn xác.
- **Zero-WDA USB & Wi-Fi + Auto Hot-Swap**: Rút cáp tự chuyển sang Wi-Fi 60fps, cắm cáp tự nâng cấp về USB không tắt cửa sổ.
- **Tự động chẩn đoán 8 tầng (`idock doctor`)**: Kiểm tra từ Apple Driver, AMFI Developer Mode, DDI Tunnel đến GPU/WMF Decoder.
