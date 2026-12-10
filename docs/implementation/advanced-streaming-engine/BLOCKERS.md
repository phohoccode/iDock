# Advanced Streaming Engine — Active Blockers

| Blocker ID | Category | Affected Tasks / PoCs | Description | Mitigation / Status |
|---|---|---|---|---|
| BLK-01 | Optical Hardware Lab | T01 (optical), T09 (P07), T15 | No high-speed camera / photodiode / ETW optical capture rig on dev host to measure true glass-to-glass capture-to-display and input-to-photon latency. | Measure and report exact internal host stage spans (`HostMonotonic`) and mark optical metrics `NOT TESTED` / `UNAVAILABLE`. |
| BLK-02 | WDA Runner Environment | T07 (live knobs), T08 (source actions), P04 | Physical iPhone has `installed_wda_bundles: []`; live WDA settings negotiation cannot be verified on device. | Implement read-only capability matrix (`T07`) and deterministic host-only adaptive controller (`T08`) with explicit `ReceiverSideOnly` label. |
| BLK-03 | Native High-FPS Proof | T09, P06, P07 | Sustained >60 unique source FPS from CoreDevice/AirPlay and high-Hz display unique presentation are unproven (`INCONCLUSIVE`). | Keep 90/120 FPS profile hidden/disabled; never duplicate frames to claim high FPS. |
| BLK-04 | D3D11/DXVA Interop PoC | T06, P03, A04 | WMF async MFT + D3D11 shared handle interop with `wgpu` requires dedicated adapter/fence/color PoC. | Deferred behind feature flag; preserve stable dynamic WMF NV12 CPU upload baseline. |
| BLK-05 | Legal / Distribution HOLDs | T10–T12, T15, S21 | Inherited Production Readiness HOLDs for `shairplay` (LGPL), FairPlay provenance, and DDI redistribution remain active. | Keep AirPlay audio deferred (`SilentAudioHandler`) and fail-closed compliance gates intact. |
| BLK-06 | Clean Windows Lab | T15 | Clean Windows N / fresh VM testing requires external clean environment. | Local dev host cannot substitute for clean Windows verification; mark clean-Windows gates `NOT TESTED`. |
