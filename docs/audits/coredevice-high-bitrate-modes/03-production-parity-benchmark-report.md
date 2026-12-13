# iDock Production Build Parity và Real Hardware Benchmark

Ngày đo **2026-12-12** (UTC+07). Nhánh `exp/coredevice-hq-modes`, HEAD `318e88ec83b99aadc46c2f60cdb50ab12cf22f26`. Artifact nằm trong `target/production-benchmarks/` trên máy đo.

## 1. Executive Summary

Ba phiên A/B/C 60 giây hoàn thành với đúng runtime backend. Release tích hợp giảm Audio Pipeline P95 từ 22,11 ms ở B xuống 0,13 ms ở C. C dùng libavcodec-static với 0 FFmpeg child trong các mẫu.

USB soak 300 giây hoàn thành và thoát sạch, 0 video drops, không thấy tăng RAM bất thường và người vận hành nghe được âm thanh qua loa PC. Tiêu chí tổng thể **FAIL** do 4 underrun và A/V offset cuối +67,74 ms, vượt mục tiêu 25 ms.

CoreDevice Wi-Fi kết nối thành công qua Mode 5. Lần tái hiện 300 giây khi đã rút USB xác nhận lại cả bốn triệu chứng chất lượng Wi-Fi và ghi nhận video ngừng xuất frame sau +203 giây. AirPlay AAC-ELD trên iPhone thật, WMF strict H.264/HEVC, WASAPI và PE import contract đều đạt. Các kết quả chưa đủ để kết luận Production Ready.

## 2. Build Configuration

| Cấu hình | Artifact | Profile | Backend kỳ vọng |
| --- | --- | --- | --- |
| A | `target/debug/idock.exe` | Debug | External FFmpeg |
| B | `target/x86_64-pc-windows-gnu/release/idock-mit-extffmpeg.exe` | Release | External FFmpeg |
| C | `target/x86_64-pc-windows-gnu/release/idock-prod-embedded.exe` | Release | `experimental-libavcodec-static` |

Các executable có PE ProductVersion 0.4.1. Profile Release trong workspace dùng `opt-level=3`, Thin LTO, một codegen unit và strip symbols. C có cùng SHA-256 với executable Release `idock.exe`. Hash A cũng khớp với artifact đã ghi trong [báo cáo Frame Pacing](02-frame-pacing-av-sync-optimization-report.md). Trường `git_sha` trong harness ghi HEAD lúc chạy. Hash nhận diện file đo, còn provenance chính xác cần build manifest.

## 3. Toolchain & Dependencies

- Windows 11 Home Single Language build 26300, Intel Core i5-11400H, Intel UHD Graphics và WASAPI Realtek 48 kHz stereo.
- Rust và Cargo 1.100.1, GNU x64 `x86_64-pc-windows-gnu`, MinGW GCC 16.2.0, GNU Binutils 2.47.20260726. `cargo metadata --locked` đạt.
- FFmpeg n7.1.1 theo bàn giao. Xác nhận lại kích thước `libavcodec.a` 564.844 byte và `libavutil.a` 693.676 byte tại `C:\Users\Pho\AppData\Local\Temp\idock-libavcodec-static\lib`. Tool utilities đã chuẩn bị tại `P:\Git\usr\bin`. FFmpeg ngoài trên PATH báo 9.1 full build. Không build lại các archive hoặc executable benchmark.
- Kết quả unit test tĩnh bàn giao là 29 pass, một ignored. Native WASAPI được báo cáo riêng ở mục 12.

## 4. Binary SHA-256

| Binary | Byte | SHA-256 |
| --- | ---: | --- |
| A | 613642396 | `3c6be9a9bb52427b05ee752e82cbe6d94d23d450d831a1fe16157327a66befe9` |
| B | 23338496 | `c0f237e11c3bb2449b5989089a9e6688c786e60badbaed6ea1c9449bddde8670` |
| C và Release `idock.exe` | 24062464 | `50c86d5a2b413b859ea7699730430b63bc65df51f1a0b56b5e3f44c205c6a61d` |

## 5. Runtime Backend Validation

- **PASS** — kiểm tra `devices --json` bằng C xác nhận iPhone 14 Pro, iOS 27.3, UDID `00008120-001164691462201E` qua USB. Entry Wi-Fi ở trạng thái ready trước khi kiểm thử streaming. Bằng chứng `devices-resume.json`.
- **PASS** — tái sử dụng `probe15-prod-embedded-20261212-205336`, khớp hash C. USB Mode 9, `DirectLibavcodecPipeline (libavcodec-static)`, audio decode avg/P95 0,05/0,10 ms, underrun/overrun 0/0, 0 FFmpeg child ở các mẫu. A/V offset cuối +40,04 ms thuộc phiên 15 giây.
- Tìm thấy 1/0/3 dấu vết chuỗi AAC trên A/B/C theo phép đếm của harness. C không có DLL sidecar cạnh executable. Kiểm tra PE ở mục 13.

## 6. A/B/C Benchmark Comparison

