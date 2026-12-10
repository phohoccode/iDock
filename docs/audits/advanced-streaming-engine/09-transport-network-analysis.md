# 09 — Transport and network

| Path | As-is | Bằng chứng cần đo |
|---|---|---|
| CoreDevice USB | CoreDeviceProxy tunnel/IP userspace qua usbmuxd stream; RSD/RemoteXPC setup; RTP UDP ở inner layer, HID control riêng trong tunnel | Queue pressure từng layer, socket/chunk batching, cancel, fragment loss, sequence wrap, queue residence khi video burst. |
| CoreDevice Wi-Fi | RemotePairing tunnel được bọc bằng TLS-PSK stream theo route pin, inner UDP. Cùng setup media, khác reliability/throttling ở outer layer | rssi/capacity nếu có OS counter đáng tin, arrival variance, anchor RTT, capture epoch. Outer stream có khả năng HOL khi loss; test đối chiếu với USB. |
| WDA | HTTP TCP multipart, request HID/W3C HTTP riêng, USB forwarder cục bộ có route | Connect/read timeout, chunk-vs-valid-frame liveness, bytes at HTTP parse; không suy TCP loss từ JPEG drop. |
| AirPlay | shairplay video mirror TCP, sessions và time sync/audio khác theo mode | Hiểu version line Transport/RTSP metadata từ known source, video TCP HOL, observe no forced transport. Audio channel riêng cần P08. |

[CoreDevice](../../../crates/idock-ios/src/coredevice_stream.rs), [wireless](../../../crates/idock-ios/src/wireless.rs), [forwarder](../../../crates/idock-ios/src/forwarder.rs), [upstream](26-evidence-and-references.md#r02).

Instrumentation đo ingress bytes, complete AU/JPEG, sender gap và cadence. Synthetic traffic/Wi-Fi degradation chỉ trong lab sau cấp quyền. TCP_NODELAY chỉ cân nhắc cho socket control ứng dụng thực sự sở hữu, so A/B size/RTT và timeout, tránh áp dụng toàn socket. Có thể ưu tiên input edges, audio callback continuity, video deadlines và diagnostics sampling **trong scheduler host**. Outer stack/tunnel shared vẫn có fair-use và wire order do protocol. Không mặc định có QoS iPhone, không thay TCP/UDP/QUIC. Limit noncritical analytics CPU/queue trước chất lượng video; WDA HTTP request priority chỉ khi backend cho phép và P04 không ảnh hưởng input.

Giữ timeout connect/valid-first-frame/data, budget theo peer và fault class, cancellation ưu tiên. Đo traffic-drop và reconnect dựa trên valid frames, giữ old epoch quarantine. Không dùng một mốc RTCP packet arrival thay valid media progress. [Recovery](18-failure-recovery-design.md).

