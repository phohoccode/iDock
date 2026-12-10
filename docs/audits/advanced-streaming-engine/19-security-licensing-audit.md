# 19 — Security, licensing and distribution

Kế thừa [audit](../production-readiness/16-security-licensing-audit.md) và [approval manifest](../../release/distribution-approval.json). Gate advanced trong plan chạy trong release policy hiện có, giữ HOLD theo artifact/shairplay, FairPlay và nguồn DDI đang được review. Không gắn blocker phát hành mới cho feature chưa enable. No additional dependency proposed as approved.

| Surface | Exposure | Treatment/evidence |
|---|---|---|
| shairplay 0.13.0 | LGPL-3.0-or-later upstream, FairPlay provenance, optional codec stacks, network parsing | Review linkage/relinkability/notice/corresponding source và upstream modifications theo artifact. Chữ ký/SBOM/pin, compliance owner ký trước feature ship. Không suy quyền từ permissive API availability. |
| HEVC/H.264/AAC formats | Patent/licensing riêng với open-source code, codec coverage tùy geography/distribution/business | Prefer OS-managed codec đã có và feature probe. AAC MFT profile applicability riêng. Không bundle Store HEVC extension; check obligations/patents with owner. |
| CPAL / WASAPI | CPAL hiện có, platform code ABI và device permissions; dependency impact khi tăng profile | Kiểm tra lockfile feature tree/notice/license distribution, no new audio stack cho vòng đầu. CPAL 0.15.3 Apache-2.0; Symphonia 0.6.1 MPL-2.0, Rubato 3.0.0 MIT theo Cargo tarballs. Đối chiếu notices, source obligations và build features trước approval. |
| Symphonia/Rubato/FFmpeg | Transitively present codecs không đồng nghĩa mọi profile; FFmpeg flags đổi LGPL/GPL/nonfree constraints; byte size/update | Review per enabled feature, no new DLL/install startup dependency; FFmpeg nghiên cứu ngoài scope trước approved decision. |
| Stream parser / GPU / audio buffers | Input không tin cậy, packet length, format/crop/overflow, allocations, memory sharing và lifetime | Cap byte/time/size/rate, typed validation, malformed fixtures và property tests, System32 loading, handles fenced. |
| Privacy and authorization | Screen/audio, pairing identity, WDA input, source policy, accidental output route | Explicit opt-in, visible active sound, mute/default handling, authenticated peer mapping, redacted export. No raw screen, audio, keys, sensitive paths, arbitrary private traffic. Respect DRM/call policy. |
| Clean distribution | Media Foundation missing, ecosystem prerequisites, no device, unsigned/unknown artifact | Existing clean Windows gates, no auto-install, selector capability and fallback. Confirm no new startup required dependency and manifest/notice consistency. |

Kết luận giấy phép là đánh giá kỹ thuật của dependencies hiện thấy, legal clearance pending. [R11](26-evidence-and-references.md#r11).

