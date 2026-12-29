use super::*;
use std::sync::atomic::AtomicBool;
use tokio::net::TcpListener;

#[test]
fn parses_devices_l_usb_wifi_tls_and_unauthorized_accurately() {
    let sample = "\
R58M123456A            device product:panther model:Pixel_7 device:panther transport_id:1
192.168.1.42:5555      device product:panther model:Pixel_7 device:panther transport_id:2
adb-R58M123456A-abc._adb-tls-connect._tcp device product:panther model:Pixel_7 device:panther transport_id:3
RFCW999999B            unauthorized transport_id:4
";
    let devs = parse_devices_l(sample);
    assert_eq!(devs.len(), 4);
    assert_eq!(devs[0].connection, ConnectionType::Usb);
    assert_eq!(devs[0].state, AdbDeviceState::Device);
    assert_eq!(devs[0].model.as_deref(), Some("Pixel 7"));
    assert_eq!(devs[1].connection, ConnectionType::Wifi);
    assert_eq!(devs[2].connection, ConnectionType::Wifi);
    assert_eq!(devs[3].state, AdbDeviceState::Unauthorized);
}

#[tokio::test]
async fn mock_adb_tcp_server_round_trips_devices_and_shell() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        for _ in 0..2 {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut len_buf = [0u8; 4];
            sock.read_exact(&mut len_buf).await.unwrap();
            let len = usize::from_str_radix(std::str::from_utf8(&len_buf).unwrap(), 16).unwrap();
            let mut cmd_buf = vec![0u8; len];
            sock.read_exact(&mut cmd_buf).await.unwrap();
            let cmd = std::str::from_utf8(&cmd_buf).unwrap();
            if cmd == "host:devices-l" {
                let body = "R58M123456A device model:Pixel_9 transport_id:7\n";
                let resp = format!("OKAY{:04x}{body}", body.len());
                sock.write_all(resp.as_bytes()).await.unwrap();
            } else if cmd.starts_with("host:transport:") {
                sock.write_all(b"OKAY").await.unwrap();
                let mut l2 = [0u8; 4];
                sock.read_exact(&mut l2).await.unwrap();
                let n2 = usize::from_str_radix(std::str::from_utf8(&l2).unwrap(), 16).unwrap();
                let mut c2 = vec![0u8; n2];
                sock.read_exact(&mut c2).await.unwrap();
                assert!(std::str::from_utf8(&c2).unwrap().starts_with("shell:"));
                sock.write_all(b"OKAYR58M123456A\n").await.unwrap();
            }
        }
    });

    let client = AdbClient::new(addr, None);
    let devs = client.list_devices().await.unwrap();
    assert_eq!(devs.len(), 1);
    assert_eq!(devs[0].serial, "R58M123456A");
    assert_eq!(devs[0].model.as_deref(), Some("Pixel 9"));

    let out = client
        .shell("R58M123456A", "getprop ro.serialno")
        .await
        .unwrap();
    assert_eq!(out.trim(), "R58M123456A");
}

#[tokio::test]
async fn mock_adb_sync_round_trips_list_recv_and_send_stream() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();

    tokio::spawn(async move {
        for _ in 0..3 {
            let (mut sock, _) = listener.accept().await.unwrap();
            // 1. host:transport:<serial>
            let mut l1 = [0u8; 4];
            sock.read_exact(&mut l1).await.unwrap();
            let n1 = usize::from_str_radix(std::str::from_utf8(&l1).unwrap(), 16).unwrap();
            let mut c1 = vec![0u8; n1];
            sock.read_exact(&mut c1).await.unwrap();
            sock.write_all(b"OKAY").await.unwrap();
            // 2. sync:
            let mut l2 = [0u8; 4];
            sock.read_exact(&mut l2).await.unwrap();
            let n2 = usize::from_str_radix(std::str::from_utf8(&l2).unwrap(), 16).unwrap();
            let mut c2 = vec![0u8; n2];
            sock.read_exact(&mut c2).await.unwrap();
            assert_eq!(&c2, b"sync:");
            sock.write_all(b"OKAY").await.unwrap();
            // 3. sync request header
            let mut req = [0u8; 8];
            sock.read_exact(&mut req).await.unwrap();
            let arg_len = u32::from_le_bytes([req[4], req[5], req[6], req[7]]) as usize;
            let mut arg = vec![0u8; arg_len];
            sock.read_exact(&mut arg).await.unwrap();
            match &req[0..4] {
                b"LIST" => {
                    // Emit 1 dir ("Docs") and 1 file ("hello.txt") then DONE
                    for (name, mode, size) in [
                        ("Docs", 0o040755u32, 0u32),
                        ("hello.txt", 0o100644u32, 5u32),
                    ] {
                        let mut pkt = Vec::new();
                        pkt.extend_from_slice(b"DENT");
                        pkt.extend_from_slice(&mode.to_le_bytes());
                        pkt.extend_from_slice(&size.to_le_bytes());
                        pkt.extend_from_slice(&1700000000u32.to_le_bytes());
                        pkt.extend_from_slice(&(name.len() as u32).to_le_bytes());
                        pkt.extend_from_slice(name.as_bytes());
                        sock.write_all(&pkt).await.unwrap();
                    }
                    let mut done = [0u8; 20];
                    done[0..4].copy_from_slice(b"DONE");
                    sock.write_all(&done).await.unwrap();
                }
                b"RECV" => {
                    let payload = b"hello android sync";
                    sock.write_all(b"DATA").await.unwrap();
                    sock.write_all(&(payload.len() as u32).to_le_bytes())
                        .await
                        .unwrap();
                    sock.write_all(payload).await.unwrap();
                    sock.write_all(b"DONE\0\0\0\0").await.unwrap();
                }
                b"SEND" => {
                    let mut received = Vec::new();
                    loop {
                        let mut ch = [0u8; 8];
                        sock.read_exact(&mut ch).await.unwrap();
                        if &ch[0..4] == b"DATA" {
                            let n = u32::from_le_bytes([ch[4], ch[5], ch[6], ch[7]]) as usize;
                            let mut b = vec![0u8; n];
                            sock.read_exact(&mut b).await.unwrap();
                            received.extend_from_slice(&b);
                        } else if &ch[0..4] == b"DONE" {
                            break;
                        }
                    }
                    assert_eq!(received, b"upload payload");
                    sock.write_all(b"OKAY\0\0\0\0").await.unwrap();
                }
                other => panic!("unexpected sync tag {other:?}"),
            }
        }
    });

    let client = AdbClient::new(addr, None);
    let entries = client
        .sync_list("SER1", "/sdcard/Download/iDock")
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries[0].is_dir());
    assert_eq!(entries[0].name, "Docs");
    assert!(!entries[1].is_dir());
    assert_eq!(entries[1].name, "hello.txt");

    let cancel = AtomicBool::new(false);
    let mut sink = Vec::new();
    let n = client
        .sync_recv_to_writer(
            "SER1",
            "/sdcard/Download/iDock/hello.txt",
            &mut sink,
            &cancel,
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(n, 18);
    assert_eq!(sink, b"hello android sync");

    let mut src = std::io::Cursor::new(b"upload payload".to_vec());
    let sent = client
        .sync_send_stream(
            "SER1",
            "/sdcard/Download/iDock/up.txt",
            &mut src,
            0o644,
            &cancel,
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(sent, 14);
}
