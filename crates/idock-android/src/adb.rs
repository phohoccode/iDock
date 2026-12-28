//! Pure-Rust ADB smart-socket client (`127.0.0.1:5037`) with zero external runtime
//! requirements for iOS-only users, non-blocking device discovery, pure-Rust `sync:SEND`
//! file deployment, `localabstract:` multi-session tunneling, and explicit user-initiated
//! Wi-Fi TCP/IP and Wireless Debugging pairing.

use idock_core::{ConnectionType, IdockError, Result};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tracing::{debug, info};

pub const DEFAULT_ADB_ADDR: &str = "127.0.0.1:5037";
const ADB_CONNECT_TIMEOUT: Duration = Duration::from_millis(350);
const ADB_CMD_TIMEOUT: Duration = Duration::from_secs(5);
const ADB_SYNC_CHUNK: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdbDeviceState {
    Device,
    Unauthorized,
    Offline,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbDeviceEntry {
    pub serial: String,
    pub state: AdbDeviceState,
    pub connection: ConnectionType,
    pub model: Option<String>,
    pub device_codename: Option<String>,
    pub product: Option<String>,
    pub transport_id: Option<String>,
}

/// Locates an already-installed `adb.exe` on the host without ever downloading external binaries.
pub fn discover_adb_binary(custom_path: Option<&str>) -> Option<PathBuf> {
    if let Some(custom) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Some(p);
        }
    }

    let exe_name = if cfg!(target_os = "windows") {
        "adb.exe"
    } else {
        "adb"
    };

    // 1. Sibling to idock.exe or sibling `platform-tools/adb.exe`
    if let Ok(cur_exe) = std::env::current_exe() {
        if let Some(dir) = cur_exe.parent() {
            let direct = dir.join(exe_name);
            if direct.is_file() {
                return Some(direct);
            }
            let bundled = dir.join("platform-tools").join(exe_name);
            if bundled.is_file() {
                return Some(bundled);
            }
        }
    }

    // 2. iDock managed tools folder (`%LOCALAPPDATA%\iDock\tools\platform-tools\adb.exe`)
    let managed = idock_core::platform_paths::app_data_dir()
        .join("tools")
        .join("platform-tools")
        .join(exe_name);
    if managed.is_file() {
        return Some(managed);
    }

    // 3. System PATH
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // 4. Standard Android SDK location on Windows
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let sdk_adb = PathBuf::from(local_app_data)
            .join("Android")
            .join("Sdk")
            .join("platform-tools")
            .join(exe_name);
        if sdk_adb.is_file() {
            return Some(sdk_adb);
        }
    }

    None
}

/// Pure-Rust client speaking the ADB host/transport TCP protocol (`127.0.0.1:5037`).
#[derive(Debug, Clone)]
pub struct AdbClient {
    addr: String,
    custom_adb_path: Option<String>,
}

impl Default for AdbClient {
    fn default() -> Self {
        Self::new(DEFAULT_ADB_ADDR, None)
    }
}

impl AdbClient {
    pub fn new(addr: impl Into<String>, custom_adb_path: Option<String>) -> Self {
        Self {
            addr: addr.into(),
            custom_adb_path,
        }
    }

    pub fn addr(&self) -> &str {
        &self.addr
    }

    /// Checks whether the ADB server socket is currently reachable without spawning anything.
    pub async fn is_server_running(&self) -> bool {
        tokio::time::timeout(ADB_CONNECT_TIMEOUT, TcpStream::connect(&self.addr))
            .await
            .is_ok_and(|r| r.is_ok())
    }

    /// Ensures the local ADB server is running ONLY if `adb` is already installed on the machine.
    /// Returns `Ok(false)` silently if ADB is not installed (so iOS-only users are never bothered).
    pub async fn ensure_server_if_installed(&self) -> Result<bool> {
        if self.is_server_running().await {
            return Ok(true);
        }
        let Some(adb_bin) = discover_adb_binary(self.custom_adb_path.as_deref()) else {
            return Ok(false);
        };
        start_local_adb_server(&adb_bin).await?;
        Ok(self.is_server_running().await)
    }

    async fn connect_raw(&self) -> Result<TcpStream> {
        let stream = tokio::time::timeout(ADB_CONNECT_TIMEOUT, TcpStream::connect(&self.addr))
            .await
            .map_err(|_| IdockError::Other(format!("ADB server timeout at {}", self.addr)))?
            .map_err(|e| {
                IdockError::Other(format!("ADB server unreachable at {}: {e}", self.addr))
            })?;
        let _ = stream.set_nodelay(true);
        Ok(stream)
    }

