# Changelog

Tất cả các thay đổi quan trọng của **iDock** đều được ghi nhận tại đây.

## [v0.7.1] - 2026-12-28

### Cải thiện hiệu suất & Điều khiển Wi-Fi
- **Tối ưu toàn diện độ trễ điều khiển qua Wi-Fi**:
  - Sửa nhịp điều tiết `TouchMove` tính từ **thời điểm bắt đầu gửi** (`10 ms` ở mạng ổn định / `16 ms` khi nghẽn, bỏ độ trễ nhân tạo ngay sau `TouchDown` và giữ `0 ms` trên cáp USB), giúp phản hồi kéo thả trên Wi-Fi sát cảm giác cáp Type-C hơn rõ rệt.
  - Bỏ ép cứng bộ đệm socket TCP `2 MiB` trên đường hầm Wi-Fi (khôi phục Windows TCP Receive Window Auto-Tuning cùng `SO_SNDBUF = 128 KiB` và `TCP_NODELAY`), giảm **3.76×** tồn đọng bufferbloat khi Wi-Fi giật cục; bỏ cấp phát đệm `4 MiB` thừa trên mỗi lượt quét `usbmuxd`.
  - Nâng cấp kênh điều khiển HID sang trình điều khiển HTTP/2 chủ động (`ProactiveUhidClient` / `ProactiveIndigoClient`) có `write_outbox` an toàn khi hủy tác vụ và tự rút `SETTINGS`/`WINDOW_UPDATE`/`PING` không chặn, **xóa bỏ hoàn toàn hiện tượng khựng mỗi 64 KiB khi kéo liên tục 60–120 giây**.
  - Thay hàng đợi điều khiển RTP FIFO bằng hàng đợi ưu tiên 5 slot giữ đúng ngữ nghĩa giao thức (`FIR` > `RTCP` > `FrameAck` > `RCTL`), không làm rơi tín hiệu điều khiển bắt buộc và nâng ngưỡng gửi RTCP RR nghẽn nhanh (`jitter >= 35 ms` hoặc `loss >= 2.0%`) mà không làm sai lệch số liệu báo cáo.
- **Tối ưu tầng đường hầm người dùng `jktcp` (`third_party/jktcp`)**:
  - Ưu tiên gói TCP/HID trước gói UDP điều khiển với cơ chế chia lượt chống starvation cho UDP, TCP ACK, vòng nhận RTP và tác vụ bảo trì RTO.
  - Gộp outbox không chờ (`0 ms`, tối đa 16 KiB / 1 bản ghi TLS) an toàn với ghi từng phần (partial write) và hủy tác vụ; áp dụng **RFC 6298 Adaptive RTO** (`500 ms` khởi tạo / `400 ms` tối thiểu trên Wi-Fi) loại bỏ gửi lại giả TCP-over-TCP khi Wi-Fi có spike 200–350 ms.
  - Giảm ~80% số lần cấp phát heap trên đường nhận gói RTP (`1.00` lần cấp phát/gói thay vì ~5+ lần/gói).
- **Mở rộng HUD đo hiệu năng (`Ctrl+Shift+F`)**: Bổ sung chỉ số `HID P50/P95/P99`, hàng đợi worker, số lần stall HTTP/2, số lần reopen kênh HID, số lần retransmit đường hầm và ước lượng `input-to-photon`.

### Sửa lỗi
- **Phân biệt thao tác viền màn hình chính xác theo điểm ảnh (point)**: Chuẩn hóa vùng mép trên/dưới/trái theo kích thước điểm thực tế trên nhiều dòng iPhone (SE / Pro / Pro Max, cả màn hình dọc lẫn ngang), rút ngắn độ trễ giữ mép (`75 ms`) và giảm kích hoạt nhầm trên thanh điều hướng dưới.
- **An toàn hot-swap USB ↔ Wi-Fi giữa thao tác chạm**: Siết chặt kiểm tra thế hệ backend (generation barrier) trên đường nhanh live-touch và tự động nhả `touch_up` lên backend cũ khi chuyển kết nối giữa chừng, ngăn lỗi dính cảm ứng (stuck touch) hoặc rò rỉ `TouchMove`/`TouchUp` lạc sang backend mới.

## [v0.7.0] - 2026-12-20

### Tính năng mới
- **Giao diện ứng dụng song ngữ (Tiếng Việt & Tiếng Anh)**: Tự động nhận diện ngôn ngữ hệ thống Windows khi mở lần đầu và cho phép chuyển đổi nhanh giữa **Tiếng Việt** và **English** trong **Control Hub → Cài đặt**, đồng bộ toàn bộ giao diện, trạng thái kết nối và thông báo lỗi hướng dẫn.

