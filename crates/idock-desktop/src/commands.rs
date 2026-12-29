use crate::dto::{
    ActionResultDto, AudioStateDto, BootstrapStateDto, DoctorSummaryDto, FileOverviewResponseDto,
    FileTargetDto, MergedDeviceDto, SessionsPayloadDto, StartMirrorRequestDto,
};
use crate::state::{ActiveSessionMeta, DesktopAppState};
use idock_core::{
    AudioControlState, ConnectionType, DevicePlatform, HardwareButton, IdockConfig, MediaItem,
    RemoteFileEntry, SessionId, TransferSummary, MAX_CONCURRENT_SESSIONS,
};
use idock_diagnostics::{CheckStatus, FixAction};
use idock_window::{
    open_file_with_default_app, open_folder_in_explorer, pick_files_dialog, pick_folder_dialog,
    HubBackendCallbacks, HubMirrorRequest,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Size, State};

fn emit_sessions(app: &AppHandle, state: &DesktopAppState) {
    let payload = state.sessions_payload();
    let _ = app.emit("idock://sessions-changed", &payload);
}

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
pub async fn get_bootstrap_state(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<BootstrapStateDto, String> {
    let cfg = state.config_clone();
    let resolved_lang = match cfg.language.resolve() {
        idock_core::ResolvedLanguage::Vi => "vi",
        idock_core::ResolvedLanguage::En => "en",
    }
    .to_string();
    let export_dir = state.export_dir_path().to_string_lossy().to_string();
    let state_clone = state.inner().clone();
    let (audio_devices, ffmpeg_available) = tokio::task::spawn_blocking(move || {
        (
            state_clone.callbacks.list_audio_devices(),
            state_clone.callbacks.ffmpeg_available(),
        )
    })
    .await
    .unwrap_or_default();

    let sess = state.sessions_payload();
    Ok(BootstrapStateDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        config: cfg,
        resolved_lang,
        export_dir,
        audio_devices,
        devices: state.devices_dto(),
        sessions: sess.sessions,
        active_session_id: sess.active_session_id,
        ffmpeg_available,
    })
}

