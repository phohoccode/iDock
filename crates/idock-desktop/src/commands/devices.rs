use super::action_result;
use crate::dto::{ActionResultDto, BootstrapStateDto, MergedDeviceDto};
use crate::state::DesktopAppState;
use idock_window::HubBackendCallbacks;
use std::sync::Arc;
use tauri::State;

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
pub async fn mount_ddi(state: State<'_, Arc<DesktopAppState>>) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.mount_ddi(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(action_result(&state, res))
}

#[tauri::command]
pub async fn wifi_pair(state: State<'_, Arc<DesktopAppState>>) -> Result<ActionResultDto, String> {
    let st = state.inner().clone();
    let cfg = st.config_clone();
    let res = tokio::task::spawn_blocking(move || st.callbacks.wifi_pair(&cfg))
        .await
        .map_err(|e| e.to_string())?;
    Ok(action_result(&state, res))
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
    Ok(action_result(&state, res))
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
    Ok(action_result(&state, res))
}

#[tauri::command]
pub async fn detect_android_usb_hints() -> Result<Vec<idock_diagnostics::AndroidUsbOemHint>, String>
{
    tokio::task::spawn_blocking(idock_diagnostics::detect_connected_android_usb_oems)
        .await
        .map_err(|e| e.to_string())
}
