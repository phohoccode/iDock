# 17 — Compatibility matrix

Cross-test theo tuple (iPhone model, iOS build, route/backend, WDA version nếu có, Windows edition/build, codec MFT/driver, adapter, monitor mode, endpoint). Giá trị chưa có evidence end-to-end ghi unknown/NOT TESTED, kể cả khi lớp cục bộ có code. Bảng này bao gồm seed cases cần chạy trước khi công bố supported. P06/P07 kiểm chứng max res/FPS đúng tuple. [PoC](16-proof-of-concept-plan.md).

| Seed tuple | Max verified res/FPS | Adaptive source | Low latency | Audio / A/V | Hardware decode |
|---|---|---|---|---|---|
| iPhone 14 Pro + iOS lab thực tế + Core USB + Win11/iGPU/120 Hz | Unknown/unknown | UNKNOWN runtime | Host candidate P02 | offer only; UNKNOWN sync | Probe P03 |
| iPhone 14 Pro + cùng iOS + Core Wi-Fi + Win11/dGPU/144 Hz | Unknown/unknown | UNKNOWN runtime | Host candidate, outer tunnel P01 | offer only; UNKNOWN sync | Probe adapter pairing |
| iPhone 60 Hz + từng supported iOS + Core USB/Wi-Fi + Win10/60 Hz | Unknown/unknown | UNKNOWN runtime | Host candidate | offer only; UNKNOWN sync | Probe HEVC + OS driver |
| iPhone ProMotion khác + từng supported iOS + AirPlay + Win11 | Unknown/unknown | UNKNOWN runtime | Host candidate TCP | Callback upstream; playback/sync P08–10 | Probe AVC/HEVC separately |
| iPhone 14 Pro và 60 Hz controls + WDA USB/Wi-Fi + Win10/11 | Unknown/unknown; upstream settings cap 60 target | WDA settings conditional | Independent-JPEG shedding candidate | UNSUPPORTED/N/A | N/A zune CPU |
| Bất kỳ thiết bị trên Win N chưa có Media Feature Pack | Unknown/unknown | Theo backend khi start được | Host JPEG candidate | Endpoint và codec độc lập, probe | WMF check required, degrade |
| Windows N có Media Feature Pack hoặc Windows có MF thiếu HEVC | Unknown/unknown | Theo backend khi start được | Host JPEG hoặc validated AVC | Probe WAV/PCM playback/codec | AVC may work; HEVC probe riêng |
| Windows old driver/non-discrete GPU/no audio endpoint | Unknown/unknown | Theo backend | P03 & V06 fallback | Video-only khi no endpoint | Hardware unverified; CPU fallback theo codec |

CoreDevice require functional pairing/routing và Developer Mode/DDI khi runtime preflight/repo yêu cầu. Nêu iOS range chỉ sau lab tuple hoặc upstream evidence có scope. WDA cần Runner được cài/sign/start theo môi trường có quyền, JPEG + W3C. AirPlay cần user-selected receiver, bundled distribution review, mạng local có discovery/route; không mặc định Developer Mode/DDI. VM/Sandbox phù hợp clean startup/codec gating/audio endpoint giả, không chứng minh phone via USB/Wi-Fi, GPU hardware/VRR hay optical. Máy thật cho cross-layer. [Production compatibility](../production-readiness/12-windows-compatibility-matrix.md).

