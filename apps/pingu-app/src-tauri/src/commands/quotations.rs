use pingu_quotations::{CalcResult, QuotationDoc, QuotationDraft, QuotationSummaryDto};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn list_quotations(
    state: State<'_, AppState>,
    quotation_type: Option<String>,
) -> AppResult<Vec<QuotationSummaryDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_quotations::list(
        &conn,
        &ctx,
        quotation_type.as_deref(),
    )?)
}

#[tauri::command]
pub fn get_quotation(state: State<'_, AppState>, id: String) -> AppResult<QuotationDoc> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_quotations::get(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_quotation(
    state: State<'_, AppState>,
    quotation_type: String,
    contact_id: Option<String>,
) -> AppResult<QuotationDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_quotations::create(&tx, &ctx, &quotation_type, contact_id.as_deref())?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn save_quotation(
    state: State<'_, AppState>,
    draft: QuotationDraft,
) -> AppResult<QuotationDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_quotations::save(&tx, &ctx, draft)?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn calc_quotation(draft: QuotationDraft) -> CalcResult {
    pingu_quotations::calc_preview(&draft)
}

#[tauri::command]
pub fn duplicate_quotation(state: State<'_, AppState>, id: String) -> AppResult<QuotationDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_quotations::duplicate(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn delete_quotation(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_quotations::delete(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn publish_quotation_as_product(
    state: State<'_, AppState>,
    id: String,
) -> AppResult<QuotationDoc> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_quotations::publish_as_product(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(doc)
}
