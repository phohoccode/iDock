use super::ops::{fast_stream_afc_to_local, fast_stream_local_to_afc, read_afc_file_bounded_fast};
use super::protocol::{encode_header, read_afc_header};
use idevice::services::afc::opcode::{AfcFopenMode, AfcOpcode};
use idevice::services::afc::packet::AfcPacketHeader;
use idevice::services::afc::AfcClient;
use idevice::Idevice;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Minimal mock `afcd` server over `tokio::io::duplex` supporting FileOpen, Read, Write, FileClose.
async fn run_mock_afcd(
    mut srv: tokio::io::DuplexStream,
    mut store: Vec<u8>,
    rtt_delay: Duration,
) -> Vec<u8> {
    let mut cursor = 0usize;
    while let Ok(hdr) = read_afc_header(&mut srv).await {
        let extra_len = (hdr.header_payload_len - AfcPacketHeader::LEN) as usize;
        let body_len = (hdr.entire_len - hdr.header_payload_len) as usize;
        let mut extra = vec![0u8; extra_len];
        if extra_len > 0 && srv.read_exact(&mut extra).await.is_err() {
            break;
        }
        let mut body = vec![0u8; body_len];
        if body_len > 0 && srv.read_exact(&mut body).await.is_err() {
            break;
        }
        if !rtt_delay.is_zero() {
            tokio::time::sleep(rtt_delay).await;
        }

        if hdr.op_raw == AfcOpcode::FileOpen as u64 {
            let mode = u64::from_le_bytes(extra[0..8].try_into().unwrap());
            if mode == AfcFopenMode::Wr as u64 {
                store.clear();
            }
            cursor = 0;
            let mut resp = [0u8; 48];
            encode_header(&mut resp, 48, 48, 1, AfcOpcode::FileOpenRes);
            resp[40..48].copy_from_slice(&42u64.to_le_bytes());
            srv.write_all(&resp).await.unwrap();
            srv.flush().await.unwrap();
        } else if hdr.op_raw == AfcOpcode::Read as u64 {
            let req_len = u64::from_le_bytes(extra[8..16].try_into().unwrap()) as usize;
            let avail = store.len().saturating_sub(cursor).min(req_len);
            let slice = &store[cursor..cursor + avail];
            cursor += avail;
            let mut resp = vec![0u8; 40 + avail];
            encode_header(&mut resp, (40 + avail) as u64, 40, 1, AfcOpcode::Data);
            resp[40..].copy_from_slice(slice);
            srv.write_all(&resp).await.unwrap();
            srv.flush().await.unwrap();
        } else if hdr.op_raw == AfcOpcode::Write as u64 {
            store.extend_from_slice(&body);
            let mut resp = [0u8; 48];
            encode_header(&mut resp, 48, 48, 1, AfcOpcode::Status);
            resp[40..48].copy_from_slice(&0u64.to_le_bytes());
            srv.write_all(&resp).await.unwrap();
            srv.flush().await.unwrap();
        } else if hdr.op_raw == AfcOpcode::FileClose as u64 {
            let mut resp = [0u8; 48];
            encode_header(&mut resp, 48, 48, 1, AfcOpcode::Status);
            resp[40..48].copy_from_slice(&0u64.to_le_bytes());
            srv.write_all(&resp).await.unwrap();
            srv.flush().await.unwrap();
        }
    }
    store
}

#[tokio::test]
async fn pipelined_afc_download_upload_and_small_read_preserve_exact_bytes() {
    let payload: Vec<u8> = (0..(1500 * 1024))
        .map(|i| ((i * 31 + 7) & 0xFF) as u8)
        .collect();
    let (client_stream, server_stream) = tokio::io::duplex(256 * 1024);
    let server_task = tokio::spawn(run_mock_afcd(
        server_stream,
        payload.clone(),
        Duration::from_millis(2),
    ));

    let mut afc = AfcClient::new(Idevice::new(Box::new(client_stream), "test"));
    let tmp_dir = std::env::temp_dir().join("idock_afc_fast_test");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let dl_path = tmp_dir.join("downloaded.bin");
    let cancel = Arc::new(AtomicBool::new(false));

    // 1. Pipelined download (depth = 3, chunk = 256 KiB)
    let mut reported = 0u64;
    let finished = fast_stream_afc_to_local(
        &mut afc,
        "/DCIM/test.bin",
        &dl_path,
        payload.len() as u64,
        256 * 1024,
        3,
        &cancel,
        |n| reported += n,
    )
    .await
    .expect("pipelined download must succeed");
    assert!(finished);
    assert_eq!(reported, payload.len() as u64);
    let dl_bytes = std::fs::read(&dl_path).unwrap();
    assert_eq!(dl_bytes, payload);

    // 2. Pipelined upload (depth = 2, chunk = 256 KiB) on the SAME warm AfcClient!
    let mut ul_reported = 0u64;
    let ul_finished = fast_stream_local_to_afc(
        &mut afc,
        &dl_path,
        "/Documents/uploaded.bin",
        256 * 1024,
        2,
        Arc::clone(&cancel),
        |n| ul_reported += n,
    )
    .await
    .expect("pipelined upload must succeed");
    assert!(ul_finished);
    assert_eq!(ul_reported, payload.len() as u64);

    // 3. Fast 1-RTT small read on the SAME warm AfcClient!
    let small = read_afc_file_bounded_fast(&mut afc, "/Documents/uploaded.bin", 2 * 1024 * 1024)
        .await
        .expect("small fast read must succeed");
    assert_eq!(small, payload);

    drop(afc);
    let uploaded_store = server_task.await.unwrap();
    assert_eq!(uploaded_store, payload);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
