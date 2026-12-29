use super::{AdbClient, AdbSyncEntry, ADB_CMD_TIMEOUT, ADB_SYNC_CHUNK, ADB_SYNC_IO_TIMEOUT};
use idock_core::{IdockError, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

impl AdbClient {
    /// Queries remote file size on Android via pure-Rust ADB `sync:STAT`.
    pub async fn sync_stat_size(&self, serial: &str, remote_path: &str) -> Result<Option<u32>> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;
        let path_bytes = remote_path.as_bytes();
        let mut req = Vec::with_capacity(8 + path_bytes.len());
        req.extend_from_slice(b"STAT");
        req.extend_from_slice(&(path_bytes.len() as u32).to_le_bytes());
        req.extend_from_slice(path_bytes);
        stream
            .write_all(&req)
            .await
            .map_err(|e| IdockError::Other(format!("ADB sync STAT write failed: {e}")))?;

        let mut resp = [0u8; 16];
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_exact(&mut resp))
            .await
            .map_err(|_| IdockError::Other("ADB sync STAT timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync STAT read failed: {e}")))?;

        if &resp[0..4] != b"STAT" {
            return Ok(None);
        }
        let mode = u32::from_le_bytes([resp[4], resp[5], resp[6], resp[7]]);
        let size = u32::from_le_bytes([resp[8], resp[9], resp[10], resp[11]]);
        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        if mode == 0 {
            Ok(None)
        } else {
            Ok(Some(size))
        }
    }

    /// Uploads `data` to `remote_path` on Android via pure-Rust ADB `sync:SEND` (no external `adb push`).
    pub async fn sync_send(
        &self,
        serial: &str,
        remote_path: &str,
        data: &[u8],
        unix_mode: u32,
    ) -> Result<()> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;

        let spec = format!("{remote_path},{unix_mode}");
        let spec_bytes = spec.as_bytes();
        let mut hdr = Vec::with_capacity(8 + spec_bytes.len());
        hdr.extend_from_slice(b"SEND");
        hdr.extend_from_slice(&(spec_bytes.len() as u32).to_le_bytes());
        hdr.extend_from_slice(spec_bytes);
        stream
            .write_all(&hdr)
            .await
            .map_err(|e| IdockError::Other(format!("ADB sync SEND header failed: {e}")))?;

        for chunk in data.chunks(ADB_SYNC_CHUNK) {
            let mut ch = [0u8; 8];
            ch[0..4].copy_from_slice(b"DATA");
            ch[4..8].copy_from_slice(&(chunk.len() as u32).to_le_bytes());
            stream
                .write_all(&ch)
                .await
                .map_err(|e| IdockError::Other(format!("ADB sync DATA header failed: {e}")))?;
            stream
                .write_all(chunk)
                .await
                .map_err(|e| IdockError::Other(format!("ADB sync DATA body failed: {e}")))?;
        }

        let mtime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0);
        let mut done = [0u8; 8];
        done[0..4].copy_from_slice(b"DONE");
        done[4..8].copy_from_slice(&mtime.to_le_bytes());
        stream
            .write_all(&done)
            .await
            .map_err(|e| IdockError::Other(format!("ADB sync DONE failed: {e}")))?;

        let mut status = [0u8; 8];
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_exact(&mut status))
            .await
            .map_err(|_| IdockError::Other("ADB sync SEND reply timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync SEND reply failed: {e}")))?;

        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        if &status[0..4] == b"OKAY" {
            Ok(())
        } else {
            let err_len = u32::from_le_bytes([status[4], status[5], status[6], status[7]]) as usize;
            let mut msg = vec![0u8; err_len.min(1024)];
            let _ = stream.read_exact(&mut msg).await;
            Err(IdockError::Other(format!(
                "ADB sync SEND failed: {}",
                String::from_utf8_lossy(&msg)
            )))
        }
    }

    /// Lists entries inside `remote_dir` via pure-Rust ADB `sync:LIST` (exact UTF-8 filenames,
    /// zero shell escaping issues).
    pub async fn sync_list(&self, serial: &str, remote_dir: &str) -> Result<Vec<AdbSyncEntry>> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;

        let path_bytes = remote_dir.as_bytes();
        let mut req = Vec::with_capacity(8 + path_bytes.len());
        req.extend_from_slice(b"LIST");
        req.extend_from_slice(&(path_bytes.len() as u32).to_le_bytes());
        req.extend_from_slice(path_bytes);
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(&req))
            .await
            .map_err(|_| IdockError::Other("ADB sync LIST write timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync LIST write failed: {e}")))?;

        let mut entries = Vec::new();
        let mut hdr = [0u8; 20];
        loop {
            tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut hdr[..4]))
                .await
                .map_err(|_| IdockError::Other("ADB sync LIST read timeout".into()))?
                .map_err(|e| IdockError::Other(format!("ADB sync LIST read failed: {e}")))?;

            match &hdr[0..4] {
                b"DENT" => {
                    tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut hdr[4..20]))
                        .await
                        .map_err(|_| IdockError::Other("ADB sync DENT header timeout".into()))?
                        .map_err(|e| {
                            IdockError::Other(format!("ADB sync DENT header failed: {e}"))
                        })?;
                    let mode = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
                    let size = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
                    let mtime = u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]);
                    let name_len =
                        u32::from_le_bytes([hdr[16], hdr[17], hdr[18], hdr[19]]) as usize;
                    if name_len > 4096 {
                        return Err(IdockError::Other(format!(
                            "ADB sync DENT filename too long: {name_len}"
                        )));
                    }
                    let mut name_buf = vec![0u8; name_len];
                    tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut name_buf))
                        .await
                        .map_err(|_| IdockError::Other("ADB sync DENT name timeout".into()))?
                        .map_err(|e| {
                            IdockError::Other(format!("ADB sync DENT name failed: {e}"))
                        })?;
                    let name = String::from_utf8_lossy(&name_buf).into_owned();
                    if name != "." && name != ".." {
                        entries.push(AdbSyncEntry {
                            name,
                            mode,
                            size,
                            mtime,
                        });
                    }
                }
                b"DONE" => {
                    let _ = tokio::time::timeout(
                        Duration::from_millis(500),
                        stream.read_exact(&mut hdr[4..20]),
                    )
                    .await;
                    break;
                }
                b"FAIL" => {
                    let mut len_b = [0u8; 4];
                    let _ = stream.read_exact(&mut len_b).await;
                    let err_len = (u32::from_le_bytes(len_b) as usize).min(1024);
                    let mut msg = vec![0u8; err_len];
                    let _ = stream.read_exact(&mut msg).await;
                    return Err(IdockError::Other(format!(
                        "ADB sync LIST failed: {}",
                        String::from_utf8_lossy(&msg)
                    )));
                }
                other => {
                    return Err(IdockError::Other(format!(
                        "Unexpected ADB sync LIST tag: {:?}",
                        String::from_utf8_lossy(other)
                    )));
                }
            }
        }
        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        Ok(entries)
    }

    /// Streams `remote_path` from Android directly into `writer` via pure-Rust ADB `sync:RECV`
    /// with instant cancellation and chunked byte progress reporting.
    pub async fn sync_recv_to_writer<W, F>(
        &self,
        serial: &str,
        remote_path: &str,
        writer: &mut W,
        cancel: &AtomicBool,
        mut on_chunk: F,
    ) -> Result<u64>
    where
        W: AsyncWrite + Unpin,
        F: FnMut(u64),
    {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;

        let path_bytes = remote_path.as_bytes();
        let mut req = Vec::with_capacity(8 + path_bytes.len());
        req.extend_from_slice(b"RECV");
        req.extend_from_slice(&(path_bytes.len() as u32).to_le_bytes());
        req.extend_from_slice(path_bytes);
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(&req))
            .await
            .map_err(|_| IdockError::Other("ADB sync RECV write timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync RECV write failed: {e}")))?;

        let mut total_written: u64 = 0;
        let mut hdr = [0u8; 8];
        let mut buf = vec![0u8; ADB_SYNC_CHUNK];
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = stream.write_all(b"QUIT\0\0\0\0").await;
                return Err(IdockError::Other("transfer_cancelled".into()));
            }
            tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut hdr))
                .await
                .map_err(|_| IdockError::Other("ADB sync RECV header timeout".into()))?
                .map_err(|e| IdockError::Other(format!("ADB sync RECV header failed: {e}")))?;

            let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
            match &hdr[0..4] {
                b"DATA" => {
                    if len > buf.len() {
                        if len > 4 * 1024 * 1024 {
                            return Err(IdockError::Other(format!(
                                "ADB sync RECV chunk too large: {len}"
                            )));
                        }
                        buf.resize(len, 0);
                    }
                    tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut buf[..len]))
                        .await
                        .map_err(|_| IdockError::Other("ADB sync RECV data timeout".into()))?
                        .map_err(|e| {
                            IdockError::Other(format!("ADB sync RECV data failed: {e}"))
                        })?;
                    writer
                        .write_all(&buf[..len])
                        .await
                        .map_err(|e| IdockError::Other(format!("Local file write failed: {e}")))?;
                    total_written = total_written.saturating_add(len as u64);
                    on_chunk(len as u64);
                }
                b"DONE" => break,
                b"FAIL" => {
                    let err_len = len.min(1024);
                    let mut msg = vec![0u8; err_len];
                    let _ = stream.read_exact(&mut msg).await;
                    return Err(IdockError::Other(format!(
                        "ADB sync RECV failed: {}",
                        String::from_utf8_lossy(&msg)
                    )));
                }
                other => {
                    return Err(IdockError::Other(format!(
                        "Unexpected ADB sync RECV tag: {:?}",
                        String::from_utf8_lossy(other)
                    )));
                }
            }
        }
        writer
            .flush()
            .await
            .map_err(|e| IdockError::Other(format!("Local file flush failed: {e}")))?;
        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        Ok(total_written)
    }

    /// Reads a remote file into memory via ADB `sync:RECV`, rejecting files larger than `max_bytes`.
    pub async fn sync_recv_bounded(
        &self,
        serial: &str,
        remote_path: &str,
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;

        let path_bytes = remote_path.as_bytes();
        let mut req = Vec::with_capacity(8 + path_bytes.len());
        req.extend_from_slice(b"RECV");
        req.extend_from_slice(&(path_bytes.len() as u32).to_le_bytes());
        req.extend_from_slice(path_bytes);
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(&req))
            .await
            .map_err(|_| IdockError::Other("ADB sync RECV write timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync RECV write failed: {e}")))?;

        let mut out = Vec::new();
        let mut hdr = [0u8; 8];
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = stream.write_all(b"QUIT\0\0\0\0").await;
                return Err(IdockError::Other("transfer_cancelled".into()));
            }
            tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut hdr))
                .await
                .map_err(|_| IdockError::Other("ADB sync RECV header timeout".into()))?
                .map_err(|e| IdockError::Other(format!("ADB sync RECV header failed: {e}")))?;

            let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
            match &hdr[0..4] {
                b"DATA" => {
                    if out.len().saturating_add(len) > max_bytes {
                        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
                        return Err(IdockError::Other(format!(
                            "Remote file exceeds preview limit ({max_bytes} bytes)"
                        )));
                    }
                    let start = out.len();
                    out.resize(start + len, 0);
                    tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut out[start..]))
                        .await
                        .map_err(|_| IdockError::Other("ADB sync RECV body timeout".into()))?
                        .map_err(|e| {
                            IdockError::Other(format!("ADB sync RECV body failed: {e}"))
                        })?;
                }
                b"DONE" => break,
                b"FAIL" => {
                    let err_len = len.min(1024);
                    let mut msg = vec![0u8; err_len];
                    let _ = stream.read_exact(&mut msg).await;
                    return Err(IdockError::Other(format!(
                        "ADB sync RECV failed: {}",
                        String::from_utf8_lossy(&msg)
                    )));
                }
                other => {
                    return Err(IdockError::Other(format!(
                        "Unexpected ADB sync RECV tag: {:?}",
                        String::from_utf8_lossy(other)
                    )));
                }
            }
        }
        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        Ok(out)
    }

    /// Streams a local file (`reader`) to `remote_path` on Android via pure-Rust ADB `sync:SEND`
    /// with 64 KiB chunks, cancellation, and progress reporting (zero full-file RAM buffering).
    #[allow(clippy::too_many_arguments)]
    pub async fn sync_send_stream<R, F>(
        &self,
        serial: &str,
        remote_path: &str,
        reader: &mut R,
        unix_mode: u32,
        cancel: &AtomicBool,
        mut on_chunk: F,
    ) -> Result<u64>
    where
        R: AsyncRead + Unpin,
        F: FnMut(u64),
    {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, "sync:").await?;

        let spec = format!("{remote_path},{unix_mode}");
        let spec_bytes = spec.as_bytes();
        let mut hdr = Vec::with_capacity(8 + spec_bytes.len());
        hdr.extend_from_slice(b"SEND");
        hdr.extend_from_slice(&(spec_bytes.len() as u32).to_le_bytes());
        hdr.extend_from_slice(spec_bytes);
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(&hdr))
            .await
            .map_err(|_| IdockError::Other("ADB sync SEND header timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync SEND header failed: {e}")))?;

        let mut buf = vec![0u8; ADB_SYNC_CHUNK];
        let mut total_sent: u64 = 0;
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = stream.write_all(b"QUIT\0\0\0\0").await;
                return Err(IdockError::Other("transfer_cancelled".into()));
            }
            let n = reader
                .read(&mut buf)
                .await
                .map_err(|e| IdockError::Other(format!("Local file read failed: {e}")))?;
            if n == 0 {
                break;
            }
            let mut ch = [0u8; 8];
            ch[0..4].copy_from_slice(b"DATA");
            ch[4..8].copy_from_slice(&(n as u32).to_le_bytes());
            tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.write_all(&ch))
                .await
                .map_err(|_| IdockError::Other("ADB sync DATA header timeout".into()))?
                .map_err(|e| IdockError::Other(format!("ADB sync DATA header failed: {e}")))?;
            tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.write_all(&buf[..n]))
                .await
                .map_err(|_| IdockError::Other("ADB sync DATA body timeout".into()))?
                .map_err(|e| IdockError::Other(format!("ADB sync DATA body failed: {e}")))?;
            total_sent = total_sent.saturating_add(n as u64);
            on_chunk(n as u64);
        }

        let mtime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0);
        let mut done = [0u8; 8];
        done[0..4].copy_from_slice(b"DONE");
        done[4..8].copy_from_slice(&mtime.to_le_bytes());
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(&done))
            .await
            .map_err(|_| IdockError::Other("ADB sync DONE timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync DONE failed: {e}")))?;

        let mut status = [0u8; 8];
        tokio::time::timeout(ADB_SYNC_IO_TIMEOUT, stream.read_exact(&mut status))
            .await
            .map_err(|_| IdockError::Other("ADB sync SEND reply timeout".into()))?
            .map_err(|e| IdockError::Other(format!("ADB sync SEND reply failed: {e}")))?;

        let _ = stream.write_all(b"QUIT\0\0\0\0").await;
        if &status[0..4] == b"OKAY" {
            Ok(total_sent)
        } else {
            let err_len = u32::from_le_bytes([status[4], status[5], status[6], status[7]]) as usize;
            let mut msg = vec![0u8; err_len.min(1024)];
            let _ = stream.read_exact(&mut msg).await;
            Err(IdockError::Other(format!(
                "ADB sync SEND failed: {}",
                String::from_utf8_lossy(&msg)
            )))
        }
    }
}
