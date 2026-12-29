use crate::adb::{AdbClient, DEFAULT_ADB_ADDR};
use chrono::{Local, TimeZone};
use idock_core::{classify_media_kind, IdockConfig, IdockError, MediaItem, Result, ShareableApp};

pub const ANDROID_ROOT_IDOCK: &str = "android:idock";
pub const ANDROID_ROOT_DOWNLOAD: &str = "android:download";
pub const ANDROID_ROOT_DOCUMENTS: &str = "android:documents";
pub const ANDROID_ROOT_DCIM: &str = "android:dcim";
pub const ANDROID_ROOT_SDCARD: &str = "android:sdcard";

pub const ANDROID_DEFAULT_IDOCK_DIR: &str = "/sdcard/Download/iDock";

/// Returns the standard Android shared-storage locations exposed in the `Tệp tin` tab.
pub fn android_storage_roots() -> Vec<ShareableApp> {
    vec![
        ShareableApp {
            bundle_id: ANDROID_ROOT_IDOCK.to_string(),
            display_name: "iDock".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DOWNLOAD.to_string(),
            display_name: "Download".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DOCUMENTS.to_string(),
            display_name: "Documents".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_DCIM.to_string(),
            display_name: "DCIM".to_string(),
        },
        ShareableApp {
            bundle_id: ANDROID_ROOT_SDCARD.to_string(),
            display_name: "Bộ nhớ trong".to_string(),
        },
    ]
}

/// Maps a virtual root identifier (`android:idock`, `android:download`, ...) to its base `/sdcard` path.
pub fn android_root_base_dir(root_id: &str) -> &'static str {
    match root_id {
        ANDROID_ROOT_IDOCK => ANDROID_DEFAULT_IDOCK_DIR,
        ANDROID_ROOT_DOWNLOAD => "/sdcard/Download",
        ANDROID_ROOT_DOCUMENTS => "/sdcard/Documents",
        ANDROID_ROOT_DCIM => "/sdcard/DCIM",
        ANDROID_ROOT_SDCARD => "/sdcard",
        _ => ANDROID_DEFAULT_IDOCK_DIR,
    }
}

/// Resolves a UI directory path (including legacy iOS-style `/Documents/iDock` defaults) into a
/// validated canonical Android path strictly within `/sdcard`.
pub fn resolve_android_dir(root_id: &str, rel_dir: &str) -> Result<String> {
    let trimmed = rel_dir.trim();
    let candidate = if trimmed.is_empty()
        || trimmed == "/Documents"
        || trimmed == "/Documents/iDock"
        || trimmed == "/"
    {
        android_root_base_dir(root_id).to_string()
    } else if let Some(sub) = trimmed.strip_prefix("/Documents/iDock/") {
        format!("{ANDROID_DEFAULT_IDOCK_DIR}/{sub}")
    } else if let Some(sub) = trimmed.strip_prefix("/Documents/") {
        format!("{}/{sub}", android_root_base_dir(root_id))
    } else if trimmed == "/sdcard" || trimmed.starts_with("/sdcard/") {
        trimmed.to_string()
    } else {
        format!(
            "{}/{}",
            android_root_base_dir(root_id).trim_end_matches('/'),
            trimmed.trim_start_matches('/')
        )
    };
    validate_sdcard_path(&candidate, true)
}

/// Validates and normalizes an Android path, guaranteeing it stays strictly inside `/sdcard`
/// with zero `..` traversal or NUL bytes.
pub fn validate_sdcard_path(raw: &str, allow_root: bool) -> Result<String> {
    if raw.contains('\0') {
        return Err(IdockError::Other("Invalid NUL byte in Android path".into()));
    }
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                return Err(IdockError::Other(
                    "Path traversal ('..') is not allowed on Android storage".into(),
                ));
            }
            other => parts.push(other),
        }
    }
    if parts.first().copied() != Some("sdcard") {
        return Err(IdockError::Other(format!(
            "Android file operations are restricted to /sdcard (got '{raw}')"
        )));
    }
    if !allow_root && parts.len() < 2 {
        return Err(IdockError::Other(
            "Cannot modify or delete /sdcard root directly".into(),
        ));
    }
    Ok(format!("/{}", parts.join("/")))
}

/// Safely single-quote escapes an argument for Android `/system/bin/sh`.
pub fn sh_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

pub(super) fn format_unix_label(ts: i64) -> String {
    if ts <= 0 {
        return String::new();
    }
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_default()
}

pub(super) fn is_wifi_serial(serial: &str) -> bool {
    serial.contains(':') || serial.contains("_adb-tls-connect")
}

