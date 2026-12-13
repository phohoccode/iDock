# Đối chứng Stable và Experimental qua Wi-Fi

## Thiết lập

Hai tiến trình chạy tuần tự, A trước E, mỗi phiên `probe-stream` đúng 300 giây. Người vận hành xác nhận rút USB, giữ iPhone 14 Pro iOS 27.3 trên cùng AP, giữ vị trí và độ sáng, và phát lặp cùng video có chuyển động và âm thanh. Inventory, route và socket tới iPhone chứng minh kết nối WLAN. Probe headless và WASAPI muted trên cả hai, audio vẫn được giải mã và đưa vào pipeline. Chất lượng nghe qua loa PC và GUI presentation là **N/A** trong hai phiên này.

```powershell
# A, Stable có mode Wi-Fi mặc định.
idock-v0.4.1-windows-x64.exe probe-stream --wifi --seconds 300 --progress-secs 1 --prod-audio --audio-muted
# E, chọn cùng Mode 5.
idock-prod-embedded.exe probe-stream --wifi --seconds 300 --progress-secs 1 --prod-audio --audio-muted --negotiator-mode 5
```

A gọi baseline `idevice::build_screen_video_offer`. E Mode 5 gọi cùng hàm, cùng phiên bản dependency theo lockfile. Stable ghi cổng UDP và kích thước đầu ra 1184×2576. E ghi thêm effective mode 5, stream mode 4, `420f`, JBM 1 và dải offer 0,3–6,0 Mbps. Bitrate thực tế biến thiên theo nội dung và gián đoạn. Cả hai kích hoạt AAC-ELD libavcodec-static, WASAPI 48 kHz stereo, target/cap 60/240 ms.

Runner và bộ phân tích nằm trong `target/regression-benchmarks/`. Dữ liệu mới nằm trong `wifi-control-20261212-214339/{A,E}/` gồm `report.txt`, `probe.log`, SHA và arguments trong `meta.json`, `samples.csv`, `network-rtt.csv`, `interface-counters.csv`, `wlan-during.log`, và kết quả rút từ raw log. Phép đo dùng checkpoint từng giây, process khoảng 5 giây, ping iPhone/gateway và lấy mẫu WLAN khoảng 15 giây. Bộ lọc debug bật cùng hai module RTP cho A và E.

Lần khởi động `wifi-control-20261212-214314` dừng trước streaming do cách PowerShell đóng gói JSON mảng. Runner được sửa để đọc đúng inventory. Sau A, `netstat -s -p tcp` không trả kết quả kịp, nên thu mẫu TCP cuối A và kiểm tra devices ngay sau A còn thiếu. Runner chuyển sang lấy TCP IPv4 toàn host qua .NET cho E. Cặp phép đo có khoảng nghỉ giữa phiên, không chồng tiến trình và mỗi binary vẫn chỉ chạy một phiên streaming.

## Số liệu so sánh

**Cả hai phiên hoàn thành 300 giây và thoát mã 0. Cả hai đều không đạt chất lượng.** Stable dừng video đến hết phiên. E phục hồi video trong phiên này và có nhiều lỗi audio hơn. RTT, timeout, RTP gap và lượng frame nhận được khác nhau giữa hai phiên, nên chưa đủ điều kiện để xếp hạng độ ổn định theo mã nguồn.

| Video | A, Stable | E, Experimental |
| --- | ---: | ---: |
| Source / received / decoded FPS ở snapshot cuối | 30,0 / 29,5 / 2,6 | 30,0 / 13,8 / 17,6 |
| Tổng frame / FPS cả phiên | 3.549 / 11,83 | 8.792 / 29,31 |
| Compressed / decoded drops | 5.743 / 0 | 964 / 0 |
| Video Decode P50/P95/P99, ms | 7,15 / 11,60 / 13,12 | 5,81 / 11,35 / 14,21 |
| Video RTP forward gap / discontinuity | 9 / 9 | 32 / 32 |
| Stall với ≥2 checkpoint không có frame mới, gồm terminal | 1 | 2 |
| Stall dài nhất và phục hồi | 180 giây, từ +120 đến hết phiên | 41 giây, từ +258 đến checkpoint +299. Stall còn lại 3 giây |
| Bitrate telemetry cuối, kbps | 830 | 1.968 |
| Presented FPS | N/A | N/A |

| Audio và đồng bộ | A, Stable | E, Experimental |
| --- | ---: | ---: |
| PCM giải mã | 298,05 s | 280,49 s |
| Audio Pipeline avg / P95 cuối, ms | 0,09 / 0,21 | 0,36 / 0,64 |
| Audio Pipeline P95 giữa các checkpoint, ms | 0,1–2,2 | 0,1–3,4 |
| Underrun / overrun, overrun tính theo PCM sample xen kẽ | 22 / 304.446 | 70 / 978.076 |
| Occupancy min–max / cuối, ms | 42,5–238,7 / 158,1 | 10,0–240,0 / 219,8 |
| Audio RTP seq gaps / thông báo thiếu sequence sau reorder | 6 / 24 | 34 / 97 |
| Clipped samples / raw PCM peak | 0 / 0,7829 | 29.442 / 1,4699 |
| Drift trims / WASAPI restarts | 6 / 0 | 28 / 0 |
| A/V offset P50 / P95 / P99, ms | +118,21 / +204,53 / +213,97 | +162,28 / +216,86 / +272,81 |
| Max absolute A/V offset / offset cuối, ms | 221,76 / +150,10 | 1.070,38 / +218,94 |
| Checkpoint offset có `abs ≥ 25 ms` | 299/300 | 294/298 |
| Drift min–max / cuối, ppm | −375,3 đến +263,7 / +113,90 | −500,0 đến +495,5 / 0,00 |
| Checkpoint `discontinuity_reset` | 1 | 2 |
| Backend / FFmpeg child lớn nhất | Static / 0 | Static / 0 |

