# Advanced Streaming Engine — Verified Capability Matrix

| Backend | Video Codec | Source Quality Control | Host-Side Adaptation | Max Verified Source FPS | Audio Playback | Timestamp Provenance |
|---|---|---|---|---|---|---|
| **CoreDevice USB** | HEVC (WMF NV12) | Read-Only (`UNSUPPORTED` live knob) | Supported (`ReceiverSideOnly`) | 60 FPS verified (>60 `INCONCLUSIVE`) | `UNSUPPORTED` (offer/RTCP only) | `SourceTicks` (RTP 90kHz) + `HostMonotonic` |
| **CoreDevice Wi-Fi** | HEVC (WMF NV12) | Read-Only (`UNSUPPORTED` live knob) | Supported (`ReceiverSideOnly`) | 60 FPS verified (>60 `INCONCLUSIVE`) | `UNSUPPORTED` (offer/RTCP only) | `SourceTicks` (RTP 90kHz) + `HostMonotonic` |
| **AirPlay View-Only** | H.264 / HEVC (WMF NV12) | Read-Only (sender-driven) | Supported (`ReceiverSideOnly`) | 60 FPS (not >60 verified) | `DEFERRED` (PCM discarded; `shairplay` HOLD) | `Synthetic` (never used for A/V sync) + `HostMonotonic` |
| **WDA / MJPEG** | JPEG (zune-jpeg RGBA8) | `REQUIRES_VERIFICATION` (documented WDA settings; pending P04) | Supported (`ReceiverSideOnly`, complete-JPEG shedding) | <= 60 FPS (reference WDA cap) | `UNSUPPORTED` | `HostMonotonic` |
| **Mock Demo** | Synthetic RGBA8 | Configurable target FPS (15–120) | N/A | Synthetic test source only | `UNSUPPORTED` | `Synthetic` + `HostMonotonic` |