    async fn send_command(stream: &mut TcpStream, cmd: &str) -> Result<()> {
        let payload = format!("{:04x}{}", cmd.len(), cmd);
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.write_all(payload.as_bytes()))
            .await
            .map_err(|_| IdockError::Other(format!("ADB write timeout for '{cmd}'")))?
            .map_err(|e| IdockError::Other(format!("ADB write error for '{cmd}': {e}")))?;
        read_adb_status(stream, cmd).await
    }

    /// Executes a host command returning a length-prefixed string (`host:devices-l`, `host:version`, etc.).
    pub async fn host_query(&self, cmd: &str) -> Result<String> {
        let mut stream = self.connect_raw().await?;
        Self::send_command(&mut stream, cmd).await?;
        read_adb_length_prefixed(&mut stream).await
    }

    /// Lists currently attached Android devices over USB and Wi-Fi via `host:devices-l`.
    pub async fn list_devices(&self) -> Result<Vec<AdbDeviceEntry>> {
        let raw = self.host_query("host:devices-l").await?;
        Ok(parse_devices_l(&raw))
    }

    /// Opens an authenticated transport stream bound to `serial`.
    pub async fn open_transport(&self, serial: &str) -> Result<TcpStream> {
        let mut stream = self.connect_raw().await?;
        Self::send_command(&mut stream, &format!("host:transport:{serial}")).await?;
        Ok(stream)
    }

    /// Runs a short shell command on `serial` and returns its UTF-8 stdout.
    pub async fn shell(&self, serial: &str, cmd: &str) -> Result<String> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, &format!("shell:{cmd}")).await?;
        let mut buf = Vec::new();
        tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_to_end(&mut buf))
            .await
            .map_err(|_| IdockError::Other(format!("ADB shell timeout: {cmd}")))?
            .map_err(|e| IdockError::Other(format!("ADB shell read error: {e}")))?;
        Ok(String::from_utf8_lossy(&buf).into_owned())
    }

    /// Spawns a long-running shell process on `serial` (such as `app_process ... scrcpy.Server`)
    /// and returns the live `TcpStream` carrying its stdout/stderr. Dropping the stream stops it.
    pub async fn spawn_shell(&self, serial: &str, cmd: &str) -> Result<TcpStream> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, &format!("shell:{cmd}")).await?;
        Ok(stream)
    }

    /// Connects directly to an Android abstract Unix domain socket (`localabstract:<name>`)
    /// without allocating any host TCP port (enabling unlimited concurrent Android sessions).
    pub async fn connect_localabstract(
        &self,
        serial: &str,
        socket_name: &str,
    ) -> Result<TcpStream> {
        let mut stream = self.open_transport(serial).await?;
        Self::send_command(&mut stream, &format!("localabstract:{socket_name}")).await?;
        Ok(stream)
    }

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

    /// Explicitly switches a USB Android device to ADB over TCP/IP on `port` (default 5555).
    /// MUST ONLY be called in response to an explicit user action!
    pub async fn enable_tcpip(&self, usb_serial: &str, port: u16) -> Result<String> {
        let mut stream = self.open_transport(usb_serial).await?;
        Self::send_command(&mut stream, &format!("tcpip:{port}")).await?;
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(3), stream.read_to_end(&mut out)).await;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    /// Connects ADB server to a wireless endpoint (`<ip>:<port>`, works for both TCP/IP 5555 and
    /// Android 11+ Wireless Debugging TLS ports).
    pub async fn connect_wifi(&self, endpoint: &str) -> Result<String> {
        let reply = self.host_query(&format!("host:connect:{endpoint}")).await?;
        if reply.to_ascii_lowercase().contains("cannot")
            || reply.to_ascii_lowercase().contains("failed")
            || reply.to_ascii_lowercase().contains("unable")
        {
            return Err(IdockError::Other(format!(
                "ADB connect {endpoint} failed: {reply}"
            )));
        }
        Ok(reply)
    }

    /// Disconnects a stale wireless ADB endpoint (`host:disconnect:<endpoint>`).
    /// MUST ONLY be called for endpoints explicitly owned/connected by iDock after verifying
    /// they are currently `offline` (never disconnect Android Studio or external ADB endpoints).
    pub async fn disconnect_wifi(&self, endpoint: &str) -> Result<String> {
        self.host_query(&format!("host:disconnect:{endpoint}"))
            .await
    }

    /// Pairs with an Android 11+ Wireless Debugging pairing service (`<ip>:<pair_port>` + 6-digit code).
    /// MUST ONLY be called when explicitly initiated by the user.
    pub async fn pair_wireless(&self, pair_endpoint: &str, pairing_code: &str) -> Result<String> {
        let reply = self
            .host_query(&format!("host:pair:{pairing_code}:{pair_endpoint}"))
            .await?;
        if !reply.to_ascii_lowercase().contains("successfully") {
            return Err(IdockError::Other(format!(
                "ADB wireless pairing failed: {reply}"
            )));
        }
        Ok(reply)
    }
}