| Hệ thống | A, Stable | E, Experimental |
| --- | ---: | ---: |
| CPU trung bình / max, % | 0,42 / 1,04 | 0,62 / 1,09 |
| GPU trung bình / max, % | 5,71 / 23,30 | 14,61 / 38,09 |
| Working set trung bình / max, MiB | 160,28 / 164,03 | 161,30 / 164,01 |
| Private bytes trung bình / max, MiB | 169,02 / 172,76 | 170,14 / 172,82 |
| Tăng working set / private sau mẫu đầu từ 10 giây, MiB | +6,25 / +5,90 | +1,04 / +0,90 |
| Handle count / thread count, min–max | 459–591 / 22–34 | 427–594 / 21–33 |
| Tình trạng tiến trình | Thoát 0, không phục hồi video trong cửa sổ đo | Thoát 0, có frame mới ở cuối |

Thời gian tiến trình gồm setup và shutdown là 304,67 giây ở A và 302,54 ở E. A lưu 300 checkpoint. E lưu 299 checkpoint và final report của phiên 300 giây, với 35 frame mới, thêm 1 underrun và 28.676 mẫu PCM bị bỏ sau checkpoint +299 giây. Phân vị trên dùng checkpoint thực tế, không thêm mẫu giả cho +300.

## Mạng và mức độ tương đương

Cả hai giữ cùng BSSID, 802.11ax 5 GHz, kênh 100 trong các mẫu WLAN. E khởi động khoảng 104 giây sau khi A thoát do lệnh lấy TCP cuối A bị chậm. Hai phiên có cùng thiết bị, route, mode, độ phân giải, audio buffer policy và thiết lập mute. Link rate và tải RTP thực tế thay đổi.

| Điều kiện và quan sát | A, Stable | E, Experimental |
| --- | ---: | ---: |
| RTT tới iPhone trước phiên | 65 và 77 ms, 1 timeout | 42 và 190 ms, 1 timeout |
| RTT gateway trước phiên | 1 ms trong cả 3 mẫu | 1 ms trong cả 3 mẫu |
| PC WLAN RSSI / signal | −57 đến −54 dBm / 65–85% | −57 dBm / 70–86% |
| RX / TX link rates, Mbps | 288–961 / 432–721 | 576–961 / 480–865 |
| iPhone RTT P50/P95/max trong phiên, ms | 3 / 27 / 168 | 3 / 170 / 400 |
| iPhone ICMP timeout | 2/117 (1,7%) | 8/118 (6,8%) |
| Gateway RTT P50/P95/max, ms | 1 / 14 / 79 | 1 / 24 / 70 |
| Gateway ICMP timeout | 0/117 | 0/118 |
| Adapter RX / TX bytes, chênh mẫu đầu/cuối | 222.323.456 / 11.772.675 | 188.190.618 / 7.517.577 |
| Adapter RX/TX errors và discards | 0 | 0 |
| TCP IPv4 retransmit toàn host | N/A, lệnh sau phiên chưa trả kết quả | +422 trên +40.937 segments sent |
| RST trong log iDock | 0 | 0 |
| RTP Arrival Jitter, lưu lượng nền tách theo flow | N/A | N/A |

**Độ tương đương PARTIAL.** Kiểm soát được cấu hình và topology. E có RTT tail cao hơn, nhiều ICMP timeout hơn và số gap RTP cao hơn, đồng thời vẫn xuất nhiều frame hơn. Các byte adapter và CPU/GPU ở trên bao gồm cửa sổ có tải video khác nhau. Kết quả chứng minh lỗi đã có ở Stable và chỉ cho phép mô tả chênh lệch quan sát được. [Diễn giải cổng quyết định](03-regression-localization.md)

## Quy ước và giới hạn

- Frame counter hiện thời là bằng chứng chính cho stall. Một stall phục hồi trong bảng cần ít nhất hai checkpoint liên tiếp không có frame mới giữa hai lần tăng. Độ dài hồi phục tính đến checkpoint tăng tiếp theo. Terminal stall được tính từ lần tăng cuối đến mốc +300 giây, với độ phân giải checkpoint 1 giây.
- Source FPS và decoded FPS ở cuối là snapshot telemetry. Để so throughput cả phiên, dùng tổng số frame chia 300 giây. Compressed drops, decoded drops, RTP gap và audio reorder miss là các counter riêng ở các điểm đo khác nhau.
- Audio P95 là latency pipeline packet-to-PCM theo cửa sổ của bản chạy. Audio Pipeline P99 và RTP Arrival Jitter là N/A vì thiếu mẫu từng packet ở cả hai bản. RTT và timeout ICMP là số đo riêng. Startup và steady-state RAM được trình bày riêng nếu quan sát được.
- A/V offset là software telemetry. Phân vị ký hiệu P50/P95/P99 của offset giữ dấu. Maximum absolute offset đo độ lớn. Drift A/E dùng phương pháp ước lượng khác nhau. Drift trims đếm thao tác cắt buffer, không phải slope hoặc mức resample bù theo từng packet.
- Interface bytes gồm lưu lượng iDock và nền. TCP retransmission thu được theo toàn host, chưa gắn riêng với socket CDTunnel. Log timestamp là thời điểm phát hiện RTP gap. Checkpoint audio chỉ định khoảng quan sát tăng counter.
