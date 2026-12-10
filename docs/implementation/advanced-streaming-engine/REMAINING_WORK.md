# Advanced Streaming Engine — Remaining & Deferred Work

## Deferred / Flag-Off Branches (Next Pass)
1. **T06 — WMF Async MFT & D3D11/DXVA Reduced-Copy Interop (`A04`, `P03`)**:
   - Benchmark CPU NV12 upload overhead vs same-adapter D3D11 shared handle import into `wgpu`.
   - Validate GPU device loss, dynamic resolution change, and BT.709/BT.601 color accuracy.
2. **T09 — Native 90/120 FPS Qualification (`A07`, `P06`, `P07`)**:
   - Capture live CoreDevice RTP unique-frame cadence on ProMotion iPhone under active 120Hz motion workload.
   - Verify unique frame presentation on a 120Hz+ Windows display via optical or ETW present witness before exposing any High Refresh profile.
3. **T10–T12 — Real-Time Audio Streaming & A/V Sync (`A08`–`A11`, `P08`–`P10`)**:
   - Clear inherited `shairplay` / FairPlay distribution HOLDs before enabling production audio.
   - Wire AirPlay PCM callback to lock-free bounded ring buffer + `cpal` WASAPI shared endpoint with device hot-switch and independent failure isolation.
   - Verify shared clock anchors before implementing A/V drift compensation.
4. **T07/T08 Live Source Negotiation (`A06`, `P04`)**:
   - Install pinned WDA runner on test iPhone and verify documented WDA quality/FPS/scale endpoints with ACK + observed JPEG byte/dimension proof.