async fn start_local_adb_server(adb_bin: &Path) -> Result<()> {
    info!("Starting local ADB daemon via {}", adb_bin.display());
    let mut cmd = tokio::process::Command::new(adb_bin);
    cmd.arg("start-server")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let status = tokio::time::timeout(Duration::from_secs(8), cmd.status())
        .await
        .map_err(|_| IdockError::Other("Timed out starting local ADB server".into()))?
        .map_err(|e| IdockError::Other(format!("Failed spawning adb start-server: {e}")))?;
    if !status.success() {
        return Err(IdockError::Other(format!(
            "adb start-server exited with status {status}"
        )));
    }
    debug!("Local ADB daemon started cleanly");
    Ok(())
}

async fn read_adb_status(stream: &mut TcpStream, cmd: &str) -> Result<()> {
    let mut status = [0u8; 4];
    tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_exact(&mut status))
        .await
        .map_err(|_| IdockError::Other(format!("ADB status timeout for '{cmd}'")))?
        .map_err(|e| IdockError::Other(format!("ADB status read error for '{cmd}': {e}")))?;
    if &status == b"OKAY" {
        return Ok(());
    }
    if &status == b"FAIL" {
        let reason = read_adb_length_prefixed(stream)
            .await
            .unwrap_or_else(|_| "unknown ADB failure".to_string());
        return Err(IdockError::Other(format!("ADB '{cmd}' failed: {reason}")));
    }
    Err(IdockError::Other(format!(
        "Unexpected ADB status {:?} for '{cmd}'",
        String::from_utf8_lossy(&status)
    )))
}

async fn read_adb_length_prefixed(stream: &mut TcpStream) -> Result<String> {
    let mut len_hex = [0u8; 4];
    tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_exact(&mut len_hex))
        .await
        .map_err(|_| IdockError::Other("ADB length prefix timeout".into()))?
        .map_err(|e| IdockError::Other(format!("ADB length prefix read error: {e}")))?;
    let len_str = std::str::from_utf8(&len_hex)
        .map_err(|_| IdockError::Other("Invalid UTF-8 in ADB length prefix".into()))?;
    let len = usize::from_str_radix(len_str, 16)
        .map_err(|_| IdockError::Other(format!("Invalid hex ADB length '{len_str}'")))?;
    if len > 4 * 1024 * 1024 {
        return Err(IdockError::Other(format!("ADB payload too large: {len}")));
    }
    let mut buf = vec![0u8; len];
    tokio::time::timeout(ADB_CMD_TIMEOUT, stream.read_exact(&mut buf))
        .await
        .map_err(|_| IdockError::Other("ADB payload read timeout".into()))?
        .map_err(|e| IdockError::Other(format!("ADB payload read error: {e}")))?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Parses `host:devices-l` output into structured `AdbDeviceEntry` records.
pub fn parse_devices_l(raw: &str) -> Vec<AdbDeviceEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('*') || trimmed.starts_with("List of devices")
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state_str) = parts.next() else {
            continue;
        };
        let state = match state_str {
            "device" => AdbDeviceState::Device,
            "unauthorized" => AdbDeviceState::Unauthorized,
            "offline" => AdbDeviceState::Offline,
            _ => AdbDeviceState::Other,
        };
        let mut model = None;
        let mut device_codename = None;
        let mut product = None;
        let mut transport_id = None;
        for token in parts {
            if let Some(v) = token.strip_prefix("model:") {
                model = Some(v.replace('_', " "));
            } else if let Some(v) = token.strip_prefix("device:") {
                device_codename = Some(v.to_string());
            } else if let Some(v) = token.strip_prefix("product:") {
                product = Some(v.to_string());
            } else if let Some(v) = token.strip_prefix("transport_id:") {
                transport_id = Some(v.to_string());
            }
        }
        let is_wifi = serial.contains(':') || serial.contains("_adb-tls-connect");
        out.push(AdbDeviceEntry {
            serial: serial.to_string(),
            state,
            connection: if is_wifi {
                ConnectionType::Wifi
            } else {
                ConnectionType::Usb
            },
            model,
            device_codename,
            product,
            transport_id,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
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
                let len =
                    usize::from_str_radix(std::str::from_utf8(&len_buf).unwrap(), 16).unwrap();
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
}