### Cải thiện hiệu suất & Trải nghiệm
- **Tối ưu FPS & đường truyền video Wi-Fi**: Chế độ trình chiếu không chặn cho Control Hub, lưu đệm HUD, telemetry không khóa, quét HEVC kiểu SWAR, rút gọn đọc khung hình WMF còn 1 lần readback, tăng bộ đệm socket đường hầm Wi-Fi lên `2 MiB`, tách luồng RTCP outbound không chặn và tăng tốc khôi phục khung khóa (`250 ms` FIR) kèm phản hồi nghẽn mạng.
- **Âm thanh PC ổn định & tự chuyển tai nghe/loa**: Ưu tiên thời gian thực WASAPI MMCSS, **tự động chuyển theo thiết bị âm thanh mặc định** khi cắm/rút tai nghe hoặc loa, resampler không click kèm bộ lọc thông thấp 2-pole, ring buffer SPSC căn chỉnh theo khung, đệm chống giật burst trên Wi-Fi (`60 / 85 / 140 ms`), reprime đầy đủ cho Wi-Fi/AirPlay và crossfade `2 ms` sau PLC.
- **Tăng tốc truyền ảnh & tệp (USB & Wi-Fi)**: Kết nối `usbmuxd` nhanh (`TCP_NODELAY` + bộ đệm `4 MiB`), truyền AFC đường ống trượt không sao chép thừa (`afc_fast`), worker song song cho DCIM/upload, lưu đệm phiên House Arrest và giải mã ảnh thu nhỏ ở nền.
- **Điều khiển qua Wi-Fi nhạy hơn**: Đọc epoch điều khiển không khóa, điều tiết TouchMove trên Wi-Fi ở `55 Hz` và **tự phục hồi kênh HID/Indigo RSD tại chỗ** mà không làm gián đoạn hình/tiếng.

### Sửa lỗi
- **Phân biệt chạm/giữ Dynamic Island & viền màn hình**: Tách bạch thao tác chạm/giữ ở Dynamic Island hoặc cạnh màn hình khỏi thao tác vuốt hệ thống từ cạnh.
- **An toàn bộ đệm đầu ra WMF**: Trích xuất khung hình từ `reusable_out_sample` trước lần drain kế tiếp, ngăn lỗi mất/xóa khung hình trên đường giải mã CPU dùng pool.

## [v0.6.0] - 2026-12-14

### Tính năng mới
- **Adaptive Intelligence Streaming Engine**: Tự động theo dõi độ ổn định mạng (jitter, mất gói, tắc nghẽn) và phân loại ngữ cảnh sử dụng theo thời gian thực (chơi game, xem video, nhập văn bản) để tự cân chỉnh bộ đệm hình/tiếng, chọn bộ giải mã GPU tối ưu và chủ động khôi phục khi phát hiện đứng hình.
- **Truyền Ảnh & Tệp hai chiều (Native File & Media Bridge — USB & Wi-Fi)**:
  - Xuất ảnh & video gốc 100% không nén từ iPhone sang Windows (`Sao lưu ảnh mới` tự bỏ qua tệp đã có trên máy), hỗ trợ cả **cáp USB** lẫn **Wi-Fi** với bộ chuyển nhanh **`Tự động · USB · Wi-Fi`**.
  - **Lưới ảnh 4 cột kiểu Apple Photos** (mặc định) và nút chuyển nhanh 1 bấm sang **Danh sách**, tự nhớ lựa chọn, hỗ trợ xem trước ảnh trực tiếp và mở bằng ứng dụng Windows.
  - **Kéo thả tệp hai chiều kiểu AirDrop** vào toàn bộ cửa sổ Control Hub hoặc cửa sổ iPhone nổi, đi thẳng vào **`Thư mục iDock`** gọn nhẹ (tự tạo sẵn, xem trực tiếp ngay trong ứng dụng **Tệp** trên iPhone, kèm nút **`Đổi nơi chứa`** khi cần).

