# CI toolchain recovery

Baseline cf942bc71e67cdfe68e0534e487deb4c12e00585 trên main, working tree sạch trước khi sửa. Đối chiếu T02/ADR-10 về GNU release, ADR-05 về native lanes và ADR-06 về manual publication. [Production decisions](IMPLEMENTATION_DECISIONS.md).

## Nguyên nhân

[GitHub run 48576971366](https://github.com/phohoccode/iDock/actions/runs/48576971366) báo thành công ở bước cài GNU và preflight cũ, rồi dừng tại fmt vì thiếu `cargo-fmt.exe` trên `1.100.1-x86_64-pc-windows-msvc`. Workflow đã yêu cầu GNU, rustfmt và Clippy đúng trên toolchain được cài. Action pin gọi `rustup default`, còn Rustup ưu tiên file override trong repo hơn default toolchain. `channel = "1.100.1"` để Rustup dùng default host triple của runner (MSVC). Profile minimal trong file không khai báo rustfmt/Clippy cho host được chọn. `targets = ["x86_64-pc-windows-gnu"]` cài std cho compilation target, không quyết định host của Cargo, rustfmt hoặc Clippy. Máy local có default host GNU nên không gặp sai lệch host. Preflight cũ in phiên bản và kiểm tra tên tool nhưng không assert host/target/components. [Action pin](https://github.com/dtolnay/rust-toolchain/blob/d915a31d3cb64096b97269d1c7dd6373c82e7d31/action.yml#L74-L113) · [Rustup override order](https://rust-lang.github.io/rustup/overrides.html) · [Rustup profiles](https://rust-lang.github.io/rustup/concepts/profiles.html).

## Hợp đồng trước và sau

| Thành phần | Trước | Sau |
|---|---|---|
| Rust host/version | Action cài 1.100.1 GNU, file pin 1.100.1 theo default host của mỗi máy | File và action cùng pin 1.100.1-x86_64-pc-windows-gnu, preflight kiểm tra Rustup, rustc và Cargo |
| Target và std | Workflow đã truyền --target x86_64-pc-windows-gnu; không có .cargo/config.toml trong repository | Vẫn truyền GNU target và xác thực target đã cài trên active toolchain |
| rustfmt / Clippy | Action cài vào GNU; file minimal không khai báo | File và action yêu cầu cả hai; preflight kiểm tra components và chạy version commands qua Cargo |
| MinGW | gcc, windres, objdump từ PATH của máy/runner | Runner tải MinGW-Builds 15.2.0 x64 win32/SEH/MSVCRT, so SHA-256 trước khi giải nén. PATH và linker/IDOCK_WINDRES trỏ bản vừa provision. Local có thể dùng MinGW x64 sẵn có qua PATH |
| Inno Setup | Release tìm ISCC trên PATH hoặc Program Files | Release build job cài Inno Setup 6.7.4 theo asset SHA-256 và kiểm tra ISCC trước lint/build |
| Cargo.toml | Workspace rust-version 1.94, ngưỡng tương thích khai báo | Vẫn là 1.94; compiler vận hành pin 1.100.1. Không có dependency/lockfile edit |

GNU host + GNU target là hợp đồng phát hành đã chọn theo ADR-10. Nhánh resource compiler MSVC dùng rc.exe trong build.rs vẫn là khả năng build riêng, cần Windows SDK/MSVC linker và test lane độc lập nếu phát hành cho target đó. Rust GNU target vẫn cần toolchain native để build PE và một số crate C. [Source build.rs](../../../crates/idock-cli/build.rs).

## Thay đổi

- [rust-toolchain.toml](../../../rust-toolchain.toml) pin host và components. [CI](../../../.github/workflows/ci.yml) và [release](../../../.github/workflows/release.yml) giữ các action pin theo commit SHA, provision tool native riêng và đổi cache key khi cấu hình compiler thay đổi.
- [Bootstrap Windows](../../../scripts/install-ci-windows-tools.ps1) dùng curl và kiểm SHA-256 của từng bản tải. Runner windows-2022 đã báo `LZMA codec is unsupported` khi tar.exe giải nén gói MinGW. Bootstrap tải 7-Zip 26.06 standalone theo checksum và chỉ ghi GitHub environment files sau khi giải nén và kiểm tra các executable MinGW thành công. [Run lỗi](https://github.com/phohoccode/iDock/actions/runs/48583302513) · [7-Zip 26.06](https://github.com/ip7z/7zip/releases/tag/26.06) · [MinGW release](https://github.com/niXman/mingw-builds-binaries/releases/tag/15.2.0-rt_v13-rev0) · [Inno Setup 6.7.4](https://github.com/jrsoftware/issrc/releases/tag/is-6_7_4).
- [Preflight](../../../scripts/verify-build-env.ps1) xuất đủ Rustup/rustc/Cargo/rustfmt/Clippy diagnostics, kiểm tra compiler target của GCC, binutils và lockfile resolution theo target. PE validation từ chối sai kiến trúc hoặc import table không đọc được, đồng thời giữ kiểm tra version, hash và DLL cấm.
- Publish job trên runner riêng chỉ kiểm chứng artifact. Job provision binutils theo cùng checksum rồi gọi [artifact validator](../../../scripts/validate-release-artifacts.ps1) với PE-only preflight. Việc kiểm tra PE, checksum, ZIP, manifest và compliance không yêu cầu Rust hoặc cache của job build.
- Áp dụng rustfmt 1.11.0 cho 33 file Rust. CI và [script đóng gói](../../../scripts/release.ps1) chạy thêm CLI binary tests vì `--workspace --lib` không bao phủ chúng. Nếu người dùng chủ động chọn SkipBuild, script dùng target_directory do Cargo trả về để tìm binary, kể cả khi CARGO_TARGET_DIR nằm ngoài repo. Workflow release vẫn build và lấy executable từ Cargo JSON.
- Sửa điều kiện remote tag check trong publish job. Git trả 0 nếu có tag, 2 nếu không có ref khớp khi dùng --exit-code. Mã khác chặn phát hành do không thể xác minh. Guard cũ dựa vào `$?` của cả pipeline, có thể báo tag collision khi pipeline thành công dù không tìm thấy tag. Đã kiểm tra hai mã trả về bằng lookup read-only. Publish vẫn thủ công và qua environment approval. [git ls-remote](https://git-scm.com/docs/git-ls-remote).

## Kiểm chứng và giới hạn

- PASS local cho preflight, Cargo metadata --locked theo GNU, fmt --check và Clippy --all-targets. Active 1.100.1 GNU, Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100. Negative check ép stable bằng override cấp process bị từ chối, dù bản stable đang có cùng số compiler.
- PASS khi tải và giải nén MinGW pin vào thư mục tạm, chạy preflight với GCC 15.2.0 và binutils 2.45. Đã provision Inno Setup pin vào thư mục tạm riêng và preflight tìm thấy ISCC bằng PATH. Hai workflow parse YAML thành công, SHA của các action không đổi. PowerShell parser chấp nhận bốn script đã sửa/thêm.
- Debug GNU build với MinGW 15.2.0 qua PE x64, version 0.2.0/0.2.0.0 và import contract. Smoke `idock --version` trả `idock 0.2.0`. Native advisory và strict đều pass hai fixture 64×64, H.264 xuất 2 frame và HEVC xuất 1 frame. Lượt đầu trong target dùng chung gặp lỗi file kết quả build biến mất; lượt chạy lại dùng CARGO_TARGET_DIR riêng ngoài repo và cho kết quả trên.
- Portable lanes ghi 26 unit tests thư viện, 4 CLI tests và 2 media harness tests PASS. Screenshot test vẫn ignored. Hai fixture native được gọi riêng qua harness strict/advisory.
- Release GNU build với MinGW pin đã pass. Lượt đóng gói local build EXE và portable ZIP, kiểm chứng PE x64/version/import (không direct import mfplat.dll và không DLL phát triển bị cấm), SHA-256 và sáu mục bắt buộc trong ZIP. Lượt thứ hai dùng SkipBuild với CARGO_TARGET_DIR riêng, tái sử dụng đúng Release EXE vừa build và gọi ISCC 6.7.4 thành công với RequireInstaller. Validator xác minh cả ba artifact EXE, ZIP và Setup cùng tính nhất quán hash. Candidate local unsigned, installer iDock chỉ được biên dịch.
- Chạy lại artifact validator với PATH chỉ có MinGW và thư mục hệ thống để mô phỏng job publish, cả ba artifact vẫn PASS. Gỡ bản Inno Setup tạm đã provision cho kiểm thử. Các gói và log xác minh nằm trong thư mục tạm của máy kiểm thử.
- Clippy exit 0 với warning hiện có, gồm type complexity, missing safety docs và manifest unused dependencies. Lint policy và mức warning hiện tại được giữ.
- Run 48583302513 trên GitHub của bản sửa toolchain ban đầu (08717dc) đã vượt qua cài Rust nhưng dừng ở bước giải nén MinGW. Bản cập nhật 7-Zip cần run mới để xác nhận toàn tuyến. Việc kiểm thử này không tạo tag hoặc phát hành.
- Trên runner cần xác nhận lại tải các asset đã pin, tool selection khi cache restore, và advisory MFT với bộ codec của image windows-2022. Kết quả máy local không xác nhận các bước đó hoặc việc cài đặt trên Windows sạch.
- Advisory native lane ghi nhận skip/inconclusive nếu capability thiếu/không xác định. MFT đã có nhưng init/decode hỏng vẫn fail. Strict lab yêu cầu đủ decoder và fixture pass. Chạy compliance với EnforceReleaseGate đã tạo SBOM và chặn đúng ba HOLD hiện có cho shairplay, FairPlay và DDI. [Release gates](../../audits/production-readiness/18-production-release-gates.md).
