# 02 — Protocol Capability Research (Native 90 FPS Discovery)

- **Thiết bị kiểm chứng thực tế:** iPhone 14 Pro (`iPhone15,2`, màn hình ProMotion 120 Hz), iOS **27.3** (Build `24C65`), `AVConference` framework **`2265.5.2`**
- **Màn hình host Windows:** 1920×1080 @ **144 Hz**
- **Nguyên tắc:** Mọi kết luận đều dựa trên dữ liệu thực nghiệm trực tiếp (protobuf giải nén, `streamConfig`, RTP/NTP timestamp delta trong điều kiện màn hình chuyển động thực); không suy diễn từ tần số quét 120 Hz của panel ProMotion.

---

## 1. CoreDevice DisplayService USB (`com.apple.coredevice.displayservice`)

### 1.1. Khả năng hệ thống từ `get_media_support_info()`
Kết quả trực tiếp từ iPhone 14 Pro qua USB `CoreDeviceProxy` → RSD:
```text
avcFrameworkVersion: "2265.5.2"
supportedFeatures: 972
supportedFeaturesDescription:
  "Primary video display mirrored output stream, System audio output stream,
   Virtual external video output stream, Video output stream by display ID,
   Display information, Screenshot capture (Raw Value: 972)"
```
- Action `com.apple.coredevice.feature.startvideooutput` trả về `CoreDevice.ActionError code=2 ("Action is not implemented")`. Chỉ `com.apple.coredevice.feature.startmediastream` được kích hoạt trên iOS 27.3.

### 1.2. Giải mã trực tiếp `VCMediaNegotiationBlob` (`negotiatorAnswer`) từ iPhone 14 Pro
Giải nén zlib 244–289 byte `avcMediaStreamNegotiatorMediaBlob` do iOS 27.3 trả về cho thấy thiết bị sử dụng **V1 `VCMediaNegotiationBlob`** (gửi V2 `VCMediaNegotiationBlobV2` bị từ chối với `GKVoiceChatServiceErrorDomain code=32033`).

Cấu trúc `field 5` (`screenSettings` = `VCMediaNegotiationBlobVideoSettings`) do iPhone 14 Pro trả về:
- `field 3` (HEVC PT `100` và H.264 PT `123`):
  - `videoRuleCollections` (`operation=1 Encode` và `operation=2 Decode`): **CHỈ có duy nhất 1 bit định dạng `formats = 512 (0x200)`**, **KHÔNG có `formatsExt1` (field 5)**.
- `field 4` (`customVideoWidth`): `1184` (Mode 5) hoặc `1179` (Modes 2, 7, 9).
- `field 5` (`customVideoHeight`): `2560` (Mode 5) hoặc `2556` (Modes 2, 7, 9).
- `field 7` (`tilesPerFrame`): `1`, `field 8`: `15 (0xF)`.

### 1.3. Ma trận thực nghiệm toàn diện trên CoreDevice USB (`probe-video-caps`)

| Thử nghiệm | Tham số biến thiên | Kết quả `startmediastream` | `streamConfig.Framerate` | Độ phân giải / MaxBitrate | `answer.formats` | Quan sát RTP 24 kHz (`min_ts_delta`) |
|---|---|---|---:|---|---|---|
| `01_baseline_default` / `hid_scroll` | Offer mặc định (`0xc3c3`, Mode 5) + cuộn HID 120 Hz | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** (0 frame < 400) |
| `02_formats_all32` | `formats = 0xFFFF_FFFF` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `03_formats_ext1_all32` | `formats = 0xFFFF_FFFF`, `formatsExt1 = 0xFFFF_FFFF` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `04_formats_ext1_bw_high` | + Thang bitrate `20–120 Mbps`, `screen_f8 = 0xFFFF` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `05_fls_devicehub_vrae0` | `FLS;VRAE:0;SW:1;` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `06_fls_no_rr` / `07_fls_rr6_hts4` | Bỏ `RR:3` / nâng `RR:6;HTS:4` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `08_macos26_feat32` | `os_version=26.0`, `fw=2400.1`, `features=0xFFFFFFFF` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `exclude_0x200` / `only_ext1` | `formats = 0xFFFF_FDFF` / `formats = 0` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | Mode 5 khóa cứng cấu hình custom 60 FPS |
| `display_mode_primary` / `mirrored` | Đổi `CoreDeviceVideoDisplayMode` | `OK` | **`60`** | `1184×2560` / `6 Mbps` | `0x200` | `400` ticks = **60.0 FPS** |
| `AVCMediaStreamNegotiatorMode = 2` | Mode 2 (`VideoStreamMode = 2`, `420v`) | `OK` | **`60`** | `1179×2556` / **`40 Mbps`** | **`0x200`** | `400` ticks = **60.0 FPS** |
| `AVCMediaStreamNegotiatorMode = 7` | Mode 7 (`VideoStreamMode = 4`, `422f`, full FLS) | `OK` | **`60`** | `1179×2556` / **`60 Mbps`** | **`0x200`** | `400` ticks = **60.0 FPS** |
| `AVCMediaStreamNegotiatorMode = 9` | Mode 9 (`VideoStreamMode = 5`, `JitterBufferMode=0`) | `OK` | **`60`** | `1179×2556` / **`40 Mbps`** | **`0x200`** | `400` ticks = **60.0 FPS** |
| `Modes 0, 1, 3, 4, 8, 10..=20` | Toàn bộ 17 mode còn lại trong dải `0..=20` | `REJECTED` | — | — | — | `code = 32033 / 32035 / 32016` |
| `09_start_video_output` | Feature `startvideooutput` | `REJECTED` | — | — | — | `code = 2 (not implemented)` |
| `10_v2_blob_offer` | Protobuf `VCMediaNegotiationBlobV2` | `REJECTED` | — | — | — | `code = 32033` |

