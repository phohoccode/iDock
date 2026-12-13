# Quy trình benchmark iDock Production

## Chọn và xác minh artifact

1. Ghi nhánh, commit nguồn, tình trạng working tree, target `x86_64-pc-windows-gnu`, phiên bản toolchain và manifest build nếu có. Benchmark Production dùng executable Release. Ghi rõ profile và feature của từng executable.
2. Tính SHA-256 của từng executable bằng `Get-FileHash -Algorithm SHA256` và đối chiếu với manifest hoặc metadata đã lưu trước khi chạy. Giữ nguyên binary suốt phiên. Dùng thư mục Release và cấu hình build làm bằng chứng profile. Ghi mức độ xác minh nếu thiếu manifest.
3. Dùng `scripts/verify-build-env.ps1` và PE import table để kiểm tra kiến trúc, metadata, `mfplat.dll`, `avcodec*.dll`, `avutil*.dll` và `idock_eld_libavcodec.dll`. Với bản tích hợp, xác minh feature `experimental-libavcodec-static`, dấu vết bộ giải mã AAC, thư mục cạnh executable và các biến có thể ép backend. `mfplat.dll` có thể được Windows nạp theo yêu cầu cho WMF.
4. Chạy [harness Production](../../scripts/benchmark-production-parity.ps1) bằng đường dẫn executable và backend kỳ vọng. Xác minh cả backend ở runtime và backend trong báo cáo cuối. Với bản tích hợp, yêu cầu `DirectLibavcodecPipeline (libavcodec-static)`, rà log tìm fallback và kiểm tra số tiến trình con FFmpeg trong CSV. Ghi FAIL khi phát hiện backend sai, DLL sidecar được dùng hoặc FFmpeg xuất hiện. Các mẫu tiến trình có thể bỏ sót tiến trình sống ngắn.

| Cấu hình | Profile | Backend mong đợi | Vai trò |
| --- | --- | --- | --- |
| A | Debug | External FFmpeg | Đối chứng phát triển |
| B | Release | External FFmpeg | Đối chứng Release |
| C | Release | Embedded libavcodec-static | Artifact Production |

A → B đo tác động của profile khi nguồn, feature và điều kiện đo tương đương. B → C đo tác động của backend với cùng profile. A → C cho thấy chênh lệch tổng thể. Nếu không xác minh được cùng nguồn hoặc workload có khác biệt, ghi rõ và chỉ báo cáo chênh lệch quan sát được.

## Thiết bị thật và thu thập dữ liệu

1. Kiểm tra `devices --json` từ executable đã xác minh. Ghi model, iOS, UDID, transport, độ phân giải, mode yêu cầu và mode thực tế. Đóng các phiên iDock hoặc benchmark đang chạy. Giữ nguyên thiết bị, kết nối, nội dung phát lặp có chuyển động và âm thanh, chính sách audio buffer, độ phân giải và cách lấy mẫu giữa các cấu hình.
2. Chạy tuần tự từng phiên A/B/C 60 giây qua USB Mode 9. Ví dụ C dưới đây. Dùng binary và `-ExpectBackend external` tương ứng cho A và B.

   ```powershell
   .\scripts\benchmark-production-parity.ps1 -BinaryPath target\x86_64-pc-windows-gnu\release\idock-prod-embedded.exe -Label abc-c-release-static -ExpectBackend static -Transport usb -NegotiatorMode 9 -Seconds 60 -ProgressSecs 15 -SampleSecs 5
   ```

3. Chạy một phiên soak C 300 giây qua USB Mode 9, dùng `-Label soak300-release-static -Seconds 300 -ProgressSecs 15 -AudioAudible`. Nghe loa PC trong phiên và ghi nhận thời điểm, thiết bị phát và bất thường quan sát được. Ghi giới hạn quan sát, kể cả khi người vận hành chỉ nghe kiểm tra tại một thời điểm.
   - Để thu số liệu GUI (`Presented FPS`, `1% Low`, `Raw / Source-Adjusted Frame Time`, `Present Latency`, `av_offset_ms`) có gắn đầy đủ `meta.json` chứa SHA-256 binary và `samples.csv`, chạy cùng harness với `-Mode connect`:
     ```powershell
     .\scripts\benchmark-production-parity.ps1 -BinaryPath target\x86_64-pc-windows-gnu\release\idock.exe -Label gui30-release-static -Mode connect -ExpectBackend static -Transport usb -NegotiatorMode 9 -Seconds 30 -SampleSecs 5
     ```
4. Với CoreDevice Wi-Fi, dùng `-Transport wifi -NegotiatorMode auto -ExpectBackend static`. Đọc log transport và mode thực tế. Với AirPlay, xác nhận iPhone đã chọn receiver trong Screen Mirroring và log ghi nhận AAC-ELD qua `libavcodec-static`. Kết quả test trong Cargo cần được ghi riêng với lần kết nối iPhone.
5. Lưu nguyên vẹn `report.txt`, `probe.log`, `samples.csv`, `meta.json` và exit code. Ghi các mốc bắt đầu/kết thúc và thông tin workload ngoài harness. Giữ riêng các phiên bị gián đoạn. Khi tóm tắt CPU từ CSV, bỏ dòng đầu nếu giá trị 0 là mẫu khởi tạo. GPU trống nghĩa là thiếu mẫu. Đọc RAM working set, private bytes và handle theo cả khoảng biến thiên và chênh lệch đầu/cuối.

## Phạm vi số liệu và tiêu chí

- `probe-stream` chạy headless. Dùng nó cho FPS nguồn/giải mã, decode latency, drops, audio occupancy, underrun/overrun, clipping, A/V offset, drift và tài nguyên. Giá trị present bằng 0 trong probe là N/A. Lấy Unique Presented FPS, Present Latency, Raw Frame Time và Source-Adjusted Frame Time từ log GUI thực tế. Ghi cửa sổ mẫu, present mode, tần số màn hình và các thay đổi FPS nguồn.
- Các độ trễ báo cáo thuộc telemetry phần mềm. Đo Input-to-Display Latency cần phép đo quang học riêng.
- USB soak đạt khi hết 300 giây và thoát sạch, backend tĩnh hoạt động, số tiến trình con FFmpeg bằng 0, không có sidecar, không crash/deadlock và không tăng RAM bất thường. Mục tiêu là 0 video drops, 0 audio underrun/overrun và độ lớn A/V offset dưới 25 ms. Đối chiếu offset theo các mẫu tiến độ và mẫu cuối. Xác nhận chất lượng nghe và hình ảnh trong phạm vi đã quan sát. Headless chỉ kiểm chứng phần nhận và giải mã hình ảnh. Báo cáo riêng các tiêu chí không đạt hoặc thiếu bằng chứng. Phiên này chỉ kiểm chứng độ ổn định trong 5 phút.
- Dùng PASS khi đủ bằng chứng đạt tiêu chí, FAIL khi có bằng chứng vi phạm, PARTIAL khi kiểm chứng được một phần, BLOCKED khi có điều kiện cần chưa đáp ứng, NOT TESTED khi chưa thực hiện và N/A khi chỉ số nằm ngoài phép đo.
- Tái sử dụng phiên đã hoàn thành khi khớp SHA-256, profile/backend, thiết bị, transport, mode, thời lượng và cách đo. Kiểm tra đủ file, tiến độ và trạng thái kết thúc. Nếu thiếu metadata có thể đối chiếu bằng log và thời gian, đồng thời ghi mức độ chắc chắn. Mỗi artifact chỉ thay thế phép đo có cùng mục tiêu và phạm vi. Chỉ chạy phần còn thiếu hoặc bị gián đoạn.
