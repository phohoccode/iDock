use crate::dto::{FileOverviewResponseDto, FileTargetDto};
use crate::state::DesktopAppState;
use idock_core::{MediaItem, RemoteFileEntry, TransferSummary};
use idock_window::{
    open_file_with_default_app, open_folder_in_explorer, pick_files_dialog, pick_folder_dialog,
    HubBackendCallbacks,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

fn read_local_exported_map(dir: &Path) -> HashMap<String, u64> {
    let mut map = HashMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return map;
    };
    for entry in rd.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    map.insert(name.to_string(), meta.len());
                }
            }
        }
    }
    map
}

#[tauri::command]
pub async fn load_file_overview(
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    invalidate_cache: bool,
) -> Result<FileOverviewResponseDto, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;

    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;
    let export_dir = st.export_dir_path();
    let platform = resolved.platform;
    let transport_id = resolved.transport_id.clone();

    let (overview, local_exported_files) = tokio::task::spawn_blocking(move || {
        if invalidate_cache {
            st.callbacks.invalidate_file_bridge_cache();
        }
        let ov = st
            .callbacks
            .load_file_bridge_overview(&cfg, platform, Some(&transport_id))
            .map_err(|e| e.to_string())?;
        let exported = read_local_exported_map(&export_dir);
        Ok::<_, String>((ov, exported))
    })
    .await
    .map_err(|e| e.to_string())??;

    Ok(FileOverviewResponseDto {
        target: resolved,
        overview,
        local_exported_files,
    })
}

#[tauri::command]
pub async fn list_app_documents(
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    bundle_id: String,
    rel_dir: String,
) -> Result<Vec<RemoteFileEntry>, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;

    tokio::task::spawn_blocking(move || {
        st.callbacks
            .list_app_documents(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                &bundle_id,
                &rel_dir,
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn export_dcim_media(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    items: Vec<MediaItem>,
    skip_existing: bool,
) -> Result<TransferSummary, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;
    let dest_dir = st.export_dir_path();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = Some(cancel.clone());
    }

    let app_cb = app.clone();
    let res = tokio::task::spawn_blocking(move || {
        st.callbacks
            .export_dcim_media(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                items,
                dest_dir,
                skip_existing,
                cancel,
                Arc::new(move |prog| {
                    let _ = app_cb.emit("idock://transfer-progress", &prog);
                }),
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = None;
    }
    res
}

#[tauri::command]
pub async fn download_app_file(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    bundle_id: String,
    remote_path: String,
    size_bytes: u64,
) -> Result<TransferSummary, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;
    let dest_dir = st.export_dir_path();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = Some(cancel.clone());
    }

    let app_cb = app.clone();
    let res = tokio::task::spawn_blocking(move || {
        st.callbacks
            .download_app_file(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                bundle_id,
                remote_path,
                size_bytes,
                dest_dir,
                cancel,
                Arc::new(move |prog| {
                    let _ = app_cb.emit("idock://transfer-progress", &prog);
                }),
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = None;
    }
    res
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn upload_files(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    bundle_id: String,
    app_display_name: String,
    remote_dir: String,
    local_paths: Vec<String>,
) -> Result<TransferSummary, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;
    let paths: Vec<PathBuf> = local_paths.into_iter().map(PathBuf::from).collect();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = Some(cancel.clone());
    }

    let app_cb = app.clone();
    let res = tokio::task::spawn_blocking(move || {
        st.callbacks
            .upload_files_to_app(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                bundle_id,
                app_display_name,
                remote_dir,
                paths,
                cancel,
                Arc::new(move |prog| {
                    let _ = app_cb.emit("idock://transfer-progress", &prog);
                }),
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Ok(mut g) = state.transfer_cancel.lock() {
        *g = None;
    }
    res
}

#[tauri::command]
pub async fn create_app_folder(
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    bundle_id: String,
    parent_dir: String,
    folder_name: String,
) -> Result<String, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;

    tokio::task::spawn_blocking(move || {
        st.callbacks
            .create_app_folder(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                &bundle_id,
                &parent_dir,
                &folder_name,
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn delete_app_entry(
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    bundle_id: String,
    remote_path: String,
    is_dir: bool,
) -> Result<(), String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;

    tokio::task::spawn_blocking(move || {
        st.callbacks
            .delete_app_entry(
                &cfg,
                resolved.platform,
                Some(&resolved.transport_id),
                &bundle_id,
                &remote_path,
                is_dir,
            )
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn open_media_external(
    state: State<'_, Arc<DesktopAppState>>,
    target: FileTargetDto,
    item: MediaItem,
) -> Result<String, String> {
    let resolved =
        state.resolve_file_bridge_target(target.physical_id.as_deref(), target.transport_mode)?;
    let st = state.inner().clone();
    let mut cfg = st.config_clone();
    cfg.file_bridge_transport = target.transport_mode;

    let path = tokio::task::spawn_blocking(move || {
        st.callbacks
            .download_media_to_temp(&cfg, resolved.platform, Some(&resolved.transport_id), &item)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())??;

    open_file_with_default_app(&path);
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    open_folder_in_explorer(Path::new(&path));
    Ok(())
}

#[tauri::command]
pub async fn pick_export_folder(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<Option<String>, String> {
    let lang = state.resolved_lang();
    let title = lang
        .pick(
            "Chọn thư mục lưu tệp & ảnh từ điện thoại",
            "Select Export Folder",
        )
        .to_string();
    let picked = tokio::task::spawn_blocking(move || pick_folder_dialog(&title))
        .await
        .map_err(|e| e.to_string())?;
    if let Some(dir) = picked {
        let dir_str = dir.to_string_lossy().to_string();
        if let Ok(mut cfg) = state.config.lock() {
            cfg.file_bridge_export_dir = Some(dir_str.clone());
            let _ = cfg.save();
        }
        return Ok(Some(dir_str));
    }
    Ok(None)
}

#[tauri::command]
pub async fn pick_upload_files(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<Vec<String>, String> {
    let lang = state.resolved_lang();
    let title = lang
        .pick(
            "Chọn tệp để gửi sang điện thoại",
            "Select Files to Send to Phone",
        )
        .to_string();
    let paths = tokio::task::spawn_blocking(move || pick_files_dialog(&title))
        .await
        .map_err(|e| e.to_string())?;
    Ok(paths
        .into_iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect())
}

#[tauri::command]
pub async fn cancel_transfer(state: State<'_, Arc<DesktopAppState>>) -> Result<(), String> {
    if let Ok(g) = state.transfer_cancel.lock() {
        if let Some(flag) = g.as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn list_local_exported_files(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<HashMap<String, u64>, String> {
    let dir = state.export_dir_path();
    tokio::task::spawn_blocking(move || read_local_exported_map(&dir))
        .await
        .map_err(|e| e.to_string())
}
