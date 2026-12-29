use super::protocol::{
    afc_close_raw, afc_open_raw, discard_exact, encode_header, next_pkt_num, read_afc_header,
    with_raw_socket,
};
use idevice::services::afc::opcode::{AfcFopenMode, AfcOpcode};
use idevice::services::afc::packet::AfcPacketHeader;
use idevice::services::afc::AfcClient;
use idock_core::{IdockError, Result};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::sync::mpsc;

/// Fast 1-RTT small file read (e.g. grid thumbnails & previews) with zero extra EOF round-trip
/// when the returned chunk is shorter than the requested size.
pub(crate) async fn read_afc_file_bounded_fast(
    afc: &mut AfcClient,
    remote_path: &str,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let remote = remote_path.to_string();
    with_raw_socket(afc, |mut sock| async move {
        let fd = match afc_open_raw(&mut sock, &remote, AfcFopenMode::RdOnly).await {
            Ok(fd) => fd,
            Err(e) => {
                // If open was rejected cleanly by AFC status (file doesn't exist), socket is STILL valid!
                let keep = matches!(&e, IdockError::Protocol { stage, .. } if stage == "afc_fast::open_rejected");
                return (if keep { Some(sock) } else { None }, Err(e));
            }
        };

        let chunk_req = max_bytes.clamp(64 * 1024, 512 * 1024);
        let mut out = Vec::new();
        let mut req = [0u8; 56];
        let mut err_out: Option<IdockError> = None;

        loop {
            encode_header(&mut req, 56, 56, next_pkt_num(), AfcOpcode::Read);
            req[40..48].copy_from_slice(&fd.to_le_bytes());
            req[48..56].copy_from_slice(&(chunk_req as u64).to_le_bytes());
            if let Err(e) = sock.write_all(&req).await {
                err_out = Some(IdockError::Protocol {
                    stage: "afc_fast::small_read_wr".into(),
                    message: e.to_string(),
                });
                return (None, Err(err_out.unwrap()));
            }
            if let Err(e) = sock.flush().await {
                return (
                    None,
                    Err(IdockError::Protocol {
                        stage: "afc_fast::small_read_flush".into(),
                        message: e.to_string(),
                    }),
                );
            }
            let resp = match read_afc_header(&mut sock).await {
                Ok(h) => h,
                Err(e) => return (None, Err(e)),
            };
            let extra_hdr = (resp.header_payload_len - AfcPacketHeader::LEN) as usize;
            let body_len = (resp.entire_len - resp.header_payload_len) as usize;
            if extra_hdr > 0 {
                if let Err(e) = discard_exact(&mut sock, extra_hdr).await {
                    return (None, Err(e));
                }
            }
            if resp.op_raw == AfcOpcode::Status as u64 {
                if body_len > 0 && discard_exact(&mut sock, body_len).await.is_err() {
                    return (
                        None,
                        Err(IdockError::Protocol {
                            stage: "afc_fast::small_read_status".into(),
                            message: "AFC status error".into(),
                        }),
                    );
                }
                break;
            }
            if body_len == 0 {
                break;
            }
            if out.len().saturating_add(body_len) > max_bytes {
                if discard_exact(&mut sock, body_len).await.is_err() {
                    return (
                        None,
                        Err(IdockError::Other(
                            "Tệp quá lớn để xem trước nhanh — bấm \"Mở ngoài\" để xem.".into(),
                        )),
                    );
                }
                err_out = Some(IdockError::Other(
                    "Tệp quá lớn để xem trước nhanh — bấm \"Mở ngoài\" để xem.".into(),
                ));
                break;
            }
            let start = out.len();
            out.resize(start + body_len, 0);
            if let Err(e) = sock.read_exact(&mut out[start..]).await {
                return (
                    None,
                    Err(IdockError::Protocol {
                        stage: "afc_fast::small_read_body".into(),
                        message: e.to_string(),
                    }),
                );
            }
            // Short read means EOF immediately — saves an entire RTT on every thumbnail!
            if body_len < chunk_req {
                break;
            }
        }

        if afc_close_raw(&mut sock, fd).await.is_err() {
            return (None, err_out.map(Err).unwrap_or(Ok(out)));
        }
        match err_out {
            Some(e) => (Some(sock), Err(e)),
            None => (Some(sock), Ok(out)),
        }
    })
    .await
}