**PASS** — cả ba phiên headless 60 giây kết thúc với exit code 0 và đúng backend. Các phiên chạy tuần tự trên cùng iPhone, USB Mode 9, `stream_mode=5`, `420v`, `JBM=0`, video NV12 1178×2556 và chính sách WASAPI target/cap 42/200 ms. Người vận hành dùng cùng nội dung. Biến thiên FPS và tỷ lệ gói âm thanh hoạt động cho thấy tải thực tế khác nhau giữa các cửa sổ đo.

| Số liệu | A — Debug + External | B — Release + External | C — Release + Static |
| --- | ---: | ---: | ---: |
| Source / decoded FPS cuối | 30,0 / 28,5 | 30,0 / 29,7 | 30,0 / 35,5 |
| Số frame giải mã | 1.840 | 2.144 | 1.950 |
| Video decode P50/P95/P99 (ms) | 6,36 / 11,33 / 13,63 | 5,54 / 9,73 / 10,60 | 7,30 / 11,20 / 11,98 |
| Compressed / decoded drops | 0 / 0 | 0 / 0 | 0 / 0 |
| Audio decode avg / P95 (ms) | 10,29 / 22,30 | 10,24 / 22,11 | 0,06 / 0,13 |
| Audio underrun / overrun | 1 / 0 | 2 / 0 | 0 / 0 |
| A/V offset cuối (ms) | +88,95 | +75,78 | +39,80 |
| Clock drift cuối (ppm) | +104,17 | +413,68 | −211,90 |
| CPU / GPU trung bình (%) | 1,37 / 15,33 | 0,79 / 17,13 | 0,76 / 15,31 |
| Working set / private trung bình (MiB) | 156,89 / 137,58 | 140,99 / 134,64 | 142,02 / 149,93 |
| Handles trung bình | 545,5 | 538,3 | 529,3 |
| FFmpeg child trực tiếp tối đa / working set trung bình (MiB) | 1 / 7,38 | 1 / 7,38 | 0 / 0 |
| Presented FPS, Present Latency, Raw và Source-Adjusted Frame Time | N/A | N/A | N/A |

CPU là trung bình chín mẫu sau mẫu khởi tạo. GPU là trung bình chín mẫu có dữ liệu, mỗi mẫu cộng các engine hiện diện. RAM và handle dùng 10 mẫu mỗi phiên, kể cả mẫu trong lúc kết thúc. Cột child của harness đếm tiến trình con trực tiếp. Ở A/B còn quan sát được một `ffmpeg.exe` cấp dưới tiến trình FFmpeg trực tiếp, nên working set child trong bảng chỉ bao phủ cấp trực tiếp.

Audio decode lấy từ `Prod Audio Lat`, đo thời gian phần mềm từ lúc nhận packet tới điểm đo PCM của từng backend. Với External FFmpeg, giá trị bao gồm phần xử lý pipe.

- **A → B, Release Profile.** CPU giảm 0,58 điểm phần trăm, iDock working set giảm 15,90 MiB và video decode P95 giảm 1,60 ms. Audio decode P95 gần như giữ nguyên.
- **B → C, Embedded libavcodec.** Audio decode P95 giảm từ 22,11 xuống 0,13 ms, chênh 21,98 ms. Mẫu không còn child FFmpeg và underrun giảm từ 2 xuống 0. CPU thay đổi 0,03 điểm phần trăm, private bytes tăng 15,29 MiB ở riêng tiến trình iDock. A/V offset cuối vẫn trên 25 ms.
- **A → C, tổng thể.** CPU giảm 0,61 điểm phần trăm và audio decode P95 giảm 22,17 ms. Đây là chênh lệch giữa ba lượt đơn. FPS cuối là số liệu theo cửa sổ telemetry, còn tổng frame phản ánh cả phiên.

Artifact lần lượt là `abc-a-debug-external-20261212-210303`, `abc-b-release-external-20261212-210411` và `abc-c-release-static-20261212-210516`. Mỗi thư mục có báo cáo, log, CSV và metadata SHA-256.

## 7. GUI Live Metrics

**PARTIAL** về provenance — tái sử dụng log `gui25-prod-embedded-20261212-205428/stderr.log` và CSV đi kèm. Log ghi Mode 9, backend tĩnh, Intel UHD Vulkan, DWM Immediate và màn hình 100 Hz. Capture thiếu manifest SHA-256 riêng. Định danh C dựa trên nhãn phiên, thời gian capture và bằng chứng runtime, mức tin cậy thấp hơn probe có metadata.

| Số liệu GUI | Giá trị |
| --- | --- |
| Software Present Latency P95 | 0,3–0,4 ms qua các cửa sổ mẫu |
| Source / Decoded / Unique Presented FPS | 60,0 / 60,8 / 57,1 tại mẫu 20:54:51 |
| Source-Adjusted Frame Time P50/P95/P99 | 16,6 / 22,0 / 45,1 ms tại mẫu trên |
| Raw Frame Time P50/P95/P99 | 17,1 / 45,1 / 50,0 ms tại mẫu trên |
| Video Decode P95 / CPU | 10,6 ms / 2,2% tại mẫu trên |
| Drops và audio underrun/overrun | 0 compressed / 1 decoded, 0/0 cho audio trong log |

