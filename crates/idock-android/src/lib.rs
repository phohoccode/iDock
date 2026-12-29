//! `idock-android` — Native Rust Android mirroring, control, wireless debugging, and
//! auto-reconnect crate for iDock.
//!
//! Architecture:
//! - Pure-Rust ADB smart-socket client (`127.0.0.1:5037`) with zero impact on iOS-only users.
//! - Pinned `scrcpy-server v3.2` (Apache-2.0, verified SHA-256) deployed ephemerally to
//!   `/data/local/tmp` via pure-Rust ADB `sync:SEND` (no APK install).
//! - Direct `localabstract:scrcpy_{scid:08x}` sockets allowing unlimited simultaneous Android
//!   sessions alongside simultaneous iPhones.
//! - Android 11+ Wireless Debugging (`_adb-tls-connect._tcp.local.`), explicit user-initiated
//!   ADB TCP/IP, and generation-guarded automatic reconnection.

pub mod adb;
pub mod audio;
pub mod auto_fps;
pub mod device;
pub mod file_bridge;
pub mod input;
pub mod reconnect;
pub mod scrcpy_proto;
pub mod server_deploy;
pub mod session;
pub mod wireless;

pub use adb::{
    discover_adb_binary, parse_devices_l, AdbClient, AdbDeviceEntry, AdbDeviceState, AdbSyncEntry,
    DEFAULT_ADB_ADDR,
};
pub use audio::{
    pcm_i16le_to_f32_into, ANDROID_RAW_AUDIO_CHANNELS, ANDROID_RAW_AUDIO_SAMPLE_RATE_HZ,
};
pub use auto_fps::{
    initial_auto_fps, resolve_android_bitrate_mbps, resolve_android_stream_params,
    snap_down_to_ladder, AndroidAutoFpsController, ReconfigureReason, ResolvedAndroidStreamParams,
    ANDROID_FPS_LADDER,
};
pub use device::{
    discover_android_devices, parse_display_modes_from_dumpsys, query_android_display_modes,
    query_device_wifi_ip, AndroidDeviceInfo, AndroidDisplayModes,
};
pub use file_bridge::{
    android_root_base_dir, android_storage_roots, create_android_folder, delete_android_entry,
    download_android_file, download_android_media_to_temp, export_android_dcim_media,
    fetch_android_media_preview_bytes, fetch_android_media_thumbnails_batch,
    list_android_documents, load_android_file_bridge_overview, upload_files_to_android,
    ANDROID_DEFAULT_IDOCK_DIR, ANDROID_ROOT_IDOCK,
};
pub use input::AndroidScrcpyInputBackend;
pub use reconnect::reconnect_backoff_delay;
pub use scrcpy_proto::{
    AUDIO_CODEC_DISABLED, AUDIO_CODEC_RAW, SCRCPY_SERVER_DOWNLOAD_URL, SCRCPY_SERVER_SHA256,
    SCRCPY_SERVER_VERSION, VIDEO_CODEC_H264, VIDEO_CODEC_H265,
};
pub use server_deploy::{
    download_verified_scrcpy_server, find_local_scrcpy_server_path, is_verified_server_at,
    load_verified_scrcpy_server, managed_scrcpy_server_path, verify_pinned_scrcpy_server_bytes,
};
pub use session::{
    start_android_mirror_session, start_android_mirror_session_with_clipboard_sink,
    AndroidMirrorSession,
};
pub use wireless::{
    connect_discovered_wireless_debugging, discover_wireless_debugging_services,
    enable_android_wifi_tcpip, pair_android_wireless_debugging, WirelessAdbService,
    ADB_TLS_CONNECT_SERVICE, ADB_TLS_PAIRING_SERVICE, DEFAULT_ADB_TCPIP_PORT,
};
