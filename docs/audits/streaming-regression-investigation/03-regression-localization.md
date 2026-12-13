# Khoanh vùng regression

## Nguồn gốc có thể xác định

Bản Stable tải từ GitHub tái hiện terminal video stall, underrun, PCM dropped samples và offset ngoài ±25 ms. Video frame counter dừng sau +120 giây trong khi RTP audio tiếp tục. Hiện tượng tương tự đã xuất hiện trong dữ liệu E lịch sử. Do đó `66449a8`, `5ba14f4` và `318e88e` nằm sau một mốc đã có lỗi. Sự thay đổi tần suất hoặc mức độ của lỗi cần dữ liệu mạng, cadence và cặp phép thử phù hợp.

Các phép đối chiếu giới hạn để nhận diện cơ chế chung cho thấy:

- Cả tag và HEAD có xử lý RTP forward gap, yêu cầu làm mới IDR và HEVC recovery gate. Chờ keyframe sau discontinuity là một nhánh cần tách khỏi WMF stall. Cơ chế này đã có ở baseline A.
- Stable và E Mode 5 đi qua cùng builder offer của `idevice`. Nhóm High-Fidelity thêm các mode khác và metadata. Phiên Wi-Fi đã cố định chế độ tương đương.
- Nhóm OLS và audio policy của `318e88e` thay đổi ước lượng drift và target USB. Policy Wi-Fi 60/240 ms giống theo công thức cũ và số liệu runtime. Bộ ước lượng drift cần so bằng cùng timestamp trace.
- Bổ sung color-range trong HEVC output và telemetry drift trong RTP pump là các thay đổi kiểm tra được. Chưa có dữ liệu gắn thay đổi này với việc video ngừng xuất frame.

## Cổng quyết định

**Scenario B** áp dụng cho chất lượng chung. Cả A và E có audio underrun/overrun và video stall. A không phục hồi trong 180 giây cuối, còn E phục hồi sau khoảng 41 giây và kết thúc với hơn gấp đôi số frame. E có nhiều lỗi audio hơn.

**Scenario E** áp dụng khi muốn quy chênh lệch cho mã nguồn. E có RTT iPhone P95 170 ms so với 27 ms ở A, timeout 8/118 so với 2/117, và 32 video RTP forward gap so với 9. Thời điểm chạy tuần tự, cadence thực tế và mức gián đoạn khác nhau. Hiện tượng terminal stall trên cùng binary E ở phép đo lịch sử cũng cho thấy video recovery biến thiên giữa các phiên.

Không có mốc B/C/D nào được build hay chạy và chưa có nhãn GOOD/BAD. Các nhóm thay đổi vẫn là biến cần tách nếu có trace tái lập. Giữ kết luận **chưa xác nhận regression** và ưu tiên xác minh các điểm đo riêng của đường receive/recovery. [Kết quả A/E](02-stable-vs-experimental-benchmark.md)
