//! Android 11+ system audio pipeline (`scrcpy-server v3.2` `audio_codec=raw`,
//! 48 kHz stereo signed 16-bit little-endian PCM -> Windows WASAPI `AudioOutput`).
//!
//! Design properties:
//! - Zero external audio decoder dependencies (no Opus/FFmpeg required).
//! - Reusable `Vec<f32>` scratch buffer: zero heap allocations on steady-state audio packets.
//! - Independent per-session WASAPI `AudioOutput` controlled by `LiveAudioController`
//!   (enable, mute, volume, output device switch, endpoint self-healing).
//! - Clean graceful degradation on Android < 11 (`AUDIO_CODEC_DISABLED == 0`): audio task exits
//!   silently while video + touch control continue uninterrupted.

use crate::scrcpy_proto::{
    read_audio_codec_id, read_stream_packet, AUDIO_CODEC_AAC, AUDIO_CODEC_DISABLED,
    AUDIO_CODEC_ERROR, AUDIO_CODEC_RAW,
};
use idock_core::{LiveAudioController, SessionId, StreamingProfile, TelemetryTracker};
use idock_video::{AudioOutput, AudioOutputConfig, LibavcodecEldDecoder};
use std::time::{Duration, Instant};
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::sync::watch;
use tracing::{debug, info, warn};

/// Official `scrcpy-server v3.2` `AudioConfig` sample rate & channels (`48 kHz`, stereo).
pub const ANDROID_RAW_AUDIO_SAMPLE_RATE_HZ: u32 = 48_000;
pub const ANDROID_RAW_AUDIO_CHANNELS: usize = 2;

/// Fast zero-allocation check for digital silence (`|i16| <= 4`, ~`-78 dBFS`) on raw Android PCM.
#[inline]
pub fn is_pcm_i16le_silent(raw_bytes: &[u8]) -> bool {
    raw_bytes
        .as_chunks::<2>()
        .0
        .iter()
        .all(|c| i16::from_le_bytes(*c).unsigned_abs() <= 4)
}

/// Converts interleaved signed 16-bit little-endian PCM bytes into normalized `f32` samples
/// `[-1.0, 1.0]` inside a reusable scratch buffer with zero steady-state allocations.
#[inline]
pub fn pcm_i16le_to_f32_into(raw_bytes: &[u8], out: &mut Vec<f32>) {
    out.clear();
    let sample_count = raw_bytes.len() / 2;
    if out.capacity() < sample_count {
        out.reserve(sample_count - out.capacity());
    }
    const INV_I16: f32 = 1.0 / 32768.0;
    for chunk in raw_bytes.chunks_exact(2) {
        let s = i16::from_le_bytes([chunk[0], chunk[1]]);
        out.push(s as f32 * INV_I16);
    }
}

