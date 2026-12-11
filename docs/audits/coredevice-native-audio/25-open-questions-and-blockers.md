# Câu hỏi còn mở và blockers

| ID | Trạng thái / câu hỏi | Bằng chứng cần có | Owner / dependency |
| --- | --- | --- | --- |
| Q01 | HYPOTHESIS: exact AAC-ELD subtype/frame length, PCM output rate/channels và ASC của iDock | Typed status + raw answer/full AU và ELD A06, xác nhận LD-SBR/rate/channel/ASC derivation | Lab sau T01/G0 |
| Q02 | UNKNOWN: mode8 có mọi iOS, bitmask từng bit, negotiation Opus/LPCM/LC, fallback/priority | A02 controlled trial và từng A03–A05 có lý do. Catalog theo model/OS/transport | Owner duyệt phép thay đổi offer lab. Không chặn default lane |
| Q03 | UNKNOWN: CPAL QPC position căn PC output và route notifications đủ tốt | A07 loopback/callback + A08 per-endpoint alignment `IAudioClock/IMMNotificationClient` nếu cần | Host Realtek, USB/Bluetooth và Win matrix |
| Q04 | UNKNOWN: Apple NTP/CNAME mapping common origin, SR cadence, 24k/48k condition | Full RTCP both streams, common sender clock evidence, fixture AV flash/impulse, drift across reconnect | A08/owner chọn independent nếu thiếu |
| Q05 | BLOCKED: lựa chọn ELD lab/product/distribution | Review exact FDK/FFmpeg/Rust versions/license/native source/BOM, patent scope, clean GNU proof | Owner/legal trước A06, G2, G6 tương ứng |
| Q06 | BLOCKED: public current distribution | shairplay LGPL/FairPlay provenance/DDI requirements, lawful artifact scope | Legal/owner, [10](10-licensing-and-patent-audit.md) |
| Q07 | UNKNOWN: repeated live HID cadence và full-res p95/video drops/60 FPS telemetry | A09 10/60/300/1800 s cùng workload. Live reference log only partial | Owner cho physical bench time |
| Q08 | UNKNOWN: Windows N + Media Feature Pack, signed clean host và native codec install availability | A10 clean VMs, exact binary/runtime module evidence, signing under current policy | Windows images/endpoint hardware/driver access |
| Q09 | UNKNOWN: iOS protected media, route interruptions, source/session audio lifetime changes và Wi-Fi | Physical trials consent, supported matrix và evidence no transport impact | Owner release scope USB-first, A09/AC06 |
| Q10 | BLOCKED: chọn reproducible checkpoint sau commit Wi-Fi đồng thời `70eb4aa` | Owner chọn `04bf039` hay `70eb4aa` làm baseline, bootstrap SHA/provenance, matching fixture/EXE metadata | T01, xem [02](02-current-project-state.md) và [27](27-final-audit-report.md) |

Không có full-AU/PCAP iDock hoặc fresh live test trong bằng chứng audit hiện tại. Local host test / benchmark fixture không đóng Q01–Q04. Những mục support trước PCAP và luật hạn chế release vẫn tách biệt về acceptance. [Evidence IDs](02-current-project-state.md#sổ-bằng-chứng).