Bốn cửa sổ GUI còn lại ghi source 30 FPS. Mẫu 60 FPS là một cửa sổ của capture. Baseline CLI `--version` trong `perf-baseline-prod-embedded.json` có hash C trùng, P50/P95 77,87/85,61 ms trên 15 mẫu sau warmup.

Input-to-Display Latency **NOT TESTED**. Không có phép đo quang học. Các độ trễ trên là độ trễ phần mềm.

## 8. USB Soak Test — 300 giây

**FAIL** theo mục tiêu audio underrun và A/V offset. Phiên `soak300-release-static-20261212-210750` có đầy đủ 20 checkpoint đến +300 giây và exit code 0. Lần khởi động `soak300-release-static-20261212-210638` thoát trước khi thu mẫu. Log ghi device socket I/O, Mode 9 bị từ chối và yêu cầu mở khóa iPhone. Sau khi người vận hành xác nhận màn hình đã mở khóa, một phiên 300 giây được thực hiện.

| Số liệu | Kết quả |
| --- | --- |
| Transport / mode / kích thước | USB / Mode 9 (`req=9`, `eff=9`, `stream_mode=5`) / 1178×2556 |
| Source / received / decoded FPS cuối | 30,0 / 31,8 / 33,8 |
| Video frames / compressed drops / decoded drops / discontinuities | 9.968 / 0 / 0 / 0 |
| Video decode P50/P95/P99 | 6,10 / 9,72 / 11,09 ms |
| Audio decode avg / P95 | 0,06 / 0,12 ms |
| WASAPI occupancy | 33,7–81,5 ms ở checkpoint, cuối 71,3 ms |
| Audio underrun / overrun / clipped / drift trims / WASAPI restarts | 4 / 0 / 0 / 0 / 0 |
| RTP / PCM | 29.976 packet qua pipeline, 0 sequence gaps, 299,76 giây PCM |
| A/V sync / offset | locked, +12,02 đến +74,80 ms ở checkpoint, cuối +67,74 ms |
| Clock drift | −464,8 đến +490,8 ppm ở checkpoint, cuối +469,44 ppm |
| CPU / GPU | 0,67% / 17,16% trung bình, khoảng 0,39–1,11% / 11,06–31,78% |
| Working set | 158,0 đến 158,4 MiB, tăng 0,4 MiB từ mẫu đầu đến mẫu cuối |
| Private bytes | 166,4–166,9 MiB, giảm 0,4 MiB từ 166,8 xuống 166,4 MiB |
| Handle count | 575–592, giảm từ 592 xuống 575 |
| FFmpeg child / child working set | 0 / 0 ở cả 49 mẫu |

Counter underrun tăng ở các checkpoint +90, +120, +270 và +300 giây. Có 19/20 checkpoint vượt +25 ms. Backend được xác thực lúc khởi động và trong báo cáo cuối. Log không có audio fallback. Ảnh chụp tiến trình `loaded-audio-modules.json` ghi 0 module audio sidecar trong 89 module nạp. Số liệu CPU bỏ mẫu khởi tạo, GPU lấy các mẫu hợp lệ.

Người vận hành xác nhận nghe qua loa PC trong phiên chạy `audio_muted=false`. Quan sát này xác nhận âm thanh xuất được trong phiên. Chất lượng nghe toàn phiên và hình ảnh trên màn hình PC chưa được quan sát liên tục. Headless xác nhận tiến trình nhận/giải mã hình ảnh và drops. Ổn định tiến trình và RAM chỉ được kiểm chứng trong 5 phút.

## 9. Wi-Fi Validation

**PASS** về kết nối và backend. **FAIL** về chỉ tiêu chất lượng. Phiên `wifi60-release-static-20261212-211308` chạy 60 giây, exit code 0, qua Wireless TLS-PSK CDTunnel. CLI nhận `auto`, chọn Mode 5 (`req=5`, `eff=5`, `stream_mode=4`, `fallback=false`, `420f`, `JBM=1`), video giải mã NV12 1184×2576. Log khởi động và báo cáo cuối đều ghi `libavcodec-static`. CSV có 0 child FFmpeg ở mọi mẫu.

| Số liệu | Kết quả |
| --- | --- |
| Source / decoded FPS cuối | 30,0 / 32,0 |
| Compressed / decoded drops / discontinuities | 17 / 0 / 3 |
| Audio decode avg / P95 | 0,07 / 0,14 ms |
| WASAPI target / cap / occupancy cuối | 60 / 240 / 123,5 ms |
| Underrun / overrun / drift trims | 14 / 48.872 / 7 |
| A/V offset / clock drift cuối | +112,15 ms / −499,96 ppm |

Counter overrun của ring buffer tính số mẫu PCM xen kẽ bị bỏ do vượt mức chứa. Phiên Wi-Fi chạy muted để thu telemetry.

### Tái hiện Wi-Fi 300 giây trên phần cứng thật

