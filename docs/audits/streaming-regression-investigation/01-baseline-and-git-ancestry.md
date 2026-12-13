# Baseline và lịch sử Git

Kiểm tra local và origin cho thấy `v0.4.1` là lightweight tag tại `1e160aaac28563fba5cf27fe42011f39f30db4fe`. GitHub release và manifest phát hành xác nhận cùng commit. `git merge-base main exp/coredevice-hq-modes` cũng trả về commit này. [Phát hành v0.4.1](https://github.com/phohoccode/iDock/releases/tag/v0.4.1)

```text
1e160aa (v0.4.1)
  ├─ 66449a8 (exp/native-90fps-telemetry)
  │   └─ 5ba14f4 (High-Fidelity)
  │       └─ 318e88e (exp/coredevice-hq-modes)
  └─ ... ─ 2eb210c (main)
```

| Mốc | Commit | Vai trò và artifact |
| --- | --- | --- |
| A, Stable chính thức | `1e160aaac28563fba5cf27fe42011f39f30db4fe` | Release GNU x64 tải từ GitHub. Manifest xác nhận feature `experimental-libavcodec-static`. |
| B, Native 90 FPS | `66449a8d60cf2b4e09e50a514948833143fea2df` | Tip của nhánh Native 90 FPS, parent trực tiếp của C. |
| C, High-Fidelity | `5ba14f4a7f1064e1e79f7305b2e88fb7f7153079` | Parent trực tiếp của D. |
| D, Frame Pacing và A/V | `318e88ec83b99aadc46c2f60cdb50ab12cf22f26` | Đối chứng Release External sẵn có có hash `c0f237e11c3bb2449b5989089a9e6688c786e60badbaed6ea1c9449bddde8670`. Bằng chứng nguồn dựa trên bàn giao và metadata lúc đo. |
| E, Current Production | Cùng HEAD với D theo bàn giao và metadata | Release GNU x64 `idock-prod-embedded.exe`, backend static được xác minh qua PE, dấu vết AAC và runtime. E thiếu manifest build riêng đối chiếu trực tiếp với SHA nguồn. |

D ↔ E được phân loại là **so sánh cấu hình build** theo provenance hiện có. A ↔ E cùng backend tĩnh trong phép đối chứng này. A được đóng gói trên CI và E là build local đã có nên điều kiện build không hoàn toàn được tái tạo.

| Artifact được xác minh | SHA-256 |
| --- | --- |
| A, 23.828.480 byte | `ef2771049c0ba9ff3c262735f5632c6a372cf40676722dd7d0fd39a51be209c9` |
| E, 24.062.464 byte | `50c86d5a2b413b859ea7699730430b63bc65df51f1a0b56b5e3f44c205c6a61d` |

Manifest A ghi GNU `x86_64-pc-windows-gnu`, Rust 1.100.1 và `signed=false`. SHA-256 của executable khớp cả API release và manifest đã kiểm tra hash. Lưu manifest, metadata và executable trong `target/regression-benchmarks/stable-v041-official/`. Hai binary được dùng trực tiếp. Worktree riêng chỉ cần khi phải build mốc B/C/D chưa có artifact hợp lệ. [Manifest chính thức](https://github.com/phohoccode/iDock/releases/download/v0.4.1/artifact-manifest.json)

## Bằng chứng được tái sử dụng

- [Modes 2/7/9](../coredevice-high-bitrate-modes/01-modes-2-7-9-benchmark-report.md) ghi USB Mode 9 đạt 30.668 kbps so với 4.453 kbps của Mode 5 trong phiên 8 giây. Wi-Fi Mode 5 cũng có một cửa sổ ngắn sạch. Các phiên ngắn không đại diện cho ổn định 300 giây.
- [Pacing và A/V](../coredevice-high-bitrate-modes/02-frame-pacing-av-sync-optimization-report.md) ghi lợi ích GUI và cả underrun trên hai phiên USB 300 giây trước đó dùng External FFmpeg.
- [Production Parity](../coredevice-high-bitrate-modes/03-production-parity-benchmark-report.md) và [SOP](../../perf/production-benchmark-sop.md) mô tả các fixture, profile và giới hạn headless. A/B/C cũ là phép so sánh Debug/Release/backend, ký hiệu khác ma trận A–E của điều tra này.
- `target/production-benchmarks/wifi300-repro-network-20261212-212405/` cung cấp toàn bộ checkpoint, timestamp RTP, cửa sổ tăng counter và dữ liệu mạng cho lần E trước đó. Kết quả đó là bằng chứng lịch sử; cặp A/E dùng hai lần đo mới.
