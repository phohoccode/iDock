# Ma trận khả thi codec

**Legend**. **M** = số đo/log iDock hoặc lịch sử có ghi xuất xứ. **T** = theo chuẩn/công thức. **Ư** = dự báo kỹ thuật chờ benchmark. Các đánh giá footprint và CPU là tương đối. RTP clock, PCM rate, frame and packet duration là các đại lượng riêng.

| Tiêu chí | Opus | LPCM | AAC-LC | AAC-ELD |
| --- | --- | --- | --- | --- |
| CoreDevice compatibility | UNKNOWN | UNKNOWN | UNKNOWN | Probable từ mode 8, E11/E12 |
| Negotiation | A03 khi có candidate | A04 khi có candidate | A05 khi có candidate | Offer mặc định nhận audio. A01/A06 xác minh profile |
| RTP/wire | T RFC 7587, một Opus packet/RTP payload, RTP 48 kHz dù PCM rate khác. 2.5–60 ms/frame, gói tổng ≤120 ms. Mono/stereo, ToC và mapping theo config | T L16 network byte order và interleaved. L24 có RFC riêng. CoreDevice format, rate, bit depth, layout/endian và packetization UNKNOWN | T RFC 3640/6416 hoặc raw có ASC. AOT 2, cần biết AU boundaries | T AOT 39, ER/ASC riêng, ELD SBR tùy config. Peer thấy raw AU. IDock chưa có full frame active |
| Available decoder | libopus, Rust candidates | Parse/convert và AudioOutput | WMF AAC MFT, Symphonia | Native FFmpeg no LD-SBR tại n8.0, FDK. Có Rust port cần review |
| Complexity Ư | Vừa. FFI, PLC/FEC, build | Thấp nếu stereo, format và MTU rõ | Vừa, ASC/framing/MFT platform | Cao do configs, decoder/ABI/legal |
| Audio latency T/Ư | Frame 2.5–60 ms + lookahead, aggregation, queue. FEC thêm chờ packet sau | Không có delay nén, phụ thuộc ptime/queue | 1024/48 kHz ≈ 21,33 ms (960 → 20 ms) + codec/lookahead/queue | 480/48 kHz = 10 ms, 512 ≈10,67 ms + codec delay. M iDock delta 480, E2E chưa đo |
| CPU / RAM Ư | Thấp–vừa. Fixed decoder state. Rust cần đo | Thấp. Copy và conversion. Float stereo 10 ms = 3.840 B | Thấp–vừa, buffer nguyên AU | Vừa tùy native/Rust/SBR, cần đọc stream info. Cap memory |
| Bandwidth | T ví dụ 96 kb/s payload. Dependency vào offer | T 48k stereo 16/24/32 bit = 1,536/2,304/3,072 Mb/s. 10 ms s16 = 1920 B, cần fit MTU bằng ptime nhỏ hơn/packetization đã chứng minh | T ví dụ 128–256 kb/s stereo theo encoder | M 361–378 B và ~100 pps lịch sử: ~289–302 kb/s payload nếu ổn định. 388 B và 399 B xuất hiện ở các run khác. Chưa cộng overhead |
| Quality | Lossy, tốt ở music stereo tùy bitrate/mode | Lossless tại format nguồn | Lossy, tune cho music | Lossy, low-delay, xác nhận stereo/separation thực tế |
| Rust integration | Rust API native/Rust, Windows GNU cần test | Rust ≤ vài module, no decoder dep | WMF COM hoặc Rust MPL codec | C/C++ FFI/Pure Rust port. ABI/narrow profile |
| Dependency footprint / size Ư | Native decoder nhỏ–vừa, pinned build hoặc Rust. Delta chưa đo | Thấp nhất, PCM converter code | WMF OS nhỏ nhất theo bundle. Symphonia nhỏ–vừa | FDK/Rust port vừa–lớn. FFmpeg tổng lớn trừ build tối giản. Chưa đo |
| Copyright | libopus BSD-3, wrapper/sources riêng | iDock-owned transform | WMF OS terms hoặc MPL-2.0 | FDK bespoke/Rust derivative. FFmpeg LGPL tùy config |
| Patent | Published Opus grants có điều kiện, review claim bên ngoài theo policy | PCM linear không kéo license codec AAC/Opus | AAC review, kể cả OS path | AAC + ELD review, trường hợp FDK có điều kiện patent rõ |
| Windows | Static C/Rust toolchain và WASAPI | WASAPI shared + format adapt | WMF documented LC, N cần capability. Symphonia không phụ thuộc MF | Không documented AOT39 trong stock AAC MFT, cần third party |
| Single EXE | Khả thi nếu static và imports sạch | Khả thi nhất nếu sender hỗ trợ | Khả thi WMF OS hoặc static Rust với notices | Khả thi kỹ thuật. Quyền phân phối quyết định, FFmpeg sidecar không đạt |
| Maintenance | C reference mature, pure Rust cần vectors/soak | Thấp khi chỉ stereo s16 | WMF platform hoặc codec crate pinned | Cao cho ABI, flags, provenance và luật |
| Technical risk | Sender selection và conformance | Sender selection, MTU/packet rate và transport contention | Sender và platform availability | Framing/ASC variants, docs iOS và legal |
| Production readiness | Chưa qua A03 | Chưa qua A04 | Chưa qua A05 | Có reference ngoại bộ, chưa qua A01/A06/A10 |

[E12–E15](02-current-project-state.md#sổ-bằng-chứng) · [Opus RFC 7587](https://www.rfc-editor.org/rfc/rfc7587) · [L16 RFC 3551 §4.5.11](https://www.rfc-editor.org/rfc/rfc3551) · [L24 RFC 3190](https://www.rfc-editor.org/rfc/rfc3190) · [Media Foundation AAC](https://learn.microsoft.com/en-us/windows/win32/medfound/aac-decoder) · [ELD](07-codec-identification-evidence.md).

**Primary cho research**: default offer, thử ELD bằng libav native AOT39, tham chiếu output đối chiếu FDK nếu cần và được duyệt. **Primary production**: codec thực sự phát được và qua tất cả gate. Trong trường hợp nhiều lựa chọn đạt, LPCM là ưu tiên đơn giản nếu cả MTU/USB và A/B đạt, Opus libopus là ưu tiên nén kế tiếp. **Secondary**: AAC-LC qua WMF nếu đủ platform support, Symphonia LC nếu cần lựa chọn pure Rust được duyệt. ELD qua backend được duyệt khi chỉ ELD đã xác nhận hoặc các lựa chọn khác thất bại. **Fallback runtime**: video và HID tiếp tục, thông báo audio unavailable/degraded. Thử reopen endpoint có giới hạn với cùng codec đã xác nhận. Không fallback ngầm sang AirPlay hoặc đổi offer khi chạy.
