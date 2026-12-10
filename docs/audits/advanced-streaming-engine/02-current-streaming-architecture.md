# 02 — Pipeline As-Is

Status VERIFIED cho đường code dưới đây. Capture, GOP, encoder mode, timestamp nguồn và thời điểm phát sáng của màn hình thuộc tầng ngoài tiến trình và chưa được đo.

~~~mermaid
flowchart LR
  I["iOS app / capture / encode"] --> C["CoreDevice UDP bên trong tunnel"]
  I --> W["WDA HTTP MJPEG"]
  I --> A["AirPlay TCP mirror"]
  C --> R["RSD + RemoteXPC setup / HEVC RTP reassembly"]
  R --> Q["Tokio mpsc 16 AU"]
  Q --> M["WMF HEVC"]
  W --> J["Multipart JPEG / zune-jpeg"]
  A --> S["shairplay / sync queue 24"]
  S --> H["Annex B + WMF AVC/HEVC"]
  M --> F["watch latest VideoFrame"]
  J --> F
  H --> F
  F --> P["winit PhoneWindow / wgpu Y + UV hoặc RGBA"]
  P --> D["Surface present / DWM / display"]
  A --> AU["shairplay PCM callback"]
  AU --> X["SilentAudioSession"]
~~~

~~~mermaid
flowchart LR
  O["winit pointer/key"] --> MAP["coordinate mapping / rate limit"]
  MAP --> DIS["tokio dispatch / SwappableInputBackend"]
  DIS --> HID["CoreDevice HID + gesture worker"]
  DIS --> WDA["HTTP W3C commands"]
  HID --> APP["iOS input / response"]
  WDA --> APP
  APP --> VIDEO["capture / encode / receive / render"]
~~~

| Path và symbol | Owner, bộ nhớ và áp lực ngược |
|---|---|
| [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L321) start_coredevice_mirror_over_tunnel | Tokio tunnel/UDP, RemoteXPC thiết lập dịch vụ, RTP reassembly sở hữu payload. AU Vec chuyển vào mpsc 16, try_send full bỏ AU mới. Watchdog marker, frame ACK và RTCP riêng, FIR throttled khi mất/overflow. Audio datagram hiện tiêu thụ qua đường RTCP. |
| [coredevice.rs](../../../crates/idock-video/src/coredevice.rs#L38) CoreDeviceHevcVideoSource | Consumer chạy WMF đồng bộ trên Tokio spawn_blocking với blocking_recv; NV12 vào watch. Init/worker error đi về supervisor. Per-frame decode Err hiện chủ yếu ghi debug; CoreDevice PTS lấy elapsed host. PTS/AU identity/source cadence hiện chưa được bảo toàn xuyên suốt. |
| [wmf.rs](../../../crates/idock-video/src/wmf.rs#L759) decode_annex_b_typed | COM sample input copy, synchronous ProcessInput/Output. Output contiguous buffer và crop NV12, có nhánh type-change. MFT có mặt không chứng minh hardware. |
| [mjpeg.rs](../../../crates/idock-video/src/mjpeg.rs#L44) MjpegVideoSource | Reqwest/Tokio HTTP; multipart accumulator, JPEG cuối hoàn chỉnh mỗi batch; decode zune đồng bộ sang Vec RGBA; cap bộ đệm và reconnect/watchdog theo chunk; HTTP success reset budget trước first valid JPEG. Ranh giới JPEG độc lập thuận tiện cho shedding. |
| [airplay.rs](../../../crates/idock-video/src/airplay.rs#L255) IdockAirPlayVideoHandler | shairplay nhận dữ liệu, callback try_send qua sync queue 24, worker thread theo video session; config + media chung queue. Annex B allocation, synthetic clock, chung watch sink, callback PCM bị discard. |
| [video.rs](../../../crates/idock-core/src/video.rs) VideoFrame, VideoSource | Arc chứa bytes, watch giữ giá trị gần nhất, sequence và pts_us chưa đủ để định danh qua peer/transport/stream epoch. Slow consumer có thể bỏ qua giá trị đã decode. |
| [lib.rs](../../../crates/idock-window/src/lib.rs#L372) PhoneWindow và [gpu.rs](../../../crates/idock-window/src/gpu.rs#L614) GpuRenderer | Winit UI/render owner, polling watch và upload. Persistent plane textures khi kích thước ổn định, GPU shader NV12, write_texture staging. Mirror dùng wgpu trực tiếp, Hub dùng egui/wgpu. |
| [lib.rs](../../../crates/idock-window/src/lib.rs#L476) input, [coredevice_stream.rs](../../../crates/idock-ios/src/coredevice_stream.rs#L25) LiveTouchCmd | Coalesce/throttle cursor, async submit, HID live worker; ordered edges hiện thiếu contract bao trùm GUI và backend swap. WDA dùng HTTP riêng với JPEG. |
| [hotswap.rs](../../../crates/idock-cli/src/hotswap.rs#L194) spawn_hotswap_supervisor, [gui_backend.rs](../../../crates/idock-cli/src/gui_backend.rs#L120) start_mirror | Tokio quản lý active pump, same-peer USB/Wi-Fi, cancel/retry, swap input handle. AirPlay là mode riêng, không mặc định cấp HID. |
| [telemetry.rs](../../../crates/idock-core/src/telemetry.rs#L141) record_frame | Mutex tracker chung, counters khác nhau giữa backend, p95 sort ở hot path. CPU submit proxy chưa phải display timestamp. |

Các API, phiên bản và trường chưa được xác minh trong [evidence](26-evidence-and-references.md).