/// Pipelined AFC -> Local File downloader with overlapped async disk writer, recycled buffers,
/// and NTFS `set_len` pre-allocation.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn fast_stream_afc_to_local<F>(
    afc: &mut AfcClient,
    remote_path: &str,
    local_path: &Path,
    expected_size: u64,
    chunk_bytes: usize,
    pipeline_depth: usize,
    cancel: &AtomicBool,
    mut on_chunk: F,
) -> Result<bool>
where
    F: FnMut(u64),
{
    let remote = remote_path.to_string();
    let local = local_path.to_path_buf();
    let depth = pipeline_depth.clamp(1, 4);

    // Pre-create & pre-allocate local file before checking out AFC socket
    let file = tokio::fs::File::create(&local)
        .await
        .map_err(IdockError::Io)?;
    if expected_size > 0 {
        let _ = file.set_len(expected_size).await;
    }

    with_raw_socket(afc, |mut sock| async move {
        let fd = match afc_open_raw(&mut sock, &remote, AfcFopenMode::RdOnly).await {
            Ok(fd) => fd,
            Err(e) => {
                let keep = matches!(&e, IdockError::Protocol { stage, .. } if stage == "afc_fast::open_rejected");
                return (if keep { Some(sock) } else { None }, Err(e));
            }
        };

        // Overlapped async disk writer with recycled buffers (0 steady-state allocs)
        let (disk_tx, mut disk_rx) = mpsc::channel::<Vec<u8>>(depth + 1);
        let (recycle_tx, mut recycle_rx) = mpsc::channel::<Vec<u8>>(depth + 2);
        for _ in 0..(depth + 2) {
            let _ = recycle_tx.try_send(vec![0u8; chunk_bytes]);
        }

        let disk_task = tokio::spawn(async move {
            let mut writer = BufWriter::with_capacity(chunk_bytes.min(1024 * 1024), file);
            while let Some(buf) = disk_rx.recv().await {
                if let Err(e) = writer.write_all(&buf).await {
                    return Err(IdockError::Io(e));
                }
                let _ = recycle_tx.try_send(buf);
            }
            writer.flush().await.map_err(IdockError::Io)?;
            Ok::<(), IdockError>(())
        });

        let mut in_flight: usize = 0;
        let mut issued_bytes: u64 = 0;
        let mut eof_reached = false;
        let mut cancelled = false;
        let mut stream_err: Option<IdockError> = None;
        let mut req = [0u8; 56];

        // Prime sliding window with up to `depth` 56-byte Read requests (never fills OS send buf!)
        let issue_one_read = |req_buf: &mut [u8; 56], fd: u64, len: usize| {
            encode_header(req_buf, 56, 56, next_pkt_num(), AfcOpcode::Read);
            req_buf[40..48].copy_from_slice(&fd.to_le_bytes());
            req_buf[48..56].copy_from_slice(&(len as u64).to_le_bytes());
        };

        let can_issue_more = |eof: bool, issued: u64| -> bool {
            if eof {
                return false;
            }
            if expected_size > 0 {
                issued < expected_size
            } else {
                true
            }
        };

        // Initial pipeline fill
        while in_flight < depth && can_issue_more(eof_reached, issued_bytes) {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }
            let req_len = if expected_size > 0 {
                (expected_size - issued_bytes).min(chunk_bytes as u64) as usize
            } else {
                chunk_bytes
            };
            issue_one_read(&mut req, fd, req_len);
            if let Err(e) = sock.write_all(&req).await {
                stream_err = Some(IdockError::Protocol {
                    stage: "afc_fast::dl_req_write".into(),
                    message: e.to_string(),
                });
                break;
            }
            issued_bytes = issued_bytes.saturating_add(req_len as u64);
            in_flight += 1;
        }
        if stream_err.is_none() && in_flight > 0 {
            if let Err(e) = sock.flush().await {
                stream_err = Some(IdockError::Protocol {
                    stage: "afc_fast::dl_req_flush".into(),
                    message: e.to_string(),
                });
            }
        }

        // Main sliding-window pump: drain 1 response -> hand off to disk -> issue next Read
        while stream_err.is_none() && in_flight > 0 {
            let resp = match read_afc_header(&mut sock).await {
                Ok(h) => h,
                Err(e) => {
                    stream_err = Some(e);
                    break;
                }
            };
            in_flight -= 1;

            let extra_hdr = (resp.header_payload_len - AfcPacketHeader::LEN) as usize;
            let body_len = (resp.entire_len - resp.header_payload_len) as usize;
            if extra_hdr > 0 {
                if let Err(e) = discard_exact(&mut sock, extra_hdr).await {
                    stream_err = Some(e);
                    break;
                }
            }

            if resp.op_raw == AfcOpcode::Status as u64 {
                if body_len > 0 {
                    let _ = discard_exact(&mut sock, body_len).await;
                }
                eof_reached = true;
            } else if body_len == 0 {
                eof_reached = true;
            } else {
                let mut buf = recycle_rx
                    .try_recv()
                    .unwrap_or_else(|_| Vec::with_capacity(body_len));
                buf.resize(body_len, 0);
                if let Err(e) = sock.read_exact(&mut buf).await {
                    stream_err = Some(IdockError::Protocol {
                        stage: "afc_fast::dl_body".into(),
                        message: e.to_string(),
                    });
                    break;
                }
                if body_len < chunk_bytes && expected_size == 0 {
                    eof_reached = true;
                }
                if !cancelled {
                    on_chunk(body_len as u64);
                    if disk_tx.send(buf).await.is_err() {
                        stream_err = Some(IdockError::Other("Disk writer closed early".into()));
                        break;
                    }
                }
            }

            if !cancelled && cancel.load(Ordering::Relaxed) {
                cancelled = true;
            }

            // Refill window up to `depth` while not cancelled and not at EOF
            if !cancelled && can_issue_more(eof_reached, issued_bytes) {
                let mut wrote_any = false;
                while in_flight < depth && can_issue_more(eof_reached, issued_bytes) {
                    let req_len = if expected_size > 0 {
                        (expected_size - issued_bytes).min(chunk_bytes as u64) as usize
                    } else {
                        chunk_bytes
                    };
                    issue_one_read(&mut req, fd, req_len);
                    if let Err(e) = sock.write_all(&req).await {
                        stream_err = Some(IdockError::Protocol {
                            stage: "afc_fast::dl_req_write".into(),
                            message: e.to_string(),
                        });
                        break;
                    }
                    issued_bytes = issued_bytes.saturating_add(req_len as u64);
                    in_flight += 1;
                    wrote_any = true;
                }
                if wrote_any && stream_err.is_none() {
                    if let Err(e) = sock.flush().await {
                        stream_err = Some(IdockError::Protocol {
                            stage: "afc_fast::dl_req_flush".into(),
                            message: e.to_string(),
                        });
                        break;
                    }
                }
            }
        }

        // Signal disk writer to flush and finish
        drop(disk_tx);
        let disk_res = match disk_task.await {
            Ok(r) => r,
            Err(e) => Err(IdockError::Other(format!("Disk writer join error: {e}"))),
        };

        if let Some(err) = stream_err {
            return (None, Err(err));
        }

        // Close remote FD cleanly — keeps warm AFC session alive even after user cancel!
        if let Err(e) = afc_close_raw(&mut sock, fd).await {
            return (None, Err(e));
        }

        if let Err(e) = disk_res {
            return (Some(sock), Err(e));
        }
        (Some(sock), Ok(!cancelled))
    })
    .await
}

