//! `idock-android` — Native Rust Android mirroring, control, and discovery crate for iDock.
//!
//! Architecture:
//! - Pure-Rust ADB smart-socket client (`127.0.0.1:5037`) with zero impact on iOS-only users.
//! - Pinned `scrcpy-server v3.2` (Apache-2.0, verified SHA-256) deployed ephemerally to
//!   `/data/local/tmp` via pure-Rust ADB `sync:SEND` (no APK install).
//! - Direct `localabstract:scrcpy_{scid:08x}` sockets allowing unlimited simultaneous Android
//!   sessions alongside simultaneous iPhones.

pub mod adb;
pub mod device;
pub mod input;
pub mod scrcpy_proto;
pub mod server_deploy;
pub mod session;

pub use adb::{
    discover_adb_binary, parse_devices_l, AdbClient, AdbDeviceEntry, AdbDeviceState,
    DEFAULT_ADB_ADDR,
};
pub use device::{discover_android_devices, query_device_wifi_ip, AndroidDeviceInfo};
pub use input::AndroidScrcpyInputBackend;
pub use scrcpy_proto::{
    AUDIO_CODEC_DISABLED, AUDIO_CODEC_RAW, SCRCPY_SERVER_DOWNLOAD_URL, SCRCPY_SERVER_SHA256,
    SCRCPY_SERVER_VERSION, VIDEO_CODEC_H264, VIDEO_CODEC_H265,
};
pub use server_deploy::{
    download_verified_scrcpy_server, find_local_scrcpy_server_path, is_verified_server_at,
    load_verified_scrcpy_server, managed_scrcpy_server_path, verify_pinned_scrcpy_server_bytes,
};
pub use session::{start_android_mirror_session, AndroidMirrorSession};