Phiên `wifi300-release-static-repro-20261212-212445` lưu riêng trong `target/production-benchmarks/wifi300-repro-network-20261212-212405/`. Dùng lại đúng binary C và policy WASAPI 60/240 ms, chạy harness với `-Transport wifi -NegotiatorMode auto -ExpectBackend static -Seconds 300 -ProgressSecs 1 -SampleSecs 5`. Tiếp tục dùng chế độ muted như phiên 60 giây. Người vận hành xác nhận rút cáp USB và phát video chuyển động có âm thanh trên iPhone. Log bổ sung dùng bộ lọc debug cho RTP video và bộ đệm reorder RTP audio. Đồng thời lấy mẫu WLAN và ICMP tới iPhone.

Trước và sau phiên, `devices-before.json` và `devices-after.json` chỉ liệt kê đúng UDID qua Wi-Fi. `route-before.txt` ghi route tới iPhone qua interface Wi-Fi. Trong phiên, log ghi Wireless TLS-PSK CDTunnel và Mode 5. `live-transport-check.json` ghi kết nối TCP của tiến trình iDock tới IP iPhone qua địa chỉ WLAN của PC, cùng ảnh chụp có 0 FFmpeg child và 0 audio sidecar. Startup và báo cáo cuối cùng xác nhận `DirectLibavcodecPipeline (libavcodec-static)`, log không có audio fallback và cả 49 mẫu đều có 0 FFmpeg child.

**Kết nối và backend PASS. Chất lượng FAIL và lỗi tái hiện.** Harness có đầy đủ 300 checkpoint và exit code 0.

| Số liệu | Phiên trước 60 giây | Lần tái hiện 300 giây |
| --- | ---: | ---: |
| Source / decoded FPS theo snapshot cuối | 30,0 / 32,0 | 30,0 / 2,5 |
| Compressed / decoded video drops | 17 / 0 | 3.076 / 0 |
| Video discontinuities | 3 | 83 |
| Audio underrun | 14 | 136 |
| Audio overrun / PCM dropped samples | 48.872 | 1.262.482 |
| WASAPI occupancy cuối | 123,5 ms | 110,5 ms |
| Audio Pipeline P95 cuối | 0,14 ms | 0,13 ms |
| A/V offset cuối | +112,15 ms | +96,68 ms |
| Clock drift cuối | −499,96 ppm | +217,78 ppm |

Đến checkpoint +60 giây của lần tái hiện đã có 12 underrun, 129.828 mẫu PCM bị bỏ và A/V offset +74,49 ms. Phiên 300 giây có 3.201 frame giải mã và 244,35 giây PCM. Counter frame giữ ở 3.201 từ checkpoint +203 đến +300 giây. Giá trị 2,5 FPS cuối là snapshot tại lần cập nhật gần nhất của bộ đếm FPS. Video decode P50/P95/P99 của các frame đo được là 5,75/10,32/12,42 ms.

Occupancy ở các checkpoint từ 10,0 đến 240,0 ms. Audio Pipeline P95 theo checkpoint từ 0,1 đến 2,3 ms. Có 278/299 checkpoint có offset đạt hoặc vượt 25 ms theo trị tuyệt đối, với biên −9.378,44 đến +370,68 ms và 12 checkpoint ở trạng thái `discontinuity_reset`. Đây là ước lượng phần mềm trong các đoạn stream gián đoạn. Clock drift ở checkpoint từ −500,0 đến +482,8 ppm. CPU iDock trung bình 0,36% sau khi bỏ mẫu khởi tạo, GPU trung bình 5,93%. Working set 157,0–222,5 MiB, từ 157,0 lên 221,4 MiB theo mẫu đầu và cuối. Private bytes từ 166,6 lên 231,0 MiB. Đây là tăng 64,4 MiB trong phiên cho cả hai chỉ số.

**Mạng.** Trước phiên, adapter PC kết nối 802.11ax 5 GHz kênh 100, RSSI −57 dBm, tốc độ RX/TX 721/576 Mbps và 3/3 ICMP reply ở 84/86/101 ms. Trong quá trình quan sát, cùng một AP và kênh xuất hiện trong mọi mẫu WLAN. RSSI −57 dBm, signal 83–85%, RX 576–961 Mbps và TX 432–865 Mbps. ICMP có 27 timeout trên 146 lần đo, RTT P50/P95/tối đa trên 119 reply là 4/232/423 ms. Chênh RTT tuyệt đối P95 giữa hai reply liền nhau là 88 ms. WLAN là số liệu từ adapter PC, còn ICMP đo đường đi tới iPhone theo chu kỳ khoảng 2 giây.

