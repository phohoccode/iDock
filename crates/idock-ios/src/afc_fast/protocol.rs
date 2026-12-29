use idevice::services::afc::opcode::{AfcFopenMode, AfcOpcode};
use idevice::services::afc::packet::AfcPacketHeader;
use idevice::services::afc::{AfcClient, MAGIC};
use idevice::{Idevice, ReadWrite};
use idock_core::{IdockError, Result};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

static NEXT_FAST_PKT_NUM: AtomicU64 = AtomicU64::new(10_000_000);

#[inline]
pub(super) fn next_pkt_num() -> u64 {
    NEXT_FAST_PKT_NUM.fetch_add(1, Ordering::Relaxed)
}

#[inline]
pub(super) fn encode_header(
    buf: &mut [u8],
    entire_len: u64,
    header_payload_len: u64,
    pkt_num: u64,
    op: AfcOpcode,
) {
    buf[0..8].copy_from_slice(&MAGIC.to_le_bytes());
    buf[8..16].copy_from_slice(&entire_len.to_le_bytes());
    buf[16..24].copy_from_slice(&header_payload_len.to_le_bytes());
    buf[24..32].copy_from_slice(&pkt_num.to_le_bytes());
    buf[32..40].copy_from_slice(&(op as u64).to_le_bytes());
}

pub(super) struct ParsedHeader {
    pub(super) entire_len: u64,
    pub(super) header_payload_len: u64,
    pub(super) op_raw: u64,
}

pub(super) async fn read_afc_header<R: tokio::io::AsyncRead + Unpin>(
    rd: &mut R,
) -> Result<ParsedHeader> {
    let mut raw = [0u8; 40];
    rd.read_exact(&mut raw)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "afc_fast::read_header".into(),
            message: format!("Lỗi đọc gói dữ liệu AFC: {e}"),
        })?;
    let magic = u64::from_le_bytes(raw[0..8].try_into().unwrap());
    if magic != MAGIC {
        return Err(IdockError::Protocol {
            stage: "afc_fast::bad_magic".into(),
            message: format!("Invalid AFC magic: 0x{magic:016X}"),
        });
    }
    let entire_len = u64::from_le_bytes(raw[8..16].try_into().unwrap());
    let header_payload_len = u64::from_le_bytes(raw[16..24].try_into().unwrap());
    let op_raw = u64::from_le_bytes(raw[32..40].try_into().unwrap());
    if header_payload_len < AfcPacketHeader::LEN || entire_len < header_payload_len {
        return Err(IdockError::Protocol {
            stage: "afc_fast::bad_lengths".into(),
            message: format!(
                "Malformed AFC header lengths: entire={entire_len}, hdr={header_payload_len}"
            ),
        });
    }
    Ok(ParsedHeader {
        entire_len,
        header_payload_len,
        op_raw,
    })
}

pub(super) async fn discard_exact<R: tokio::io::AsyncRead + Unpin>(
    rd: &mut R,
    mut remaining: usize,
) -> Result<()> {
    let mut sink = [0u8; 4096];
    while remaining > 0 {
        let n = remaining.min(sink.len());
        rd.read_exact(&mut sink[..n])
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "afc_fast::discard".into(),
                message: e.to_string(),
            })?;
        remaining -= n;
    }
    Ok(())
}

