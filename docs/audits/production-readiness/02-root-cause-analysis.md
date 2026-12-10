# 02 · RCA cho HEVC trên CI

**Kết luận đã xác minh** — suite mặc định đang yêu cầu một Windows MFT HEVC có thể activate và cấu hình được. Thông báo lỗi được tạo ở cuối `create_decoder_mft` khi không thu được transform qua các lần enumerate/activate. Code gộp nhiều trạng thái, nên log hiện có chưa xác định được runner thiếu codec, thiếu registration khả dụng, bị filter subtype/NV12 hay có candidate bị lỗi activate. [F01](22-risk-register.md#f01) · [F02](22-risk-register.md#f02).

## Đường thực thi

1. Release workflow dùng `windows-latest`, gọi `scripts/release.ps1 -Target x86_64-pc-windows-gnu -PackageOnly`. Script vẫn chạy `cargo test --release --workspace --lib` trước build và ném lỗi khi mã trả về khác 0. Không có bước bố trí HEVC. [Workflow](../../../.github/workflows/release.yml#L111) · [script](../../../scripts/release.ps1#L99).
2. Test `initializes_real_windows_media_foundation_hevc_mft` có `cfg(all(test, target_os = "windows"))`, gọi `new_codec(Hevc, 1179, 2556)` rồi `expect`, kiểm tra kích thước và flush. Không bơm bitstream, không phân loại mức tăng tốc. Cả tag v0.2.0 và working tree có cùng điều kiện test, khác số dòng. [Test](../../../crates/idock-video/src/wmf.rs#L645).
3. `new_codec` gọi `CoInitializeEx(MTA)`, rồi `MFStartup`. Với lỗi được cung cấp, control flow đã đi qua `MFStartup` thành công và vào tìm transform. Code chỉ lưu `hr.is_ok()` từ COM, bỏ HRESULT lỗi. `MFTEnumEx` dùng input HEVC, output NV12, lần đầu sync/local/sort-filter, lần sau thêm hardware và async. Code bỏ qua HRESULT của enumerate/activate và thử candidate tiếp theo. Chỉ H.264 có nhánh CLSID sau enumeration. [WMF](../../../crates/idock-video/src/wmf.rs#L49) · [Microsoft MFTEnumEx](https://learn.microsoft.com/en-us/windows/win32/api/mfapi/nf-mfapi-mftenumex).
4. Một transform đã activate cũng chưa chứng minh decode được. `configure_types`, chuyển định dạng, nhận frame, async event pump và D3D device manager là vấn đề sau bước trên. Chúng cần lỗi có stage riêng và test fixture. Code dùng `ProcessInput/ProcessOutput` đồng bộ dù có unlock async; không có D3D manager. [Async MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/asynchronous-mfts) · [D3D11 decode](https://learn.microsoft.com/en-us/windows/win32/medfound/supporting-direct3d-11-video-decoding-in-media-foundation).

## Bằng chứng môi trường

| Mệnh đề | Trạng thái | Bằng chứng và giới hạn |
|---|---|---|
| Run dispatch gần nhất thất bại tại Build, Test, Package. | VERIFIED | Public job `149103441698` của run `48532499722`. Prepare PASS, Publish SKIP. Dispatch head `f31d63f` khác release ref checkout. [Job](https://github.com/phohoccode/iDock/actions/runs/48532499722/job/149103441698). |
| Lỗi test HEVC và exit 101 trong sự cố. | VERIFIED với nguồn người dùng | Nội dung được cung cấp khớp control flow từ tag. API tải full log trả 403. Thiếu dòng Set up job, runner image version, HRESULT và danh sách transform của run. |
| Máy audit có Microsoft HEVC Video Extension. | VERIFIED | Appx trong user hiện tại báo `2.5.48.0`. Máy Windows 11 Home build 26300, GNU x64, có iGPU và dGPU. Kết quả chạy local xem [E04](23-evidence-and-references.md#e04). |
| Runner thiếu extension hoặc codec/registration khác user desktop. | INFERRED | Hosted job sạch dùng image biến động, workflow không provision codec. Store package, OEM decoder, runtime Server, activation context và driver có thể khác. Image README hiện hành không chứng minh trạng thái image hồi đó. |
| Output filter NV12 hoặc activation failure che một HEVC transform đã đăng ký. | HYPOTHESIS | Các nhánh bị gộp chứng minh khả năng này. Cần ghi HRESULT từng bước và đối chiếu enumeration với/không output filter, không thay đổi máy khi probe. |

GitHub hiện liệt kê `windows-latest` trong dòng Windows Server 2025 x64. Đây là họ image cho job hiện hành. Edition, image revision và các features của run bị lỗi vẫn cần dòng `Set up job`. Windows Server image có toolchain và khả năng media khác desktop, không có cam kết về Store Extension, registration theo user, GPU video engine hay hardware MFT. Sự hiện diện của nền tảng MF tại `MFStartup` không bảo đảm bộ codec HEVC. [GitHub runner image mapping](https://github.com/actions/runner-images) · [Microsoft HEVC MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/h-265---hevc-video-decoder).

## Trả lời bảy câu hỏi

1. Máy phát triển có setup khác (Appx HEVC thấy được). CI chỉ chứng minh không tạo được candidate bằng đường hiện tại. Khác biệt chính xác phải đo cùng binary kiến trúc, account và runner image.
2. Lỗi **thiết kế test** là xác định được: Windows được dùng như điều kiện thay thế cho capability. **Implementation** có lỗi phân loại, kiểm tra và fallback. **Nguyên nhân môi trường cụ thể** còn mở.
3. Có. Windows sạch/N, user khác, môi trường offline, GPU/driver khác và codec không đăng ký có thể lặp lại. Khi DLL WMF vắng, PE quan sát còn có thể lỗi trước `main`. [F03](22-risk-register.md#f03).
4. CoreDevice USB/Wi-Fi và `probe-stream` dùng cùng HEVC decoder. AirPlay dùng HEVC nếu nhận HvcC và H.264 nếu AvcC. WDA MJPEG và mock không cần decoder HEVC nhưng vẫn dùng chung executable có import WMF hiện tại.
5. Có thể preflight MF startup → enumerate → activate → set types → fixture NV12. Sau khi codec/profile thật xuất hiện, cần xác minh lại với stream thật. Package inventory chỉ là tín hiệu giải thích.
6. H.264 test cũng áp đặt runtime thật. Appx Apple không chứng minh driver/Trust, GPU enumerate khác đường render, MinGW/compiler/ISCC và network DDI là các trường hợp cùng loại. [Inventory](03-dependency-inventory.md).
7. Trước mắt tách suite portable khỏi lane native, giữ lỗi thật trong lane được yêu cầu capability và tái hiện runner. Tiếp theo dùng probe chung, cô lập WMF khỏi startup, xử lý decoder/tunnel riêng và hiển thị lựa chọn tương thích đủ phụ thuộc. [ADR](17-architecture-decisions.md) · [T01](20-implementation-task-specs.md#t01).

## Chốt RCA thực nghiệm sau audit

Lưu ref và runner ImageOS/ImageVersion từ log Setup, OS edition/build, kiến trúc process, kết quả load/startup, Appx per-user nếu truy vấn được, HRESULT từng lượt enum, count, loại candidate, activation/media-type stage, frame fixture. Chạy cùng detector ở hosted, máy sạch không HEVC và máy HEVC đã cấu hình. Chỉ gắn nhãn Missing khi probe thành công và chứng minh không có đường decoder phù hợp. Kết quả không tái hiện được hoặc bị policy coi là Unknown. Không cài codec để biến suite mặc định thành PASS.
