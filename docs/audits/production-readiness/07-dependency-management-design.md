# 07 · Quản lý setup theo tính năng

```mermaid
stateDiagram-v2
  [*] --> Detect
  Detect --> Classify
  Classify --> Ready : functional probe đạt
  Classify --> Notify : setup cần cho mode đang chọn
  Notify --> Limited : tiếp tục với tính năng còn dùng được
  Notify --> Setup : user chọn nguồn chính thức
  Setup --> Verify : quay lại hoặc bấm Kiểm tra lại
  Verify --> Ready : probe functional đạt
  Verify --> Notify : lỗi có hướng xử lý
  Verify --> Restart : setup báo cần khởi động
  Restart --> Verify : mở lại
```

| Dependency | Startup / lazy | Setup, quyền, restart | Offline và recovery |
|---|---|---|---|
| D01–D04/D26/D27/D31 | CI/build only. Tool versions và checksum trước build | Rust upstream, compiler chính thức, GitHub runner version và Inno upstream. Chỉ lab/build admin nếu installer tool yêu cầu | Verified tool cache, fail khi mất trusted input. Không giấu lỗi bằng package cũ |
| D05/D29 Windows baseline | Loader bắt buộc. Kiểm import trước publish | Servicing chính thức, VC runtime chỉ khi PE cần và có quyền. User setup prompt có version cụ thể | Cho installer copy offline nếu supported, không tải DLL lẻ. OS không đáp ứng → thông báo hướng dẫn |
| D06 MFP | Sau lazy isolation, probe khi chọn CoreDevice/AirPlay | Windows Optional Features trên N. Permission policy có thể yêu cầu admin, MFP yêu cầu restart theo Microsoft | WDA/demo và CLI nếu available, policy managed offline phải có gói sanctioned của IT. Sau restart recheck |
| D07/D08 MFT | Lazy native worker | H.264 dùng OS MFT, HEVC hướng tới Microsoft Store hoặc OEM entitlement hợp lệ. Store absent/managed thì explicit setup blocked. Không tự mở Store hoặc cài nếu chưa chọn. | Có codec thì decode local. Thiếu thì WDA hoặc view mode đủ decoder. Không suy restart HEVC nếu provider chưa báo |
| D09/D10 GPU | Hub cần renderer hiện tại. Test backend khác; lazy hardware decoder | Windows Update/OEM trusted driver, restart theo vendor. Always-on-top không cần admin | CLI/headless doctor và cảnh báo Win32 tối thiểu nếu UI fail. WARP chỉ nếu PoC đạt |
| D11/D12 Apple USB | Khi bấm kết nối, setup Wi-Fi, inspect hoặc doctor | Apple Devices Microsoft Store hoặc Apple support path đã xác minh. Driver/service policy enterprise. User unlock, Trust và bật Dev Mode theo hướng dẫn. iPhone restart nếu bật Dev Mode | Dùng AirPlay theo LAN/codec hoặc Wi-Fi đã ghép nếu thật sự online. Không tự pair/revoke |
| D13/D18/D19/D21/D22/D23 | Bundled code, lazy feature. Không cần app dev tools khi chạy | Verify manifests/notices ở build, fallback typography và clipboard khi thiếu desktop context | Giữ offline operation. Failed write/report không làm mất session |
| D14 DDI | Khi USB control cần mount. Phân biệt mount state với cached assets | Owner approve trusted source/rights, HTTPS + pinned manifest/hash/size, Apple TSS nếu cần. Không lưu TSS secrets/stdout | Đã mount thì fast path; cache hợp lệ không bảo đảm offline TSS. Mismatch purge/re-download có consent, integrity error permanent đến recheck |
| D15 WDA | Chỉ compatibility mode | Signed IPA/Runner do user quản lý, trust/setup route chính thức upstream/Apple. Không tự tải/install/renew signing | Local runner dùng khi setup sẵn. Hết hạn có hướng dẫn re-provision, đổi AirPlay hoặc native |
| D16/D17/D20 Network/AirPlay/audio | Receiver bind chỉ sau user action; audio output chưa triển khai | Opt-in private network; scoped firewall action riêng với preview chính xác và quyền. LGPL/FairPlay gate trước ship | LAN không cần Internet, offline không có NIC thì USB. Stop đóng listener, user thấy silent capability |
| D24/D25/D28 OS tools/settings | Background health; no mutation lúc startup | API typed, user data current user, consent theo từng fix. No whole-app elevation | Permission denied trả action/manual guide và truncated safe evidence |
| D30 dependencies không được dùng | Không gate | Không setup | Complete feature-specific checks |

## Hợp đồng action và integrity

`SetupAction` chỉ mang action ID, feature key, namespace provider, official allowlisted link/Settings URI, payload build nếu có, quyền/khởi động, user label, verify callback. Không đưa arbitrary command từ network/JSON vào shell. App luôn tách “mở hướng dẫn” với thực thi. Nếu bản cài do dự án phân phối, chỉ tải qua HTTPS từ kênh đã review, ký + verify publisher/timestamp/hash exact, allowlisted redirects và size limit, ghi file atomic trong thư mục user-owned, không dùng CWD/PATH để load. Trường hợp chỉ mở Store hoặc Settings thì thực hiện functional recheck, không tự nhận đã thành công. No network trong fast startup trừ user/feature yêu cầu. Config cũ giữ lại, optional setup không chặn các tính năng khác. [Capability design](05-capability-detection-architecture.md) · [Licensing](16-security-licensing-audit.md).