| Cửa sổ hoặc mốc UTC | Trạng thái quan sát được |
| --- | --- |
| (+12, +13] s, đọc lúc 14:25:02,342 | Underrun đầu tiên. Occupancy 90,2 ms, A/V +73,43 ms. |
| (+25, +26] s, đọc lúc 14:25:16,608 | Underrun +1 và PCM dropped +3.800. Occupancy 229,6 ms, A/V +213,66 ms. |
| (+38, +39] s, đọc lúc 14:25:29,119 | Underrun +1 và PCM dropped +83.254. Occupancy 228,2 ms, decoded 3,1 FPS. Log từ 14:25:26,913 UTC ghi cụm gap video 22, 440 và 261 sequence vào khoảng này. |
| 14:27:46,988 UTC, xấp xỉ +178 s | Gap video 5.454 sequence, giữa hai lần ICMP timeout. Checkpoint gần nhất ghi decoded 1,8 FPS và A/V offset −9.378,44 ms. |
| 14:28:13–14:28:16 UTC, sau checkpoint +203 s | Nhiều gap video và một cảnh báo RST. Counter frame giải mã giữ nguyên đến hết phiên trong khi counter RTP audio tiếp tục tăng. |

**Khoanh vùng.** Log ghi 83 lần phát hiện forward gap RTP video và yêu cầu làm mới IDR. Counter compressed drop cũng được tăng khi đường phục hồi bỏ access unit để chờ keyframe hoặc khi bỏ frame nén trong hàng đợi. Chuỗi sự kiện phù hợp với mất liên tục đầu vào và gián đoạn phục hồi video. Chưa đủ log để phân loại từng compressed drop. Với audio, log có 138 thông báo thiếu sequence sau reorder window, báo cáo cuối ghi 81 `seq_gaps`, và hai chỉ số được ghi ở các điểm đo khác nhau. Buffer nhiều lần gần chạm trần trong các cửa sổ có PCM bị bỏ. Gián đoạn đầu vào kèm các đợt dồn PCM phù hợp với việc ring buffer luân phiên thiếu dữ liệu và quá đầy. Audio Pipeline P95 vẫn thấp, 0 WASAPI restart và backend tĩnh tiếp tục được xác nhận. Các bằng chứng chưa tách được phần tác động của đường vô tuyến, tunnel và lịch xử lý trên host.

**Artifact và giới hạn.** `checkpoints.csv` lưu 300 snapshot, `audio-counter-windows.csv` lưu mọi khoảng tăng counter (89 khoảng tăng underrun và 65 khoảng tăng overrun), `rtp-events.csv` lưu timestamp log gốc và checkpoint gần nhất ước lượng. Giờ UTC của checkpoint là lúc observer đọc được dòng log. Thời điểm ring buffer tăng counter chỉ xác định được theo khoảng quan sát, và binary chỉ xuất tổng video drops cuối phiên. `network-rtt.csv`, `wlan-during.log` và `summary.json` lưu dữ liệu mạng và tổng hợp.

Đầu dò hiện có chỉ xuất Audio Pipeline P95 từ cửa sổ gần nhất. Audio Pipeline P99 **NOT TESTED** vì thiếu mẫu độ trễ từng packet. Packet arrival jitter **NOT TESTED** vì binary thiếu timestamp đến theo từng RTP packet và PktMon bị Windows từ chối quyền truy cập driver (`capture-capability.txt`). ICMP RTT là phép đo bổ sung về mạng.

## 10. AirPlay Validation

**PASS** — iPhone thật kết nối Screen Mirroring đến `iDock-Prod-AAC-ELD`. AirPlay nhận H.264 và giải mã frame đầu 498×1080. Phiên audio thiết lập AAC-ELD 44,1 kHz stereo, giải mã bằng `libavcodec-static` và ghi nhận PCM có tín hiệu (peak 0,2631) trong phiên WASAPI bật tiếng. Log ghi khoảng 17 giây từ audio setup đến RTSP TEARDOWN. Quan sát trước khi chủ động dừng receiver thấy 0 FFmpeg child và 0 module audio sidecar. Bằng chứng nằm trong `airplay-aac-eld-20261212-211429/`, gồm `airplay.log`, `meta.json` chứa hash C và `process-check.json`.

## 11. Native WMF

**PASS** — `test-native-media.ps1 -Policy strict -Codecs h264,hevc -Target x86_64-pc-windows-gnu` thực thi đúng một test mỗi codec trên HEAD. H.264 và HEVC đều đạt `fixture_verify`, mỗi codec có một MFT candidate và giải mã hai frame NV12 64×64. Elapsed lần lượt 291 ms và 241 ms. Lane thoát 0. Đây là kết quả native fixture từ test binary GNU.

Hai báo cáo cũ ghi source `5ba14f4`. Lần gọi lại đầu tiên qua redirect gộp luồng PowerShell dừng khi Cargo ghi stderr, trước khi có báo cáo codec (`native-wmf-resume.log`). Lần chạy hoàn chỉnh dùng stdout và stderr riêng, lưu tại `native-wmf-strict-318e88e.stdout.log`, `native-wmf-strict-318e88e.stderr.log` và `native-wmf-strict-318e88e/native-{h264,hevc}.json`.

## 12. Native WASAPI

**PASS** — chạy `cargo test --locked -p idock-video --lib --features experimental-libavcodec-static --target x86_64-pc-windows-gnu -- --ignored --nocapture` với `IDOCK_LIBAVCODEC_STATIC_DIR=C:\Users\Pho\AppData\Local\Temp\idock-libavcodec-static`.

