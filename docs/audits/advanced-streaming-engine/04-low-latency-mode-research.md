# 04 — Ultra-low latency

**CONDITIONAL GO** cho host pipeline. Latest-frame watch và GPU NV12 đã có. Lợi ích cần chứng minh ở frame age và optical input-to-photon, tránh giảm cadence bình thường hoặc tăng recovery sau packet gap. [Pipeline](02-current-streaming-architecture.md).

- Compressed CoreDevice/AirPlay giữ thứ tự AU/config và giới hạn theo age, byte, depth. Drop đã xảy ra khi queue full. Nếu mất AU có thể ảnh hưởng chuỗi reference, đánh dấu discontinuity, invalidate decoder output sau lỗi, giữ parameter set hợp lệ, dùng refresh đã xác minh theo backend hoặc restart với budget. Tiếp tục từ điểm truy cập ngẫu nhiên sạch sau khi schema PoC xác nhận codec flags. Thiếu bằng chứng dependency thì xử lý theo khả năng mất reference. JPEG độc lập có thể giữ JPEG hoàn chỉnh mới nhất. [RFC 7798](26-evidence-and-references.md#r01).
- Sau decode, giữ slot latest cho Low Latency và đo thời gian cuối cùng đã hiển thị. Balanced giữ chính sách mặc định cho đến khi có baseline. High Quality chỉ có nghĩa nếu có source control đã chứng minh hoặc policy đồng bộ có khác biệt đo được. Tách stale/duplicate/surface-retry và intentional drop.
- MFT low-latency là candidate có điều kiện. Thử sync vs async đúng lifecycle, MFT nhận setting và đo output. Tái sử dụng worker WMF hiện có; tách JPEG decode khỏi I/O khi scheduling trace xác nhận contention; gom sample buffers và giữ quota.
- Dùng frame-ready winit user event có coalescing, xin redraw một lần khi có work. Render chrome vẫn xử lý độc lập. Kiểm thử Mailbox/FIFO theo refresh rate và DWM. Khi surface timeout/reconfigure báo trạng thái riêng, không tính frame đã present.
- Input dùng ordered lane nhận event tại UI, movement replaceable trong cùng pointer/barrier/epoch; Down/Up và key edges là barrier. Queue bounded, khi overflow edge phát lỗi và release/cancel có kiểm soát. Handoff không tự động replay input cũ. Tối ưu WDA riêng với native HID.

T03–T06 cần so A/B Baseline↔Low Latency trên cùng cảnh/transport/GPU. Cho phép roll back từng flag. Degrade sạch về sync WMF, CPU texture upload, renderer mặc định. [PoC](16-proof-of-concept-plan.md), [queue ADR](20-architecture-decisions.md#a02).

