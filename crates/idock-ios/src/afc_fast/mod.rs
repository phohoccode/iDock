//! Zero-copy, sliding-window pipelined AFC transfer engine with overlapped disk I/O.
//!
//! Uses `idevice 0.1.68`'s public `AfcClient::idevice` + `Idevice::get_socket()` / `Idevice::new()`
//! so we eliminate all three `idevice::afc::FileDescriptor` bottlenecks WITHOUT forking `idevice`:
//! 1. **Zero 64 KiB write slicing** and **zero 3× 1 MiB copies per chunk** (reads/writes directly
//!    into pre-allocated recycled buffers on `Box<dyn ReadWrite>`).
//! 2. **True AFC Sliding-Window Pipelining** (`depth = 3` download / `depth = 2` upload via
//!    deadlock-free `tokio::io::split` + `try_join!` + `unsplit`).
//! 3. **Overlapped Disk I/O** via bounded producer/consumer channels + `BufReader`/`BufWriter`
//!    + NTFS `set_len` pre-allocation on downloads.
//! 4. **1-RTT Small File Read** (`read_afc_file_bounded_fast`) that detects EOF on short reads
//!    instead of burning an extra EOF round-trip on every 15 KB thumbnail.

mod ops;
mod protocol;
#[cfg(test)]
mod tests;

pub(crate) use ops::{
    fast_stream_afc_to_local, fast_stream_local_to_afc, read_afc_file_bounded_fast,
};
