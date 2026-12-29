use super::cache::{acquire_warm_session, return_warm_session};
use idevice::services::afc::AfcClient;
use idock_core::{
    sanitize_remote_name, FileBridgeTransportMode, IdockError, RemoteFileEntry, Result,
};
use tracing::warn;

/// Normalizes any relative path inside an app's `House Arrest` container so it is strictly
/// rooted under `/Documents`.
pub fn normalize_documents_path(raw: &str) -> String {
    let trimmed = raw.trim().replace('\\', "/");
    let stripped = trimmed
        .trim_start_matches('/')
        .strip_prefix("Documents")
        .unwrap_or(trimmed.trim_start_matches('/'))
        .trim_start_matches('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in stripped.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            valid => parts.push(valid),
        }
    }
    if parts.is_empty() {
        "/Documents".to_string()
    } else {
        format!("/Documents/{}", parts.join("/"))
    }
}

/// Joins a child name onto a `/Documents/...` base directory safely.
pub fn join_documents_path(parent: &str, child_name: &str) -> Option<String> {
    let clean = sanitize_remote_name(child_name)?;
    let base = normalize_documents_path(parent);
    Some(format!("{base}/{clean}"))
}

/// Lists all files & folders inside an app's `/Documents` (reuses cached HouseArrest session).
pub async fn list_app_documents(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    rel_dir: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let dir_path = normalize_documents_path(rel_dir);
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let mut afc = match sess.take_or_connect_house_arrest(bundle_id).await {
            Ok(a) => a,
            Err(e) if attempt == 0 => {
                warn!("Warm session house_arrest connect failed ({e}); reconnecting once...");
                continue;
            }
            Err(e) => return Err(e),
        };
        match list_app_documents_on_afc(&mut afc, &dir_path).await {
            Ok(entries) => {
                sess.return_house_arrest(bundle_id, afc);
                return_warm_session(sess).await;
                return Ok(entries);
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session list_app_documents failed ({e}); reconnecting once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

async fn list_app_documents_on_afc(
    afc: &mut AfcClient,
    dir_path: &str,
) -> Result<Vec<RemoteFileEntry>> {
    let names = match afc.list_dir(dir_path).await {
        Ok(list) => list,
        Err(_) if dir_path == "/Documents/iDock" => {
            // Auto-create the dedicated `/Documents/iDock` folder on first open so the user
            // always lands in a clean, ready-to-use `iDock` folder without manual setup.
            let _ = afc.mk_dir(dir_path).await;
            afc.list_dir(dir_path)
                .await
                .map_err(|e| IdockError::Protocol {
                    stage: "file_bridge::list_dir".into(),
                    message: format!("Không đọc được thư mục {dir_path}: {e}"),
                })?
        }
        Err(e) => {
            return Err(IdockError::Protocol {
                stage: "file_bridge::list_dir".into(),
                message: format!("Không đọc được thư mục {dir_path}: {e}"),
            })
        }
    };

    let mut entries = Vec::new();
    for name in names {
        if name == "." || name == ".." || name.starts_with('.') {
            continue;
        }
        let full_path = format!("{dir_path}/{name}");
        let Ok(info) = afc.get_file_info(&full_path).await else {
            continue;
        };
        let is_dir = info.st_ifmt == "S_IFDIR";
        let modified_unix = info.modified.and_utc().timestamp();
        let modified_label = info.modified.format("%d/%m/%Y %H:%M").to_string();
        entries.push(RemoteFileEntry {
            path: full_path,
            name,
            is_dir,
            size_bytes: if is_dir { 0 } else { info.size as u64 },
            modified_unix,
            modified_label,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| {
            if a.is_dir {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            } else {
                b.modified_unix
                    .cmp(&a.modified_unix)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }
        })
    });
    Ok(entries)
}

/// Creates a new subfolder inside an app's `/Documents` directory.
pub async fn create_app_folder(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    parent_dir: &str,
    folder_name: &str,
) -> Result<String> {
    let target = join_documents_path(parent_dir, folder_name).ok_or_else(|| {
        IdockError::Other(
            "Tên thư mục không hợp lệ (không được để trống hoặc chứa ký tự đặc biệt).".into(),
        )
    })?;
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let mut afc = match sess.take_or_connect_house_arrest(bundle_id).await {
            Ok(a) => a,
            Err(e) if attempt == 0 => {
                warn!("Warm session create_app_folder connect failed ({e}); retrying once...");
                continue;
            }
            Err(e) => return Err(e),
        };
        let res = afc.mk_dir(&target).await.map_err(|e| IdockError::Protocol {
            stage: "file_bridge::mk_dir".into(),
            message: format!("Không tạo được thư mục mới: {e}"),
        });
        match res {
            Ok(()) => {
                sess.return_house_arrest(bundle_id, afc);
                return_warm_session(sess).await;
                return Ok(target);
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session create_app_folder failed ({e}); retrying once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

/// Deletes a file or directory strictly inside an app's `/Documents/...` container.
pub async fn delete_app_entry(
    usbmuxd_addr: &str,
    target_udid: Option<&str>,
    mode: FileBridgeTransportMode,
    bundle_id: &str,
    remote_path: &str,
    is_dir: bool,
) -> Result<()> {
    let clean = normalize_documents_path(remote_path);
    if clean == "/Documents" {
        return Err(IdockError::Other(
            "Không được phép xóa thư mục gốc Documents.".into(),
        ));
    }
    for attempt in 0..2 {
        let mut sess = acquire_warm_session(usbmuxd_addr, target_udid, mode, attempt > 0).await?;
        let mut afc = match sess.take_or_connect_house_arrest(bundle_id).await {
            Ok(a) => a,
            Err(e) if attempt == 0 => {
                warn!("Warm session delete_app_entry connect failed ({e}); retrying once...");
                continue;
            }
            Err(e) => return Err(e),
        };
        let r = if is_dir {
            afc.remove_all(&clean).await
        } else {
            afc.remove(&clean).await
        };
        let res = r.map_err(|e| IdockError::Protocol {
            stage: "file_bridge::delete".into(),
            message: format!("Không xóa được mục đã chọn: {e}"),
        });
        match res {
            Ok(()) => {
                sess.return_house_arrest(bundle_id, afc);
                return_warm_session(sess).await;
                return Ok(());
            }
            Err(e) if attempt == 0 => {
                warn!("Warm session delete_app_entry failed ({e}); retrying once...");
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_documents_paths_and_prevents_root_escape() {
        assert_eq!(normalize_documents_path(""), "/Documents");
        assert_eq!(normalize_documents_path("/"), "/Documents");
        assert_eq!(normalize_documents_path("/Documents"), "/Documents");
        assert_eq!(
            normalize_documents_path("/Documents/Work/../../secret"),
            "/Documents/secret"
        );
        assert_eq!(
            normalize_documents_path("Work\\Sub\\."),
            "/Documents/Work/Sub"
        );
    }

    #[test]
    fn joins_sanitized_child_names_under_documents() {
        assert_eq!(
            join_documents_path("/Documents/Work", "report.pdf"),
            Some("/Documents/Work/report.pdf".to_string())
        );
        assert_eq!(join_documents_path("/Documents", ".."), None);
    }
}
