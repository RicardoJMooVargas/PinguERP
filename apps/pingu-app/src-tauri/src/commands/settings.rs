use pingu_settings::{UnitDto, UpdateSettingsInput, WorkspaceSettingsDto};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<WorkspaceSettingsDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_settings::get_settings(&conn, &ctx)?)
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    input: UpdateSettingsInput,
) -> AppResult<WorkspaceSettingsDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_settings::update_settings(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn list_units(state: State<'_, AppState>) -> AppResult<Vec<UnitDto>> {
    let conn = state.lock_conn();
    Ok(pingu_settings::list_units(&conn)?)
}