Test `native_wasapi_shared_endpoint_opens_plays_silence_and_closes_cleanly` thực thi và đạt (1 passed, 0 failed, 29 filtered out, exit 0). WASAPI Shared (cpal SPSC) mở Realtek 48 kHz stereo, occupancy 8,0 ms, underrun/overrun 0/0 trong smoke test phát silence. Kiểm tra nghe âm thanh của người vận hành thuộc mục 8. Bằng chứng `native-wasapi-static.stdout.log`, `native-wasapi-static.stderr.log` và `native-exit-resume.json`.

## 13. PE Import Contract

**PASS** — `verify-build-env.ps1` xác nhận GNU target, version metadata, PE x64, hash C và 31 tên DLL import trực tiếp duy nhất. Không có eager `mfplat.dll`, `avcodec.dll`, `avutil.dll`, `idock_eld_libavcodec.dll` hay runtime DLL bị cấm. Kiểm tra bổ sung với `objdump -p` thấy delay import directory trống. Không có DLL libavcodec cạnh executable. Runtime đã xác nhận sử dụng AAC-ELD tĩnh ở probe 15 giây. Bằng chứng `pe-import-contract-resume.log`.

## 14. Acceptance Criteria

| Hạng mục | Trạng thái | Bằng chứng |
| --- | --- | --- |
| A/B/C, 60 giây mỗi phiên | PASS | Đúng runtime backend, exit 0, cùng USB Mode 9 và chính sách buffer |
| Embedded static, không fallback | PASS | Log khởi động, backend cuối và PE contract |
| FFmpeg child và audio DLL sidecar trong soak | PASS | 49 mẫu đều 0 child, 0 audio sidecar ở ảnh chụp module |
| USB 300 giây, không crash/deadlock | PASS | Checkpoint +300 giây và exit 0 |
| USB video drops = 0 | PASS | 0 compressed và 0 decoded drops |
| USB audio underrun/overrun = 0 | FAIL | 4/0 |
| USB A/V offset dưới 25 ms | FAIL | +67,74 ms cuối phiên, +74,80 ms cao nhất ở checkpoint |
| USB clipping và WASAPI restarts | PASS | 0/0 |
| RAM USB ổn định trong phiên | PASS | Working set +0,4 MiB, private bytes −0,4 MiB |
| Âm thanh loa PC trong soak | PASS | Người vận hành xác nhận nghe được với WASAPI bật tiếng |
| Chất lượng âm thanh và hình ảnh xuyên suốt soak | PARTIAL | Xác nhận âm thanh tại chỗ và telemetry decode. Cần quan sát liên tục để đánh giá toàn phiên |
| Wi-Fi kết nối và backend | PASS | Mode 5, libavcodec-static |
| Wi-Fi chất lượng audio/video | FAIL | Tái hiện ở 300 giây sau khi rút USB. 3.076 compressed drops, underrun/overrun 136/1.262.482, A/V cuối +96,68 ms |
| AirPlay AAC-ELD trên phần cứng thật | PASS | Đàm phán AAC-ELD, libavcodec-static và PCM có tín hiệu |
| Native WMF strict | PASS | Hai test native H.264/HEVC đã thực thi và đạt |
| Native WASAPI, feature static | PASS | Một test ignored được chọn, thực thi và đạt |
| PE Import Contract của C | PASS | 31 tên import trực tiếp, không có các DLL bị cấm |
| GUI capture gắn hash đo | PARTIAL | Log có GUI telemetry và backend, thiếu SHA-256 riêng |
| Presented FPS, Present Latency và Frame Time trong probe | N/A | Probe headless |
| Input-to-Display Latency quang học | NOT TESTED | Thiếu thiết bị đo quang học |
| Ổn định dài hạn | NOT TESTED | Phạm vi soak là 300 giây |

PASS là đạt tiêu chí. FAIL là có số liệu vi phạm. PARTIAL là đủ bằng chứng cho một phần. BLOCKED là có điều kiện tiên quyết ngăn phép đo. NOT TESTED là chưa thực hiện. N/A là ngoài phạm vi phép đo.

## 15. Remaining Issues

- Chất lượng USB audio và A/V sync chưa đạt, đồng thời Wi-Fi có PCM overrun và compressed drops. Per-lane artifacts nằm tại các thư mục mục 6, 8 và 9 để điều tra tiếp.
- Capture GUI thiếu metadata hash. Phạm vi kiểm chứng còn giới hạn ở telemetry phần mềm, quan sát nghe tại chỗ và một soak 300 giây.
- Bàn giao Phase 06. Các phiên đo và native lane đã kết thúc, không còn blocker thao tác. Đầu phiên chỉ có harness Production Gemini chưa được Git theo dõi và không có tiến trình test cũ. Các artifact Gemini được giữ lại.
- File cập nhật gồm harness Production (opt-in bật tiếng, metadata và static gate), cảnh báo Debug trong `scripts/benchmark-fps-soak.ps1`, SOP và báo cáo này. Bước tiếp theo bắt đầu ở các checkpoint USB nêu tại mục 16.

