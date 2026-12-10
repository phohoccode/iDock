# 10 — Decoder and GPU

[WMF](../../../crates/idock-video/src/wmf.rs#L313) đã có platform probe, lựa chọn MFT, typed errors và geometry; sync ProcessInput/Output, tạo sample/contiguous buffer và copy NV12. MFT fallback có thể enumerate async, nhánh unlock chưa chứng minh async event pump hợp lệ. Synchronous MFT hoạt động theo contract hiện tại, hardware chưa được chứng minh bởi name/activation. Sample binding NAL media time khác capture clock. Pixel pipeline bằng [GpuRenderer](../../../crates/idock-window/src/gpu.rs#L614) giữ texture giữa các kích thước giống nhau, upload Y/UV hoặc RGBA, NV12 shader hiện có giả định về màu. Fallback CPU conversion riêng khi cần. [Microsoft](26-evidence-and-references.md#r06).

| Candidate | Điều kiện và phép đo | Rollback |
|---|---|---|
| Sync WMF / CPU NV12 upload | Baseline HEVC/AVC, giữ low-delay attribute nếu MFT hỗ trợ và P03 cho thấy gain | Giữ codec path cũ và typed unsupported. |
| Dedicated decoder owner với sample pool | COM/apartment ownership, out-of-band control, cap in-flight/decode pending, ensure stream-change/reorder | Sync route hiện tại, tắt pool flag. |
| Async WMF | Event generator NeedInput/HaveOutput/DrainComplete, bind devices đúng order, cancel event callbacks | Probe riêng; fallback sync theo typed error nếu hợp lệ; no loop. |
| D3D11 DXGI surfaces → renderer | Cùng adapter LUID, format/stride/crop/color/range, shared handles và fencing/mutex, lifetime đến GPU completion, DX11→DX12/Vulkan backend compatibility. P010 chỉ enable khi toàn tuyến pass. | Continue NV12 CPU path; unlock/release/recreate trên driver/device loss. |
| Unified renderer replacement | Chi phí rewrite lớn, thiếu evidence | REJECTED cho scope này. |

Benchmark P03 phân biệt CPU hardware system-copy và GPU copy/reduced-copy. Lấy CPU time/thread, copy bytes/frame, upload/queue, GPU decode engine counters, GPU wait, memory, truth source hardware. So iGPU và dGPU cùng adapter/topology, rotate/dynamic crop, 60/120 display và Windows N. Dùng fixtures color bars, limited/full range, HDR/P010 capability và invalid geometry. Validate frame identity, encoder quality giữ nguyên, pixel tolerance dựa trên fixture, no leaks. Không báo “zero copy” khi chỉ bỏ được một CPU copy. [A03/A04](20-architecture-decisions.md#a03).

