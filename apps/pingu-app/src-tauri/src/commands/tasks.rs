use pingu_tasks::{
    CreateTaskInput, ProductionTaskDto, TaskError, TaskQueueSummaryDto, UpdateTaskInput,
};
use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn list_tasks(
    state: State<'_, AppState>,
    include_closed: Option<bool>,
) -> AppResult<Vec<ProductionTaskDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_tasks::list(
        &conn,
        &ctx,
        include_closed.unwrap_or(false),
    )?)
}

#[tauri::command]
pub fn get_task(state: State<'_, AppState>, id: String) -> AppResult<ProductionTaskDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_tasks::get(&conn, &ctx, &id)?)
}

#[tauri::command]
pub fn create_task(
    state: State<'_, AppState>,
    input: CreateTaskInput,
) -> AppResult<ProductionTaskDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_tasks::create(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn update_task(
    state: State<'_, AppState>,
    id: String,
    input: UpdateTaskInput,
) -> AppResult<ProductionTaskDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let doc = pingu_tasks::update(&tx, &ctx, &id, input)?;
    tx.commit()?;
    Ok(doc)
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_tasks::delete(&tx, &ctx, &id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn tasks_summary(state: State<'_, AppState>) -> AppResult<TaskQueueSummaryDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_tasks::summary(&conn, &ctx)?)
}

#[tauri::command]
pub fn convert_task_to_sale(
    state: State<'_, AppState>,
    id: String,
    qty_scaled: Option<i64>,
) -> AppResult<ProductionTaskDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;

    let task = pingu_tasks::get(&tx, &ctx, &id)?;
    if task.sale_id.is_some() {
        return Err(TaskError::InvalidInput(
            "Este pedido ya está convertido a venta".to_string(),
        )
        .into());
    }
    let qid = task.quotation_id.as_deref().ok_or_else(|| {
        TaskError::InvalidInput("El pedido no tiene una cotización origen vinculada".to_string())
    })?;

    let sale = pingu_sales::create_from_quotation(
        &tx,
        &ctx,
        qid,
        qty_scaled.unwrap_or(10_000),
        task.contact_id.as_deref(),
    )?;
    let updated =
        pingu_tasks::link_sale_by_task_id(&tx, &ctx, &id, &sale.id, sale.contact_id.as_deref())?;
    tx.commit()?;
    Ok(updated)
}