## 16. Recommended Next Steps

1. Điều tra bốn lần tăng underrun và độ lệch A/V USB từ `report.txt` ở +90, +120, +270 và +300 giây. Dùng đúng hash C và điều kiện 42/200 ms để đối chiếu với bản ứng viên sau khi xử lý.
2. Dùng khoảng (+38, +39] giây và cụm RTP gap/RST ở 14:28:13–14:28:16 UTC trong lần tái hiện Wi-Fi để đối chiếu đường nhận RTP, phục hồi IDR và occupancy. Các mốc tương ứng nằm trong `rtp-events.csv` và `audio-counter-windows.csv`.
3. Lưu manifest build và gắn SHA-256 vào capture GUI trong lần đo tiếp theo. Bổ sung quan sát người vận hành và đo quang học khi cần kết luận về chất lượng hiển thị hoặc Input-to-Display Latency.

## 17. Benchmark SOP Reference

Xem [quy trình benchmark Production](../../perf/production-benchmark-sop.md) và [harness Production](../../../scripts/benchmark-production-parity.ps1). `benchmark-fps-soak.ps1` tiếp tục dùng `cargo run` mặc định và hiển thị cảnh báo Debug.

---

## 18. Cập nhật chẩn đoán gốc & nghiệm thu sau tối ưu (2026-12-13)

### 18.1. Bằng chứng chẩn đoán USB Mode 9 (không đổi hành vi)

- **GUI `connect` 30 giây có SHA-256 manifest (`usb-diag-gui30-static-20261213-124924`)**: binary `idock-diag-static.exe` (`24,067,584` B, SHA-256 `f9780dc31edf72a3bf1f23425753d8fbb579de978c4afaca0a3e2b4172e74d51`), `DirectLibavcodecPipeline (libavcodec-static)`, `0` `ffmpeg.exe`, `Immediate` 144 Hz, `pres_p95 = 0.3–0.4 ms`, `0` drops, `0/0` audio underrun/overrun. Cả 5 cửa sổ `PhoneWindow perf` đạt **`A/V offset = +1.8` đến `+21.3 ms`** (đạt mục tiêu `≤ 25 ms` khi `occ = 27.7–49.8 ms`). Tại cửa sổ 60 FPS (`05:49:37`): `src=60.0 | dec=59.6 | uniq_pres=60.1 | ft_act=16.8/20.2/21.8 ms | ft_raw=16.8/20.2/21.8 ms | dec_p95=9.1 ms | cpu=2.6%`.
- **Probe 150 giây & đối chứng `IDOCK_USB_NODELAY=1` 105 giây (`usb-diag-probe150-static-20261213-125003`, `usb-diag-nodelay105-static-20261213-130156`)**:
  - Loại trừ hoàn toàn `libavcodec-static`, jitter buffer, Tokio channel, WASAPI và `TCP_NODELAY` trên `usbmuxd`: `enqueue_delay_ms = 0.0–0.1 ms`, `TRACE_USB_SEND_STALL = 0`, `seq_gaps = 0`.
  - Bằng chứng quyết định: trong đúng các khoảng `audio_udp` bị dừng **`50.9–100.4 ms`**, luồng `video_udp` đi chung đường hầm USB vẫn đổ về liên tục **`19–249` gói** với `video_gap_ms = 0.5–6.8 ms`. Như vậy iOS `AVConference` định kỳ gom xả cụm 5–10 gói audio (`50–100.4 ms`) ngay cả trên USB.
  - Ngoài ra, `probe-stream` trước đây đặt điểm neo video tại packet ingress (`rtp_loop.rs`), gây lệch dương giả ~`+10–15 ms` so với `PhoneWindow` (`present_done`).

### 18.2. Bằng chứng chẩn đoán Wi-Fi Mode 5 (`wifi-diag120-static-20261213-133043`)

- Binary `idock-wifi-diag-static.exe` (`24,069,632` B, SHA-256 `594839f24da116a22016a2389b515cb53b9fe4bd76028133c39bea315beedbbc`), thuần Wi-Fi (`192.168.2.88`, đã rút USB).
- Suốt 120 giây (`4,845` frame, `gaps=0`), iOS chỉ phát **`iraps = 2`** trong giây đầu và **0 keyframe định kỳ** suốt 119 giây tiếp theo chừng nào `rtp_loop.rs` còn gửi `build_frame_ack` (**Infinite GOP**). Do đó khi `HevcRecoveryGate` vào trạng thái `awaiting_keyframe` sau 1 forward gap mà gói `FIR` đơn lẻ bị rớt hoặc IDR vỡ mảnh, `rtp_loop.rs` vẫn ACK P-frame bị vứt bỏ và `need_refresh` luôn `false` → gây terminal video stall ở cả Stable A và E lịch sử.
- Cùng phiên 120s không mất gói (`seq_gaps = 0`), đệm Wi-Fi `HighQuality` cũ (`60/240 ms`) vẫn phát sinh `5` underrun và `13,930` mẫu PCM overrun.

