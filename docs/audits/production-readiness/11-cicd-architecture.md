# 11 · CI/CD

```mermaid
flowchart LR
  D["Dispatch bump/custom hoặc push tag v*"] --> P["Prepare trên windows-latest"]
  P --> R["Commit version, push main và tag"]
  R --> B["Checkout tag / stable GNU + cache + ISCC"]
  B --> T["release.ps1 test lib"]
  T --> X["Build / stage / package / SHA / notes"]
  X --> Pub["GitHub Release"]
  T --> Fail["Exit 101 nếu HEVC test fail"]
```

Current prepare có `contents: write` toàn workflow, không validate concurrency/ref collision/explicit SHA publish, checkout dùng refs mutable. `-Bump none` và custom trùng version có thể trỏ ở tag cũ. Actions tags mutable, `stable` và `windows-latest` trôi. Inno tìm local hoặc choco install unpinned. Native tool exit checks thiếu ở prepare git calls. Tag do default GITHUB_TOKEN push không tự trigger workflow thông thường, nhưng tag push từ token/người dùng khác có thể phát hành. Hai trigger không thay schema gate và intended manual release. Chính xác image run thất bại chưa có log. [F18–F24](22-risk-register.md#f18) · [GitHub runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [GitHub token triggers](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow).

```mermaid
flowchart TD
  PR["PR / main CI, quyền read"] --> Q["Checkout SHA, pin tools/restore, fmt, clippy, unit, fake integration"]
  D["Run workflow: patch/minor/major/custom"] --> V["Reserve version, validate base SHA và collisions"]
  V --> C["Prepare candidate commit trên ref riêng"]
  C --> Q
  Q --> B["Release build locked, PE imports/version, SBOM/advisories"]
  B --> S["Protected sign job: EXE + setup/uninstaller, final hashes"]
  S --> L["Installer smoke máy sạch và artifact validation"]
  B --> H["Strict codec / thiết bị / performance lab"]
  L --> G["Release gates + protected environment approval"]
  H --> G
  G --> P["Verify lại refs, update main/tag theo CAS, publish exact artifact"]
  G --> F["Fail: giữ reports, release ghim trước đó giữ nguyên"]
```

## Workflow đề xuất

1. CI `.github/workflows/ci.yml` read-only cho PR/sources, checkout SHA với persist-credentials false, Rust/MinGW/ISCC pin source + checksum, runner label Windows version đã duyệt. Restore `Cargo.lock` và vetted cache key compiler/target/profile/hash/image tool family. Log image ID, compile GNU và optionally MSVC PoC. fmt --check baseline, clippy, unit và integration. Check test expectation count, native availability report tách.
2. Giữ `release.yml` **chỉ publish do workflow_dispatch** với patch/minor/major/custom và nhánh mặc định đã bảo vệ. `none` nếu giữ cần mô tả dry-run hoặc resume cùng exact candidate, không ngầm lấy tag cũ. Lọc SemVer numeric hợp lệ cho PE, không dẫn shell trực tiếp từ expression. Concurrency group cho mọi release, cancel-in-progress false, kiểm collision cả tag/ref và existing release. Fetch/pin base SHA và previous release ancestor, kiểm lại base/ref khi publish.
3. Sinh candidate commit ở local hoặc protected staging ref phù hợp policy. Output manifest nguồn chính xác, include version/changelog/lock, không cập nhật main/public tag trước gate. Build bin **một lần** từ candidate, verify import, DLL/resource manifest, tests, SBOM/license/OSV, version. Bỏ `--skip-tests` cho published artifact. Archive unsigned artifact với hash metadata, protect immutable upload.
4. Signing job trusted environment, signing credentials chỉ có ở đây, OIDC nếu provider hỗ trợ. Ký binary trước đóng gói, verify publisher/OID/time stamp. Ký setup và uninstaller via ISCC. Tạo ZIP/notes/hash từ những byte đã ký. Không tải cache từ untrusted contexts trong signing/publishing jobs.
5. Validate structural setup, clean smoke, required lab/native/performance evidence gắn cùng source/target/hash để người duyệt. Lab snapshot là artifact riêng, không chạy secrets hoặc persistent self-host runner với PR công khai. Không bypass test khi warning.
6. Publish job giới hạn `contents: write` sau approve, read-only các job khác. Resolve ref collisions bằng immutable intent, race to main thì fail và chuẩn bị lại. Dùng update main/tag atomic nếu policy hỗ trợ, nếu không dùng protected release branch/merge gate và xác nhận tag SHA riêng, không force push. Tạo draft, upload đúng set, verify size+hash và public metadata rồi publish. Kiểm rerun idempotent: resume cùng manifest; không ghi đè release public khác bytes. External publish failure giữ draft và candidate, retry verify trước khi tiếp tục. 
7. Rollback dùng release trước đã ký và ghi known issue. Nếu release đã public, không đổi tag/artifact âm thầm. Dùng quy trình withdraw/disclose và version mới. Repro artifact từ audited input, ledger key cho first approval, runner/image, signature & digest. [Release gates](18-production-release-gates.md).

Các thay đổi thuộc `ci.yml`, `release.yml`, script version/changelog transaction và `release.ps1` stage/publish contracts. GitHub rulesets, environment approval, signing provider và lab owner là input của chủ dự án. [T02](20-implementation-task-specs.md#t02) · [T13](20-implementation-task-specs.md#t13).
