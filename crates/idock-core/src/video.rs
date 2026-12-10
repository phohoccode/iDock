use crate::Result;
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Rgba8,
    Nv12,
}

#[derive(Debug, Clone)]
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    pub pts_us: u64,
    pub frame_seq: u64,
    pub data: Arc<Vec<u8>>,
}

/// Pluggable video stream source (AirPlay H.264/HEVC, WDA MJPEG, or Mock).
#[async_trait]
pub trait VideoSource: Send + Sync {
    fn backend_name(&self) -> &'static str;

    /// Runs the capture/decode loop, pushing latest frames into `tx` (drop-oldest semantics via watch).
    async fn run(
        self: Box<Self>,
        tx: watch::Sender<Option<VideoFrame>>,
        shutdown: watch::Receiver<bool>,
    ) -> Result<()>;
}
