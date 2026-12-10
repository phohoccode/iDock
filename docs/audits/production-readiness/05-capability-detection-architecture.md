# 05 · Capability engine

Dùng `idock-diagnostics` làm lớp tổng hợp và projection của `doctor`, mở rộng `idock-core` bằng types không phụ thuộc platform. `idock-video` sở hữu probe chung với decoder, `idock-ios` sở hữu USB/AMFI/DDI/Tunnel/WDA, `idock-window` sở hữu probe graphics tương thích surface. CLI composer cung cấp providers cho cả Hub, CLI và TUI. Không tạo crate riêng trước khi chứng minh vòng phụ thuộc cần thiết. `idock-window` đã phụ thuộc diagnostics nên tránh chiều ngược lại bằng trait injection. [ADR-03](17-architecture-decisions.md#adr-03).

```text
CapabilityKey = { kind, scope: Host | User | Adapter | DeviceAlias | Session }
State = Available | Unavailable | Degraded | Unsupported
      | RequiresSetup | RequiresRestart | Unknown
Evidence = { stage, provider, outcome_code, os_hresult?, elapsed_ms, checked_at }
Result = { key, generation, state, facts, evidence[], action_ids[], valid_until }
ProbeContext = { deadline, cancellation, privilege, selected_device, requested_mode }
Probe::run(context) -> Result
Registry::get_snapshot(filter) / request_recheck(keys, reason) / subscribe()
FeatureDecision = { mode, state, blocking_keys[], optional_keys[], alternatives[] }
```

`Unavailable` có bằng chứng negative, ví dụ enumeration thành công không có decoder phù hợp. `RequiresSetup` gắn action được hỗ trợ vào negative evidence. `RequiresRestart` chỉ khi biết setup cần restart hoặc provider report xác nhận. `Degraded` thể hiện fallback cụ thể, ví dụ software với hiệu suất đã đo. `Unsupported` do kiến trúc/build/OS ngoài support policy đã định. `Unknown` khi timeout, query bị từ chối, capability chưa probe hoặc kết quả mâu thuẫn. Tách `execution stage` khỏi `State`. Ví dụ decoder có mặt nhưng fixture fail là unusable tại stage Decode, không biến thành “thiếu extension”.

| Probe | Triển khai hiện có để tái sử dụng | Bằng chứng mục tiêu |
|---|---|---|
| OS/CPU/elevation | std env const và Win32 bindings | OS build/edition, process/native machine qua IsWow64Process2 khi có, user token và khả năng riêng theo action. Version API có manifest/unsupported fallback. |
| Media runtime | `wmf.rs::new_codec`, E802 | Module load và MFStartup riêng, MFT list/activate/type/fixture, per candidate HRESULT. Direct3D decode projection chỉ Available nếu decode thực chạy trên device, profile/adapter ghi rõ. |
| GPU | `HubGpuSurface::create`, `GpuRenderer::new`, E801 | Cùng policy backend fallback, adapter group, driver metadata khi API cung cấp, create device + tiny submit, usable surface prove on real window. Tách headless from present. |
| USB/Apple | `UsbmuxdClient`, AMDS check | SCM/SetupAPI/PnP và package inventory chỉ hint, probe TCP và ListDevices/Lockdown mức chức năng. Không tự perform pairing để probe. |
| Device | `inspect_usb_device`, `wireless` | Trust, AMFI, mount state, RSD service properties, match peer. Query WDA bundle khi mode cần, tách HTTP session và first MJPEG frame. |
| LAN | `discover_wifi_devices`, native Wi-Fi mDNS | NIC/routing/peer/mDNS/listener/ACL tách. Không dùng default Internet route làm tiêu chí LAN. Discovery có thời hạn, không suy kết luận khi không thấy peer. |
| Runtime tùy tính năng | `DesktopClipboard`, AirPlay server, DDI cache | Các key theo mode, Store/Windows Optional Feature inventory hint, cache verified. Audio key disabled implementation theo build. |

## Khởi động, cache, sự kiện

- Phase nhanh đọc OS/config/local semantic prerequisites. Hiện GUI ngay sau khi có renderer UX. Thử probe theo tính năng, giới hạn concurrency, mỗi key có singleflight ngoài UI thread. COM startup→activate→drop trên cùng worker và giờ chờ parent. Timeout báo Unknown, quản lý worker bị kẹt bằng admission limit hoặc helper killable qua PoC, không spawn vô hạn.
- Cache trong memory theo OS build/user/backend/adapter driver và device alias. Probe OS/môi trường ổn định theo process. Đề xuất TTL dương host 10 phút, âm host 30 giây, device tối đa 5 giây nếu không event, điều chỉnh bằng đo. Không cache kết luận credential hay bí mật, không persist pairing evidence. Invalidate khi Plug/Unplug, network changed, sleep/resume, device reset, profile/driver change, config mode change, setup xong hoặc Recheck. Generation và deadline chặn worker stale ghi đè; in-flight teardown không block UI.
- Cùng snapshot drive `doctor` và `HubEvent`; UI chỉ render subset, event coalescing theo generation. CLI `doctor --json` stable fields với schema version. `connect`/GUI start lấy mode eligibility, chạy targeted preflight trước mở stream; sau negotiation verify profile và coi first valid frame là Ready/Streaming.
- Recheck không mutate hệ thống. Setup chạy bằng intent user, capture action outcome có nguồn chứng minh, recheck key tương ứng khi resume, giới hạn retry. `doctor --fix` chỉ action typed, preview giống execution, không cưỡng ép restart. [UX](08-first-launch-ux-design.md) · [diagnostics](14-diagnostics-design.md) · [T06](20-implementation-task-specs.md#t06).
