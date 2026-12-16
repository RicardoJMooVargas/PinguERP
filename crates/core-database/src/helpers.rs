use pingu_foundation::{now_ms, Hlc};
use rusqlite::{params, Transaction};
use serde::Serialize;

use crate::DbError;

#[derive(Debug, Clone)]
pub struct Ctx {
    pub workspace_id: String,
    pub device_id: String,
    pub user_id: String,
}

#[derive(Debug, Clone)]
pub struct Meta {
    pub now: i64,
    pub hlc: String,
    pub device_id: String,
}

pub fn meta_values(ctx: &Ctx) -> Meta {
    Meta {
        now: now_ms(),
        hlc: Hlc::next(&ctx.device_id),
        device_id: ctx.device_id.clone(),
    }
}

pub fn record_outbox<T: Serialize>(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    table_name: &str,
    record_id: &str,
    operation: &str,
    payload: &T,
    base_version: i64,
) -> Result<(), DbError> {
    let id = pingu_foundation::new_id();
    let now = now_ms();
    let hlc = Hlc::next(&ctx.device_id);
    let payload_json = serde_json::to_string(payload)?;
    tx.execute(
        "INSERT INTO sync_outbox (
            id, workspace_id, table_name, record_id, operation,
            payload_json, changed_fields, base_version, hlc_timestamp,
            user_id, status, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', ?7, ?8, ?9, 'pending', ?10)",
        params![
            id,
            ctx.workspace_id,
            table_name,
            record_id,
            operation,
            payload_json,
            base_version,
            hlc,
            ctx.user_id,
            now
        ],
    )?;
    Ok(())
}

pub fn next_folio(tx: &Transaction<'_>, ctx: &Ctx, doc_type: &str) -> Result<String, DbError> {
    let (id, prefix, next_number, padding): (String, String, i64, usize) = tx.query_row(
        "SELECT id, prefix, next_number, padding
         FROM document_sequences
         WHERE workspace_id = ?1 AND device_id = ?2 AND doc_type = ?3",
        params![ctx.workspace_id, ctx.device_id, doc_type],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;

    let now = now_ms();
    tx.execute(
        "UPDATE document_sequences SET next_number = ?1, updated_at = ?2 WHERE id = ?3",
        params![next_number + 1, now, id],
    )?;

    Ok(format!("{prefix}{next_number:0padding$}"))
}

const SOFT_DELETE_TABLES: &[&str] = &[
    "categories",
    "contacts",
    "catalog_items",
    "machines",
    "labor_and_process_rates",
    "quotations",
    "quotation_product_lines",
    "quotation_materials",
    "quotation_supplies",
    "quotation_labor_lines",
    "quotation_machine_lines",
    "quotation_external_services",
    "sales",
    "sale_items",
    "production_tasks",
    "document_files",
];

pub fn soft_delete(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    table: &str,
    id: &str,
) -> Result<(), DbError> {
    if !SOFT_DELETE_TABLES.contains(&table) {
        return Err(DbError::InvalidTable(table.to_string()));
    }
    let meta = meta_values(ctx);
    let sql = format!(
        "UPDATE {table}
         SET deleted_at = ?1, updated_at = ?1, hlc_timestamp = ?2,
             device_id = ?3, version = version + 1, sync_status = 'pending'
         WHERE id = ?4 AND workspace_id = ?5 AND deleted_at IS NULL"
    );
    let affected = tx.execute(
        &sql,
        params![meta.now, meta.hlc, meta.device_id, id, ctx.workspace_id],
    )?;
    if affected > 0 {
        let version: i64 = tx.query_row(
            &format!("SELECT version FROM {table} WHERE id = ?1"),
            params![id],
            |r| r.get(0),
        )?;
        let payload = serde_json::json!({ "id": id, "deletedAt": meta.now });
        record_outbox(tx, ctx, table, id, "DELETE", &payload, version)?;
    }
    Ok(())
}