### Cải thiện hiệu suất & Trải nghiệm
- **Tối ưu Wi-Fi File Bridge & thư viện ảnh siêu lớn (10.000 – 50.000+ ảnh)**:
  - Quét nhanh thư viện ảnh qua Wi-Fi (~2–3 giây thay vì chờ tải toàn bộ metadata), giữ phiên kết nối nóng trong RAM (TTL 60 giây) và truyền gói lớn **1 MiB** trên USB / **256 KiB** trên Wi-Fi mã hóa.
  - Lưu đệm ảnh thu nhỏ kết hợp **GPU LRU (tối đa 180 ảnh)** và **ổ cứng (giới hạn 50 MB, tự dọn ảnh cũ nhất)** giúp mở lại tức thì; tự hủy lô thumbnail cũ khi cuộn xa, chờ dừng cuộn `100 ms` và dùng bộ đếm chọn `O(1)` cho thao tác `Chọn tất cả`.
  - Giới hạn quét nhanh song song 4 luồng trên USB khi thư viện vượt 2.000 mục để mở dưới 1 giây.
- **Làm mới Control Hub Liquid Glass**: Thống nhất kích thước cửa sổ `540 × 700` mượt 60 FPS, tối giản câu chữ tiếng Việt dễ hiểu cho người dùng phổ thông, sửa hiển thị menu chọn và nút bị mờ ở chế độ Sáng.

## [v0.5.0] - 2026-12-13

### Tính năng mới
- **USB High-Bitrate Mode 9 (20–40 Mbps, 1179×2556 gốc, `JBM=0`) & Mode 2**: Tự động đàm phán chế độ truyền siêu sắc nét qua cáp USB với cơ chế fallback an toàn về Mode 5 khi thiết bị từ chối, nâng băng thông hình ảnh lên gấp nhiều lần so với bản `v0.4.1`.
- **Chuẩn hóa dải màu BT.709 `420v` (Limited) / `420f` (Full)**: Đồng bộ dải màu chính xác xuyên suốt WMF DXVA → GPU shader (`chassis.wgsl`) → chụp ảnh màn hình, giữ màu đen OLED sâu và không bị xám bệt khi chạy Mode 9.
- **HUD đo hiệu năng trực tiếp (`Ctrl+Shift+F`) & Telemetry Phase 05**: Hiển thị trực tiếp FPS (`Requested / Negotiated / Actual Source / Decoded / Presented`), `1% Low`, Bitrate (Mbps), dải màu, Decode/Present latency, CPU, Audio underrun/overrun và A/V Sync ngay trên cửa sổ iPhone nổi cùng trang **Kiểm tra (Doctor)** mở rộng trong Hub.
- **Quy trình benchmark Production Parity chuẩn hóa**: Bổ sung [benchmark-production-parity.ps1](scripts/benchmark-production-parity.ps1) (hỗ trợ cả `probe` headless lẫn `connect` GUI có gắn SHA-256 manifest) và [production-benchmark-sop.md](docs/perf/production-benchmark-sop.md) nhằm đảm bảo đo trên bản Release nhúng tĩnh `libavcodec-static`.

### Cải thiện hiệu suất & Đồng bộ A/V
- **DWM `Immediate` Present Mode**: Giảm độ trễ trình chiếu `Present Latency P95` xuống **`0.3–0.4 ms`** trên màn hình 100 Hz / 144 Hz+, tách riêng **Source-Adjusted vs Raw Frame Time / 1% Low** để phản ánh trung thực độ mượt khi iPhone VFR hạ nhịp ở màn hình tĩnh.
- **OLS Clock Drift & Post-Decode Video Anchor**: Nâng cấp bộ ước lượng trôi đồng hồ bằng hồi quy OLS cửa sổ dài và cập nhật neo video sau bước giải mã WMF trên `probe-stream`, giúp drift hội tụ ổn định (`−54 ppm` USB / `+37 ppm` Wi-Fi).
- **Đệm âm thanh `HighQuality` chống underrun/overrun**: Cân chỉnh đệm `HighQuality` (`110/280 ms` USB, `130/360 ms` Wi-Fi) theo bằng chứng cụm xả gói `50–100.4 ms` từ iOS `AVConference`, đạt **`0` underrun / `0` overrun** suốt soak test 5 phút trên cả USB Mode 9 lẫn Wi-Fi Mode 5 (trong khi vẫn giữ `LowLatency` 25/35 ms và `Balanced` 32/45 ms cho nhu cầu độ trễ tối thiểu).

### Sửa lỗi
- **Khắc phục lỗi treo video vô hạn trên Wi-Fi (Infinite-GOP livelock)**: Đồng bộ trạng thái `awaiting_keyframe` giữa `HevcRecoveryGate` và `rtp_loop.rs` để tạm dừng gửi `frame_ack` trên các P-frame bị vứt bỏ, tự động gửi lại yêu cầu khung khóa `FIR` mỗi `500 ms` cho tới khi giải mã được IDR sạch, đồng thời cho phép gói đảo thứ tự nhẹ trong cửa sổ `1..=16` đi qua `HevcDepacketizer`.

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
