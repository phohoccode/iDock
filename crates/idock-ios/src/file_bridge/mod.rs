//! Native iOS File & Media Bridge (`AFC` + `House Arrest` + `installation_proxy`).
//!
//! Supports three prioritized native transports with a 60-second warm session cache:
//! 1. **USB (`usbmuxd`)** — fastest, works without Developer Mode.
//! 2. **Direct Wi-Fi TCP (`ip:62078` via Apple PairRecord)** — native OS TCP (zero `CdTunnel`
//!    userspace TCP overhead), reaching full 5 GHz LAN throughput (~25–45 MB/s) and parallel `/DCIM` scan.
//! 3. **Encrypted Wi-Fi RSD (`RemotePairing` -> `CdTunnel`)** — automatic fallback when port 62078 is closed.

mod apps;
mod cache;
mod export;
mod overview;
mod thumbs;
mod upload;

pub use apps::{
    create_app_folder, delete_app_entry, join_documents_path, list_app_documents,
    normalize_documents_path,
};
pub use cache::invalidate_file_bridge_cache;
pub use export::{download_app_file, export_dcim_media};
pub use overview::load_file_bridge_overview;
pub use thumbs::{download_media_to_temp, fetch_media_preview_bytes, fetch_media_thumbnails_batch};
pub use upload::upload_files_to_app;
