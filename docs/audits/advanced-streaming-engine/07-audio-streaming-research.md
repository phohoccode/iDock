# 07 — Audio streaming

**CONDITIONAL GO** cho playback AirPlay hợp lệ nếu P08/P09 và compliance pass. CoreDevice audio playback INCONCLUSIVE, WDA audio UNSUPPORTED theo đường hiện tại.

| Backend | Evidence | Khả năng cần xác minh |
|---|---|---|
| CoreDevice USB/Wi-Fi | Stream offer có system audio và receive loop xử lý RTCP; không có pipeline RTP audio→codec→PCM. Video elementary HEVC. | Tách media và control theo evidence, validate payload/timing/route và quyền nhận trên cặp thiết bị của người dùng. Codec và scope UNKNOWN. |
| AirPlay | shairplay audio handler nhận format và PCM float interleaved, có flush. iDock cài SilentAudioHandler, callback không phát. | P08 kiểm chứng audio/video cùng peer trên mirror mode đã chọn, upstream buffer delay/timing, callback reentrancy, route thực tế ở iPhone. |
| WDA/MJPEG | JPEG và HTTP control, không thấy audio channel. | Giữ controls unavailable. Không ghép audio ứng biến từ thiết bị/kênh khác. |

## Nguồn và codec

Bắt đầu từ test tone, game/app và clip tự tạo trong session được người dùng chọn. Media/notification có thể phụ thuộc route, iOS policy, focus và phiên bản. Không hứa hỗ trợ call, FaceTime, DRM, protected media, microphone hay tiếng ở iPhone đồng thời. ReplayKit có mô hình app/broadcast được phép, khác với dịch vụ mirroring đã nối. Không lấy tài liệu ReplayKit để suy quyền CoreDevice. [Apple sources](26-evidence-and-references.md#r10).

| Format | Chọn sử dụng | Chi phí và phân phối |
|---|---|---|
| PCM f32 | Handoff output từ shairplay; giữ rate/channels/frames metadata | Không thêm decode hoặc codec DLL; tốn bộ nhớ/băng thông sau decode; profile format/resample thực tế. |
| PCM L16/ALAC | Có đường liên quan trong upstream AirPlay; giữ decode upstream ở branch hợp lệ | L16 không cần decoder compressed; ALAC mất ít bandwidth hơn PCM ở nguồn, thêm decode. Xác nhận cấu hình build/giấy phép upstream. |
| AAC | Có đường buffered audio upstream; AAC MFT hoặc stock upstream chỉ theo codec config đo được | Profile AAC-LC/HE/ELD có ma trận khác nhau, Windows N/availability phải probe thực. Review patent và quyền phân phối codec. |
| Opus/khác | UNKNOWN trên source iDock | Giữ không chọn, không thêm dependency. |
| FFmpeg | Dự phòng nghiên cứu riêng từ audit trước | Tăng artifact, DLL/I/O, security updates và obligation theo build flags, chưa được phê duyệt. |

Upstream Symphonia/rubato xử lý decode/resample theo feature tree thực. So WASAPI shared qua CPAL hiện có với direct WASAPI event-driven khi cần IAudioClock/notifications. Các wrapper Rust khác chỉ cần khảo sát nếu CPAL thiếu chức năng đã đo, tránh hai audio engines. [Windows audio](26-evidence-and-references.md#r08), [CPAL](26-evidence-and-references.md#r09).

## Từ AudioOutput đến endpoint

[AudioOutput](../../../crates/idock-video/src/audio.rs) hiện độc lập, sample-count VecDeque khóa Mutex trong callback, i16→f32, lấy default config nhưng ép kiểu mẫu f32, zero-fill và chưa map format/channel. Đề xuất giữ CPAL hiện có, mở WASAPI shared theo format thương lượng thực tế. Dedicated owner Windows giữ stream, callback realtime chỉ drain ring SPSC preallocated, apply gain/ramp và fill silence, không log/allocate/khóa. Decode/resample/channel map ở producer riêng. Dùng frames cho watermark và duration để không phụ thuộc stereo. Chia upstream buffering/endpoint buffer, tránh jitter buffer kép. Handle explicit endpoint removal, default-change nếu ở Follow default, retry hữu hạn, re-prime, báo muted/degraded. WASAPI exclusive tùy PoC, tăng nguy cơ độc chiếm endpoint. Direct WASAPI event-driven/IAudioClock tiếp tục nếu CPAL không đủ clock/notify và P09 chỉ ra vấn đề. [Windows audio](26-evidence-and-references.md#r08), [CPAL](26-evidence-and-references.md#r09).