/// Spawns an isolated async audio consumer task for one Android session generation.
/// Dropping or signaling `shutdown_rx` immediately closes the WASAPI endpoint cleanly.
pub(crate) fn spawn_android_raw_audio_task(
    audio_stream: TcpStream,
    audio_ctrl: LiveAudioController,
    telemetry: TelemetryTracker,
    mut shutdown_rx: watch::Receiver<bool>,
    session_id: SessionId,
    is_wifi: bool,
    profile: StreamingProfile,
) {
    tokio::spawn(async move {
        let mut audio_reader = BufReader::with_capacity(64 * 1024, audio_stream);
        let codec_id = tokio::select! {
            res = shutdown_rx.changed() => {
                if res.is_err() || *shutdown_rx.borrow() {
                    return;
                }
                return;
            }
            res = tokio::time::timeout(Duration::from_secs(5), read_audio_codec_id(&mut audio_reader)) => {
                match res {
                    Ok(Ok(id)) => id,
                    Ok(Err(e)) => {
                        debug!("Android audio header ended ({session_id}): {e}");
                        return;
                    }
                    Err(_) => {
                        warn!("Android audio header timed out ({session_id}); continuing video-only");
                        return;
                    }
                }
            }
        };

        if codec_id == AUDIO_CODEC_DISABLED {
            info!(
                "Android audio disabled by device ({session_id}, likely Android < 11); continuing video+control cleanly"
            );
            return;
        }
        let is_aac = codec_id == AUDIO_CODEC_AAC;
        if codec_id == AUDIO_CODEC_ERROR || (!is_aac && codec_id != AUDIO_CODEC_RAW) {
            warn!(
                "Android audio codec 0x{codec_id:08x} unsupported/disabled ({session_id}); continuing video-only"
            );
            return;
        }

        let audio_backend_label = if is_aac {
            "Android AAC 128k -> WASAPI"
        } else {
            "Android RAW PCM -> WASAPI"
        };
        if is_wifi && !is_aac {
            warn!(
                "Android Wi-Fi audio fell back to uncompressed RAW PCM 48kHz stereo (~1.54 Mbps, {session_id}); build with --features experimental-libavcodec-static for 128 kbps AAC"
            );
        } else {
            info!(
                "Android 11+ {} audio active ({session_id}, wifi={is_wifi}, profile={profile:?})",
                if is_aac {
                    "AAC 128kbps"
                } else {
                    "RAW PCM 48kHz stereo"
                }
            );
        }

        let mut ctrl_rx = audio_ctrl.subscribe();
        let mut ctrl_state = audio_ctrl.snapshot();
        let mut output: Option<AudioOutput> = open_wasapi_if_enabled(&ctrl_state, is_wifi, profile);
        let mut aac_decoder: Option<LibavcodecEldDecoder> = None;
        let mut f32_scratch: Vec<f32> = Vec::with_capacity(4096);
        let mut last_stats_at = Instant::now();
        let mut last_reopen_attempt = Instant::now() - Duration::from_secs(5);

        loop {
            if *shutdown_rx.borrow() {
                break;
            }

            let pkt = tokio::select! {
                res = shutdown_rx.changed() => {
                    if res.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                    continue;
                }
                res = ctrl_rx.changed() => {
                    if res.is_ok() {
                        let next = ctrl_rx.borrow().clone();
                        let device_changed = next.device_name != ctrl_state.device_name;
                        let enable_changed = next.enabled != ctrl_state.enabled;
                        ctrl_state = next;

                        if !ctrl_state.enabled {
                            output = None;
                        } else if enable_changed || device_changed || output.is_none() {
                            output = open_wasapi_if_enabled(&ctrl_state, is_wifi, profile);
                        } else if let Some(ref out) = output {
                            out.set_volume(ctrl_state.volume);
                            out.set_muted(ctrl_state.muted);
                        }
                    }
                    continue;
                }
                res = read_stream_packet(&mut audio_reader) => {
                    match res {
                        Ok(p) => p,
                        Err(e) => {
                            debug!("Android RAW audio stream closed ({session_id}): {e}");
                            break;
                        }
                    }
                }
            };

            if pkt.is_config {
                if is_aac && !pkt.payload.is_empty() {
                    match LibavcodecEldDecoder::open(
                        &pkt.payload,
                        ANDROID_RAW_AUDIO_SAMPLE_RATE_HZ,
                        ANDROID_RAW_AUDIO_CHANNELS as u16,
                    ) {
                        Ok(dec) => {
                            info!(
                                "Android AAC decoder initialized ({session_id}, asc={}B, mode={})",
                                pkt.payload.len(),
                                dec.mode().short_label()
                            );
                            aac_decoder = Some(dec);
                        }
                        Err(e) => {
                            warn!("Failed initializing Android AAC decoder ({session_id}): {e}");
                            break;
                        }
                    }
                }
                continue;
            }
            if pkt.payload.is_empty() || !ctrl_state.enabled {
                continue;
            }

            // Self-heal WASAPI endpoint if user unplugged headphones or switched default output
            let need_reopen = output.as_ref().is_some_and(|o| !o.is_healthy());
            if (need_reopen || output.is_none())
                && last_reopen_attempt.elapsed() >= Duration::from_secs(2)
            {
                last_reopen_attempt = Instant::now();
                output = open_wasapi_if_enabled(&ctrl_state, is_wifi, profile);
            }

            if let Some(ref out) = output {
                let (sr, ch) = if is_aac {
                    let Some(ref mut dec) = aac_decoder else {
                        continue;
                    };
                    match dec.decode_au_f32(&pkt.payload, &mut f32_scratch) {
                        Ok((sr, ch)) if !f32_scratch.is_empty() => (sr, ch as usize),
                        Ok(_) => continue,
                        Err(e) => {
                            debug!("Android AAC frame decode skip ({session_id}): {e}");
                            continue;
                        }
                    }
                } else {
                    // Single-layer silence shedding is owned authoritatively by `AudioOutput`
                    // (at `occ > target + 60 ms`) so Android RAW PCM never erodes the jitter cushion.
                    pcm_i16le_to_f32_into(&pkt.payload, &mut f32_scratch);
                    (ANDROID_RAW_AUDIO_SAMPLE_RATE_HZ, ANDROID_RAW_AUDIO_CHANNELS)
                };
                out.push_pcm_f32(&f32_scratch, sr, ch);

                if last_stats_at.elapsed() >= Duration::from_millis(500) {
                    last_stats_at = Instant::now();
                    let st = out.stats();
                    telemetry.set_audio_status(
                        audio_backend_label,
                        st.sample_rate_hz,
                        st.channels,
                        st.occupancy_ms,
                        st.underruns,
                    );
                    telemetry.set_audio_overruns(st.overruns);
                }
            }
        }

        drop(output);
        debug!("Android RAW PCM audio task stopped cleanly ({session_id})");
    });
}

