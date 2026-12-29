pub mod devices;
pub mod doctor;
pub mod files;
pub mod mirror;
pub mod phone;
pub mod settings;

use crate::dto::ActionResultDto;
use crate::state::DesktopAppState;
use tauri::{AppHandle, Emitter};

pub(crate) use devices::*;
pub(crate) use doctor::*;
pub(crate) use files::*;
pub(crate) use mirror::*;
pub(crate) use phone::*;
pub(crate) use settings::*;

pub(super) fn emit_sessions(app: &AppHandle, state: &DesktopAppState) {
    let payload = state.sessions_payload();
    let _ = app.emit("idock://sessions-changed", &payload);
}

pub(super) fn action_result(
    state: &DesktopAppState,
    res: Result<String, impl std::fmt::Display>,
) -> ActionResultDto {
    match res {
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
    }
}
