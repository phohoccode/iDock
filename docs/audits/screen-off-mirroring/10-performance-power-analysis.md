# 10 · Hiệu năng và công suất

**NOT MEASURED** trên iPhone. Audit không chạy phiên live, không đổi cấu hình panel/Auto-Lock, không có kết quả saving pin, độ trễ hoặc thermal. Native codec init/fixture trên Windows đo decoder host, không đo iPhone/off-mode. Có thể tắt nguồn panel mà SoC/compositor/encoder/Wi-Fi vẫn dùng điện, giữ màn sáng lâu bằng fallback có thể tăng tổng năng lượng. Tần số quét ProMotion lên tới 120 Hz theo thông số không phải tần số video capture được bảo đảm. [R04](17-evidence-and-references.md#r04).

## Lab A/B

Ghép cặp trên cùng model/iOS build, DDI/provider, nguồn video, scene chạy thử có timer/counter hoặc video pattern hợp lệ, phiên bản iDock và iGPU/dGPU. Đo riêng USB (có thể sạc) và Wi-Fi (dùng pin hoặc nguồn external ổn định). Ghi môi trường RF, khoảng cách, router, bitrate/codec/profile, độ phân giải, orientation, local ambient, AOD/Night Shift/auto brightness/power mode do owner cho phép. Không trộn ước lượng USB dòng sạc với energy tiêu thụ của điện thoại.

| Chỉ số | Phương pháp | Tránh sai số |
|---|---|---|
| iPhone battery | Wi-Fi không sạc, battery trend dài đủ độ phân giải, đoạn start/stop cùng phạm vi SoC. Nếu thiết bị lab có meter tổng được hiệu chuẩn, log Wh và charging state. | % pin thấp độ phân giải và hệ thống có thermal/throttling. USB power meter có năng lượng vào và mức sạc, không đo điện riêng panel. |
| Công suất panel/luminance | Provider readback được định nghĩa cho built-in panel, light meter/camera manual exposure không che sensor. Có đối chứng scene sáng, black screen, dim, AOD. Panel power riêng chỉ đo nếu có telemetry thiết bị hợp lệ, không tháo máy. | Optical dark chứng minh không phát sáng trong giới hạn dụng cụ, không chứng minh power state off. Total system W không đủ phân rã panel. |
| Device temperature | Nhiệt bề mặt bằng sensor/camera được hiệu chuẩn hoặc thermal status công khai của app lab nếu có, cùng vị trí/hướng, ambient và chiều sạc. | Không có sensor OS hợp lệ thì chỉ báo surface. Dừng khi thiết bị báo nóng/power restrictions. |
| Frame rate, cadence, drops | Tách RTP timestamps/AU, decoder seq, `watch` overwrite, upload/present, nội dung động. Log gap/burst, cadence p50/p95/p99, packet/drop reasons, local display refresh và bitrate. | Không dùng repaint frame cũ, PCR/RTCP hoặc decode FPS thay actual distinct picture cadence. Static content adaptive FPS cần đối chứng scene động. |
| Video latency | Camera cùng clock quay iPhone ở panel On baseline và PC, hoặc app lab timecode được đồng bộ khi panel Off. Đo ingest→decode→present bằng monotonic PC clock, label domain. | Không dùng camera nhìn panel đã tắt để tính photon. Không trừ đồng hồ iPhone/Windows chưa hiệu chuẩn. |
| Input latency | Mốc Windows event, native send/receipt và app effect/counter trên frame. Device test ASCII tap/swipe/scroll/type. | API return chỉ là delivery/processing ở boundary. Bỏ mẫu app bị overlay/lock trong positive test và ghi riêng nguyên nhân. |
| CPU/GPU, bandwidth | ETW/Performance Counters, CPU%, working set, GPU 3D/Video Decode, NIC tunneled bytes và app media bytes. | Cùng driver, instrumentation overhead đo A/A, GUI hidden/present modes không lẫn. |
| Session stability | Record healthy minutes, intervals suspended, first frame after reconnect, local wake events, auth state and restoration outcome. | Bounded gap rõ giữa planned handoff và guarantee “uninterrupted”. Không báo zero gap khi chỉ giữ cửa sổ mở. |

## Thiết kế đối chứng và ngân sách

A/A cùng ordinary mirror để ước tính nhiễu. A = panel On mức sáng và workload cố định, B = physical Off chỉ khi provider qua P1–P6. D = manual dim riêng, E = manual auto-lock dài hơn riêng. D/E không được đặt vào nhãn B. Làm nhiều lượt A/B xen kẽ, cùng duration, median và p95/p99 với count/sai số đo. Lượt soak 30 phút và 60 phút đề xuất cho phiên ngắn/dài trước khi đặt SLA. Nếu brightness tự tăng do ambient hoặc lock xảy ra, đánh dấu out-of-condition và báo separately.

SLO release do chủ dự án chốt từ measured baseline. Với mỗi metric tách `baseline_p95`, noise band, allowed change và absolute target nếu có. Mất input hoặc panel wake trong positive test là lỗi chức năng dù latency trung bình tốt. Không đòi giữ 60 FPS tuyệt đối trên scene tĩnh hoặc thay codec/range/quality để đạt số. [P8](11-proof-of-concept-plan.md#p8) · [Validation](15-validation-test-plan.md).
