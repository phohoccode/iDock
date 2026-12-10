# 15 · Hiệu năng và chi phí tài nguyên

## Mức đã đo

- Micro smoke `target/release/idock.exe --version` qua Python `subprocess.run(capture_output=True, CREATE_NO_WINDOW)`, sequential, stopwatch per process, 5 warm-up và 30 mẫu, assertion output `idock 0.2.0` và exit 0. Median **126.43 ms**, p95 nearest rank **158.67 ms**, range **93.50–165.32 ms**. Kết quả gồm process launch và stdout, trên máy local đang làm audit (có build nền, không kiểm power/thermal), chỉ tham khảo. Không đại diện Hub startup hay build đang review. Artifact sẵn có chưa truy xuất được source identity. [E05](23-evidence-and-references.md#e05).
- Existing PE **21,802,496 bytes**. ZIP v0.1 local **7,981,917 bytes**, khác version của PE. Không so như cùng release. Installer/installed size chưa đo cho baseline. 
- GUI startup, idle/peak RAM, decode timing thật, CPU/GPU khi streaming, input-to-photon, video FPS, drops, pacing, recovery và HEVC hardware → **NOT MEASURED**. Init test có success không phải benchmark. `probe-stream` cần iPhone, trước audit code còn ambiguous zero-frame exit. Không suy ra 60/120 FPS từ constant. [F29](22-risk-register.md#f29).

| Chỉ số | Technique đề xuất | Bài so sánh và hạ tầng |
|---|---|---|
| Startup | ETW/QPC process start → first Hub present + actionable input, no-device, cold/hot separately | Standard user VM/physical, Defender on, first install/offline, repeated start |
| Installer & installed bytes | Archive file bytes, sum installed files before/after, tách user caches | signed EXE/ZIP/setup, static/dynamic/helper variants |
| Idle/active RAM | private bytes, working set, handles and GPU memory counters | 30 s warmup, 5 min runs, steady p95 + peaks after resume/rotation |
| CPU usage/GPU | ETW CPU scheduler, GPU Video Decode + 3D engines/adapter, queue waiting and readback | WMF sync, verified hardware MFT, experimental CPU decoder same stream, iGPU + dGPU + older hardware |
| Init/decode and pacing | time MF load/init/setup/profile, first keyframe, per frame timestamps ingest/decode/upload/present | same synthetic fixture 1080/phone-native portrait/landscape, fragments/corrupt and restart, preserve color/crop tolerances |
| FPS/drops | distinguish source/assembled/decoded/presented, sequence gap/drop reasons/backlog | Browser content replay known motion, durations/resolution and observed refresh, no target from comments |
| Input | Windows event→packet→ack; separately camera-based hand gesture/input-to-photon with synchronized timestamps | USB vs paired Wi-Fi, identical app gesture selected, RR + tail latency |
| Recovery | detach or known stall→first new usable frame + HID ready. p50/p95, no input wrong peer | USB replug and Wi-Fi stall, repeated cancellation/resume |

## Budget và gate

Mỗi environment pin commit, artifact hash, power plan, machine model class, driver, OS build, iOS build, codec/profile/bitdepth, Wi-Fi channel/RTT, fixtures digest. Chạy A/A để đo noise, sau đó A/B interleave ít nhất 5 lượt độc lập cùng duration. Report raw sample counts/p50/p95/p99 and variance, paired differences. Sau khi có baseline chọn SLO người dùng và cảnh báo theo sai số đã đo. Công thức đề xuất `maxAllowed = min(productSlo, baseline_p95 + max(noise_band, approved_delta))` với metric càng thấp càng tốt, quy tắc tương ứng cho FPS/drop. Chỉ approve giới hạn nếu baseline phù hợp. Thiếu baseline material → gate chưa xác minh, không đặt con số tùy ý. Baseline CLI tham khảo không đo regression GUI. 

Capability probe khởi động MF/GPU có chi phí và IO, nên lazy, cache bounded và idle timer. MSI/Inno size impact của bundled FFmpeg/helper cần đo chính byte signed, security inventory. CPU fallback có thể cạnh tranh input worker và burn battery, show appropriate degraded before auto-use. RTX/iGPU probes không tự xác nhận hardware class. Đồng bộ hotswap frame seq và gen lifetime, tránh copy thêm lần khi crop. [T12](20-implementation-task-specs.md#t12) · [Gate](18-production-release-gates.md).