#[tauri::command]
pub async fn scan_devices(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<Vec<MergedDeviceDto>, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let raw = tokio::task::spawn_blocking(move || st.callbacks.scan_devices(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(state.update_devices(&raw))
}

#[tauri::command]
pub async fn start_mirror(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    req: StartMirrorRequestDto,
) -> Result<SessionsPayloadDto, Box<ActionResultDto>> {
    // Serialize every connect / auto-switch / disconnect transition so clicking across devices
    // rapidly can never spawn concurrent windows or race teardown.
    let _transition_guard = state.session_transition_lock.lock().await;

    let req_key = if req.kind == "airplay" {
        "__airplay__".to_string()
    } else {
        req.physical_id
            .clone()
            .or_else(|| req.udid.clone())
            .unwrap_or_else(|| req.kind.clone())
    };

    // Idempotent guard: if AirPlay or this physical device already has an active mirror session,
    // simply focus its existing window instead of spawning a duplicate session.
    let existing_sid = state.sessions.lock().ok().and_then(|map| {
        map.values()
            .find(|m| {
                if req.kind == "airplay" {
                    m.physical_id == "__airplay__" || m.udid == "__airplay__"
                } else {
                    !req_key.is_empty() && (m.physical_id == req_key || m.udid == req_key)
                }
            })
            .map(|m| m.session_id)
    });
    if let Some(sid) = existing_sid {
        if let Ok(mut active) = state.active_session_id.lock() {
            *active = Some(sid);
        }
        state.mirror_mgr.focus_session(sid);
        emit_sessions(&app, &state);
        return Ok(state.sessions_payload());
    }

    // Guard against concurrent launches while a transition is in progress
    {
        let mut connecting = state.connecting_keys.lock().map_err(|e| {
            Box::new(ActionResultDto {
                ok: false,
                message: e.to_string(),
                error: None,
            })
        })?;
        if !connecting.is_empty() || !connecting.insert(req_key.clone()) {
            return Ok(state.sessions_payload());
        }
    }

    // Single-Active-Session Auto-Switch: cleanly close any existing mirror window and wait for
    // full teardown + resource settle before starting the newly selected device.
    if MAX_CONCURRENT_SESSIONS <= 1 && state.active_session_count() > 0 {
        let _removed = state.drain_all_session_meta();
        emit_sessions(&app, &state);
        let closed_windows = state.mirror_mgr.close_all_and_wait().await;
        if closed_windows > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(180)).await;
        }
    }

    let hub_req = match req.kind.as_str() {
        "airplay" => HubMirrorRequest::AirPlayViewOnly,
        "device" => HubMirrorRequest::Device {
            udid: req.udid.unwrap_or_default(),
            platform: req.platform.unwrap_or(DevicePlatform::Ios),
            physical_id: req.physical_id.unwrap_or_default(),
            transport_id: req.transport_id,
            connection: req.connection.unwrap_or(ConnectionType::Usb),
            ip: req.ip,
        },
        _ => HubMirrorRequest::AutoBest,
    };

    let st = state.inner().clone();
    let cfg = st.config_clone();
    let active_count = if MAX_CONCURRENT_SESSIONS <= 1 {
        1
    } else {
        st.active_session_count().saturating_add(1)
    };
    let clipboard_guard = st.clipboard_guard.clone();

    let launch_res = tokio::task::spawn_blocking(move || {
        st.callbacks
            .start_mirror_with_context(hub_req, &cfg, active_count, Some(clipboard_guard))
    })
    .await;

    // Clear connecting lock regardless of outcome
    if let Ok(mut connecting) = state.connecting_keys.lock() {
        connecting.remove(&req_key);
    }

    let mut launch = match launch_res {
        Ok(Ok(l)) => l,
        Ok(Err(e)) => {
            let raw = e.to_string();
            let loc = state.localize_err(&raw);
            return Err(Box::new(ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }));
        }
        Err(e) => {
            let raw = e.to_string();
            let loc = state.localize_err(&raw);
            return Err(Box::new(ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }));
        }
    };

    // Ensure clipboard guard is wired into the floating PhoneWindow too
    if launch.options.clipboard_guard.is_none() {
        launch.options.clipboard_guard = Some(state.clipboard_guard.clone());
    }

    let session_id = launch.session_id;
    let physical_id = launch.physical_id.clone();
    let udid = launch.udid.clone();
    let platform = launch.platform;
    let title = launch.options.title.clone();
    let always_on_top = launch.options.always_on_top;
    let display_power_on = launch.options.initial_display_power_on;
    let telemetry = launch.telemetry.clone();
    let audio_ctrl = launch.audio_ctrl.clone();
    let retry_wifi_notify = launch.retry_wifi_notify.clone();
    let budget_tx = launch.budget_tx.take();
    let resource_lease = launch.resource_lease.take();

    // Register session metadata before opening the native winit/wgpu window
    if let Ok(mut map) = state.sessions.lock() {
        if MAX_CONCURRENT_SESSIONS <= 1 {
            map.clear();
        }
        map.insert(
            session_id,
            ActiveSessionMeta {
                session_id,
                physical_id,
                udid,
                platform,
                title,
                telemetry,
                audio_ctrl,
                retry_wifi_notify,
                budget_tx,
                _resource_lease: resource_lease,
                always_on_top,
                is_landscape: false,
                display_power_on,
            },
        );
    }
    if let Ok(mut active) = state.active_session_id.lock() {
        *active = Some(session_id);
    }

    // Open native GPU floating mirror window on dedicated OS thread and await actual creation
    let open_res = state.mirror_mgr.open_session_and_wait(launch).await;
    if let Err(err) = open_res {
        state.cleanup_session_meta(session_id);
        emit_sessions(&app, &state);
        let loc = state.localize_err(&err.to_string());
        return Err(Box::new(ActionResultDto {
            ok: false,
            message: loc.message.clone(),
            error: Some(loc),
        }));
    }

    state.rebalance_budgets();
    emit_sessions(&app, &state);
    Ok(state.sessions_payload())
}