**Kết luận CoreDevice USB:** `AVConference` trên iOS 27.3 khóa cứng `Framerate = 60` (tập luật duy nhất `0x200`) cho tất cả 4 negotiator mode hợp lệ (`2, 5, 7, 9`), bất kể bitrate (6–60 Mbps), FLS (`RR`/`HTS`), độ phân giải hay thao tác cuộn ProMotion 120 Hz.

---

## 2. CoreDevice DisplayService Wi-Fi (RemotePairing TLS-PSK `CdTunnel`)

- Sử dụng chính xác cùng dịch vụ RSD `com.apple.coredevice.displayservice` và cùng tầng `AVConference` trên iPhone qua đường hầm TLS-PSK IPv6 (`MTU 16000`).
- Thực nghiệm baseline Wi-Fi xác nhận `source = 60.0 fps` (`ts_delta = 400` ticks @ 24 kHz) và `streamConfig.Framerate = 60`.
- **Kết luận CoreDevice Wi-Fi:** Cùng giới hạn cứng **60 FPS** của iOS `AVConference`.

---

## 3. AirPlay 2 Screen Mirroring (`third_party/shairplay`)

### 3.1. Thực nghiệm trực tiếp với `maxFPS = 90` & `refreshRate = 1/90`
Mở rộng `third_party/shairplay` (`GET /info` → `displays[0]`) để quảng bá:
```text
widthPixels = 1920, heightPixels = 1080, maxFPS = 90, refreshRate = 0.0111111111
```
Chạy `idock airplay --name "iDock 90FPS Probe" --fps 90` và kết nối từ **iPhone 14 Pro (iOS 27.3)** trong khi cuộn liên tục (`4,072 – 11,679 kbps`):
- **Header timestamp 128-byte (định dạng NTP 32.32 monotonic uptime):**
  - `0x00007C9AFA8F9096 → 0x00007C9AFED4AE42` (`Δ = 71,638,444` ticks)
  - `0x00007C9AFED4AE42 → 0x00007C9B0319CCA1` (`Δ = 71,638,623` ticks)
  - `0x00007C9B0319CCA1 → 0x00007C9B075EEBB3` (`Δ = 71,638,802` ticks)
  - Quy đổi giây thực: `71,638,578 / 2^32 = 0.01667966 s = 16.680 ms` → **`59.95 FPS`**.
- **Lưu lượng thực đo khi cuộn mạnh:** `recv = 59.0 – 61.2 fps`, `dec = 55.2 – 57.4 fps`, `498×1080 H.264`, `decode p95 = 3.42 – 3.91 ms`.

**Kết luận AirPlay 2:** Bộ mã hóa AirPlay Screen Mirroring của iOS bỏ qua yêu cầu `maxFPS = 90` / `refreshRate = 1/90` và **khóa cứng nguồn phát ở 60 FPS (`16,68 ms`/frame)**.

---

## 4. Đánh giá khả thi các cơ chế capture khác (Zero-App Policy)

| Cơ chế | Yêu cầu phía iPhone / Windows | Trần FPS thực tế | Đánh giá cho iDock |
|---|---|---|---|
| **USB QuickTime / CoreMediaIO (`CMIO`)** | Đòi hỏi chuyển USB Configuration sang giao diện `CMIO` qua WinUSB/libusb | Giới hạn lịch sử 60 FPS trên iOS | **KHÔNG TƯƠNG THÍCH:** Xung đột trực tiếp với Apple Mobile Device USB Driver (`usbmuxd`), làm mất CoreDevice HID & Audio |
| **WDA MJPEG (`mjpegServerFramerate`)** | Đòi hỏi sideload WebDriverAgent.ipa | Tài liệu WDA trần 60 FPS; thực tế 20–45 FPS do mã hóa JPEG từng khung | **UNSUPPORTED:** Chậm hơn và mất trải nghiệm Zero-App |
| **ReplayKit Broadcast Extension** | Đòi hỏi cài & ký ứng dụng phụ trên iPhone | `RPScreenRecorder` / `RPBroadcastSampleHandler` trên iOS giới hạn 60 FPS | **NGOÀI PHẠM VI & UNSUPPORTED:** Phá vỡ triết lý Zero-App và vẫn bị khóa 60 FPS |

---

## 5. Tổng kết Phase 02

Không tồn tại cơ chế streaming Zero-App nào trên iOS 27.3 (kể cả trên iPhone 14 Pro màn hình ProMotion 120 Hz) cho phép xuất luồng video gốc vượt **60 FPS**. Mọi giới hạn ở đây là **giới hạn cứng từ tầng capture/encoder của iOS** (`AVConference` mode 2/5/7/9 và AirPlay Mirroring), không phải do iDock.
