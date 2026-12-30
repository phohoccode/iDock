use super::emit_sessions;
use crate::dto::{ActionResultDto, SessionsPayloadDto, StartMirrorRequestDto};
use crate::state::{ActiveSessionMeta, DesktopAppState};
use idock_core::{ConnectionType, DevicePlatform, SessionId, MAX_CONCURRENT_SESSIONS};
use idock_window::{HubBackendCallbacks, HubMirrorRequest};
use std::sync::Arc;
use tauri::{AppHandle, State};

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
    let startup_notice = launch.startup_notice.take();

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
    let mut payload = state.sessions_payload();
    payload.notice = startup_notice;
    Ok(payload)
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
