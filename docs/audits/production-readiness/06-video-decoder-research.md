# 06 · Video decoder và fallback

```mermaid
flowchart LR
  I[iPhone] --> C[CoreDevice USB proxy hoặc Wi-Fi TLS-PSK]
  I --> W[WDA HTTP USB forward hoặc LAN]
  I --> A[AirPlay LAN / shairplay]
  C --> R[RTP HEVC depacketize / access unit / ACK và keyframe]
  W --> J[Multipart MJPEG extractor]
  A --> S[AvcC hoặc HvcC / Annex B]
  R --> Q[Bounded HEVC queue]
  S --> D[WMF H264 hoặc HEVC worker]
  Q --> D
  J --> Z[zune-jpeg RGBA]
  D --> F[Latest frame NV12]
  Z --> F
  F --> G[wgpu upload / NV12 shader / present]
  G --> O[Display]
```

| Backend | Xác minh protocol/runtime | Cách tương thích khả thi |
|---|---|---|
| CoreDevice | `build_screen_video_offer` trong idevice **0.1.68** tạo descriptor HEVC, RTP PT 100, downstream HEVC depacketizer. Code không có H.264 offer hay parser H.264 cho CoreDevice. Dịch vụ Apple riêng, không có bằng chứng iPhone accept H.264. Video và HID gắn với cùng session. | Giữ HEVC, thử MFT candidates cùng codec. Nếu thiếu, hướng dẫn setup hoặc chọn WDA/MJPEG nếu đủ thiết lập. Đổi codec negotiation pending và không trên critical path. [Upstream evidence](23-evidence-and-references.md#e07). |
| AirPlay | shairplay phân loại AvcC/HvcC/Payload, iDock có hai decoder branches, default H.264 khi payload tới sớm. Có thể nhận hai codec từ code, chưa chứng minh encoder iOS downgrade khi receiver thay advertisement. `mirror_port` khai báo, không được truyền vào builder hiện tại. Có receiver GUI nhưng không playback audio. | Chọn decoder sau xác định codec. Dùng candidate compatible cùng codec. Chỉ được quảng bá H.264-only sau PoC upstream flags, iOS matrix và license clearance. Return reason nếu peer vẫn gửi codec không hỗ trợ. |
| WDA | Endpoint WDA MJPEG → zune-jpeg RGBA. Không có H.264/HEVC negotiation trong code. WDA cần runner được ký và provision. HTTP readiness khác MJPEG ready, USB forward local. | Thay **session** có điều khiển thật qua WDA nếu đã xác minh endpoint. Chất lượng và cách gõ, kéo hoặc cấp quyền có thể khác do JPEG và XCUITest. Trình bày trước khi chọn. |
| Mock | Synthetic RGBA, no physical device. | Kiểm GPU/UI hữu ích khi codec/Apple thiếu, ghi rõ là demo. |

Hiện `watch` chỉ giữ frame cuối (latency bias, có drop). WMF copy buffer CPU, chuẩn hóa NV12 crop/stride trong working tree, shader giả định BT.709 full range. Không mang P010/HDR/color metadata end to end. Đồng thời đưa AirPlay và MJPEG vào cùng channel có hệ quả [F10](22-risk-register.md#f10). `CoreDeviceHevcVideoSource` report Streaming trước frame đầu; AirPlay init/decoder failure ghi log. `probe-stream` có thể in 0 frame rồi trả Ok, cần dùng success/error semantic khi làm gate. WMF non-Windows là stub, không có pipeline H.26x software độc lập. 

## Ma trận lựa chọn

Dấu hỏi là phải PoC. Chi phí định tính dựa vào paths và mô hình copy. Chưa có số benchmark.

| Phương án | Tương thích và codec | CPU/GPU/latency/memory/quality | Bundle/độ khó/bảo trì | License/patent/security | Quyết định |
|---|---|---|---|---|---|
| WMF sync native | H.264 có CLSID path, HEVC tùy install + profiles | CPU/copy phụ thuộc transform, giữ NV12 và quality hiện có theo fixture. Hardware chưa đo. | không ship decoder DLL, complexity vừa | OS servicing, quyền extension riêng | Ưu tiên nếu preflight và actual frame PASS |
| WMF async hardware/D3D11 | iGPU/dGPU driver và profile decode, tương tác D3D surface | Có thể giảm CPU; readback sang wgpu có thể triệt lợi ích. Async lifecycle và device-lost cần đo. | MFT event pump, DXGI manager và adapter interop phức tạp | OS/driver update; verify native interop | Pending PoC, không default bằng enum |
| Direct D3D11 Video/DXVA hay D3D12 Video | Driver/decoder profile nền Windows, API thấp, cần parser/DPB | Có thể zero copy sau interop. Điều kiện profile Main/Main10, stride, color và GPU reset phải đo. | Rất cao; driver/device matrix, D3D12 video support query | không tự cấp quyền codec redistrib; own FFI maintenance | Chưa chọn; không thay WMF trong P0/P1 |
| FFmpeg/libavcodec LGPL build CPU, hwaccel tùy chọn | HEVC/AVC, nhiều profiles; D3D11VA tùy build | CPU/range/SIMD theo CPU. Copy/min latency và RAM cần đo; preserve timestamps/crop. | DLL/signatures/SBOM hoặc helper, parser surface lớn, patch cadence | Build không GPL/nonfree, corresponding source, notices, relinking và patent clearance | Pending, ứng viên PoC ưu tiên nếu business cần offline HEVC |
| libde265 native | HEVC software x64, không AVC; FFI | CPU và latency chưa đo, cần convert planes/stride | Extra DLL/FFI, review security upkeep | LGPL upstream, nghĩa vụ và patent riêng | Pending benchmark đối chứng, không bundle mặc định |
| Rust wrapper / decoder Rust | Wrapper thường kéo native lib; chưa xác minh decoder pure Rust đủ profiles/quality | Phụ thuộc SIMD/reference frames, fuzz coverage và saturation | Review maintenance/fixtures/toolchain, license từng crate | Pure Rust không thay quyền codec | Chưa chọn; không nhận README làm compatibility proof |
| OpenH264 | H.264 only | AVC compatibility/CPU needs PoC | Binary/source upstream | Cisco binary patent terms khác tự build | Loại khỏi giải HEVC; chỉ xét AVC nếu scope có |
| Dùng WDA MJPEG / AirPlay | Chuyển backend, điều kiện setup khác | Đổi semantics input/video/quality. Không cam kết tương đương native. | Code có sẵn, thống nhất session planner | WDA ký hợp lệ; AirPlay F25 | Fallback cấp tính năng, user chọn |
| Cài Microsoft component qua Store | HEVC nếu provider được expose | Phụ thuộc platform/driver | On-demand setup, không nhét DLL | Microsoft distribution channel; no bundling right established | Hướng dẫn hợp lệ, recheck functional |

[Microsoft H.264 MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder) · [D3D11](https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation) · [FFmpeg legal](https://ffmpeg.org/legal.html) · [libde265](https://github.com/strukturag/libde265) · [OpenH264](https://github.com/cisco/openh264).

## PoC gates

1. Dùng synthetic fixture AVC/HEVC (IDR+parameter sets và segment resilient) kèm sha256/metadata và quyền phân phối. Test decode first/last, expected tolerance, dimensions/crop/range, 8-bit / Main10 reject hoặc đúng, orientation change, malformed bounded. Giữ stream nguyên codec, không transcode để làm test qua.
2. Native candidates sync và async trên host thiếu HEVC, host có HEVC, WARP/iGPU/dGPU. Ghi stage, HRESULT và bằng chứng hardware, không dùng tên adapter. Check same GPU adapter ảnh hưởng shared texture/init. Thử absent MF với import lazy ở [T04](20-implementation-task-specs.md#t04).
3. So sánh CPU decoder cùng HEVC fixture, stream thật đã đồng ý, present pacing, peak RAM, jank input CPU-only và installer bytes. Chỉ thông qua sau báo cáo hiệu năng và quyền phân phối. [Performance](15-performance-impact-analysis.md).
4. AirPlay negotiation chỉ sau legal gate; record accepted codec, fallback behavior theo iOS build và isolate test lab. Không sửa remote pairing, protocol hoặc decode DRM protected content để chứng minh.
