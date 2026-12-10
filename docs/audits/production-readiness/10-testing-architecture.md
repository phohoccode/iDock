# 10 · Kiểm thử theo capability

## Hiện trạng

Các test lib trong workspace: usbmuxd encode/header và IPv4 sockaddr, diagnostics redaction, input viewport mapping, JPEG multipart boundaries, AirPlay AVCC/key/mDNS metadata, layout portrait/landscape, hai test init MFT theo Windows cfg. Working tree thêm crop NV12 test. Screenshot generation trong `idock-window/src/screenshot_gen.rs` được ignore, chạy sẽ ghi vào ảnh README, cần đổi output root nếu lab chạy ở tương lai. Không có verify native decode bằng bitstream, GPU device-lost, physical iPhone/codec matrix hay install/upgrade test trong CI. Debug local 14 PASS, 1 ignore. Release local và giới hạn xem [E04](23-evidence-and-references.md#e04).

| Loại | Prerequisite | Hosted | Local/lab | Evidence |
|---|---|---|---|---|
| Unit deterministic | Locked toolchain và fixtures nhỏ | Bắt buộc | Có | pure decode/layout/config/parsers/state/redaction |
| Integration | Synthetic mux/WDA/clock/mock registry, true tempfile | Bắt buộc | Có | no binding to user devices, test loopback, validate backpressure/cleanup |
| Platform headless | Windows stable, process/module checks | Bắt buộc theo target | Clean VM | no GPU/HEVC assumption, verify loader/CLI/artifact and negative capability |
| Native codecs | WMF + exact profile/decoder, licensed synthetic AVC/HEVC files | Awareness, runner thiếu thì báo skip có lý do | Strict H.264 và HEVC on trusted desktop lab | stage enum/init/decode NV12; first timestamp & color/crop |
| GPU render & regressions | Desktop session surface, driver, iGPU/dGPU | Không dùng làm certification. Offscreen tùy runner | Có, thật và WARP/VM separate | submit/present smoke, screenshot compare tolerance, sleep/wake |
| Hardware Device | Device test dedicated, trusted data cable, same LAN, setup known | Không | Self-host/physical hoặc manual witnessed | pair, mount DDI, touch path, hot swap, no wrong device |
| Setup | Signed bundle, standard user clean snapshot | Artifact structural only, smoke nếu interactive desktop thực có | Clean Hyper-V/Sandbox/physical according to features | Installer code, install log, signatures, PATH/user data, lifecycle |
| Performance | Fixed hardware/power/drivers/build and fixtures, telemetry | Noisy, only broad smoke | Dedicated perf lab | p50/p95/p99, repeat, semantics defined |

## Contract MFT test

- Tách tests hardware/OS integration khỏi default `--workspace --lib`. Selector tên lane/code rõ ràng, test cargo harness chỉ gọi evidence harness. Skip có record trên report machine-readable, không dùng return Ok để đếm PASS. Home lab strict per required keys, step bắt buộc assert run count, expected GPU/accel và verified fixture.
- Probe phase `Unsupported` nếu target sai có evidence, `Absent` nếu enum thành công và candidates không phù hợp, `Inconclusive` nếu error/timeout/unknown. Nếu known absent ở lane advisory thì SKIP reason và coverage status. Nếu capability required thì FAIL absence/Unknown, nếu available nhưng activate/configure/decode sai thì FAIL ở mọi lane. Ambiguous probe failure trên hosted được report INCONCLUSIVE, không ghi đạt feature và không được thay strict gate. Điều kiện script xem [T01](20-implementation-task-specs.md#t01).
- Cùng selector/configuration với production, tách assert init và decode. Fixture tạo từ đồ họa/tín hiệu tự sản xuất, tối thiểu một GOP/IDR và discontinuity, expected width/height/stride/checksum hoặc normalized range tolerances, không lấy stream cá nhân. Kiểm typed HRESULT, COM lifetime MTA, async worker, repeated init/drop, queue saturation, cancellation and no-frame wait. Dùng synthetic providers để buộc absence và activate fail ở hosted. Test CI absence không cần uninstall codec.
- Mỗi test native ghi `schema, source_sha, artifact_hash, target, image_version, codec, policy, stage, candidate_count, acceleration_evidence, outcome, reason_code`. Không upload pairing/key/host name. Log strict failing fixture cho triage, OS and driver metadata theo allowlist. Self-hosted không chạy PR untrusted. [Validation cases](21-validation-test-plan.md).