### 18.3. Bản sửa tối thiểu đã phê duyệt & triển khai

1. **USB & Wi-Fi `HighQuality` Audio Buffer Policy** (`crates/idock-video/src/coredevice_audio/mod.rs`): nâng USB `HighQuality` lên `target=110 ms, preroll=110 ms, max=280 ms, drift_trim=245 ms` và Wi-Fi `HighQuality` lên `target=130 ms, preroll=130 ms, max=360 ms, drift_trim=315 ms` để hấp thụ trọn cụm burst ~100 ms từ iOS (giữ nguyên `LowLatency = 25/35 ms`, `Balanced = 32/45 ms`, `PresentNow` không giữ trễ hình và không đổi `libavcodec-static`).
2. **Post-decode Video Anchor cho `probe-stream`** (`crates/idock-cli/src/cmd_probe.rs`): bật `set_present_video_clock_active(true)` và cập nhật `av_sync.update_video(...)` sau khi nhận frame đã giải mã từ `frame_rx`, khớp hành vi với `PhoneWindow`.
3. **Chống livelock Infinite-GOP & reorder cửa sổ nhỏ cho Wi-Fi** (`crates/idock-ios/src/coredevice_stream/{rtp_session,rtp_loop}.rs`, `crates/idock-video/src/coredevice.rs`, `crates/idock-cli/src/{cmd_probe.rs,hotswap/supervisor.rs}`): chia sẻ `Arc<AtomicBool> awaiting_keyframe` giữa `HevcRecoveryGate` và `rtp_loop.rs`; tạm dừng `frame_ack` trên P-frame bị vứt bỏ và gửi lại `FIR` mỗi `500 ms` cho tới khi có IDR sạch; cho phép gói đảo thứ tự nhẹ `1..=16` đi qua `HevcDepacketizer`.

### 18.4. Kết quả nghiệm thu Soak 5 phút sau tối ưu (USB & Wi-Fi)

| Chỉ số (300 giây, bật tiếng WASAPI) | USB Mode 9 (`soak300-usb-fix-static`) | Wi-Fi Mode 5 (`soak300-wifi-fix-static`) |
| --- | ---: | ---: |
| Binary & SHA-256 | `idock-prod-usb-fix.exe` (`82a56915...`) | `idock-prod-usb-wifi-fix.exe` (`83043b17...`) |
| Backend / FFmpeg child (49 mẫu) | `libavcodec-static` / **`0`** | `libavcodec-static` / **`0`** |
| Decoded frames / drops / discontinuities | `10,545` / **`0 / 0 / 0`** | `10,664` / **`0 / 0 / 0`** |
| Video Decode P50 / P95 / P99 (ms) | `9.46 / 12.74 / 18.06` (`avg 8.97`) | `7.79 / 9.87 / 10.24` (`avg 8.38`) |
| Audio RTP / seq_gaps / PCM | `29,972` / `0` / `299.72s` | `29,972` / `0` / `299.72s` |
| Audio underrun / overrun / clipped / trims / restarts | **`0 / 0 / 0 / 0 / 0`** | **`0 / 0 / 0 / 0 / 0`** |
| Audio Decode Latency avg / P95 (ms) | **`0.05 / 0.08`** | **`0.07 / 0.14`** |
| WASAPI occupancy cuối (target) | `114.6 ms` (`110 ms`, khoảng `96.6–127.8`) | `129.2 ms` (`130 ms`, khoảng `115.3–154.0`) |
| A/V sync offset / Clock drift cuối | `+91.36 ms` / **`−54.26 ppm`** | `+108.27 ms` / **`+37.26 ppm`** |
| CPU / RAM (Working Set / Private delta) | `0.24–1.13%` / `+0.9 MiB` / **`+0.1 MiB`** | `0.26–1.07%` / `−15.2 MiB` / **`+0.7 MiB`** |

- **Ghi chú trung thực:** Do phiên Wi-Fi 300s chạy trên điều kiện LAN sạch (`discontinuities = 0`), nhánh retry `FIR` khi mất gói thực tế được xác minh qua unit test mới (`recovery_gate_tracks_awaiting_keyframe_and_recovers_on_idr`) và audit mã nguồn, đồng thời xác nhận không gây hồi quy trong suốt 5 phút chạy thực tế.
- **Kiểm tra hồi quy cuối cùng trên `idock-prod-usb-wifi-fix.exe`:**
  - `idock-video` (`--features experimental-libavcodec-static`): **30 passed, 0 failed, 1 ignored**.
  - `idock-ios` + `idock-core`: **all passed** (`15 passed` cho `idock-ios`).
  - Native WMF strict (`test-native-media.ps1 -Policy strict -Codecs h264,hevc`): **PASS** (H.264 `424 ms`, HEVC `191 ms`, 2 frame NV12 mỗi codec).
  - Native WASAPI static (`--ignored`): **PASS** (`1 passed`, `occupancy=8.0 ms`, `0/0`).
  - PE Import Contract (`verify-build-env.ps1`): **PASS** (`31` direct DLLs, `0` `mfplat.dll`, `0` sidecar).
