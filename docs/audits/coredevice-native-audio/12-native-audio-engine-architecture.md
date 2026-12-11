# Blueprint Audio Engine

Đề xuất USB-first. Audio độc lập theo capability/profile của session, build flag và runtime opt-in. Một codec đã xác nhận ở initial production candidate. Wi-Fi tiếp tục video/HID và đo riêng trước khi native audio được enable trên transport đó. [E08–E12](02-current-project-state.md#sổ-bằng-chứng).

```mermaid
flowchart LR
  S["CoreDevice paired session"] --> R["Audio RTP/RTCP receiver"]
  S --> V["HEVC receiver → DXVA pool → present"]
  S --> H["Ordered HID"]
  R --> P["Validate / sequence / depacketize"]
  P --> J["Bounded RTP/AU jitter & reorder"]
  J --> D["Codec adapter"]
  D --> A["PCM layout / stateful rate conversion"]
  A --> B["Frame-aligned PCM SPSC"]
  B --> W["CPAL WASAPI Shared"]
  W --> E["Windows audio endpoint"]
  R --> C["Audio/video sender clock mapping"]
  W --> C
  C --> V
```

Nếu xác nhận raw one-AU payload, validate/depacketize trước jitter. Nếu fragmentation/aggregation, jitter giữ packet fragments theo seq/timestamp trong deadline rồi depacketizer phát complete AU, accounting theo đúng layer. RTCP report/liveness vòng riêng control tiếp tục khi decode/playback unavailable. Media data gắn `SessionEpoch`, stream generation, SSRC/timebase ID. Sync thêm playout generation và endpoint clock. Chỉ publish sync decision tới window qua snapshot bounded sau A08.

## Ownership và API đề xuất

| Crate | File hiện tại / file đề xuất | Contract |
| --- | --- | --- |
| idock-core | `session_epoch.rs`, `telemetry.rs`, `config.rs`, `error.rs`, `error_vi.rs`, `av_sync.rs`. Mới `audio_types.rs` | `AudioSessionConfig` lưu enabled/FollowDefault/Explicit ID/volume/mute. Versioned Option + default disabled với cấu hình cũ. `NegotiatedAudioFormat` gồm codec, config provenance, RTP/PCM rates, channels/layout, framing, cipher, mode, PT, stream identity và bounds. `AudioState` Off, Observing, Priming, Playing, Degraded, Unsupported. `AudioPlaybackEvent` state/endpoint/epoch/stats. `AudioError` support/format/decode/endpoint/clock/stop, localized reason. |
| idock-ios | `coredevice_stream.rs`. Mới `coredevice_audio.rs` | Receiver owns sockets/negotiation, emits bounded `AudioTrack` with format, packet and clock channels, `try_send`. Session stop/epoch authoritative. Reuse RTP parser and RTCP builder when compatible. Retain full SR safely. No dependency on idock-video. |
| idock-video | `audio.rs`, `lib.rs`, optional submodules `audio/{depacketize,jitter,decoder,resample,session}.rs` | Own decode worker, `AudioDecoder` internal contract prepare/decode/conceal/reset + samples consumed/produced. Caller-owned bounded output buffer. `AudioSessionHandle` stop/control/state, playback clock samples. CPAL sink existing. Separate generic output contract only when tests/second sink justify. |
| idock-cli | `main.rs`, `hotswap.rs`, `gui_backend.rs`, `session_recovery.rs`, `session_plan.rs` | Compose producer/decoder/playback, bind lifetimes to master session. Flags `--audio/--no-audio`, `--audio-device` ID/FollowDefault, probe audio counters/codec/sync/why. Existing invocations keep default. No audio process required for probe metadata. |
| idock-window | `hub.rs`, `lib.rs`, `scheduler.rs` | Hub enable/mute/volume/default endpoint with capability reason. Enqueue bounded commands, never join. Scheduling hook after decode/surface upload policy, controlled hold only for verified anchor and profile. |
| idock-tui | `src/lib.rs` | Reuse shared capability/config state, expose toggle/device and errors when UI owns or can forward session controls, keep live and launch preference distinct. |
| idock-diagnostics | `checks.rs`, `model.rs`, `registry.rs` | Structured redacted capability `capture / verified codec / decoder / endpoint / sync`, new optional fields or schema version with contract tests. |
| idock-input | Current crate | No audio ownership. Regression tests for ordering and release. |

Proposed build feature `coredevice-native-audio` at CLI forwarding to relevant optional modules/dependency features, off by default during experimental rollout. Keep CPAL sink and AirPlay plumbing shared where appropriate. No new workspace crate in initial integration, minimizing ownership changes and cycles. Review separation only if consumers grow or owner chooses a build-profile split. Public interfaces are proposed, and paths under `audio/` are design candidates for implementation. Feature-off preserves socket/control behavior of baseline route. [Roadmap](21-implementation-roadmap.md).
