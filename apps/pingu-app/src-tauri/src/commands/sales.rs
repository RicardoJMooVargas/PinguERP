use pingu_sales::{SaleDoc, SaleMetaUpdate, SaleSummaryDto, SalesKpiSummaryDto};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn list_sales(
    state: State<'_, AppState>,
    status: Option<String>,
) -> AppResult<Vec<SaleSummaryDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sales::list(&conn, &ctx, status.as_deref())?)
}

#[tauri::command]
pub fn get_sale(state: State<'_, AppState>, id: String) -> AppResult<SaleDoc> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sales::get(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_sale_from_quotation(
    state: State<'_, AppState>,
    quotation_id: String,
    qty_scaled: i64,
    contact_id: Option<String>,
) -> AppResult<SaleDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_sales::create_from_quotation(
        &tx,
        &ctx,
        &quotation_id,
        qty_scaled,
        contact_id.as_deref(),
    )?;
    pingu_tasks::link_sale_for_quotation(&tx, &ctx, &quotation_id, &doc.id, doc.contact_id.as_deref())?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn add_sale_item_from_quotation(
    state: State<'_, AppState>,
    sale_id: String,
    quotation_id: String,
    qty_scaled: i64,
) -> AppResult<SaleDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_sales::add_item_from_quotation(
        &tx,
        &ctx,
        &sale_id,
        &quotation_id,
        qty_scaled,
    )?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn add_sale_payment(
    state: State<'_, AppState>,
    sale_id: String,
    amount_scaled: i64,
    payment_method: String,
    reference_number: Option<String>,
    notes: Option<String>,
) -> AppResult<SaleDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_sales::add_payment(
        &tx,
        &ctx,
        &sale_id,
        amount_scaled,
        &payment_method,
        reference_number.as_deref(),
        notes.as_deref(),
    )?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn update_sale_meta(
    state: State<'_, AppState>,
    sale_id: String,
    upd: SaleMetaUpdate,
) -> AppResult<SaleDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_sales::update_meta(&tx, &ctx, &sale_id, upd)?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn delete_sale(state: State<'_, AppState>, sale_id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_sales::delete(&tx, &ctx, &sale_id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn sales_summary(
    state: State<'_, AppState>,
    from_ms: i64,
    to_ms: i64,
) -> AppResult<SalesKpiSummaryDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sales::summary(&conn, &ctx, from_ms, to_ms)?)
}
