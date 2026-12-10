# 06 · Architecture Decision Records

## ADR-01
### NO-GO cho panel power qua kiến trúc hiện tại
- **Context, current implementation, problem** — DisplayService chọn nguồn video. iDock có input Power/Lock, không có interface quản lý panel. Trạng thái có thể tối, vẫn locked/AOD hoặc stream freeze. [SO01–SO05](16-risk-register.md).
- **Lựa chọn** — Bật tính năng bằng Power/Lock, dùng brightness, hoặc chỉ tiếp tục research khi có provider có quyền. Hai lựa chọn đầu không thực hiện được contract vật lý. Chọn **NO-GO** cho feature delivery tại baseline. Không đưa control bật được vào GUI/CLI hiện tại.
- **Tác động** — Không đổi pipeline, footprint và latency ở trạng thái mặc định. Mất shortcut panel-off trên phiên hiện tại. Giải pháp thay thế manual có nhãn đúng. [Feasibility](05-technical-feasibility-matrix.md).
- **Điều kiện mở lại** — P1 có nguồn mô tả capability, scope và quyền sử dụng, không dùng hành vi vượt xác thực. P2–P8 qua trên profile quảng bá. Không có readback đáng tin thì giữ NO-GO.

## ADR-02
### Tham chiếu hành vi Apple, không ghép giao thức
- **Context/problem** — iPhone Mirroring trên Mac điều khiển iPhone khóa trong phiên Apple-authorized. iDock CoreDevice ghép tin cậy cho developer service. [Nghiên cứu Apple](04-apple-mirroring-research.md).
- **Lựa chọn** — Port Apple feature, tạo external app scene, hoặc giữ hai hệ thống tách; chọn phương án cuối. Không evidence Windows API/entitlement hay source routing dùng chung. Delegate qua Mac cũng thay kiến trúc, yêu cầu Mac, license/UX và transport riêng.
- **Kết quả** — Học lifecycle, điều khiển có chỉ báo, consent, idle expiry, local takeover. Không nghiên cứu để tái tạo phần bảo mật của Apple, thay identity hoặc mở iPhone khi auth bị từ chối.
- **Validation** — Mô tả giới hạn trong UX, public contract review theo iOS. Companion app chỉ xét cho phạm vi app cụ thể với yêu cầu khác, không phải nền tảng cho iDock v0.2.

## ADR-03
### Capability và proof đa trục, dùng cơ chế session hiện có
- **Context/problem** — RTCP, decode, redraw và send HID là các mốc khác nhau. Input `health_check` luôn true. Supervisor có fallback sang thiết bị USB đầu tiên. [SO04/SO07/SO09](16-risk-register.md).
- **Lựa chọn** — Rải checkbox riêng, dùng watchdog host làm proof, hoặc lập model typed cạnh supervisor và reuse diagnostic registry. Chọn model typed, không tạo plane điều khiển độc lập. Implementation **Pending** vì thiếu provider.
- **Tác động** — Small control path ngoài data path, không sửa HEVC/reconfigure GPU. Khi đủ điều kiện, projection với scope device/profile/epoch và `Unknown` chặn xác nhận.
- **Validation** — Test frame stale/duplicate, HID ack không effect, state observed sai peer/epoch, UX no capability, switch identity. [State machine](07-screen-off-session-design.md).

## ADR-04
### Khôi phục có quyền, có giới hạn và luôn tôn trọng thao tác trên iPhone
- **Context/problem** — `stop_media_stream` và teardown chưa có restore. Host không gửi được yêu cầu khi tiến trình crash hoặc mất cả USB và Wi-Fi. [SO06/SO10](16-risk-register.md).
- **Lựa chọn** — Toggle power khi exit, dựa vào Drop/journal process, hoặc dùng idempotent desired-state/lease ở thiết bị với manual recovery kiểm chứng. Chỉ phương án cuối đáp ứng release gate. Tính năng **Pending** nếu chưa có fail-safe behavior.
- **Tác động** — Phức tạp hơn ở control path, cần test ordering và race. Giữ iPhone user override, không nới lock policy. Recovery journal chỉ cho cảnh báo chứ không lưu raw secrets hay tự áp lệnh trở lại.
- **Validation** — Timeout, crash, cable pull, resuming, stale generation, manual wake, locked/reboot. [Restoration](08-display-restoration-recovery.md).

## ADR-05
### Fallback manual có nhãn riêng
- **Context/problem** — Apple cho phép người dùng chỉnh độ sáng và thời gian Auto-Lock. Code host không có API hợp lệ cho brightness hoặc idle timer systemwide. [R03/R05](17-evidence-and-references.md#r03).
- **Lựa chọn** — Hướng dẫn người dùng, auto gửi input giả, hoặc cài helper app. Chọn hướng dẫn manual theo yêu cầu phù hợp. Auto fake taps gây thao tác ngoài ý muốn và thay đổi idle semantics. Companion app không phù hợp mục tiêu hiện tại.
- **Tác động** — Không thay binary pipeline. Có thể giúp màn hình ít chói, không tạo bất kỳ promise privacy, battery, uptime hoặc panel off. Luôn hiển thị thông tin theo cài đặt do user chủ động.
- **Validation** — UX/help sử dụng đúng tên, người dùng có thể khôi phục bằng Control Center/Settings, hoạt động khi chế độ native unavailable. QA đo ở profile riêng. [UX](09-ui-ux-design.md).

## ADR-06
### Feature opt-in và giới hạn profile đã kiểm thử
- **Context/problem** — Off-mode có thể thay cadence, app state, visibility, thao tác nhập và wake. iPhone 14 Pro chưa được chạy PoC. [SO08/SO12](16-risk-register.md).
- **Lựa chọn** — Auto-enable theo model, cho chế độ best-effort, hoặc runtime allowlist theo evidence với default off. Chọn option cuối, **Pending**.
- **Tác động** — Capability generation hết hạn sau sleep/update/reconnect, chỉ tiếp tục khi xác minh lại. Không auto migration từ normal mirror hoặc khi user mới chọn thiết bị khác. Early UI chỉ có help.
- **Validation** — Cùng model, iOS build, DDI, transport, provider version và real hardware evidence. Tách regression normal mirror và off-mode. [Compatibility](12-compatibility-matrix.md).