#[tauri::command]
pub async fn stop_mirror(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<SessionsPayloadDto, String> {
    let _transition_guard = state.session_transition_lock.lock().await;
    let sid = SessionId(session_id);
    let _ = state.mirror_mgr.close_session_and_wait(sid).await;
    state.cleanup_session_meta(sid);
    state.rebalance_budgets();
    emit_sessions(&app, &state);
    Ok(state.sessions_payload())
}

#[tauri::command]
pub async fn focus_session(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<(), String> {
    let sid = SessionId(session_id);
    if let Ok(mut active) = state.active_session_id.lock() {
        *active = Some(sid);
    }
    state.mirror_mgr.focus_session(sid);
    state.rebalance_budgets();
    emit_sessions(&app, &state);
    Ok(())
}

#[tauri::command]
pub async fn select_active_session(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<SessionsPayloadDto, String> {
    let sid = SessionId(session_id);
    if let Ok(mut active) = state.active_session_id.lock() {
        *active = Some(sid);
    }
    state.rebalance_budgets();
    emit_sessions(&app, &state);
    Ok(state.sessions_payload())
}

#[tauri::command]
pub async fn retry_wifi_now(
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<(), String> {
    let sid = SessionId(session_id);
    let notify = state
        .sessions
        .lock()
        .ok()
        .and_then(|m| m.get(&sid).and_then(|s| s.retry_wifi_notify.clone()));
    if let Some(n) = notify {
        n.notify_one();
    }
    Ok(())
}

#[tauri::command]
pub async fn mount_ddi(state: State<'_, Arc<DesktopAppState>>) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.mount_ddi(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(match res {
        Ok(msg) => ActionResultDto {
            ok: true,
            message: msg,
            error: None,
        },
        Err(e) => {
            let loc = state.localize_err(&e.to_string());
            ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }
        }
    })
}

#[tauri::command]
pub async fn wifi_pair(state: State<'_, Arc<DesktopAppState>>) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.wifi_pair(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(match res {
        Ok(msg) => ActionResultDto {
            ok: true,
            message: msg,
            error: None,
        },
        Err(e) => {
            let loc = state.localize_err(&e.to_string());
            ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }
        }
    })
}

#[tauri::command]
pub async fn reveal_developer_mode(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.reveal_developer_mode(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(match res {
        Ok(msg) => ActionResultDto {
            ok: true,
            message: msg,
            error: None,
        },
        Err(e) => {
            let loc = state.localize_err(&e.to_string());
            ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }
        }
    })
}

#[tauri::command]
pub async fn android_enable_wifi(
    state: State<'_, Arc<DesktopAppState>>,
    serial: String,
) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.android_enable_wifi(&serial, &cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(match res {
        Ok(msg) => ActionResultDto {
            ok: true,
            message: msg,
            error: None,
        },
        Err(e) => {
            let loc = state.localize_err(&e.to_string());
            ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }
        }
    })
}

#[tauri::command]
pub async fn phone_button(
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
    button: HardwareButton,
) -> Result<(), String> {
    state.mirror_mgr.press_button(SessionId(session_id), button);
    Ok(())
}

