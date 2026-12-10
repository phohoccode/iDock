# 00 · Tóm tắt cho chủ dự án

**Chưa đủ điều kiện phát hành production.** iDock 0.2.0 build được GNU debug và release trên Windows phát triển. Mỗi profile có 14 test lib PASS và 1 ignore. Cả hai test khởi tạo H.264/HEVC PASS trên máy có HEVC Extension. Job phát hành công khai trước đó dừng ở bước Build, Test, Package. Tách kiểm thử theo capability là điểm bắt đầu hợp lý, còn khả năng triển khai sạch cần thêm công việc. [RCA](02-root-cause-analysis.md) · [E04](23-evidence-and-references.md#e04).

| Blocker | Quyết định cần thực thi |
|---|---|
| **F01. Suite mặc định đòi HEVC MFT thật** | T01 tạo portable suite và native strict fixture lane. Lỗi chỉ xác minh không có MFT kích hoạt qua selector hiện tại, chưa chỉ ra chính xác lý do môi trường. |
| **F03. PE import `mfplat.dll` sớm** | T04 chứng minh load lazy hoặc boundary khác trên Windows thiếu Media Foundation, như Windows N chưa setup. Có thể chặn app trước cả màn hình hướng dẫn. |
| **F21. Push version/tag trước kiểm thử** | Giữ nút Run workflow, dời mutation/public release sau test, signing, validation và approval trên cùng candidate. |
| **F25. Giấy phép của Shairplay/FairPlay chưa được xử lý trong artifact** | Chặn phân phối đến khi quyền và LGPL combined-work obligations được giải quyết. Review độc lập DDI và advisory matches. |

**32 finding** gồm Critical 4, High 21, Medium 6, Low 1, Informational 0. [Risk register](22-risk-register.md).

Ưu tiên decoder native được probe đến output fixture, reuse Doctor để báo capability typed, và cho người dùng chọn WDA nếu WDA thực sự có sẵn. CoreDevice hiện chỉ có HEVC offer đã xác minh. FFmpeg hoặc libde265 bundle, hardware async MFT, H.264 negotiation không được chốt trước PoC và review. [ADRs](17-architecture-decisions.md).

Để xác nhận production cần machine không Media Foundation/HEVC, clean install và nâng cấp đã ký, iPhone thật trên USB/Wi-Fi và capability strict decode tests. OSV exact lock check tìm sáu package với advisory match, chưa chứng minh các call path bị ảnh hưởng. Chưa có số đo media/input production. [Security](16-security-licensing-audit.md) · [Gates](18-production-release-gates.md).
