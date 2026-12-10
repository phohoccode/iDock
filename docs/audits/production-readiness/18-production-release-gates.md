# 18 · Production release gates

| Gate | Lớp | Điều kiện | Evidence cần lưu | Chặn khi |
|---|---|---|---|---|
| G01 | Mandatory | Locked GNU build reproducible inputs, type/static/fmt policy, portable unit+integration | toolchain/image manifest, source SHA, test reports, curated lock diff | syntax/type failures, unexpected artifacts/lock drift, no real tests |
| G02 | Mandatory | Clean startup without programming tools và capability graceful degradation | standard user VM, exact EXE/ZIP/setup, PE import diff, no MF/no HEVC smoke theo claim | loader crash, silent exit, missing mandatory dependency |
| G03 | Hardware-specific | H.264 + HEVC real decode capability fixtures trên claimed profiles | strict reports init/first frame/pixels, iGPU/dGPU as applicable | native missing or failing where required, unknown/skip in strict |
| G04 | Hardware-specific | Claimed CoreDevice USB/Wi-Fi/setup/HotSwap/HID/WDA/AirPlay verified | sanitized real-device evidence with exact versions, policy and frame/input receipts | no iPhone proving core path, wrong peer, infinite retries, unsupported claims |
| G05 | Mandatory | advisory and unsafe/supply-chain triage, no leak | SBOM, source review, pinned actions, remediation or scoped documented exception where allowed | severe reachable issue, uncontrolled secret/log, unverifiable dependencies |
| G06 | Mandatory and Manual | component distribution rights, AirPlay/DDI/FairPlay/FFmpeg if present | reviewer/owner decision, notices, source/relink/permissions, distribution scope | rights or obligations unresolved, no waiver via claim adjustment alone if binary still includes code |
| G07 | Mandatory | Per-user signed installer/portable exact inputs, upgrade/uninstall clean, PATH ownership | T13 W01/W03/W04/W09/W11 lifecycle, SHA/publisher/timestamp/registry | privilege surprise, mismatched installer/wrong architecture, unsigned production artifact |
| G08 | Mandatory | Tag/release metadata/version checks, checksums and release notes | final artifact manifest checked, input SHA protected, version consistency, supported compatibility and limitations | mutation before gate, incomplete set, checksum mismatch |
| G09 | Conditional/hardware | Product baseline performance, approved regression budget when changing pipeline | p50/p95/p99 reproducible lab and visual comparison | unapproved material input/render performance or quality regression |
| G10 | Manual | Owner scope, sign/publish approval, required lab evidence and known limits | explicit approval in protected environment, reviewer and time, evidence links | missing evidence/decision, can't substitute local dev results |

Acceptable limits subject to scope and evidence: no audio playback, limited CoreDevice keyboard/clipboard, supported Windows subset and WDA setup friction, only AirPlay view-only when promoted. Lack of MF must not break features claimed on OS without MF. Unknown on optional host capability may be shown as such but does not fulfill required release evidence. RC can be staged privately under policy, latest public production release only after gates. Safety-critical user/device mixups and licensing cannot be resolved by hiding checks.

**Audit verdict: chưa đủ điều kiện production.** Current known blockers F01/F03/F21/F25, prerequisites F18–F24/F28/F30. Local debug PASS and historical release failure are observed. Strict fixtures, hardware physical, N startup, clean installer, provenance/licensing and release workflow under protected approval chưa xác minh. [Final report](25-final-audit-report.md).