/// Parses Android `df -k /sdcard` output into `(total_bytes, free_bytes)`.
pub fn parse_df_k_output(raw: &str) -> (u64, u64) {
    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        // Toybox/Busybox `df -k`: Filesystem 1K-blocks Used Available Use% Mounted
        if cols.len() >= 4 {
            if let (Ok(total_kb), Ok(avail_kb)) = (cols[1].parse::<u64>(), cols[3].parse::<u64>()) {
                return (total_kb.saturating_mul(1024), avail_kb.saturating_mul(1024));
            }
        }
        // Wrapped line case where filesystem name was printed on previous line
        if cols.len() >= 3 {
            if let (Ok(total_kb), Ok(avail_kb)) = (cols[0].parse::<u64>(), cols[2].parse::<u64>()) {
                return (total_kb.saturating_mul(1024), avail_kb.saturating_mul(1024));
            }
        }
    }
    (0, 0)
}

/// Parses `stat -c '%Y|%s|%n'` lines emitted by the Android `/sdcard/DCIM` + `/sdcard/Pictures` scan.
pub fn parse_android_media_scan(raw: &str) -> Vec<MediaItem> {
    let mut items = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.splitn(3, '|');
        let (Some(mtime_s), Some(size_s), Some(path_s)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let remote_path = path_s.trim();
        if !remote_path.starts_with("/sdcard/") || remote_path.contains("/.") {
            continue;
        }
        let name = remote_path.rsplit('/').next().unwrap_or(remote_path);
        let Some(kind) = classify_media_kind(name) else {
            continue;
        };
        let modified_unix = mtime_s.trim().parse::<i64>().unwrap_or(0);
        let size_bytes = size_s.trim().parse::<u64>().unwrap_or(0);
        items.push(MediaItem {
            remote_path: remote_path.to_string(),
            name: name.to_string(),
            size_bytes,
            modified_unix,
            modified_label: format_unix_label(modified_unix),
            kind,
        });
    }
    items.sort_by(|a, b| {
        b.modified_unix
            .cmp(&a.modified_unix)
            .then_with(|| b.name.cmp(&a.name))
    });
    items
}

pub(super) async fn connect_adb(config: &IdockConfig) -> Result<AdbClient> {
    let adb = AdbClient::new(DEFAULT_ADB_ADDR, config.adb_path.clone());
    if !adb.ensure_server_if_installed().await? {
        return Err(IdockError::Other(
            "Không tìm thấy ADB (Android Platform Tools). Cài ADB hoặc chạy `idock doctor --fix`."
                .into(),
        ));
    }
    Ok(adb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use idock_core::MediaKind;

    #[test]
    fn validates_sdcard_paths_and_blocks_traversal_and_system_roots() {
        assert_eq!(
            validate_sdcard_path("/sdcard/Download/iDock/test.pdf", false).unwrap(),
            "/sdcard/Download/iDock/test.pdf"
        );
        assert!(validate_sdcard_path("/sdcard/../etc/passwd", false).is_err());
        assert!(validate_sdcard_path("/data/local/tmp/foo", false).is_err());
        assert!(validate_sdcard_path("/sdcard", false).is_err());
        assert_eq!(validate_sdcard_path("/sdcard", true).unwrap(), "/sdcard");

        // Legacy iOS default `/Documents/iDock` maps cleanly to Android iDock folder
        assert_eq!(
            resolve_android_dir(ANDROID_ROOT_IDOCK, "/Documents/iDock").unwrap(),
            "/sdcard/Download/iDock"
        );
        assert_eq!(
            resolve_android_dir(ANDROID_ROOT_DOWNLOAD, "/Documents").unwrap(),
            "/sdcard/Download"
        );
    }

    #[test]
    fn parses_android_df_k_and_media_scan_newest_first() {
        let df_sample = "\
Filesystem     1K-blocks     Used Available Use% Mounted on
/dev/fuse      115800000 42300000  73500000  37% /storage/emulated
";
        let (total, free) = parse_df_k_output(df_sample);
        assert_eq!(total, 115_800_000 * 1024);
        assert_eq!(free, 73_500_000 * 1024);

        let scan_sample = "\
1700000100|4200000|/sdcard/DCIM/Camera/IMG_20260101_100000.jpg
1700000200|15800000|/sdcard/DCIM/Camera/VID_20260101_100100.mp4
1700000250|22400000|/sdcard/Movies/ScreenRecording_01.mp4
1700000300|1200|/sdcard/DCIM/.thumbnails/123.jpg
1700000400|500|/sdcard/DCIM/Camera/note.txt
";
        let items = parse_android_media_scan(scan_sample);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "ScreenRecording_01.mp4");
        assert_eq!(items[0].kind, MediaKind::Video);
        assert_eq!(items[1].name, "VID_20260101_100100.mp4");
        assert_eq!(items[1].kind, MediaKind::Video);
        assert_eq!(items[2].name, "IMG_20260101_100000.jpg");
        assert_eq!(items[2].kind, MediaKind::Photo);
    }

    #[test]
    fn single_quote_escaping_handles_spaces_and_apostrophes() {
        assert_eq!(
            sh_single_quote("/sdcard/Download/My 'File' (1).jpg"),
            "'/sdcard/Download/My '\\''File'\\'' (1).jpg'"
        );
    }
}
