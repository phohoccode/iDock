# 05 — Adaptive video quality

**CONDITIONAL GO** cho adapt host và PoC WDA. Quyền đổi chất lượng khi đang stream qua CoreDevice/AirPlay hiện INCONCLUSIVE.

| Backend | Knob có evidence | Runtime, restart và giới hạn |
|---|---|---|
| CoreDevice USB | Builder pin có offer AVC/HEVC, FLS và ladder, iDock dùng HEVC receiver | Không có setter mức bitrate/resolution/FPS/GOP/profile trong route hiện đọc. RCTL/RTCP refresh signal không chứng minh runtime quality control. Kiểm chứng offer, ACK, actual bitstream riêng từng case. |
| CoreDevice Wi-Fi | Chia sẻ media session setup, khác tunnel | Trạng thái USB không chứng minh Wi-Fi. Runtime/controlled restart/fixed encoder UNKNOWN. |
| WDA MJPEG | Appium XCUITest settings mjpegServerFramerate, mjpegScalingFactor, mjpegServerScreenshotQuality | Chi tiết server/version/cấu hình có hiệu lực với iDock cần P04. Không có bitrate encoder trực tiếp, H.26x profile hoặc GOP. |
| AirPlay | shairplay nhận cấu hình và frames từ sender | Không thấy iDock điều khiển bitrate/res/FPS. Format change sender-driven cần xử lý như discontinuity khi cần. |

[R02](26-evidence-and-references.md#r02), [R04](26-evidence-and-references.md#r04), [R05](26-evidence-and-references.md#r05).

## Phân loại pressure

Link dùng bytes tại ingress theo protocol layer, arrival gap/variance, sequence/loss có định nghĩa, RTT chỉ khi có support và queue transport age. Goodput là tốc độ nhận của stream hiện tại, capacity là ước lượng có uncertainty. Decode dùng enqueue→output, queue occupancy, no-output/error, cadence; renderer dùng upload, GPU eligible timestamps, unique surface submit, compositor FPS và DWM mode. Nếu cả hai cùng đổi hoặc evidence thiếu, đánh dấu Mixed/Unknown. Không suy ra IP packet loss từ decoder gaps, hoặc Wi-Fi congestion từ mọi drop.

## Controller đề xuất

Giữ Auto policy độc lập transport. Rolling robust stats theo từng epoch, warm-up sau start/route change. Áp lực xấu liên tiếp giảm một bậc, tốt bền tăng một bậc, có hysteresis bất đối xứng, cooldown, soak time, user min/max, budget lần đổi. Host-only action giới hạn upload/shed decoded hoặc JPEG đã xác minh và báo giảm tải máy nhận. Source action chỉ có nếu capability nói hỗ trợ, one-in-flight, generation và TTL, xác nhận qua wire + cadence/dimensions rồi commit. Reject thông số, timeout, mismatch hoặc fail restart → rollback và khóa knob đến khi recheck. No-source cap giữ video hiện tại.

Ứng viên 480p/720p/1080p/Native/Custom ánh xạ sang long edge hoặc width/height thực tế, khóa aspect ratio, preserve orientation và encoder alignment; label effective resolution. WDA scale percentage và FPS thực tế mới quyết định profile. Figure resize desktop không thay đổi bitrate. Giữ chế độ Manual/Balanced trên mọi backend. [P04/P05](16-proof-of-concept-plan.md#p04).

