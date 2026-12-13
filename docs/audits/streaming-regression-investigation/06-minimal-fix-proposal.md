# Cổng đề xuất bản sửa tối thiểu

**Trạng thái (2026-12-13): ĐÃ XÁC MINH NGUYÊN NHÂN GỐC, PHÊ DUYỆT VÀ NGHIỆM THU.**

## Bằng chứng vượt cổng (2026-12-13)

1. **Video stall Wi-Fi (Infinite-GOP / `HevcRecoveryGate` livelock):** Phiên `wifi-diag120-static-20261213-133043` ghi nhận suốt 120 giây (`4,845` frame) iOS chỉ phát `iraps = 2` ở giây đầu rồi 0 keyframe định kỳ khi `rtp_loop.rs` tiếp tục gửi `build_frame_ack`. Khi `HevcRecoveryGate` vào `awaiting_keyframe = true` sau forward gap mà gói `FIR` đơn lẻ bị mất hoặc IDR lỗi, `rtp_loop.rs` không biết decoder đang kẹt, vẫn ACK P-frame và `need_refresh` luôn `false` → treo video vô hạn.
2. **Audio underrun/overrun (iOS 50–100.4 ms burst):** Phiên `usb-diag-nodelay105-static-20261213-130156` chứng minh ngay cả trên USB có `TCP_NODELAY`, trong lúc `video_udp` chảy đều (`19–249` gói, `video_gap_ms = 0.5–6.8 ms`), `audio_udp` bị iOS `AVConference` gom xả theo cụm `50–100.4 ms` (`enqueue_delay = 0.0–0.1 ms`, `seq_gaps = 0`). Đệm `HighQuality` cũ (`42 ms` USB / `60 ms` Wi-Fi) nhỏ hơn cụm burst này.

## Bản sửa tối thiểu đã phê duyệt & triển khai

- `crates/idock-ios/src/coredevice_stream/{rtp_session,rtp_loop}.rs` + `crates/idock-video/src/coredevice.rs` + `crates/idock-cli/src/{cmd_probe.rs,hotswap/supervisor.rs}`: chia sẻ `Arc<AtomicBool> awaiting_keyframe` giữa `HevcRecoveryGate` và `rtp_loop.rs` để tạm dừng `build_frame_ack` trên P-frame bị vứt bỏ và gửi lại `FIR` mỗi `500 ms` cho tới khi WMF giải mã IDR sạch; đồng thời cho phép gói đảo thứ tự nhẹ `1..=16` đi vào `HevcDepacketizer`.
- `crates/idock-video/src/coredevice_audio/mod.rs`: nâng đệm `HighQuality` USB lên `110/280 ms` và Wi-Fi lên `130/360 ms` (giữ nguyên `LowLatency` `25/35 ms`, `Balanced` `32/45 ms`, `PresentNow` và `libavcodec-static`).
- `crates/idock-cli/src/cmd_probe.rs`: đồng bộ điểm neo video `probe-stream` sang post-decode khớp `PhoneWindow`.
- **Kiểm chứng:** `30/30` `idock-video` static unit tests, `15/15` `idock-ios`, Native WMF strict H.264/HEVC, Native WASAPI static, PE import contract (`31` DLL / `0` `mfplat.dll`), **USB Mode 9 Soak 5 phút (`0/0/0/0/0`)** và **Wi-Fi Mode 5 Soak 5 phút (`0/0/0/0/0`)**. Xem chi tiết tại [mục 18 báo cáo Production](../coredevice-high-bitrate-modes/03-production-parity-benchmark-report.md#18-cập-nhật-chẩn-đoán-gốc--nghiệm-thu-sau-tối-ưu-2026-12-13).
- **Phương án rollback:** `git checkout -- crates/idock-ios/src/coredevice_stream/rtp_session.rs crates/idock-ios/src/coredevice_stream/rtp_loop.rs crates/idock-video/src/coredevice.rs crates/idock-video/src/coredevice_audio/mod.rs crates/idock-cli/src/cmd_probe.rs crates/idock-cli/src/hotswap/supervisor.rs`.
