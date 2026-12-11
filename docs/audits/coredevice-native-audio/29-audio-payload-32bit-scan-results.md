# 29 — Kết quả 32-Bit Audio Payload Scan & Quyết định đóng PoC-A02/A03/A04

**Ngày ghi nhận**: 11/12/2026  
**Trạng thái**: **VERIFIED** (đo trực tiếp qua USB trên iPhone 14 Pro, iOS 27.3, `avcFrameworkVersion = 2265.5.2`, `supportedFeatures = 972`, đang phát âm thanh thật).  
**Quyết định chính thức**:
- **Đóng PoC-A02 / PoC-A03 / PoC-A04 với kết quả `NO-GO`** cho Opus, LPCM và AAC-LC trên cấu hình CoreDevice `DisplayService` (`NegotiatorMode=6`, `AudioStreamMode=8`) đã kiểm thử.
- **Chọn `AAC-ELD PT 101` (`bit 12`, 48 kHz stereo, 480 samples/frame, `ASC = [0xF8, 0xE6, 0x50, 0x00]`) làm codec chính** cho CoreDevice System Audio.
- **Không tiếp tục nghiên cứu codec negotiation** nếu không có bằng chứng mới từ phiên bản iOS / phần cứng khác.

---

## 1. Môi trường & Thông tin thiết bị

- `get_media_support_info()`:
  - `supportedFeatures = 972` (`Primary video display mirrored output stream, System audio output stream, Virtual external video output stream, Video output stream by display ID, Display information, Screenshot capture`).
  - `avcFrameworkVersion = "2265.5.2"`.
- Công cụ đo: `idock probe-audio-masks` (`crates/idock-ios/src/audio_mask_probe.rs`), giữ nguyên offer production mặc định `0x5E7F` sau thử nghiệm (`post_restore_0x5E7F` PASS).

---

## 2. Bảng kết quả quét toàn bộ 32-bit (`0..=31`) & kiểm thử sâu

| Nhóm / Thử nghiệm | Bitmask (`f4`) | `start_ok` | `TX_PT` | `MODE` | `RTP / RTCP` | `OBS_PT / ΔTS` | Ghi nhận thực tế |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `baseline_default_0x5E7F` | `0x00005E7F` | **true** | **101** | 8 | **16 / 0** | `101 / 480` | `363..395 B` active AU (`89 D3 14...` / `89 AD 63...`), answer `f4=0x1600, f5=0x0600, f6=1` |
| `negative_zero_0x0000` | `0x00000000` | false | - | - | 0 / 0 | - | `ERR: code=32033 detailed=4` (không có codec chung) |
| `bit_00`, `bit_09` | `0x00000001`, `0x00000200` | false | - | - | 0 / 0 | - | `ERR: code=32016 detailed=105 (Invalid Parameter)` (`0x600` thuộc `secondaryFlags`) |
| `bit_01` | `0x00000002` | true | `106` | 8 | **0 / 0** *(0/1 kèm video)* | - | Chỉ nhận RTCP RR 44 B, **0 gói RTP** |
| `bit_02` | `0x00000004` | true | `105` | 8 | **0 / 0** | - | **0 gói RTP** |
| `bit_03` | `0x00000008` | true | `104` | 8 | **0 / 0** | - | **0 gói RTP** |
| `bit_04` | `0x00000010` | true | `122` | 8 | **0 / 0** *(0/1 kèm video)* | - | **0 gói RTP** |
| `bit_05` | `0x00000020` | true | `121` | 8 | **0 / 0** | - | **0 gói RTP** |
| `bit_06` | `0x00000040` | true | `119` | 8 | **0 / 0** *(0/1 kèm video + `f5/sbr`)* | - | Chỉ nhận `RTCP RR (81 C9 00 07...)`, **0 gói RTP** |
| `bit_11` | `0x00000800` | true | `108` | 8 | **0 / 0** *(0/1 kèm video + `f5/sbr`)* | - | Chỉ nhận `RTCP RR (81 C9 00 07...)`, **0 gói RTP** |
| **`bit_12`** | **`0x00001000`** | **true** | **101** | **8** | **16 / 0** | **`101 / 480`** | **`298..395 B` (`89 97 EB...`) — bit duy nhất phát RTP audio thực** |
| `default_minus_bit12_0x4E7F` | `0x00004E7F` | true | `104` | 8 | **0 / 1** *(kèm video)* | - | Fallback `PT 104`, chỉ nhận RTCP RR 44 B, **0 gói RTP** |
| `bit_07, 08, 10, 13..=31` | 22 bit còn lại | false | - | - | 0 / 0 | - | Toàn bộ trả `ERR: code=32033 detailed=4` |
| `all_bits_0_31` | `0xFFFFFFFF` | **true** | **101** | **8** | **16 / 0** | `101 / 480` | iOS ưu tiên chọn `PT 101` |
| `post_restore_0x5E7F` | `0x00005E7F` | **true** | **101** | **8** | **16 / 0** | `101 / 480` | Khôi phục hoàn toàn (`363..400 B`) |

---

## 3. Phân tích kỹ thuật

1. Tầng `VCMediaNegotiator` (dùng chung với AVConference/FaceTime) chấp nhận thương lượng 7 payload khác (`106, 105, 104, 122, 121, 119, 108`), nhưng `AudioStreamMode=8` (`audioSystemOutput`, 48 kHz stereo) chỉ đẩy dữ liệu RTP ra mạng khi codec là **AAC-ELD 48 kHz stereo (`bit 12` → `PT 101`)**.
2. Với cả 7 payload type còn lại (kể cả khi bật kèm luồng video và `secondaryFlags`/`useSBR`), iOS chỉ gửi gói RTCP Receiver Report (`PT=201`, 44 B) và hoàn toàn im lặng ở chiều RTP.
3. Trong toàn bộ `streamConfig` trả về: `AudioStreamMode = 8`, `Direction = 1`, `RTCPEnabled = true`, `SRTPCipherSuite = 0`, `SRTCPCipherSuite = 0`, `NetworkClockID = 18446744073709551615`, `SyncStreamToken = 0`.

---

## 4. Kết quả First Audible Sound PoC & Quy tắc bảo toàn

- PoC âm thanh đầu tiên (`crates/idock-video/src/poc_audio.rs`, subcommand `idock poc-audio`) giải mã `PT 101` qua Streaming Matroska + external `ffmpeg` -> lock-free WASAPI Shared (`AudioOutput`) đã **PASS** thực tế trên thiết bị thật.
- Bảo toàn nguyên vẹn mã nguồn PoC và `probe-audio-masks` như điểm mốc (checkpoint) trên nhánh phát triển riêng; **không push hoặc merge vào `main`**.
