//! Native Android File & Media Bridge over pure-Rust ADB (`sync:LIST`, `sync:RECV`, `sync:SEND`).
//!
//! Features:
//! - Storage summary (`df -k /sdcard`) + USB/Wi-Fi transport detection
//! - Fast single-call `/sdcard/DCIM` + `/sdcard/Pictures` media scan for Photos & Videos grid
//! - Direct thumbnail & inline preview fetching via bounded ADB `sync:RECV`
//! - Two-way file browsing, upload (with recursive folder support + Android MediaScanner broadcast),
//!   download, folder creation, and safe path-validated deletion under `/sdcard/`.

mod media;
mod paths;
mod transfer;

pub use media::{
    create_android_folder, delete_android_entry, download_android_media_to_temp,
    fetch_android_media_preview_bytes, fetch_android_media_thumbnails_batch,
    list_android_documents, load_android_file_bridge_overview,
};
pub use paths::{
    android_root_base_dir, android_storage_roots, parse_android_media_scan, parse_df_k_output,
    resolve_android_dir, sh_single_quote, validate_sdcard_path, ANDROID_DEFAULT_IDOCK_DIR,
    ANDROID_ROOT_DCIM, ANDROID_ROOT_DOCUMENTS, ANDROID_ROOT_DOWNLOAD, ANDROID_ROOT_IDOCK,
    ANDROID_ROOT_SDCARD,
};
pub use transfer::{download_android_file, export_android_dcim_media, upload_files_to_android};
