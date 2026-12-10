use crate::wmf::{WmfCodec, WmfVideoDecoder};
use async_trait::async_trait;
use idock_core::{
    PixelFormat, Result, SessionState, TelemetryTracker, VideoFrame, VideoSource,
};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, watch};
use tracing::{debug, info, warn};

/// Decodes Zero-WDA CoreDevice Annex-B HEVC NAL bursts via Windows Media Foundation HEVC MFT
/// directly into GPU-ready NV12 `VideoFrame`s.
pub struct CoreDeviceHevcVideoSource {
    hevc_rx: mpsc::Receiver<Vec<u8>>,
    telemetry: TelemetryTracker,
}

impl CoreDeviceHevcVideoSource {
    pub fn new(hevc_rx: mpsc::Receiver<Vec<u8>>, telemetry: TelemetryTracker) -> Self {
        Self { hevc_rx, telemetry }
    }
}

#[async_trait]
impl VideoSource for CoreDeviceHevcVideoSource {
    fn backend_name(&self) -> &'static str {
        "CoreDevice Native HEVC (WMF NV12)"
    }

    async fn run(
        mut self: Box<Self>,
        tx: watch::Sender<Option<VideoFrame>>,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let mut decoder = WmfVideoDecoder::new_codec(WmfCodec::Hevc, 1179, 2556)?;
        let started = Instant::now();
        let mut seq: u64 = 0;

        info!("CoreDevice HEVC -> WMF NV12 decoder loop started");
        self.telemetry.set_state(SessionState::Streaming);

        loop {
            tokio::select! {
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        break;
                    }
                }
                maybe_nal = self.hevc_rx.recv() => {
                    let Some(annex_b) = maybe_nal else {
                        warn!("CoreDevice HEVC channel closed");
                        break;
                    };
                    let raw_len = annex_b.len();
                    let t0 = Instant::now();
                    let pts_100ns = (started.elapsed().as_nanos() / 100) as i64;
                    match decoder.decode_annex_b(&annex_b, pts_100ns) {
                        Ok(Some(decoded)) => {
                            let dec_ms = t0.elapsed().as_secs_f32() * 1000.0;
                            seq += 1;
                            self.telemetry.record_frame(decoded.width, decoded.height, raw_len, dec_ms);
                            let frame = VideoFrame {
                                width: decoded.width,
                                height: decoded.height,
                                format: PixelFormat::Nv12,
                                pts_us: started.elapsed().as_micros() as u64,
                                frame_seq: seq,
                                data: Arc::new(decoded.nv12_data),
                            };
                            let _ = tx.send(Some(frame));
                        }
                        Ok(None) => {}
                        Err(e) => {
                            debug!("HEVC WMF decode waiting for IDR/VPS/SPS/PPS: {e}");
                        }
                    }
                }
            }
        }

        Ok(())
    }
}
