# 0x5E7F và codec negotiation

**E07 VERIFIED**. `build_audio_media_blob` của idevice 0.1.68 ghi varint 24.191 decimal = `0x5E7F` vào nested field 4 trong field 3. Ký hiệu `audioPayloads` là tên mô tả field đã reverse-engineer, mã pin không công khai enum chính thức hoặc tùy chọn. Mã decode answer nhìn field 3 qua struct `CodecFeatures` của dialect schema riêng, cần bằng chứng trước khi đánh đồng field offer và answer. [Nguồn offer pin](https://docs.rs/idevice/0.1.68/src/idevice/services/core_device/display_stream/negotiation.rs.html#203-217).

| Bit tính từ LSB | Trạng thái trong offer | Evidence codec / priority |
| --- | --- | --- |
| 0, 1, 2, 3, 4, 5, 6 | 1 | UNKNOWN mỗi bit |
| 7 | 0 | UNKNOWN |
| 8 | 0 | UNKNOWN |
| 9, 10, 11, 12 | 1 | UNKNOWN mỗi bit |
| 13 | 0 | UNKNOWN |
| 14 | 1 | UNKNOWN |
| 15 trở lên | 0 trong literal | UNKNOWN ý nghĩa/reserved |

**E13 UNKNOWN**. `0x5E7F` tương ứng tập bit bật, song có thể là tổ hợp capability, flag hoặc value enum. Một offer, một mode/PT và một iOS capture không giải hệ mapping. Không suy PT từ bit position, enum AAC AOT, bảng AirPlay/FaceTime, thứ tự byte hoặc hex giống nhau. Các nguồn peer được kiểm xác nhận đường default audio, chưa cung cấp bảng mapping có thể áp dụng cho DisplayService. Không có bằng chứng codec priority, force, implicit fallback hay tính ổn định xuyên iOS. Có thể thử chỉnh blob có chủ đích trong lab nếu owner duyệt. IPhone chấp nhận và chọn codec mong muốn là giả thuyết.

## Tiêu chuẩn kết luận

- Một bit được gắn codec khi có definition đúng service/build hoặc có đối chứng baseline, toggle/re-add và single candidate hợp lệ kèm thay đổi metadata, framing và decoded PCM. Nếu kết quả chỉ ra tổ hợp bit thì ghi mapping tổ hợp kèm điều kiện. Kết quả server từ chối hoặc selected PT đổi chỉ ghi như hành vi negotiation.
- Có priority thực nghiệm khi ≥2 codec được xác minh riêng và offer hỗn hợp được lặp lại cùng điều kiện, thứ tự được test độc lập nếu có field ordering. Nếu fallback gửi codec ngoài offer, xác minh lại cấu trúc offer và capture cả session. Không tự retry unsupported với chuỗi mask trong production.
- Mỗi case giữ video profile, connection parameters, device/iOS build, permissions, workload, setup/teardown và clocks cố định. Ba lần/session độc lập, default pre/post và negative control hợp lệ, một biến đổi mỗi offer, hữu hạn thời gian. Candidate bits chưa có nguồn thì A02 ở mức khám phá sau phê duyệt. A03–A05 có điều kiện. [A02–A05](18-live-device-poc-plan.md#poc-a02--audio-bitmask-mapping).
