# 11 · Proof of Concept trên thiết bị thật

**Audit chưa thực hiện PoC nào.** Thiết bị ưu tiên là iPhone 14 Pro của người dùng nếu người dùng cho phép riêng tại giai đoạn thử. Ghi iOS build, DDI build, model, AOD/power policy và transport dưới alias lab. Cần iPhone có thao tác vật lý bình thường, cáp Lightning dữ liệu, PC Windows có decoder HEVC/GPU được xác minh, Mac Apple-supported chỉ khi so sánh sản phẩm Apple, đồng hồ đồng bộ, camera/lux meter và LAN lab. Dùng app có sẵn với dữ liệu giả và hoạt ảnh hoặc fixture tự sở hữu. Companion app lab nếu được duyệt chỉ là dụng cụ đo bổ sung, không premise của MVP.

## Gate và mẫu log

- P1 là kiểm chứng capability có tài liệu và quyền, làm được read-only. **Nếu P1 không có provider hợp lệ, P2–P8 cho panel-off bị BLOCKED.** Có thể chạy baseline panel On/control tests theo quyền riêng, hoặc hướng dẫn manual dim. Không dùng kết quả đó làm PASS cho physical off.
- Cần chứng minh đường operator wake/unlock và readback cách ly trước bất kỳ mutation nào. P2 làm ngắn với kiểm restore tối thiểu đi kèm. P6 kiểm recovery nhiều case trước P7/P8. Chỉ Paused/NeedsAction nếu iOS lock, overlay, policy hoặc validation chưa rõ. Hủy nếu iPhone không tự khôi phục theo contract hoặc cần bước ngoài cơ chế xác thực thông thường.
- Mẫu lab `case_id, commit/artifact, device_alias, ios_build, ddi_build, edition, transport, provider_contract, authorization, panel_evidence, media_tick/frame_seq/content_counter, input_observed, expected, actual, timestamps, restore_outcome, status`. Dùng log schema allowlist. Không lưu UDID thật, token, pairing file, mật mã, screenshot cá nhân, raw RSD plist. Chỉ thu sáng/tối bằng camera hướng panel test, không ghi camera/micro nếu không cần.

## P1
### Capability discovery

| Trường | Kế hoạch |
|---|---|
| Objective | Xác định tồn tại API panel power/readback/restore chính thức hoặc được cấp quyền trong cùng ngữ cảnh iDock. |
| Prerequisites | Source/SDK/upstream exact build, quyền user và cặp pairing sẵn nếu tiếp tục probe. Phụ thuộc vendor/owner approval cho protocol. |
| Equipment | PC source, iPhone 14 Pro lab tùy được phép, cáp data, account/OS được chủ thiết bị vận hành. |
| Procedure | Lập danh mục client methods. Đối chiếu tài liệu được phép dùng với installed profile. Nếu có authorization, đọc service inventory/support/status qua các read-only call đã biết và chỉ thu allowlisted fields. Tìm bằng chứng cho power/readback, session authorization và expiry/local takeover. |
| Expected | Capability grant/constraints rõ hoặc unsupported/unknown rõ. |
| Actual | Audit đã đọc source, chưa chạy probe trên iPhone. Không thấy method power/readback trong code đã kiểm tra. |
| Pass | Provider có tài liệu và quyền phù hợp, định danh panel, distinction power/lock, semantics set/readback/restore và local override xác định, đủ thiết kế P2. |
| Fail | Method chỉ lock/dim, phải đoán opcode, grant không phù hợp, không xác minh được scope. Unknown/permission denied ghi riêng. |
| Safety | Read-only, không sửa profile/mount/pair hoặc send packet không biết. Nếu query có side effect chưa rõ thì bỏ. |
| Recovery | Đóng probe connection theo deadline, ghi Unknown hoặc Unsupported theo evidence. |
| Verification | VERIFIED inventory mã. **NOT TESTED** probe live, gate chưa đạt. |

## P2
### Physical Display-Off

