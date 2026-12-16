use pingu_contacts::{ContactDetailDto, ContactDto, ContactInput};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn list_contacts(
    state: State<'_, AppState>,
    filter: Option<String>,
) -> AppResult<Vec<ContactDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_contacts::list(&conn, &ctx, filter.as_deref())?)
}

#[tauri::command]
pub fn get_contact(state: State<'_, AppState>, id: String) -> AppResult<ContactDetailDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_contacts::get(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_contact(
    state: State<'_, AppState>,
    input: ContactInput,
) -> AppResult<ContactDetailDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_contacts::create(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn update_contact(
    state: State<'_, AppState>,
    id: String,
    input: ContactInput,
) -> AppResult<ContactDetailDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_contacts::update(&tx, &ctx, &id, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn delete_contact(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_contacts::delete(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}
