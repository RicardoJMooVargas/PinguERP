use pingu_catalog::{
    CatalogItemDetailDto, CatalogItemDto, CatalogItemInput, LaborRateDto, LaborRateInput,
    MachineDto, MachineInput,
};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn list_catalog_items(
    state: State<'_, AppState>,
    kind: Option<String>,
) -> AppResult<Vec<CatalogItemDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::list_items(
        &conn,
        &ctx,
        kind.as_deref(),
    )?)
}

#[tauri::command]
pub fn get_catalog_item(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<CatalogItemDetailDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::get_item(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_catalog_item(
    state: State<'_, AppState>,
    input: CatalogItemInput,
) -> AppResult<CatalogItemDetailDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::create_item(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn update_catalog_item(
    state: State<'_, AppState>,
    id: String,
    input: CatalogItemInput,
) -> AppResult<CatalogItemDetailDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::update_item(&tx, &ctx, &id, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn delete_catalog_item(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_catalog::delete_item(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn catalog_unit_cost(
    state: State<'_, AppState>,
    item_id: String,
    usage_unit_id: String,
) -> AppResult<i64> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::unit_cost_for_usage(
        &conn,
        &ctx,
        &item_id,
        &usage_unit_id,
    )?)
}

#[tauri::command]
pub fn list_machines(state: State<'_, AppState>) -> AppResult<Vec<MachineDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::list_machines(&conn, &ctx)?)
}

#[tauri::command]
pub fn get_machine(state: State<'_, AppState>, id: String) -> AppResult<MachineDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::get_machine(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_machine(
    state: State<'_, AppState>,
    input: MachineInput,
) -> AppResult<MachineDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::create_machine(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn update_machine(
    state: State<'_, AppState>,
    id: String,
    input: MachineInput,
) -> AppResult<MachineDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::update_machine(&tx, &ctx, &id, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn delete_machine(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_catalog::delete_machine(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn list_rates(
    state: State<'_, AppState>,
    kind: Option<String>,
) -> AppResult<Vec<LaborRateDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::list_rates(
        &conn,
        &ctx,
        kind.as_deref(),
    )?)
}

#[tauri::command]
pub fn get_rate(state: State<'_, AppState>, id: String) -> AppResult<LaborRateDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_catalog::get_rate(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_rate(
    state: State<'_, AppState>,
    input: LaborRateInput,
) -> AppResult<LaborRateDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::create_rate(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn update_rate(
    state: State<'_, AppState>,
    id: String,
    input: LaborRateInput,
) -> AppResult<LaborRateDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_catalog::update_rate(&tx, &ctx, &id, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn delete_rate(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_catalog::delete_rate(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}
