# iDock · Chọn chế độ và kiểm tra yêu cầu hệ thống

Bảng này mô tả phiên bản **iDock v0.6.0** trên [GitHub Releases](https://github.com/phohoccode/iDock/releases). Mỗi bản phát hành đều đính kèm `artifact-manifest.json` và `SHA256SUMS.txt` ghi lại mã nguồn, cấu hình build và mã kiểm tra của bộ cài, ZIP và file EXE chạy trực tiếp.

## So sánh các chế độ

| Chế độ | iPhone và kết nối | Điều khiển | Sao chép văn bản | Âm thanh trên PC |
|---|---|---|---|---|
| **Điều khiển đầy đủ** | iOS 17+, USB hoặc Wi-Fi sau khi ghép đôi qua USB (có phát hiện & ghép lại khi khóa Wi-Fi bị hủy) | Chuột, thu phóng hai ngón, nút cứng, **gõ tiếng Việt có dấu (VNI/Telex + UniKey/EVKey/IME)** và phím tắt soạn thảo qua CoreDevice Native HID | **Hai chiều** qua CoreDevice Pasteboard (`Ctrl+C/V/X`) | **Có** qua Windows WASAPI + **tự động giảm âm loa iPhone** (tùy chọn trong Cài đặt) |
| **AirPlay — Chỉ xem** | Cùng mạng Wi-Fi (iOS 17 trở lên) | Chỉ chiếu màn hình | Không hỗ trợ | **Có** (giải mã AAC-ELD & ALAC → Windows WASAPI, dùng chung âm lượng/tắt tiếng/chọn loa) |
| **Chế độ tương thích** | iOS 15+, USB hoặc Wi-Fi với WebDriverAgent (WDA) đã ký và cấu hình | Chuột, thu phóng, nhập Unicode và IME | Hai chiều với văn bản | Không hỗ trợ |
| **Trải nghiệm thử** | `idock demo` chạy trên PC, không cần iPhone | Màn hình và điều khiển mô phỏng | Không đồng bộ với thiết bị | Không hỗ trợ |

## Yêu cầu máy và iPhone

- **Windows 10 hoặc 11 x64** cần GPU và driver hỗ trợ DirectX 12 hoặc Vulkan để mở giao diện đồ họa. Phạm vi trên mô tả yêu cầu của ứng dụng. Kết quả kiểm thử theo máy được ghi trong [báo cáo kiểm chứng](docs/implementation/production-readiness/VALIDATION_RESULTS.md).
- **Cáp USB** cần driver và dịch vụ kết nối từ Apple Devices. Với điều khiển đầy đủ, bật Chế độ nhà phát triển trên iPhone và tin cậy máy tính. Với WDA ký để phát triển, bật Chế độ nhà phát triển từ iOS 16. AirPlay và chế độ thử không dùng thiết lập này. [Hướng dẫn của Apple](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/).
- **Video** dùng Windows Media Foundation cho HEVC ở chế độ điều khiển đầy đủ và H.264 hoặc HEVC với AirPlay. Cài HEVC Video Extensions nếu Windows thiếu bộ giải mã cần thiết. Trên Windows N thiếu Media Foundation, cài Media Feature Pack và khởi động lại. WDA dùng bộ giải mã JPEG tích hợp và demo tạo hình ảnh tại chỗ. [Hướng dẫn Media Feature Pack](https://support.microsoft.com/en-au/windows/experience/platform-variants/media-feature-pack-for-windows-10-11-n-february-2023).
- **Tăng tốc video** dùng D3D11/DXVA khi phần cứng và driver phù hợp. Đường giảm sao chép vẫn đọc khung hình qua bộ đệm trung gian và có thể chuyển sang đường giải mã phần mềm.

## Âm thanh, gõ tiếng Việt và bộ giải mã

- **Âm thanh hệ thống & AirPlay**: Bản đóng gói chính thức của v0.6.0 nhúng bộ giải mã AAC-ELD `libavcodec` qua cờ `experimental-libavcodec-static`, giúp phát âm thanh qua Windows WASAPI ở cả **Điều khiển đầy đủ (CoreDevice)** lẫn **Chỉ xem (AirPlay)** ngay khi mở mà không cần cài thêm phần mềm. FFmpeg bên ngoài (`ffmpeg.exe` cạnh file thực thi hoặc trên `PATH`) dùng làm phương án dự phòng khi tự build từ mã nguồn không nhúng `libavcodec`.
- **Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge)**: Xuất ảnh/video gốc từ iPhone không nén (kèm Lưới ảnh 4 cột & Danh sách), xem trước trực tiếp, và kéo thả tệp hai chiều giữa Windows và **`Thư mục iDock`** trên iPhone qua cả cáp USB lẫn Wi-Fi mà không cần cài thêm app trung gian.
- **Tự động giảm âm loa iPhone**: Khi phát âm thanh CoreDevice trên Windows, iDock tự hạ âm lượng loa vật lý của iPhone theo cơ chế pre-fader (không tắt luồng âm thanh trên PC) để tránh tiếng vọng; khi tắt âm thanh trên PC, âm lượng iPhone được khôi phục lại. Có thể bật/tắt trong tab **Cài đặt**.
- **Gõ tiếng Việt & Clipboard CoreDevice**: Ở chế độ Điều khiển đầy đủ, iDock hỗ trợ gõ đủ 134 ký tự tiếng Việt có dấu qua HID (chế độ **VNI mặc định** hoặc **Telex**, chọn trong Cài đặt, tương thích tốt với bàn phím tiếng Việt trên iOS và UniKey/EVKey trên Windows) cùng đồng bộ Clipboard 2 chiều qua dịch vụ Pasteboard của CoreDevice.