/// Transport- and profile-aware WASAPI buffer sizing for Android `scrcpy` audio streams.
pub fn android_audio_buffer_config(
    device_name: Option<String>,
    is_wifi: bool,
    profile: StreamingProfile,
) -> AudioOutputConfig {
    let (target_ms, max_buffer_ms) = if is_wifi {
        match profile {
            StreamingProfile::LowLatency => (65u32, 240u32),
            StreamingProfile::Balanced | StreamingProfile::Auto => (95, 340),
            StreamingProfile::HighQuality => (130, 420),
        }
    } else {
        match profile {
            StreamingProfile::LowLatency => (30, 160),
            StreamingProfile::Balanced | StreamingProfile::Auto => (45, 220),
            StreamingProfile::HighQuality => (75, 280),
        }
    };
    AudioOutputConfig {
        device_name,
        max_buffer_ms,
        preroll_ms: target_ms,
        target_buffer_ms: Some(target_ms as f32),
        strict_full_reprime: is_wifi,
    }
}

fn open_wasapi_if_enabled(
    state: &idock_core::AudioControlState,
    is_wifi: bool,
    profile: StreamingProfile,
) -> Option<AudioOutput> {
    if !state.enabled {
        return None;
    }
    let cfg = android_audio_buffer_config(state.device_name.clone(), is_wifi, profile);
    match AudioOutput::open_with_config(cfg) {
        Ok(out) => {
            out.set_volume(state.volume);
            out.set_muted(state.muted);
            Some(out)
        }
        Err(e) => {
            warn!("Failed opening WASAPI output for Android audio: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_pcm_i16le_to_f32_accurately_and_reuses_buffer() {
        let samples_i16: [i16; 4] = [0, 16384, -32768, 32767];
        let mut raw = Vec::new();
        for s in samples_i16 {
            raw.extend_from_slice(&s.to_le_bytes());
        }
        // Append trailing odd byte to verify chunks_exact(2) never panics
        raw.push(0xFF);

        let mut scratch = Vec::with_capacity(64);
        let cap_before = scratch.capacity();
        pcm_i16le_to_f32_into(&raw, &mut scratch);

        assert_eq!(scratch.len(), 4);
        assert_eq!(scratch.capacity(), cap_before);
        assert!((scratch[0] - 0.0).abs() < 1e-6);
        assert!((scratch[1] - 0.5).abs() < 1e-4);
        assert!((scratch[2] + 1.0).abs() < 1e-6);
        assert!((scratch[3] - 0.9999695).abs() < 1e-4);
    }

    #[tokio::test]
    async fn gracefully_exits_audio_task_when_device_signals_disabled_codec() {
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            // Android < 11 disables audio by writing 0x00000000
            sock.write_all(&AUDIO_CODEC_DISABLED.to_be_bytes())
                .await
                .unwrap();
        });

        let stream = TcpStream::connect(addr).await.unwrap();
        let ctrl = LiveAudioController::new(Default::default());
        let tel = TelemetryTracker::new();
        let (_stx, srx) = watch::channel(false);
        spawn_android_raw_audio_task(
            stream,
            ctrl,
            tel,
            srx,
            SessionId::next(),
            false,
            StreamingProfile::Auto,
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    #[test]
    fn android_audio_policy_scales_by_transport_and_streaming_profile() {
        let usb_ll = android_audio_buffer_config(None, false, StreamingProfile::LowLatency);
        let usb_bal = android_audio_buffer_config(None, false, StreamingProfile::Balanced);
        let usb_hq = android_audio_buffer_config(None, false, StreamingProfile::HighQuality);
        assert_eq!(usb_ll.preroll_ms, 30);
        assert_eq!(usb_ll.max_buffer_ms, 160);
        assert!(!usb_ll.strict_full_reprime);
        assert_eq!(usb_bal.preroll_ms, 45);
        assert_eq!(usb_bal.max_buffer_ms, 220);
        assert_eq!(usb_hq.preroll_ms, 75);
        assert_eq!(usb_hq.max_buffer_ms, 280);

        let wifi_ll = android_audio_buffer_config(None, true, StreamingProfile::LowLatency);
        let wifi_auto = android_audio_buffer_config(None, true, StreamingProfile::Auto);
        let wifi_hq = android_audio_buffer_config(None, true, StreamingProfile::HighQuality);
        assert_eq!(wifi_ll.preroll_ms, 65);
        assert_eq!(wifi_ll.max_buffer_ms, 240);
        assert!(wifi_ll.strict_full_reprime);
        assert_eq!(wifi_auto.preroll_ms, 95);
        assert_eq!(wifi_auto.max_buffer_ms, 340);
        assert_eq!(wifi_hq.preroll_ms, 130);
        assert_eq!(wifi_hq.max_buffer_ms, 420);
    }
}