| Trường | Kế hoạch |
|---|---|
| Objective | Chứng minh panel power Off mà vẫn giữ ngữ cảnh iOS foreground và không gây device lock. |
| Prerequisites | P1 PASS, owner approved, paired trusted lab, auth/panel observer có ngữ nghĩa, operator đã xác minh đường restore và fail-safe. |
| Equipment | iPhone 14 Pro, PC, cáp data, test scene sáng/chuyển động, camera fixed exposure hoặc lux meter. |
| Procedure | Ghi On→brightness-min→normal control trên profile approved chỉ nếu dùng đối chứng đó, và AOD/Lock manual case riêng. Trong phiên healthy On, gửi một desired-state request thuộc API đã được cấp quyền. Đọc panel state, thu optical corroboration và app/lock state. Khôi phục ngay trong thử ngắn có owner đứng cạnh. |
| Expected | Panel readback Off và optical off, active scene vẫn được xác nhận, device không đi vào lock trong mode mục tiêu. |
| Actual | Chưa chạy. |
| Pass | Verified state đúng built-in panel, phù hợp tín hiệu quang ngoài, không đổi auth boundary, xác nhận phục hồi. Nếu chỉ thấy màn đen thì chưa đủ. |
| Fail | Lock/AOD/dim, panel readback Unknown, ảnh đen thay cho proof, local restore không hoạt động. |
| Safety | Không ngắt passcode hoặc sửa timeout nhằm né auth. Dừng ngay nếu thiết bị lock, nóng, hiển thị alert, hoặc operator không thể đánh thức theo bình thường. |
| Recovery | Restore owner state qua cơ chế đã xác minh khi còn link. Nếu mất link, dùng local wake và auth trực tiếp. |
| Verification | **BLOCKED** bởi P1. |

## P3
### Video continuity

| Trường | Kế hoạch |
|---|---|
| Objective | Xác minh HEVC vẫn có nội dung mới và present được khi panel Off. |
| Prerequisites | P2 PASS, test scene tiến triển, WMF native fixture PASS ở host. |
| Equipment | iPhone 14 Pro, PC with telemetry, đồng hồ và optional packet counters trong app. |
| Procedure | Dùng workload động trước và sau Off, so RTP AU, decode seq, presentation và counter scene. Ghi color/geometry/fps/gap của phase. Thử no-video while RTCP-liveness bằng fixture receiver, không tác động iPhone thật. |
| Expected | Frame mới, nội dung mới, cùng app/codec, panel vẫn Off. |
| Actual | Chưa chạy. |
| Pass | Một cửa sổ 60 giây đề xuất của scene động có content progression xuyên suốt, max gap và quality trong budget chốt sau A/A, không có black/snapshot-only. |
| Fail | Link còn nhưng frame stale, decoder đi đen, đổi sang MJPEG, app suspend hoặc Off readback mất. |
| Safety | Test nội dung giả, không capture protected data hay tick giả frame counter. |
| Recovery | Stop input, restore panel khi còn quyền, phân loại decode/transport/app state riêng. |
| Verification | **BLOCKED** bởi P2. |

## P4
### Native input continuity

| Trường | Kế hoạch |
|---|---|
| Objective | Chứng minh thao tác chuột/phím được app nhận trong trạng thái Off. |
| Prerequisites | P2/P3 PASS, Indigo và Universal HID available, observer auth state và effect. |
| Equipment | Safe app view, scroller có item markers, text field trống chỉ ASCII, measurement PC. |
| Procedure | Thử tap vào control hiện số, swipe, scroll theo mapping iDock, nhập nhóm ASCII, xóa/kết thúc trong app giả. Đo event→frame effect. Kiểm pressed release ở close/reconnect, không dùng phím nguồn/lock làm input thử chính. |
| Expected | App đúng peer phản hồi với từng action, vẫn cùng auth/panel, no stuck touch. |
| Actual | Chưa chạy. |
| Pass | Tất cả input class đã liệt kê có effect đo được trên frame mới, không chỉ send OK; không mở iPhone app khác hoặc gặp security UI. |
| Fail | HID no-op, mất phím/sai action/peer, phải đánh thức panel, input over lock. |
| Safety | Owner điều khiển sequence trên nội dung giả. Không nhập password, không chạm system dialogs. |
| Recovery | Release input còn hợp lệ, chặn queue cũ, restore nếu có ownership. |
| Verification | **BLOCKED** bởi P2/P3. |

## P5
### Display wake prevention

| Trường | Kế hoạch |
|---|---|
| Objective | Chứng minh thao tác remote thường không làm panel bật, thao tác vật lý vẫn lấy lại quyền. |
| Prerequisites | P4 PASS, readback cadence và thiết bị quang đủ để bắt transient wake. |
| Equipment | Sensor/camera synchronized, baseline dim/On để hiệu chuẩn, iPhone/PC. |
| Procedure | Lặp các input được phép với thời điểm đã ghi và theo dõi panel xuyên giữa các thao tác. Đối chứng local wake có owner hiện diện. Ghi rõ alert/AOD/notification ambient behavior, không suppress iOS system events. |
| Expected | Không wake do click, swipe, scroll, ASCII. Người dùng dùng thao tác vật lý để wake bình thường. |
| Actual | Chưa chạy. |
| Pass | Không observed wake ở độ phân giải đã công bố, panel probe xác nhận Off giữa epochs và local wake thực sự thành công. |
| Fail | Flash/wake do remote action, không thể local wake, observer thiếu sampling resolution. |
| Safety | Không can thiệp local wake, không ép Off trở lại khi user chạm máy. |
| Recovery | Dừng tính năng nếu có wake không chờ đợi, xác thực thủ công nếu cần. |
| Verification | **BLOCKED** bởi P4. |

