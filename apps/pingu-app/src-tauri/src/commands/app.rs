use pingu_database::{meta_values, record_outbox};
use pingu_foundation::{now_ms, DocRef, Hlc};
use pingu_settings::{UnitDto, WorkspaceSettingsDto};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrapDto {
    pub db_path: String,
    pub onboarding_completed: bool,
    pub settings: WorkspaceSettingsDto,
    pub units: Vec<UnitDto>,
    pub recent_docs: Vec<DocRef>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CompleteOnboardingInput {
    pub business_name: Option<String>,
    pub device_name: Option<String>,
    pub start_clean: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashItemDto {
    pub module: String,
    pub kind: Option<String>,
    pub id: String,
    pub icon: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub deleted_at: i64,
}

fn query_recent_for_module(
    conn: &rusqlite::Connection,
    workspace_id: &str,
    module: &str,
    limit: i64,
) -> Result<Vec<DocRef>, AppError> {
    let mut out = Vec::new();
    match module {
        "quotations" => {
            let mut stmt = conn.prepare(
                "SELECT id, quotation_type, icon, title, folio, updated_at
                 FROM quotations
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                let qt: String = r.get(1)?;
                let icon: Option<String> = r.get(2)?;
                let fallback = match qt.as_str() {
                    "production" => "🏭",
                    "service" => "🛠️",
                    _ => "🛒",
                };
                Ok(DocRef {
                    module: "quotations".to_string(),
                    kind: Some(qt),
                    id: r.get(0)?,
                    icon: icon.unwrap_or_else(|| fallback.to_string()),
                    title: r.get(3)?,
                    subtitle: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        "sales" => {
            let mut stmt = conn.prepare(
                "SELECT id, status, icon, sale_note_folio, customer_name_snapshot, updated_at
                 FROM sales
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                let icon: Option<String> = r.get(2)?;
                Ok(DocRef {
                    module: "sales".to_string(),
                    kind: r.get(1)?,
                    id: r.get(0)?,
                    icon: icon.unwrap_or_else(|| "🧾".to_string()),
                    title: r.get(3)?,
                    subtitle: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        "contacts" => {
            let mut stmt = conn.prepare(
                "SELECT id, contact_type, icon, display_name, phone, updated_at
                 FROM contacts
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                let ct: String = r.get(1)?;
                let icon: Option<String> = r.get(2)?;
                let fallback = if ct == "supplier" { "🏭" } else { "👤" };
                Ok(DocRef {
                    module: "contacts".to_string(),
                    kind: Some(ct),
                    id: r.get(0)?,
                    icon: icon.unwrap_or_else(|| fallback.to_string()),
                    title: r.get(3)?,
                    subtitle: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        "catalog" => {
            let mut stmt = conn.prepare(
                "SELECT 'item' as k, id, icon, name, item_kind, updated_at
                 FROM catalog_items
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 UNION ALL
                 SELECT 'machine' as k, id, icon, name, 'Máquina', updated_at
                 FROM machines
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 UNION ALL
                 SELECT 'rate' as k, id, icon, name, rate_kind, updated_at
                 FROM labor_and_process_rates
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                let kind: String = r.get(0)?;
                let icon: Option<String> = r.get(2)?;
                let fallback = match kind.as_str() {
                    "machine" => "🖨️",
                    "rate" => "🔧",
                    _ => "📦",
                };
                Ok(DocRef {
                    module: "catalog".to_string(),
                    kind: Some(kind),
                    id: r.get(1)?,
                    icon: icon.unwrap_or_else(|| fallback.to_string()),
                    title: r.get(3)?,
                    subtitle: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        "tasks" => {
            let mut stmt = conn.prepare(
                "SELECT id, production_status, icon, title, source_type, updated_at
                 FROM production_tasks
                 WHERE workspace_id = ?1 AND deleted_at IS NULL
                   AND production_status NOT IN ('delivered', 'cancelled')
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                let icon: Option<String> = r.get(2)?;
                Ok(DocRef {
                    module: "tasks".to_string(),
                    kind: r.get(1)?,
                    id: r.get(0)?,
                    icon: icon.unwrap_or_else(|| "📋".to_string()),
                    title: r.get(3)?,
                    subtitle: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        "files" => {
            let mut stmt = conn.prepare(
                "SELECT f.id, f.module_code, f.file_name, COALESCE(q.title, f.relative_folder), f.updated_at
                 FROM document_files f
                 LEFT JOIN quotations q ON f.module_code = 'quotations' AND q.id = f.document_id AND q.deleted_at IS NULL
                 WHERE f.workspace_id = ?1 AND f.deleted_at IS NULL
                 ORDER BY f.updated_at DESC, f.id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit], |r| {
                Ok(DocRef {
                    module: "files".to_string(),
                    kind: r.get(1)?,
                    id: r.get(0)?,
                    icon: "📄".to_string(),
                    title: r.get(2)?,
                    subtitle: r.get(3)?,
                    updated_at: r.get(4)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        _ => {}
    }
    Ok(out)
}

#[tauri::command]
pub fn app_bootstrap(state: State<'_, AppState>) -> AppResult<AppBootstrapDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let settings = pingu_settings::get_settings(&conn, &ctx)?;
    let units = pingu_settings::list_units(&conn)?;
    let onboarding_completed: bool = conn
        .query_row(
            "SELECT onboarding_completed FROM workspaces WHERE id = ?1",
            params![ctx.workspace_id],
            |r| Ok(r.get::<_, i64>(0)? != 0),
        )
        .unwrap_or(true);

    let mut recent_docs = Vec::new();
    for m in ["quotations", "sales", "catalog", "contacts"] {
        recent_docs.extend(query_recent_for_module(&conn, &ctx.workspace_id, m, 6)?);
    }
    recent_docs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    recent_docs.truncate(12);

    Ok(AppBootstrapDto {
        db_path: state.db_path.clone(),
        onboarding_completed,
        settings,
        units,
        recent_docs,
    })
}

#[tauri::command]
pub fn complete_onboarding(
    state: State<'_, AppState>,
    input: Option<CompleteOnboardingInput>,
) -> AppResult<AppBootstrapDto> {
    let inp = input.unwrap_or_default();
    let ctx = state.ctx_snapshot();
    let now = now_ms();
    let hlc = Hlc::next(&ctx.device_id);

    {
        let mut conn = state.lock_conn();
        let tx = conn.transaction()?;

        if let Some(ref bname) = inp
            .business_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            tx.execute(
                "UPDATE workspaces
                 SET name = ?1,
                     business_display_name = ?1,
                     updated_at = ?2,
                     hlc_timestamp = ?3,
                     version = version + 1,
                     device_id = ?4
                 WHERE id = ?5",
                params![bname, now, hlc, ctx.device_id, ctx.workspace_id],
            )?;
        }

        if let Some(ref dname) = inp
            .device_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            pingu_sync::rename_current_device(&tx, &ctx, dname)?;
        }

        if inp.start_clean.unwrap_or(false) {
            let delete_order = [
                "document_files",
                "production_tasks",
                "sync_outbox",
                "sync_conflicts",
                "sync_blobs",
                "audit_logs",
                "sale_payments",
                "sale_items",
                "sales",
                "quotation_external_services",
                "quotation_machine_lines",
                "quotation_labor_lines",
                "quotation_supplies",
                "quotation_materials",
                "quotation_product_lines",
                "quotations",
                "inventory_balances",
                "inventory_movements",
                "catalog_items",
                "machines",
                "labor_and_process_rates",
                "contacts",
            ];
            for table in delete_order {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE workspace_id = ?1"),
                    params![ctx.workspace_id],
                )?;
            }
            tx.execute(
                "UPDATE document_sequences
                 SET next_number = 1, updated_at = ?1
                 WHERE workspace_id = ?2 AND doc_type IN ('quotation', 'sale_note')",
                params![now, ctx.workspace_id],
            )?;
        }

        tx.execute(
            "UPDATE workspaces
             SET onboarding_completed = 1, updated_at = ?1
             WHERE id = ?2",
            params![now, ctx.workspace_id],
        )?;
        tx.commit()?;
    }

    app_bootstrap(state)
}

#[tauri::command]
pub fn list_recent_docs(
    state: State<'_, AppState>,
    module: String,
    limit: Option<i64>,
) -> AppResult<Vec<DocRef>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    query_recent_for_module(&conn, &ctx.workspace_id, &module, limit.unwrap_or(5))
}

#[tauri::command]
pub fn quick_find(state: State<'_, AppState>, query: String) -> AppResult<Vec<DocRef>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let q = query.trim();
    if q.is_empty() {
        let mut all = Vec::new();
        for m in ["quotations", "sales", "catalog", "contacts"] {
            all.extend(query_recent_for_module(&conn, &ctx.workspace_id, m, 5)?);
        }
        all.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        all.truncate(20);
        return Ok(all);
    }

    let pattern = format!("%{q}%");
    let mut results = Vec::new();

    // Quotations
    {
        let mut stmt = conn.prepare(
            "SELECT id, quotation_type, icon, title, folio, updated_at
             FROM quotations
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND (title LIKE ?2 OR folio LIKE ?2)
             ORDER BY updated_at DESC LIMIT 10",
        )?;
        let rows = stmt.query_map(params![ctx.workspace_id, pattern], |r| {
            let qt: String = r.get(1)?;
            let icon: Option<String> = r.get(2)?;
            let fallback = match qt.as_str() {
                "production" => "🏭",
                "service" => "🛠️",
                _ => "🛒",
            };
            Ok(DocRef {
                module: "quotations".to_string(),
                kind: Some(qt),
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| fallback.to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?;
        for r in rows {
            results.push(r?);
        }
    }

    // Sales
    {
        let mut stmt = conn.prepare(
            "SELECT id, status, icon, sale_note_folio, customer_name_snapshot, updated_at
             FROM sales
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND (sale_note_folio LIKE ?2 OR COALESCE(customer_name_snapshot, '') LIKE ?2)
             ORDER BY updated_at DESC LIMIT 8",
        )?;
        let rows = stmt.query_map(params![ctx.workspace_id, pattern], |r| {
            let icon: Option<String> = r.get(2)?;
            Ok(DocRef {
                module: "sales".to_string(),
                kind: r.get(1)?,
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| "🧾".to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?;
        for r in rows {
            results.push(r?);
        }
    }

    // Catalog items, machines, rates
    {
        let mut stmt = conn.prepare(
            "SELECT 'item' as k, id, icon, name, item_kind, updated_at
             FROM catalog_items
             WHERE workspace_id = ?1 AND deleted_at IS NULL AND (name LIKE ?2 OR COALESCE(sku,'') LIKE ?2)
             UNION ALL
             SELECT 'machine' as k, id, icon, name, 'Máquina', updated_at
             FROM machines
             WHERE workspace_id = ?1 AND deleted_at IS NULL AND name LIKE ?2
             UNION ALL
             SELECT 'rate' as k, id, icon, name, rate_kind, updated_at
             FROM labor_and_process_rates
             WHERE workspace_id = ?1 AND deleted_at IS NULL AND name LIKE ?2
             ORDER BY updated_at DESC LIMIT 10",
        )?;
        let rows = stmt.query_map(params![ctx.workspace_id, pattern], |r| {
            let kind: String = r.get(0)?;
            let icon: Option<String> = r.get(2)?;
            let fallback = match kind.as_str() {
                "machine" => "🖨️",
                "rate" => "🔧",
                _ => "📦",
            };
            Ok(DocRef {
                module: "catalog".to_string(),
                kind: Some(kind),
                id: r.get(1)?,
                icon: icon.unwrap_or_else(|| fallback.to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?;
        for r in rows {
            results.push(r?);
        }
    }

    // Contacts
    {
        let mut stmt = conn.prepare(
            "SELECT id, contact_type, icon, display_name, phone, updated_at
             FROM contacts
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND (display_name LIKE ?2 OR COALESCE(phone,'') LIKE ?2 OR COALESCE(email,'') LIKE ?2)
             ORDER BY updated_at DESC LIMIT 8",
        )?;
        let rows = stmt.query_map(params![ctx.workspace_id, pattern], |r| {
            let ct: String = r.get(1)?;
            let icon: Option<String> = r.get(2)?;
            let fallback = if ct == "supplier" { "🏭" } else { "👤" };
            Ok(DocRef {
                module: "contacts".to_string(),
                kind: Some(ct),
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| fallback.to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?;
        for r in rows {
            results.push(r?);
        }
    }

    // Production Tasks
    {
        let mut stmt = conn.prepare(
            "SELECT id, production_status, icon, title, source_type, updated_at
             FROM production_tasks
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND (title LIKE ?2 OR COALESCE(notes,'') LIKE ?2)
             ORDER BY updated_at DESC LIMIT 8",
        )?;
        let rows = stmt.query_map(params![ctx.workspace_id, pattern], |r| {
            let icon: Option<String> = r.get(2)?;
            Ok(DocRef {
                module: "tasks".to_string(),
                kind: r.get(1)?,
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| "📋".to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?;
        for r in rows {
            results.push(r?);
        }
    }

    results.truncate(30);
    Ok(results)
}

#[tauri::command]
pub fn list_trash(state: State<'_, AppState>) -> AppResult<Vec<TrashItemDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let mut items = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT 'quotations' as m, quotation_type as k, id, COALESCE(icon, '📄'), title, folio, deleted_at
         FROM quotations WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'sales' as m, status as k, id, COALESCE(icon, '🧾'), sale_note_folio, customer_name_snapshot, deleted_at
         FROM sales WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'contacts' as m, contact_type as k, id, COALESCE(icon, '👤'), display_name, phone, deleted_at
         FROM contacts WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'catalog' as m, 'item' as k, id, COALESCE(icon, '📦'), name, item_kind, deleted_at
         FROM catalog_items WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'catalog' as m, 'machine' as k, id, COALESCE(icon, '🖨️'), name, model, deleted_at
         FROM machines WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'catalog' as m, 'rate' as k, id, COALESCE(icon, '🔧'), name, rate_kind, deleted_at
         FROM labor_and_process_rates WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'tasks' as m, production_status as k, id, COALESCE(icon, '📋'), title, source_type, deleted_at
         FROM production_tasks WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT 'files' as m, module_code as k, id, '📄', file_name, relative_folder, deleted_at
         FROM document_files WHERE workspace_id = ?1 AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC",
    )?;
    let rows = stmt.query_map(params![ctx.workspace_id], |r| {
        Ok(TrashItemDto {
            module: r.get(0)?,
            kind: r.get(1)?,
            id: r.get(2)?,
            icon: r.get(3)?,
            title: r.get(4)?,
            subtitle: r.get(5)?,
            deleted_at: r.get(6)?,
        })
    })?;
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

#[tauri::command]
pub fn restore_doc(
    state: State<'_, AppState>,
    module: String,
    kind: Option<String>,
    id: String,
) -> AppResult<()> {
    let table = match (module.as_str(), kind.as_deref()) {
        ("quotations", _) => "quotations",
        ("sales", _) => "sales",
        ("contacts", _) => "contacts",
        ("catalog", Some("machine")) => "machines",
        ("catalog", Some("rate")) => "labor_and_process_rates",
        ("catalog", _) => "catalog_items",
        ("tasks", _) => "production_tasks",
        ("files", _) => "document_files",
        _ => return Err(AppError::Message(format!("Unknown module: {module}"))),
    };

    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let meta = meta_values(&ctx);
    let sql = format!(
        "UPDATE {table}
         SET deleted_at = NULL, updated_at = ?1, hlc_timestamp = ?2,
             device_id = ?3, version = version + 1, sync_status = 'pending'
         WHERE workspace_id = ?4 AND id = ?5 AND deleted_at IS NOT NULL"
    );
    let affected = tx.execute(
        &sql,
        params![meta.now, meta.hlc, meta.device_id, ctx.workspace_id, id],
    )?;
    if affected > 0 {
        let version: i64 = tx.query_row(
            &format!("SELECT version FROM {table} WHERE id = ?1"),
            params![id],
            |r| r.get(0),
        )?;
        let payload = serde_json::json!({ "id": id, "restoredAt": meta.now });
        record_outbox(&tx, &ctx, table, &id, "UPDATE", &payload, version)?;
    }
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub fn reset_local_database(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let ctx = state.ctx_snapshot();
    let now = now_ms();
    let hlc = Hlc::next(&ctx.device_id);

    {
        let mut conn = state.lock_conn();
        let tx = conn.transaction()?;

        let delete_order = [
            "document_files",
            "production_tasks",
            "sync_outbox",
            "sync_conflicts",
            "sync_blobs",
            "audit_logs",
            "sale_payments",
            "sale_items",
            "sales",
            "quotation_external_services",
            "quotation_machine_lines",
            "quotation_labor_lines",
            "quotation_supplies",
            "quotation_materials",
            "quotation_product_lines",
            "quotations",
            "inventory_balances",
            "inventory_movements",
            "catalog_items",
            "machines",
            "labor_and_process_rates",
            "contacts",
        ];
        for table in delete_order {
            tx.execute(
                &format!("DELETE FROM {table} WHERE workspace_id = ?1"),
                params![ctx.workspace_id],
            )?;
        }

        tx.execute(
            "UPDATE sync_state
             SET last_pull_cursor = NULL,
                 last_push_hlc = NULL,
                 last_successful_sync_at = NULL,
                 last_error = NULL,
                 is_syncing = 0
             WHERE workspace_id = ?1",
            params![ctx.workspace_id],
        )?;

        tx.execute(
            "UPDATE document_sequences
             SET next_number = 1, updated_at = ?1
             WHERE workspace_id = ?2 AND doc_type IN ('quotation', 'sale_note')",
            params![now, ctx.workspace_id],
        )?;

        tx.execute(
            "UPDATE workspaces
             SET sync_mode = 'local_only',
                 onboarding_completed = 0,
                 cloud_endpoint = NULL,
                 sync_token = NULL,
                 s3_bucket = NULL,
                 s3_access_key = NULL,
                 s3_secret_key = NULL,
                 updated_at = ?1,
                 hlc_timestamp = ?2,
                 version = version + 1,
                 device_id = ?3
             WHERE id = ?4",
            params![now, hlc, ctx.device_id, ctx.workspace_id],
        )?;

        tx.commit()?;
    }

    let _ = app.emit("pingu:reset-onboarding", ());
    Ok(())
}
