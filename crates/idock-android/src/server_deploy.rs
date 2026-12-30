//! Pinned `scrcpy-server v3.2` verification (SHA-256) and pure-Rust ADB deployment.
//!
//! Policy:
//! - NEVER downloads `scrcpy-server` silently in the background.
//! - Rejects any local `scrcpy-server` file whose SHA-256 does not match the pinned
//!   official Genymobile/scrcpy v3.2 checksum.
//! - `download_verified_scrcpy_server()` is ONLY called on explicit user action
//!   (e.g. `idock doctor --fix` or user-approved setup command).

use crate::adb::AdbClient;
use crate::scrcpy_proto::{
    SCRCPY_SERVER_DOWNLOAD_URL, SCRCPY_SERVER_SHA256, SCRCPY_SERVER_VERSION,
};
use idock_core::{IdockError, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tracing::{debug, info};

pub const REMOTE_SCRCPY_SERVER_PATH: &str = "/data/local/tmp/idock-scrcpy-server-v3.3.4.jar";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrcpyAudioCodecArg {
    #[default]
    Raw,
    Aac,
}

impl ScrcpyAudioCodecArg {
    pub const fn as_arg(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Aac => "aac",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScrcpyLaunchOptions {
    pub scid: u32,
    pub codec: ScrcpyVideoCodecArg,
    pub max_fps: u32,
    /// When true (user target FPS matches/exceeds the device panel's native max Hz), omit the
    /// `max_fps` MediaCodec frame-dropper so 90/120 Hz hardware VSync paces frames natively
    /// without jitter-dropping early 10.8ms frames down to 45/73 FPS.
    pub uncapped_at_panel_hz: bool,
    /// When true, request zero B-frames and explicit MediaCodec `operating-rate` for low-latency
    /// 90/120 FPS hardware encoding (falls back automatically to baseline options if rejected).
    pub low_latency_codec_opts: bool,
    pub bitrate_bps: u32,
    pub max_size: Option<u32>,
    pub enable_audio: bool,
    pub audio_codec: ScrcpyAudioCodecArg,
    pub is_wifi: bool,
    pub turn_screen_off: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrcpyVideoCodecArg {
    H264,
    H265,
}

impl ScrcpyVideoCodecArg {
    pub const fn as_arg(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::H265 => "h265",
        }
    }
}

/// Computes lowercase hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Verifies `bytes` against the exact pinned `scrcpy-server v3.2` SHA-256 checksum.
pub fn verify_pinned_scrcpy_server_bytes(bytes: &[u8]) -> Result<()> {
    let actual = sha256_hex(bytes);
    if !actual.eq_ignore_ascii_case(SCRCPY_SERVER_SHA256) {
        return Err(IdockError::Other(format!(
            "scrcpy-server v{SCRCPY_SERVER_VERSION} SHA-256 mismatch! expected={SCRCPY_SERVER_SHA256}, actual={actual}"
        )));
    }
    Ok(())
}

/// Returns the managed local path where iDock stores the verified `scrcpy-server-v3.2`.
pub fn managed_scrcpy_server_path() -> PathBuf {
    idock_core::platform_paths::app_data_dir()
        .join("tools")
        .join(format!("scrcpy-server-v{SCRCPY_SERVER_VERSION}"))
}

/// Searches standard local paths for `scrcpy-server-v3.2` WITHOUT downloading anything.
pub fn find_local_scrcpy_server_path() -> Option<PathBuf> {
    let filename = format!("scrcpy-server-v{SCRCPY_SERVER_VERSION}");
    let mut candidates = Vec::new();

    if let Ok(env_p) = std::env::var("IDOCK_SCRCPY_SERVER_PATH") {
        let trimmed = env_p.trim();
        if !trimmed.is_empty() {
            candidates.push(PathBuf::from(trimmed));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(&filename));
            candidates.push(dir.join("tools").join(&filename));
            candidates.push(dir.join("scrcpy-server.jar"));
        }
    }
    candidates.push(managed_scrcpy_server_path());
    candidates.push(
        PathBuf::from("third_party")
            .join("scrcpy-server")
            .join(&filename),
    );

    candidates.into_iter().find(|p| p.is_file())
}

/// Loads and cryptographically verifies the local pinned `scrcpy-server v3.2` binary.
pub fn load_verified_scrcpy_server() -> Result<(PathBuf, Vec<u8>)> {
    let path = find_local_scrcpy_server_path().ok_or_else(|| {
        IdockError::Other(format!(
            "Không tìm thấy scrcpy-server v{SCRCPY_SERVER_VERSION}. Chạy `idock doctor --fix` hoặc đặt tệp tại {}",
            managed_scrcpy_server_path().display()
        ))
    })?;
    let bytes = std::fs::read(&path).map_err(|e| {
        IdockError::Other(format!(
            "Không đọc được scrcpy-server tại {}: {e}",
            path.display()
        ))
    })?;
    verify_pinned_scrcpy_server_bytes(&bytes)?;
    Ok((path, bytes))
}

/// Explicitly downloads `scrcpy-server-v3.2` from Genymobile GitHub Releases, verifies its
/// exact pinned SHA-256 before writing, and stores it atomically in `%LOCALAPPDATA%\iDock\tools\`.
/// MUST ONLY be called when explicitly consented by the user (`idock doctor --fix` / setup button).
pub async fn download_verified_scrcpy_server() -> Result<PathBuf> {
    info!(
        "User-initiated download of pinned scrcpy-server v{} from {}",
        SCRCPY_SERVER_VERSION, SCRCPY_SERVER_DOWNLOAD_URL
    );
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("iDock/0.7")
        .build()
        .map_err(|e| IdockError::Other(format!("HTTP client init failed: {e}")))?;

    let resp = client
        .get(SCRCPY_SERVER_DOWNLOAD_URL)
        .send()
        .await
        .map_err(|e| IdockError::Other(format!("Failed downloading scrcpy-server: {e}")))?;
    if !resp.status().is_success() {
        return Err(IdockError::Other(format!(
            "scrcpy-server download HTTP {}",
            resp.status()
        )));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| IdockError::Other(format!("Failed reading scrcpy-server body: {e}")))?;
    verify_pinned_scrcpy_server_bytes(&bytes)?;

    let dest = managed_scrcpy_server_path();
    idock_core::platform_paths::atomic_write_file(&dest, &bytes).map_err(|e| {
        IdockError::Other(format!(
            "Failed saving verified scrcpy-server to {}: {e}",
            dest.display()
        ))
    })?;
    info!(
        "Verified scrcpy-server v{} saved ({} bytes, SHA-256 OK) -> {}",
        SCRCPY_SERVER_VERSION,
        bytes.len(),
        dest.display()
    );
    Ok(dest)
}

/// Pushes the verified `scrcpy-server-v3.2` binary to `/data/local/tmp` via pure-Rust ADB sync
/// only if not already present with matching size.
pub async fn deploy_scrcpy_server_if_needed(
    adb: &AdbClient,
    serial: &str,
    server_bytes: &[u8],
) -> Result<()> {
    verify_pinned_scrcpy_server_bytes(server_bytes)?;
    let expected_size = server_bytes.len() as u32;
    if let Ok(Some(remote_size)) = adb.sync_stat_size(serial, REMOTE_SCRCPY_SERVER_PATH).await {
        if remote_size == expected_size {
            debug!(
                "scrcpy-server v{} already cached on {} ({} bytes); skipping push",
                SCRCPY_SERVER_VERSION, serial, expected_size
            );
            return Ok(());
        }
    }
    info!(
        "Deploying verified scrcpy-server v{} ({} bytes) -> {}:{}",
        SCRCPY_SERVER_VERSION, expected_size, serial, REMOTE_SCRCPY_SERVER_PATH
    );
    adb.sync_send(serial, REMOTE_SCRCPY_SERVER_PATH, server_bytes, 0o644)
        .await
}

/// Generates a non-zero 31-bit random `scid` so every concurrent Android session gets a unique
/// abstract socket `scrcpy_{scid:08x}` with zero port or socket name collision.
pub fn generate_session_scid() -> u32 {
    let u = uuid::Uuid::new_v4();
    let raw = u32::from_be_bytes([
        u.as_bytes()[0],
        u.as_bytes()[1],
        u.as_bytes()[2],
        u.as_bytes()[3],
    ]);
    (raw & 0x7FFF_FFFF).max(1)
}

pub fn scrcpy_socket_name(scid: u32) -> String {
    format!("scrcpy_{scid:08x}")
}

/// Builds the exact `app_process` command line for `scrcpy-server v3.2`.
pub fn build_scrcpy_launch_cmd(opts: &ScrcpyLaunchOptions) -> String {
    let mut args = vec![
        format!("CLASSPATH={REMOTE_SCRCPY_SERVER_PATH}"),
        "app_process".to_string(),
        "/".to_string(),
        "com.genymobile.scrcpy.Server".to_string(),
        SCRCPY_SERVER_VERSION.to_string(),
        format!("scid={:08x}", opts.scid),
        "log_level=info".to_string(),
        "tunnel_forward=true".to_string(),
        "send_dummy_byte=true".to_string(),
        "send_device_meta=true".to_string(),
        "send_codec_meta=true".to_string(),
        "send_frame_meta=true".to_string(),
        "video=true".to_string(),
        format!("video_codec={}", opts.codec.as_arg()),
        // scrcpy-server v3.2 has no on-demand REQUEST_KEYFRAME control message:
        // - USB: 2s IDR cadence for ultra-fast recovery on high bandwidth.
        // - Wi-Fi: 4s IDR cadence to balance snappy recovery against 200KB+ keyframe TCP bursts.
        // When `low_latency_codec_opts` is enabled, also hint `max-bframes=0` and `operating-rate`
        // so MediaTek/Qualcomm encoders stay in high-refresh realtime mode instead of 60fps power save.
        {
            let idr_s = if opts.is_wifi { 4 } else { 2 };
            let target_rate = opts.max_fps.clamp(30, 120);
            if opts.low_latency_codec_opts {
                format!(
                    "video_codec_options=i-frame-interval={idr_s},priority=0,max-bframes=0,operating-rate={target_rate}"
                )
            } else {
                let fallback_idr_s = if opts.is_wifi { 5 } else { 2 };
                format!("video_codec_options=i-frame-interval={fallback_idr_s},priority=0")
            }
        },
        format!("video_bit_rate={}", opts.bitrate_bps.max(1_000_000)),
        format!("audio={}", if opts.enable_audio { "true" } else { "false" }),
        "control=true".to_string(),
        "clipboard_autosync=true".to_string(),
        "cleanup=false".to_string(),
        "power_off_on_close=false".to_string(),
    ];
    // Only pass `max_fps` when intentionally capping BELOW the panel's native refresh rate (or when
    // panel Hz is unknown). Setting `max_fps=90` on a 90 Hz panel causes MediaCodec's limiter to
    // drop slightly early ~10.8ms frames, collapsing 90 Hz motion into 45-73 FPS stutter!
    if !opts.uncapped_at_panel_hz {
        args.push(format!("max_fps={}", opts.max_fps.clamp(15, 120)));
    }
    if opts.enable_audio {
        args.push(format!("audio_codec={}", opts.audio_codec.as_arg()));
        if opts.audio_codec == ScrcpyAudioCodecArg::Aac {
            // 128 kbps AAC-LC cuts Wi-Fi audio bandwidth by 12x vs 1.54 Mbps RAW PCM!
            args.push("audio_bit_rate=128000".to_string());
        }
    }
    if let Some(ms) = opts.max_size.filter(|&v| v >= 320) {
        args.push(format!("max_size={ms}"));
    }
    if opts.turn_screen_off {
        args.push("power_on=true".to_string());
    }
    args.join(" ")
}

/// Helper to check whether a local path exists and matches the pinned SHA-256.
pub fn is_verified_server_at(path: &Path) -> bool {
    std::fs::read(path)
        .ok()
        .is_some_and(|b| verify_pinned_scrcpy_server_bytes(&b).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_mismatched_scrcpy_server_sha256_and_builds_v32_command() {
        assert!(verify_pinned_scrcpy_server_bytes(b"tampered jar").is_err());
        let cmd = build_scrcpy_launch_cmd(&ScrcpyLaunchOptions {
            scid: 0x12ab_34cd,
            codec: ScrcpyVideoCodecArg::H264,
            max_fps: 60,
            uncapped_at_panel_hz: false,
            low_latency_codec_opts: false,
            bitrate_bps: 8_000_000,
            max_size: Some(1600),
            enable_audio: true,
            audio_codec: ScrcpyAudioCodecArg::Raw,
            is_wifi: false,
            turn_screen_off: false,
        });
        assert!(cmd.contains("com.genymobile.scrcpy.Server 3.3.4"));
        assert!(cmd.contains("scid=12ab34cd"));
        assert!(cmd.contains("tunnel_forward=true"));
        assert!(cmd.contains("video_codec=h264"));
        assert!(cmd.contains("video_codec_options=i-frame-interval=2,priority=0"));
        assert!(cmd.contains("max_fps=60"));
        assert!(cmd.contains("audio=true"));
        assert!(cmd.contains("audio_codec=raw"));
        assert!(cmd.contains("max_size=1600"));
        assert_eq!(scrcpy_socket_name(0x12ab_34cd), "scrcpy_12ab34cd");

        let cmd_90_uncapped = build_scrcpy_launch_cmd(&ScrcpyLaunchOptions {
            scid: 0x0000_0090,
            codec: ScrcpyVideoCodecArg::H264,
            max_fps: 90,
            uncapped_at_panel_hz: true,
            low_latency_codec_opts: true,
            bitrate_bps: 12_000_000,
            max_size: None,
            enable_audio: true,
            audio_codec: ScrcpyAudioCodecArg::Raw,
            is_wifi: false,
            turn_screen_off: false,
        });
        assert!(!cmd_90_uncapped.contains("max_fps="));
        assert!(cmd_90_uncapped.contains(
            "video_codec_options=i-frame-interval=2,priority=0,max-bframes=0,operating-rate=90"
        ));

        let cmd_wifi_aac = build_scrcpy_launch_cmd(&ScrcpyLaunchOptions {
            scid: 0x0000_0042,
            codec: ScrcpyVideoCodecArg::H265,
            max_fps: 90,
            uncapped_at_panel_hz: false,
            low_latency_codec_opts: false,
            bitrate_bps: 8_000_000,
            max_size: Some(1280),
            enable_audio: true,
            audio_codec: ScrcpyAudioCodecArg::Aac,
            is_wifi: true,
            turn_screen_off: false,
        });
        assert!(cmd_wifi_aac.contains("video_codec=h265"));
        assert!(cmd_wifi_aac.contains("video_codec_options=i-frame-interval=5,priority=0"));
        assert!(cmd_wifi_aac.contains("audio_codec=aac"));
        assert!(cmd_wifi_aac.contains("audio_bit_rate=128000"));
        assert!(cmd_wifi_aac.contains("max_fps=90"));
        assert!(cmd_wifi_aac.contains("video_bit_rate=8000000"));
        assert!(cmd_wifi_aac.contains("max_size=1280"));
    }
}
