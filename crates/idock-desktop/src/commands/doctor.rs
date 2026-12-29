use super::action_result;
use crate::dto::{ActionResultDto, DoctorSummaryDto};
use crate::state::DesktopAppState;
use idock_diagnostics::{CheckStatus, FixAction};
use idock_window::HubBackendCallbacks;
use std::sync::Arc;
use tauri::State;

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
    Ok(action_result(&state, res))
}
