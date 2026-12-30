use crate::state::DesktopAppState;
use idock_core::IdockConfig;
use std::sync::Arc;
use tauri::State;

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
    let allowed_settings_uri = url == "ms-settings:windowsupdate-optionalupdates";
    if !allowed_settings_uri && !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(
            "Only http/https URLs or vetted Windows Update settings URI are allowed".to_string(),
        );
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    Ok(())
}