#[tauri::command]
pub async fn phone_screenshot(
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<Option<String>, String> {
    Ok(state
        .mirror_mgr
        .save_screenshot(SessionId(session_id))
        .await)
}

#[tauri::command]
pub async fn phone_toggle_top(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<Option<bool>, String> {
    let sid = SessionId(session_id);
    let res = state.mirror_mgr.toggle_always_on_top(sid).await;
    if let Some(on) = res {
        if let Ok(mut map) = state.sessions.lock() {
            if let Some(m) = map.get_mut(&sid) {
                m.always_on_top = on;
            }
        }
        emit_sessions(&app, &state);
    }
    Ok(res)
}

#[tauri::command]
pub async fn phone_rotate(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
) -> Result<Option<bool>, String> {
    let sid = SessionId(session_id);
    let res = state.mirror_mgr.rotate_next(sid).await;
    if let Some(orient) = res {
        let land = orient.is_landscape();
        if let Ok(mut map) = state.sessions.lock() {
            if let Some(m) = map.get_mut(&sid) {
                m.is_landscape = land;
            }
        }
        emit_sessions(&app, &state);
        return Ok(Some(land));
    }
    Ok(None)
}

#[tauri::command]
pub async fn phone_scale(
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
    delta: f64,
) -> Result<(), String> {
    state.mirror_mgr.apply_scale(SessionId(session_id), delta);
    Ok(())
}

#[tauri::command]
pub async fn set_session_audio(
    app: AppHandle,
    state: State<'_, Arc<DesktopAppState>>,
    session_id: u64,
    audio: AudioStateDto,
) -> Result<SessionsPayloadDto, String> {
    let sid = SessionId(session_id);
    let ctrl = state
        .sessions
        .lock()
        .ok()
        .and_then(|m| m.get(&sid).and_then(|s| s.audio_ctrl.clone()));
    if let Some(c) = ctrl {
        let next: AudioControlState = audio.into();
        c.set_enabled(next.enabled);
        c.set_volume(next.volume);
        c.set_muted(next.muted);
        if next.device_name.is_some() {
            c.set_device(next.device_name);
        }
        c.set_auto_mute_iphone_on_connect(next.auto_mute_iphone_on_connect);
    }
    emit_sessions(&app, &state);
    Ok(state.sessions_payload())
}

#[tauri::command]
pub async fn set_mini_mode(app: AppHandle, mini: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        if mini {
            let _ = win.unmaximize();
            let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(400.0, 144.0))));
            let _ = win.set_size(Size::Logical(LogicalSize::new(460.0, 152.0)));
            let _ = win.set_always_on_top(true);
        } else {
            let _ = win.set_always_on_top(false);
            let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(440.0, 560.0))));
            let _ = win.set_size(Size::Logical(LogicalSize::new(540.0, 700.0)));
        }
    }
    Ok(())
}

// --- Native File & Media Bridge (iOS + Android) ---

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

// --- Doctor & Auto-Fix ---

#[tauri::command]
pub async fn run_doctor(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<DoctorSummaryDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let summary = tokio::task::spawn_blocking(move || st.callbacks.run_doctor(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    let pass_count = summary.report.count_by_status(CheckStatus::Pass);
    let warn_count = summary.report.count_by_status(CheckStatus::Warn);
    let fail_count = summary.report.count_by_status(CheckStatus::Fail);
    Ok(DoctorSummaryDto {
        report: summary.report,
        pass_count,
        warn_count,
        fail_count,
    })
}

#[tauri::command]
pub async fn apply_doctor_fix(
    state: State<'_, Arc<DesktopAppState>>,
    action: FixAction,
) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.apply_doctor_fix(&action))
        .await
        .map_err(|e| e.to_string())?;
    Ok(match res {
        Ok(msg) => ActionResultDto {
            ok: true,
            message: msg,
            error: None,
        },
        Err(e) => {
            let loc = state.localize_err(&e.to_string());
            ActionResultDto {
                ok: false,
                message: loc.message.clone(),
                error: Some(loc),
            }
        }
    })
}

// --- Settings & System ---

#[tauri::command]
pub async fn save_config(
    state: State<'_, Arc<DesktopAppState>>,
    config: IdockConfig,
) -> Result<IdockConfig, String> {
    let vn_mode = config.vietnamese_input_mode;
    config.save().map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = config.clone();
    }
    state.rebalance_budgets();
    // Propagate Vietnamese input mode & audio output settings live to all open mirror sessions
    if let Ok(map) = state.sessions.lock() {
        for (sid, meta) in map.iter() {
            state.mirror_mgr.set_vietnamese_input_mode(*sid, vn_mode);
            if let Some(ref ctrl) = meta.audio_ctrl {
                ctrl.set_device(config.audio_output_device.clone());
                ctrl.set_auto_mute_iphone_on_connect(config.auto_mute_iphone_on_connect);
            }
        }
    }
    Ok(config)
}

#[tauri::command]
pub async fn reset_config(state: State<'_, Arc<DesktopAppState>>) -> Result<IdockConfig, String> {
    let def = IdockConfig::default();
    def.save().map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = def.clone();
    }
    Ok(def)
}

#[tauri::command]
pub async fn list_audio_devices(
    state: State<'_, Arc<DesktopAppState>>,
) -> Result<Vec<String>, String> {
    let st = state.inner().clone();
    tokio::task::spawn_blocking(move || st.list_audio_devices())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Only http/https URLs are allowed".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn();
    }
    Ok(())
}
