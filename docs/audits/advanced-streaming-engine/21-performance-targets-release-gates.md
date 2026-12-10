# 21 — Performance targets and release gates

Baseline feature NOT TESTED. **Research target** là giảm P95/P99 end-to-end/frame age/copy cost, preserve quality, giữ sustained source unique FPS hơn 60 nếu backend hỗ trợ, nhịp audio liên tục và offset có bound. **Engineering target** là budgets thống kê đo bằng [methodology](15-benchmark-methodology.md), freeze trước khi so challenger. **Verified result** chỉ khi có build/topology, comparable samples, adjusted interval, trace/fixture references. **Release requirement** là các gate bên dưới cộng [Production Readiness](../production-readiness/18-production-release-gates.md).

| Gate | Required evidence và điều kiện chặn |
|---|---|
| G01 Baseline | V01–V03 và reproducible lab matrix có ít nhất one known-good control, report error/CI/sample count. T01 checkpoint đặt margin cải thiện và giới hạn regression theo baseline noise. |
| G02 Default parity | Active mode không regression startup, codec failure typing, native HID edges, WDA/AirPlay và same-peer switching. Existing tests pass trên frozen snapshot, mandatory clean Windows. |
| G03 Low Latency | P02, V03–V06 và optical tail A/B. P95/P99 trong margin baseline đã duyệt, frame/ref correctness, delivered resolution/color ở fixture match, queue/copy/resource bounded. |
| G04 Adaptive | P04/P05 theo scope. Effective knob verify, no unbounded reconnect/oscillation; no unsupported quality selection, fidelity/aspect correct. |
| G05 Native FPS | P06/P07 cùng topology; source/unique/present evidence, measure panel modes; sustained band approved cho 90/120. Repeats không tính, no fake FPS. |
| G06 Audio | P08/P09 cho playback; P10 và agreed signed offset/drift/error/continuity budget trước sync claim. Endpoint errors preserve video; startup with absent device. |
| G07 Resilience | P11/V15/V16. No crash, long soak no unbounded resource rise, no stuck input/pairing mismatch, no audio leaking on shutdown. |
| G08 Supply/privacy | V17/V18 và existing installer/approval gate. No new startup dep, notice/SBOM/license/patent/signature review, no secret/content logs. |

Freeze budgets từ paired runs. Ví dụ choose improvement margin lớn hơn 95% noise floor, acceptance so upper bound của latency+drops/copy regressions với margin dựa vào use case; user owner duyệt quality và AV threshold. Critical timings regress out-of-margin → giữ flag off và rollback. Monthly baseline refresh nếu hardware/runner thay đổi. Gate G05/G06 áp dụng khi feature được enable; các gates cũ có hiệu lực riêng. Khi thiếu dữ liệu ghi “pending baseline”.

