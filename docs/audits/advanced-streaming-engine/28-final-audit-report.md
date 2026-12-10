# 28 — Final audit report

Baseline HEAD c7cb068dd86273c15f833cf821f55faf7e0a2ae4, main working tree, v0.2.0. Đã đối chiếu Production Readiness, có nhiều hạng mục đang triển khai trước khi audit. Kết quả dưới đây là feasibility cho technical blueprint. [Baseline](01-repository-baseline.md), [evidence](26-evidence-and-references.md).

## Feature 1 — Ultra-Low Latency · CONDITIONAL GO

Latest watch và texture reuse đang chạy trong code. Delay chưa đo theo stage, drop compressed AU có thể cắt reference và GUI→HID edges chưa có ordered envelope. Present counter hiện có thể nhận cả surface retry hoặc repeat redraw. Cơ hội xác minh bằng source là thêm provenance/epoch, staging bounded, discard decoded stale, independent JPEG shedding, ordered input, coalesced frame-ready và selective MFT/GPU trials. Kỳ vọng giảm queue age và overhead, optical latency vẫn NOT TESTED. P01/P02 và P03 cho GPU-specific path. [Latency](03-end-to-end-latency-analysis.md), [low-latency plan](04-low-latency-mode-research.md).

## Feature 2 — Adaptive Video Quality · CONDITIONAL GO

WDA có documented FPS/scale/quality. iDock chưa có setter trong route, cần runner/version, ACK thực và observed JPEG proof. CoreDevice pinned builder có AVC/HEVC và static ladder; hiện only HEVC client route, live control chưa xác nhận. AirPlay sender-driven chưa thấy runtime quality client setter. Đề xuất host load policy với stage diagnostics, hysteresis và cooldown. Source switch dùng verified knob + rollback; no fake bitrate giảm từ desktop resize. [Adaptive research](05-adaptive-video-quality-research.md).

## Feature 3 — Native 90/120 FPS · INCONCLUSIVE

ProMotion 120 Hz và monitor Hz chỉ là refresh. AirPlay PTS synthetic có thể làm sai số. Existing WMF sync/CPU copy và swapchain/desktop render cần throughput proof, không thấy hardcoded 60 cap ở CoreDevice decoder; WDA MJPEG settings-cap 60 ở reference version. P06 cần physical iPhone source sustained unique, P07 high-Hz Windows plus optical/ETW. Khi chỉ chạy fixture host báo host-capacity, giữ high-refresh feature gated. [FPS research](06-native-high-fps-research.md).

## Feature 4 — Real-Time Audio · CONDITIONAL GO

AirPlay upstream cung cấp PCM callback đang discard, candidate cho first opt-in. CoreDevice audio offer/RTCP chưa có playback path hoặc codec/clock evidence. WDA không có audio. CPAL WASAPI shared và fixed ring ưu tiên, reuse dependency. Audio is optional, endpoint switch/mute/recovery độc lập. P08/P09 + inherited distribution gates trước enable; P10 cần A/V anchor cùng phiên, absent → independent/mute và trạng thái rõ. [Audio](07-audio-streaming-research.md), [sync](08-audio-video-synchronization.md).

## Readiness và bàn giao

30 Markdown, 26 findings (1 CRITICAL, 18 HIGH, 7 MEDIUM, 0 LOW, 0 INFORMATIONAL), 14 ADR, 15 tasks, 11 PoC, 20 validation cases. Release readiness chưa xác minh vì optical latency, negotiated source qualities, iOS >60 unique source, physical audio/clock/endpoint, GPU interop và artifact approvals còn pending. Không có startup dependency mới do blueprint này. Workspace 32 PASS; strict local native H.264/HEVC 2 PASS ở lượt riêng. Fixture scope và working tree drift xem [E03](26-evidence-and-references.md#e03).

First executable T01. T02/T03/T04/T05 sau dependency. T06 interop, T07/T08 runtime source, T09 native, T11/T12 production/audio sync và T15 certification đang chờ các gate được mô tả. Legal preflight độc lập, WDA/host-only capability research có thể theo roadmap. [Index](README.md), [task specs](23-implementation-task-specs.md), [handoff](27-ai-implementation-handoff.md).

