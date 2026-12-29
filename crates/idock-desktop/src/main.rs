#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dto;
mod protocols;
mod state;

use crate::dto::{DragHoverEventDto, FilesDroppedEventDto};
use crate::state::DesktopAppState;
use idock_cli::{show_windows_startup_error_dialog, CliHubCallbacks, GuiLogMakeWriter};
use idock_core::{ClipboardLoopGuard, IdockConfig};
use idock_window::{MirrorWindowNotification, PhoneWindowManagerHandle};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::Emitter;
use tokio::sync::Semaphore;
use tracing::{error, info};

fn main() {
    let log_writer = GuiLogMakeWriter::open_default();
    let _ = tracing_subscriber::fmt()
        .with_writer(log_writer)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,wgpu=warn,naga=warn")),
        )
        .try_init();

    info!("Starting iDock Desktop (Tauri v2 Liquid Glass + Native winit/wgpu Mirror Engine)");

    let tokio_workers = std::thread::available_parallelism()
        .map(|n| n.get().clamp(4, 8))
        .unwrap_or(6);
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(tokio_workers)
        .build()
    {
        Ok(r) => Arc::new(r),
        Err(e) => {
            show_windows_startup_error_dialog(&e.to_string());
            return;
        }
    };

    let callbacks = Arc::new(CliHubCallbacks::new(rt.handle().clone()));
    let config = IdockConfig::load_or_default();

    // Deferred AppHandle slot populated inside Tauri `.setup(...)` so notifications from the
    // dedicated `PhoneWindowManager` thread immediately forward into WebView2 events.
    let app_handle_slot: Arc<Mutex<Option<tauri::AppHandle>>> = Arc::new(Mutex::new(None));
    let state_slot: Arc<Mutex<Option<Arc<DesktopAppState>>>> = Arc::new(Mutex::new(None));

    let notify_app = app_handle_slot.clone();
    let notify_state = state_slot.clone();

    let mirror_mgr = match PhoneWindowManagerHandle::spawn(
        rt.handle().clone(),
        Arc::new(move |notif| {
            let app_opt = notify_app.lock().ok().and_then(|g| g.clone());
            let state_opt = notify_state.lock().ok().and_then(|g| g.clone());
            match notif {
                MirrorWindowNotification::SessionOpened { .. } => {
                    if let (Some(app), Some(st)) = (app_opt, state_opt) {
                        st.rebalance_budgets();
                        let _ = app.emit("idock://sessions-changed", &st.sessions_payload());
                    }
                }
                MirrorWindowNotification::SessionOpenFailed { session_id, error } => {
                    error!(session_id = session_id.0, %error, "Native PhoneWindow failed to open");
                    if let (Some(app), Some(st)) = (app_opt, state_opt) {
                        if let Ok(mut map) = st.sessions.lock() {
                            map.remove(&session_id);
                        }
                        st.rebalance_budgets();
                        let _ = app.emit("idock://sessions-changed", &st.sessions_payload());
                    }
                }
                MirrorWindowNotification::SessionClosed { session_id } => {
                    if let (Some(app), Some(st)) = (app_opt, state_opt) {
                        if let Ok(mut map) = st.sessions.lock() {
                            map.remove(&session_id);
                        }
                        if let Ok(mut active) = st.active_session_id.lock() {
                            if *active == Some(session_id) {
                                *active = st
                                    .sessions
                                    .lock()
                                    .ok()
                                    .and_then(|m| m.keys().next().copied());
                            }
                        }
                        st.rebalance_budgets();
                        let _ = app.emit("idock://sessions-changed", &st.sessions_payload());
                    }
                }
                MirrorWindowNotification::SessionFocused { session_id } => {
                    if let (Some(app), Some(st)) = (app_opt, state_opt) {
                        if let Ok(mut active) = st.active_session_id.lock() {
                            *active = Some(session_id);
                        }
                        st.rebalance_budgets();
                        let _ = app.emit("idock://sessions-changed", &st.sessions_payload());
                    }
                }
                MirrorWindowNotification::SessionWindowState {
                    session_id,
                    always_on_top,
                    is_landscape,
                    display_power_on,
                } => {
                    if let (Some(app), Some(st)) = (app_opt, state_opt) {
                        if let Ok(mut map) = st.sessions.lock() {
                            if let Some(m) = map.get_mut(&session_id) {
                                m.always_on_top = always_on_top;
                                m.is_landscape = is_landscape;
                                m.display_power_on = display_power_on;
                            }
                        }
                        let _ = app.emit("idock://sessions-changed", &st.sessions_payload());
                    }
                }
                MirrorWindowNotification::FilesHovering { hovering } => {
                    if let Some(app) = app_opt {
                        let _ = app.emit(
                            "idock://drag-hover",
                            &DragHoverEventDto {
                                hovering,
                                physical_id: None,
                            },
                        );
                    }
                }
                MirrorWindowNotification::FilesDropped { physical_id, paths } => {
                    if let Some(app) = app_opt {
                        let _ = app.emit(
                            "idock://files-dropped",
                            &FilesDroppedEventDto {
                                physical_id,
                                paths: paths
                                    .into_iter()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .collect(),
                            },
                        );
                    }
                }
            }
        }),
    ) {
        Ok(h) => h,
        Err(e) => {
            show_windows_startup_error_dialog(&e.to_string());
            return;
        }
    };

    let shared_state = Arc::new(DesktopAppState {
        rt: rt.clone(),
        callbacks,
        mirror_mgr,
        clipboard_guard: ClipboardLoopGuard::new(Duration::from_millis(1200)),
        config: Mutex::new(config),
        devices: Mutex::new(Vec::new()),
        sessions: Mutex::new(HashMap::new()),
        active_session_id: Mutex::new(None),
        connecting_keys: Mutex::new(HashSet::new()),
        transfer_cancel: Mutex::new(None),
        thumb_semaphore: Arc::new(Semaphore::new(4)),
    });

    if let Ok(mut s) = state_slot.lock() {
        *s = Some(shared_state.clone());
    }

    let state_for_setup = shared_state.clone();
    let app_slot_setup = app_handle_slot.clone();
    let state_for_exit = shared_state.clone();

    let result = tauri::Builder::default()
        .manage(shared_state)
        .register_asynchronous_uri_scheme_protocol("idock-thumb", protocols::handle_thumb_protocol)
        .register_asynchronous_uri_scheme_protocol(
            "idock-preview",
            protocols::handle_preview_protocol,
        )
        .setup(move |app| {
            let handle = app.handle().clone();
            if let Ok(mut slot) = app_slot_setup.lock() {
                *slot = Some(handle.clone());
            }

            // Diff-only <= 4 Hz telemetry broadcaster (emits 0 events when idle or unchanged!)
            let st_telem = state_for_setup.clone();
            let rt_telem = st_telem.rt.clone();
            let app_telem = handle.clone();
            rt_telem.spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_millis(250));
                let mut last_payload: Option<crate::dto::SessionsPayloadDto> = None;
                loop {
                    interval.tick().await;
                    let cur = st_telem.sessions_payload();
                    if cur.sessions.is_empty()
                        && last_payload
                            .as_ref()
                            .map(|p| p.sessions.is_empty())
                            .unwrap_or(true)
                    {
                        continue;
                    }
                    if last_payload.as_ref() != Some(&cur) {
                        let _ = app_telem.emit("idock://sessions-changed", &cur);
                        last_payload = Some(cur);
                    }
                }
            });

            Ok(())
        })
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if window.label() == "main" {
                    state_for_exit.mirror_mgr.shutdown();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_state,
            commands::scan_devices,
            commands::start_mirror,
            commands::stop_mirror,
            commands::focus_session,
            commands::select_active_session,
            commands::retry_wifi_now,
            commands::mount_ddi,
            commands::wifi_pair,
            commands::reveal_developer_mode,
            commands::android_enable_wifi,
            commands::phone_button,
            commands::phone_screenshot,
            commands::phone_toggle_top,
            commands::phone_rotate,
            commands::phone_scale,
            commands::set_session_audio,
            commands::set_mini_mode,
            commands::load_file_overview,
            commands::list_app_documents,
            commands::export_dcim_media,
            commands::download_app_file,
            commands::upload_files,
            commands::create_app_folder,
            commands::delete_app_entry,
            commands::open_media_external,
            commands::open_folder,
            commands::pick_export_folder,
            commands::pick_upload_files,
            commands::cancel_transfer,
            commands::list_local_exported_files,
            commands::run_doctor,
            commands::apply_doctor_fix,
            commands::save_config,
            commands::reset_config,
            commands::list_audio_devices,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        error!(error = %e, "Tauri runtime exited with error");
        show_windows_startup_error_dialog(&e.to_string());
    }
}