## P6
### Display restoration

| Trường | Kế hoạch |
|---|---|
| Objective | Chứng minh restore bình thường và fail-safe không còn tiến trình host. |
| Prerequisites | P2 preflight/restore ngắn đã đạt, provider contract/expiry được phê duyệt. |
| Equipment | Lab phone/Win test instance, external observer, không có dữ liệu cá nhân hoặc active capture khác. |
| Procedure | Thử explicit Restore, Cancel giữa transition, đóng Hub/CLI/mirror, timeout, deliberate process exit trong lab, Windows sleep, unplug cả hai link, device lock/restart theo quy trình chuyên biệt. Đo prior state, ACK/readback, local wake và expiry. |
| Expected | Restore trước teardown khi có link; device lease hết hạn hoặc local recovery được iOS cho phép khi host loss, không auto wake/restore sai device. |
| Actual | Chưa chạy. |
| Pass | Controlled exits có readback đúng, offline expiry được chứng minh trong bound công bố, local takeover bảo toàn; failure UX ghi Unconfirmed khi thiếu evidence. |
| Fail | Hai lần toggle đảo trạng thái, case crash bị kẹt, cần phá lock, timeout không hữu hạn, thông báo restored sai. |
| Safety | Owner có quyền chặn thử nghiệm. Không đổi bảo mật/bao che proof, không thử crash trên phiên thiết bị đang dùng thật. |
| Recovery | Dùng thao tác vật lý và cơ chế auth bình thường. Ghi blocker, ngừng P7/P8 nếu không đảm bảo. |
| Verification | **BLOCKED** bởi P2 và contract. |

## P7
### USB/Wi-Fi recovery

| Trường | Kế hoạch |
|---|---|
| Objective | Đánh giá continuity hoặc graceful restore/recovery khi đổi transport. |
| Prerequisites | P2–P6 PASS trên routes phù hợp, paired Wi-Fi, strict identity, restore owner verified. |
| Equipment | iPhone 14 Pro + điện thoại test thứ hai, PC, cáp data, LAN lab có thể ngắt mạng trong phạm vi test. |
| Procedure | USB→Wi-Fi đã pair và Wi-Fi→USB, rút trước/sau first frame, đổi route khi phím/drag đang giữ, iPhone thứ hai cắm trước, mất hai link. Ghi generation, lease transfer/reset, media/input gaps. |
| Expected | Cùng peer, không áp Off lên thiết bị khác. Nếu lease không chuyển được thì kết thúc mode có xác nhận hoặc Unknown và recover thủ công. |
| Actual | Chưa chạy. |
| Pass | Handoff đúng policy và no stale input, gap đo được và không mất local takeover. Chỉ gắn “continuous across transports” nếu evidence phù hợp budget riêng. |
| Fail | Fallback sang peer khác, auto off mới không có consent, vòng reconnect vô hạn, claim Live trên frame cũ. |
| Safety | Thiết bị thứ hai chỉ dùng để kiểm identity, không gửi input/power. |
| Recovery | Return normal or require user action, restore qua đúng device/lease khi được phép. |
| Verification | **BLOCKED** bởi P6. |

## P8
### Extended session và performance

| Trường | Kế hoạch |
|---|---|
| Objective | Đo stability/power/thermal và latency theo workload dài. |
| Prerequisites | P2–P7 PASS ở scope phát hành, operator consent và giới hạn thermal, plan budget từ baseline. |
| Equipment | Môi trường và dụng cụ [baseline](10-performance-power-analysis.md), iPhone, PC, RF/ambient stable. |
| Procedure | Đo A/A, rồi A/B interleaved trong 30 và 60 phút đề xuất. Track UI progress, native inputs định kỳ do operator, panel readback, redacted counters, no wake, thermal and energy. |
| Expected | Mode đủ ổn định, không auth/power regression và có so sánh bằng số thật. |
| Actual | Chưa chạy. |
| Pass | Các samples cùng profile nằm trong budget được duyệt, no unauthorized reentry/panel wake, teardown accepted. Báo saving pin chỉ nếu đo đủ và có uncertainty. |
| Fail | Freeze, wake không mong muốn, mất auth/input, unsafe thermal, artifact không cùng profile hoặc baseline thiếu. |
| Safety | Không giữ máy awake ngoài thời lượng lab, không bỏ qua cảnh báo nhiệt/iOS. |
| Recovery | End session, undo manual conditions, lưu abstract facts và loại mẫu sai môi trường. |
| Verification | **BLOCKED** bởi feasibility/hardware gate. |
