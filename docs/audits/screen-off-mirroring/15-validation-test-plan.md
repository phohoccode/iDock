# 15 · Validation test plan

Tất cả các case V là design/test plan. Không có kết quả PASS của tính năng trong audit. Dùng [PoC](11-proof-of-concept-plan.md) cho hardware proof, [compatibility](12-compatibility-matrix.md) cho tuple, [release gate production](../production-readiness/18-production-release-gates.md) cho package. Các metric thresholds cần kết quả A/A và SLO owner duyệt, không tự lấy macro/timeout hiện tại làm SLA. 

| ID | Phạm vi và môi trường | Test và acceptance | Trạng thái |
|---|---|---|---|
| V01 | Pure state unit, no device | Chạy matrix Unknown/Unsupported/Ready và write rejected, stale revision, wrong peer, auth lost, cancelled, ack-only, readback race. Chỉ transition OffActive khi đủ evidence. No store path ngoài temp. | NOT TESTED |
| V02 | CLI/GUI smoke mock | Không flag giữ ordinary mirror. Unsupported explicit request không mutate, `mirror` alias unchanged, no display-off action exposed in AirPlay/WDA. Late event không đổi UI mới. Redacted report projection. | NOT TESTED |
| V03 | Native codec + capture fake, Windows headless | Fixture HEVC actual decode if host supports it; inject cached frame, RTCP-only, duplicated content and delayed IDR. Ảnh cũ không đủ enable. Distinguish no codec/failed decoder/GPU from panel. | NOT TESTED cho đề tài |
| V04 | iPhone 14 Pro đã đủ P1/P2 | Panel logical state vs optical alongside scene counter, tap/swipe/scroll/type; record frame/video/HID separately. Compare product small latency. No spontaneous wake at measured resolution. | BLOCKED |
| V05 | Recovery physical + fake time | Restore, closed Hub/win, app crash/link loss/host sleep, restart phone and manual wake. Verify targeted generation and deadline. Unconfirmed reported as unconfirmed. | BLOCKED device, NOT TESTED synthetic |
| V06 | Two phone + routing lab | Explicit pair, USB/Wi-Fi switch, different first USB peer, simultaneous restore and local wake. Verify no input/power to second device, no carry uncertain lease. | BLOCKED Off-mode |
| V07 | Privacy and auth regression | Lock, control denied, permission revoked, native/LAN fallback UI, stale cached readiness, Device restarted. No touch/password replay; redact known synthetic private fields and content from all logs. | NOT TESTED |
| V08 | Model matrix/soak on measured profile | P8 30/60 min trial, cold/warm scenario, align baseline, verify frame pacing, native input and power readings. No untested model interpolation. | BLOCKED |
| V09 | Non-regression plain mirroring | Same exact Windows build candidate, normal USB/Wi-Fi, WDA and AirPlay as supported, resize/orientation/tap/screenshot and close. Profile no HEVC no-GPU/VM only basic paths. Default feature no new request traffic. | NOT TESTED |
| V10 | User guidance D/E | Text labels separate manual Settings workflow, no promise panel off, no auto changes. Reopening Settings restores manually, report unknown correctly. | NOT TESTED UX |

## Acceptance evidence hierarchy

1. Reproducible source/feature versions and provider permission evidence. 
2. Hardware result on exact release profile with panel readback **and** independently corroborated optical darkness, synthetic app progress and native input effect, elapsed wake comparison and restore behavior. Existing video output/test fixtures are prerequisites only.
3. Missing support → optional feature remains unavailable. Unknown → require recheck. Present-but-broken → fail lab; no ship masked by retry. Critical tests never count blocked as pass. No capability claim on all iPhones based on name/model alone.
4. Close V01/V02/V07/V09 for host regressions, device V04–V06/V08 for each advertised provider and transport. Review UI text separate score. Gate restore on all failure modes and keep iOS auth and local wake intact. QA reports hashes and the measured scope, no personal recording. [Roadmap](13-implementation-roadmap.md).
