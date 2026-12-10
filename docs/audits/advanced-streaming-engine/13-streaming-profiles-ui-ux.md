# 13 — Profiles and UI

Mở rộng Settings trong [Hub](../../../crates/idock-window/src/hub.rs), giữ typography, Lucide và pattern CTA/diagnostics hiện tại. Mirror toolbar chỉ hiện mute (khi có playback), badge lỗi cần xử lý và menu Diagnostics. Không thêm buttons của codec/FPS chưa có capability. Giá trị request, effective, confidence và reason phân biệt trong model. Default giữ behavior đang dùng.

| Profile | Media behavior đủ khác biệt | Hiện khi |
|---|---|---|
| Balanced | Baseline backend, queue deadlines bảo thủ, default audio nếu được chọn | Luôn khi backend sẵn sàng. |
| Low Latency | Latest decoded, no extra video hold, input edge priority, audio independent/optional | P02/P01 và profile acceptance pass. |
| Auto | Khi caps hợp lệ, hysteresis policy và fallback về Balanced; host-only hiện rõ “Tải máy nhận” | P05 pass. Không sinh quality slider từ telemetry đơn lẻ. |
| High Quality | Nguồn quality ceiling đã xác minh; bounded audio-master latency theo playback mode | Khi có source controls hoặc A/V policy evidence. |
| High Refresh Rate | Source + receive + decode + present đã vượt gate >60 unique trên topology | Chỉ khi P06/P07 cùng cấu hình pass; hiển thị lý do nếu mất capability. |

Settings có nhóm Streaming profile, Video quality theo sample aspect ratio, Maximum FPS dưới dạng source knob hoặc local presentation cap với tên khác, Audio enable, endpoint Follow Windows Default / explicit, Volume/Mute, Performance diagnostics. Discovery chạy background và reuse snapshot. Lỗi endpoint giữ video, hiện CTA Kiểm tra lại/Chọn thiết bị phát. Disconnect/rotate/switch backend snapshot effective cập nhật theo epoch. Persist request theo schema version, không persist live capability. Giá trị legacy target_fps giữ cho demo và enable_audio chưa wired không tự bật capture khi nâng cấp. [Configuration](../../../crates/idock-core/src/config.rs), [A12](20-architecture-decisions.md#a12).