pub(super) async fn afc_open_raw<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    sock: &mut S,
    remote_path: &str,
    mode: AfcFopenMode,
) -> Result<u64> {
    let path_bytes = remote_path.as_bytes();
    // AFC FileOpen header payload: [u64_le mode][path bytes][optional NUL]
    let hdr_len = AfcPacketHeader::LEN + 8 + path_bytes.len() as u64 + 1;
    let mut pkt = Vec::with_capacity(hdr_len as usize);
    pkt.resize(40, 0);
    encode_header(
        &mut pkt,
        hdr_len,
        hdr_len,
        next_pkt_num(),
        AfcOpcode::FileOpen,
    );
    pkt.extend_from_slice(&(mode as u64).to_le_bytes());
    pkt.extend_from_slice(path_bytes);
    pkt.push(0);

    sock.write_all(&pkt)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "afc_fast::open_write".into(),
            message: format!("Không gửi được lệnh mở tệp ({remote_path}): {e}"),
        })?;
    sock.flush().await.map_err(|e| IdockError::Protocol {
        stage: "afc_fast::open_flush".into(),
        message: e.to_string(),
    })?;

    let resp = read_afc_header(sock).await?;
    let extra_hdr = (resp.header_payload_len - AfcPacketHeader::LEN) as usize;
    let body_len = (resp.entire_len - resp.header_payload_len) as usize;
    if resp.op_raw == AfcOpcode::FileOpenRes as u64 && extra_hdr >= 8 {
        let mut fd_bytes = [0u8; 8];
        sock.read_exact(&mut fd_bytes)
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "afc_fast::open_fd".into(),
                message: e.to_string(),
            })?;
        if extra_hdr > 8 {
            discard_exact(sock, extra_hdr - 8).await?;
        }
        if body_len > 0 {
            discard_exact(sock, body_len).await?;
        }
        return Ok(u64::from_le_bytes(fd_bytes));
    }

    // Error status response
    let mut status_code = u64::MAX;
    if extra_hdr >= 8 {
        let mut sb = [0u8; 8];
        sock.read_exact(&mut sb)
            .await
            .map_err(|e| IdockError::Protocol {
                stage: "afc_fast::open_status".into(),
                message: e.to_string(),
            })?;
        status_code = u64::from_le_bytes(sb);
        if extra_hdr > 8 {
            discard_exact(sock, extra_hdr - 8).await?;
        }
    } else if extra_hdr > 0 {
        discard_exact(sock, extra_hdr).await?;
    }
    if body_len > 0 {
        discard_exact(sock, body_len).await?;
    }
    Err(IdockError::Protocol {
        stage: "afc_fast::open_rejected".into(),
        message: format!("Không mở được tệp trên iPhone ({remote_path}): AFC status {status_code}"),
    })
}

pub(super) async fn afc_close_raw<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    sock: &mut S,
    fd: u64,
) -> Result<()> {
    let mut pkt = [0u8; 48];
    encode_header(&mut pkt, 48, 48, next_pkt_num(), AfcOpcode::FileClose);
    pkt[40..48].copy_from_slice(&fd.to_le_bytes());
    sock.write_all(&pkt)
        .await
        .map_err(|e| IdockError::Protocol {
            stage: "afc_fast::close_write".into(),
            message: e.to_string(),
        })?;
    sock.flush().await.map_err(|e| IdockError::Protocol {
        stage: "afc_fast::close_flush".into(),
        message: e.to_string(),
    })?;
    let resp = read_afc_header(sock).await?;
    let rem = (resp.entire_len - AfcPacketHeader::LEN) as usize;
    if rem > 0 {
        discard_exact(sock, rem).await?;
    }
    Ok(())
}

/// Extracts the raw `Box<dyn ReadWrite>` from an `AfcClient`, runs `op`, and restores it cleanly
/// when the protocol stream remains synchronized.
pub(super) async fn with_raw_socket<T, F, Fut>(afc: &mut AfcClient, op: F) -> Result<T>
where
    F: FnOnce(Box<dyn ReadWrite>) -> Fut,
    Fut: std::future::Future<Output = (Option<Box<dyn ReadWrite>>, Result<T>)>,
{
    let udid = afc.idevice.udid().map(ToOwned::to_owned);
    let dummy = Idevice::new(Box::new(DummyRw), "idock");
    let owned_idev = std::mem::replace(&mut afc.idevice, dummy);
    let Some(sock) = owned_idev.get_socket() else {
        return Err(IdockError::Protocol {
            stage: "afc_fast::missing_socket".into(),
            message: "AFC connection socket is already closed".into(),
        });
    };
    let (returned_sock, res) = op(sock).await;
    if let Some(s) = returned_sock {
        let mut restored = Idevice::new(s, "idock");
        if let Some(u) = udid {
            restored.set_udid(u);
        }
        afc.idevice = restored;
    }
    res
}

/// Lightweight dummy `AsyncRead + AsyncWrite` used only during `std::mem::replace` swap.
struct DummyRw;
impl tokio::io::AsyncRead for DummyRw {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        _buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Err(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "AFC socket checked out",
        )))
    }
}
impl tokio::io::AsyncWrite for DummyRw {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        _buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        std::task::Poll::Ready(Err(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "AFC socket checked out",
        )))
    }
    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
}
impl std::fmt::Debug for DummyRw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DummyRw")
    }
}