/// Pipelined Local File -> AFC uploader with overlapped async disk read-ahead, single-buffer
/// zero-copy framing (no 64 KiB slicing, no 3× copies), and deadlock-free split reader/writer.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn fast_stream_local_to_afc<F>(
    afc: &mut AfcClient,
    local_path: &Path,
    remote_path: &str,
    chunk_bytes: usize,
    pipeline_depth: usize,
    cancel: Arc<AtomicBool>,
    mut on_chunk: F,
) -> Result<bool>
where
    F: FnMut(u64) + Send,
{
    let file = tokio::fs::File::open(local_path)
        .await
        .map_err(IdockError::Io)?;
    let remote = remote_path.to_string();
    let depth = pipeline_depth.clamp(1, 3);

    with_raw_socket(afc, |mut sock| async move {
        let fd = match afc_open_raw(&mut sock, &remote, AfcFopenMode::Wr).await {
            Ok(fd) => fd,
            Err(e) => {
                let keep = matches!(&e, IdockError::Protocol { stage, .. } if stage == "afc_fast::open_rejected");
                return (if keep { Some(sock) } else { None }, Err(e));
            }
        };

        // Overlapped async disk reader: reads straight into offset `48..` of pre-allocated
        // AFC Write frame buffers so sender writes `[40B hdr | 8B fd | payload]` with ZERO copy!
        const WRITE_HDR_LEN: usize = 48;
        let (disk_tx, mut disk_rx) = mpsc::channel::<(Vec<u8>, usize)>(depth + 1);
        let (recycle_tx, mut recycle_rx) = mpsc::channel::<Vec<u8>>(depth + 2);
        for _ in 0..(depth + 2) {
            let _ = recycle_tx.try_send(vec![0u8; WRITE_HDR_LEN + chunk_bytes]);
        }

        let cancel_reader = Arc::clone(&cancel);
        let reader_task = tokio::spawn(async move {
            let mut reader = BufReader::with_capacity(chunk_bytes.min(1024 * 1024), file);
            loop {
                if cancel_reader.load(Ordering::Relaxed) {
                    return Ok::<(), IdockError>(());
                }
                let mut buf = match recycle_rx.recv().await {
                    Some(b) => b,
                    None => vec![0u8; WRITE_HDR_LEN + chunk_bytes],
                };
                if buf.len() < WRITE_HDR_LEN + chunk_bytes {
                    buf.resize(WRITE_HDR_LEN + chunk_bytes, 0);
                }
                // Fill up to `chunk_bytes` per AFC Write packet
                let mut filled = 0usize;
                while filled < chunk_bytes {
                    match reader
                        .read(&mut buf[WRITE_HDR_LEN + filled..WRITE_HDR_LEN + chunk_bytes])
                        .await
                    {
                        Ok(0) => break,
                        Ok(n) => filled += n,
                        Err(e) => return Err(IdockError::Io(e)),
                    }
                }
                if filled == 0 {
                    break;
                }
                if disk_tx.send((buf, filled)).await.is_err() {
                    break;
                }
            }
            Ok::<(), IdockError>(())
        });

        // Deadlock-free concurrent pipeline: split socket so `rd` drains 48B Status ACKs while
        // `wr` streams full Write packets up to `depth` in flight!
        let (mut rd, mut wr) = tokio::io::split(sock);
        let (ack_tx, mut ack_rx) = mpsc::channel::<usize>(depth);
        let cancel_wr = Arc::clone(&cancel);

        let write_fut = async {
            let mut cancelled = false;
            while let Some((mut buf, payload_len)) = disk_rx.recv().await {
                if cancel_wr.load(Ordering::Relaxed) {
                    cancelled = true;
                    break;
                }
                // Reserve one in-flight pipeline slot BEFORE sending
                if ack_tx.send(payload_len).await.is_err() {
                    return Err(IdockError::Protocol {
                        stage: "afc_fast::ul_ack_closed".into(),
                        message: "AFC upload reader exited early".into(),
                    });
                }
                let entire_len = (WRITE_HDR_LEN + payload_len) as u64;
                encode_header(
                    &mut buf,
                    entire_len,
                    WRITE_HDR_LEN as u64,
                    next_pkt_num(),
                    AfcOpcode::Write,
                );
                buf[40..48].copy_from_slice(&fd.to_le_bytes());
                wr.write_all(&buf[..WRITE_HDR_LEN + payload_len])
                    .await
                    .map_err(|e| IdockError::Protocol {
                        stage: "afc_fast::ul_write".into(),
                        message: format!("Lỗi ghi tệp sang iPhone: {e}"),
                    })?;
                let _ = recycle_tx.try_send(buf);
            }
            wr.flush().await.map_err(|e| IdockError::Protocol {
                stage: "afc_fast::ul_flush".into(),
                message: e.to_string(),
            })?;
            drop(ack_tx);
            Ok::<bool, IdockError>(cancelled)
        };

        let read_fut = async {
            while let Some(chunk_len) = ack_rx.recv().await {
                let resp = read_afc_header(&mut rd).await?;
                let extra_hdr = (resp.header_payload_len - AfcPacketHeader::LEN) as usize;
                let body_len = (resp.entire_len - resp.header_payload_len) as usize;
                let mut status_code = 0u64;
                if extra_hdr >= 8 {
                    let mut sb = [0u8; 8];
                    rd.read_exact(&mut sb)
                        .await
                        .map_err(|e| IdockError::Protocol {
                            stage: "afc_fast::ul_status".into(),
                            message: e.to_string(),
                        })?;
                    status_code = u64::from_le_bytes(sb);
                    if extra_hdr > 8 {
                        discard_exact(&mut rd, extra_hdr - 8).await?;
                    }
                } else if extra_hdr > 0 {
                    discard_exact(&mut rd, extra_hdr).await?;
                }
                if body_len > 0 {
                    discard_exact(&mut rd, body_len).await?;
                }
                if resp.op_raw == AfcOpcode::Status as u64 && status_code != 0 {
                    return Err(IdockError::Protocol {
                        stage: "afc_fast::ul_status_err".into(),
                        message: format!("iPhone từ chối ghi tệp (AFC status {status_code})"),
                    });
                }
                on_chunk(chunk_len as u64);
            }
            Ok::<(), IdockError>(())
        };

        let pipe_res = tokio::try_join!(write_fut, read_fut);
        let reader_res = match reader_task.await {
            Ok(r) => r,
            Err(e) => Err(IdockError::Other(format!("Disk reader join error: {e}"))),
        };

        let mut sock = rd.unsplit(wr);
        match (pipe_res, reader_res) {
            (Ok((cancelled, ())), Ok(())) => {
                if let Err(e) = afc_close_raw(&mut sock, fd).await {
                    return (None, Err(e));
                }
                (Some(sock), Ok(!cancelled))
            }
            (Err(e), _) => (None, Err(e)),
            (_, Err(e)) => {
                let _ = afc_close_raw(&mut sock, fd).await;
                (Some(sock), Err(e))
            }
        }
    })
    .await
}
