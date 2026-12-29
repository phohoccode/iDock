use super::emit_sessions;
use crate::dto::{AudioStateDto, SessionsPayloadDto};
use crate::state::DesktopAppState;
use idock_core::{AudioControlState, HardwareButton, SessionId};
use std::sync::Arc;
use tauri::{AppHandle, LogicalSize, Manager, Size, State};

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
