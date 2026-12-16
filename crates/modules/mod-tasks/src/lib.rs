use pingu_database::{meta_values, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::{new_id, now_ms, DocRef};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const DAY_MS: i64 = 86_400_000;

const VALID_STATUSES: &[&str] = &[
    "pending",
    "in_progress",
    "paused",
    "done",
    "delivered",
    "cancelled",
];

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Task not found: {0}")]
    NotFound(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductionTaskDto {
    pub id: String,
    pub icon: String,
    pub title: String,
    pub notes: Option<String>,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub client_orders_count: i64,
    pub quotation_id: Option<String>,
    pub quotation_ref: Option<DocRef>,
    pub sale_id: Option<String>,
    pub sale_ref: Option<DocRef>,
    pub source_type: String,
    pub is_converted_to_sale: bool,
    pub has_payment: bool,
    pub payment_state: String,
    pub paid_total_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub due_date: Option<i64>,
    pub due_urgency: String,
    pub production_status: String,
    pub is_pinned: bool,
    pub manual_boost: i64,
    pub priority_score: i64,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CreateTaskInput {
    pub title: Option<String>,
    pub icon: Option<String>,
    pub notes: Option<String>,
    pub contact_id: Option<String>,
    pub quotation_id: Option<String>,
    pub sale_id: Option<String>,
    pub due_date: Option<i64>,
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub icon: Option<String>,
    pub notes: Option<String>,
    pub contact_id: Option<String>,
    pub clear_contact: Option<bool>,
    pub production_status: Option<String>,
    pub due_date: Option<i64>,
    pub clear_due_date: Option<bool>,
    pub is_pinned: Option<bool>,
    pub manual_boost: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskQueueSummaryDto {
    pub total_active: i64,
    pub paid_count: i64,
    pub in_progress_count: i64,
    pub overdue_or_urgent_count: i64,
    pub quotation_count: i64,
    pub sale_count: i64,
}

/// Computes the automatic priority score and delivery urgency label for a production task.
///
/// Precedence rules:
/// - Pinned by operator (`+100_000`)
/// - Payment recorded (`+12_000` paid, `+10_000` partial) — highest automatic business priority
/// - Converted to Sale (`+1_000`)
/// - Delivery due date urgency (`+800` overdue .. `+100` scheduled)
/// - Client historical order count (`min(count, 50) * 10`, up to `+500`)
/// - Manual boost (`+manual_boost`)
pub fn compute_priority_score(
    is_pinned: bool,
    payment_state: &str,
    is_converted_to_sale: bool,
    due_date: Option<i64>,
    now: i64,
    client_orders_count: i64,
    manual_boost: i64,
) -> (i64, &'static str) {
    let mut score: i64 = 0;

    if is_pinned {
        score += 100_000;
    }

    score += match payment_state {
        "paid" => 12_000,
        "partial" => 10_000,
        _ => 0,
    };

    if is_converted_to_sale {
        score += 1_000;
    }

    let (due_bonus, due_urgency) = match due_date {
        Some(d) => {
            let diff = d - now;
            if diff <= 0 {
                (800, "overdue")
            } else if diff <= DAY_MS {
                (600, "urgent")
            } else if diff <= 3 * DAY_MS {
                (400, "soon")
            } else if diff <= 7 * DAY_MS {
                (200, "scheduled")
            } else {
                (100, "scheduled")
            }
        }
        None => (0, "none"),
    };
    score += due_bonus;

    score += client_orders_count.clamp(0, 50) * 10;
    score += manual_boost;

    (score, due_urgency)
}

const SELECT_TASKS_SQL: &str = "
    SELECT
        t.id,
        t.icon,
        t.title,
        t.notes,
        t.contact_id,
        c.display_name,
        t.quotation_id,
        q.quotation_type,
        q.icon,
        q.title,
        q.folio,
        q.updated_at,
        t.sale_id,
        s.status,
        s.icon,
        s.sale_note_folio,
        s.customer_name_snapshot,
        s.updated_at,
        COALESCE(s.paid_total_scaled, 0),
        COALESCE(s.total_with_tax_scaled, 0),
        t.source_type,
        t.production_status,
        t.due_date,
        t.is_pinned,
        t.manual_boost,
        t.version,
        t.created_at,
        t.updated_at,
        CASE
            WHEN t.contact_id IS NULL THEN 0
            ELSE (
                (SELECT COUNT(*) FROM sales sc
                 WHERE sc.workspace_id = t.workspace_id
                   AND sc.contact_id = t.contact_id
                   AND sc.deleted_at IS NULL
                   AND sc.status != 'cancelled')
                +
                (SELECT COUNT(*) FROM quotations qc
                 WHERE qc.workspace_id = t.workspace_id
                   AND qc.contact_id = t.contact_id
                   AND qc.deleted_at IS NULL)
            )
        END AS client_orders_count
    FROM production_tasks t
    LEFT JOIN contacts c ON c.id = t.contact_id AND c.deleted_at IS NULL
    LEFT JOIN quotations q ON q.id = t.quotation_id AND q.deleted_at IS NULL
    LEFT JOIN sales s ON s.id = t.sale_id AND s.deleted_at IS NULL
    WHERE t.workspace_id = ?1 AND t.deleted_at IS NULL
";

fn map_task_row(r: &rusqlite::Row<'_>, now: i64) -> rusqlite::Result<ProductionTaskDto> {
    let icon: Option<String> = r.get(1)?;
    let contact_id: Option<String> = r.get(4)?;
    let contact_name: Option<String> = r.get(5)?;

    let quotation_id: Option<String> = r.get(6)?;
    let q_type: Option<String> = r.get(7)?;
    let q_icon: Option<String> = r.get(8)?;
    let q_title: Option<String> = r.get(9)?;
    let q_folio: Option<String> = r.get(10)?;
    let q_updated: Option<i64> = r.get(11)?;

    let quotation_ref = match (quotation_id.as_ref(), q_title) {
        (Some(qid), Some(qt_title)) => {
            let fallback = match q_type.as_deref() {
                Some("production") => "🏭",
                Some("service") => "🛠️",
                _ => "🛒",
            };
            Some(DocRef {
                module: "quotations".to_string(),
                kind: q_type,
                id: qid.clone(),
                icon: q_icon.unwrap_or_else(|| fallback.to_string()),
                title: qt_title,
                subtitle: q_folio,
                updated_at: q_updated.unwrap_or(0),
            })
        }
        _ => None,
    };

    let sale_id: Option<String> = r.get(12)?;
    let s_status: Option<String> = r.get(13)?;
    let s_icon: Option<String> = r.get(14)?;
    let s_folio: Option<String> = r.get(15)?;
    let s_customer: Option<String> = r.get(16)?;
    let s_updated: Option<i64> = r.get(17)?;

    let sale_ref = match (sale_id.as_ref(), s_folio) {
        (Some(sid), Some(folio)) => Some(DocRef {
            module: "sales".to_string(),
            kind: s_status.clone(),
            id: sid.clone(),
            icon: s_icon.unwrap_or_else(|| "🧾".to_string()),
            title: folio,
            subtitle: s_customer,
            updated_at: s_updated.unwrap_or(0),
        }),
        _ => None,
    };

    let paid_total_scaled: i64 = r.get(18)?;
    let total_with_tax_scaled: i64 = r.get(19)?;
    let source_type: String = r.get(20)?;
    let production_status: String = r.get(21)?;
    let due_date: Option<i64> = r.get(22)?;
    let is_pinned: bool = r.get::<_, i64>(23)? != 0;
    let manual_boost: i64 = r.get(24)?;
    let version: i64 = r.get(25)?;
    let created_at: i64 = r.get(26)?;
    let updated_at: i64 = r.get(27)?;
    let client_orders_count: i64 = r.get(28)?;

    let is_converted_to_sale = sale_ref.is_some() || (sale_id.is_some() && source_type == "sale");
    let payment_state = if !is_converted_to_sale || paid_total_scaled <= 0 {
        "unpaid".to_string()
    } else if total_with_tax_scaled > 0 && paid_total_scaled >= total_with_tax_scaled {
        "paid".to_string()
    } else if s_status.as_deref() == Some("paid") || s_status.as_deref() == Some("delivered") {
        "paid".to_string()
    } else {
        "partial".to_string()
    };
    let has_payment = payment_state != "unpaid";

    let (priority_score, due_urgency) = compute_priority_score(
        is_pinned,
        &payment_state,
        is_converted_to_sale,
        due_date,
        now,
        client_orders_count,
        manual_boost,
    );

    let fallback_icon = if is_converted_to_sale {
        "🧾"
    } else if quotation_id.is_some() {
        "🏭"
    } else {
        "📋"
    };

    Ok(ProductionTaskDto {
        id: r.get(0)?,
        icon: icon.unwrap_or_else(|| fallback_icon.to_string()),
        title: r.get(2)?,
        notes: r.get(3)?,
        contact_id,
        contact_name,
        client_orders_count,
        quotation_id,
        quotation_ref,
        sale_id,
        sale_ref,
        source_type,
        is_converted_to_sale,
        has_payment,
        payment_state,
        paid_total_scaled,
        total_with_tax_scaled,
        due_date,
        due_urgency: due_urgency.to_string(),
        production_status,
        is_pinned,
        manual_boost,
        priority_score,
        version,
        created_at,
        updated_at,
    })
}

pub fn list(
    conn: &Connection,
    ctx: &Ctx,
    include_closed: bool,
) -> Result<Vec<ProductionTaskDto>, TaskError> {
    let now = now_ms();
    let sql = if include_closed {
        SELECT_TASKS_SQL.to_string()
    } else {
        format!("{SELECT_TASKS_SQL} AND t.production_status NOT IN ('delivered', 'cancelled')")
    };

    let mut stmt = conn.prepare(&sql)?;
    let mut items = stmt
        .query_map(params![ctx.workspace_id], |r| map_task_row(r, now))?
        .collect::<Result<Vec<_>, _>>()?;

    items.sort_by(|a, b| {
        b.priority_score
            .cmp(&a.priority_score)
            .then_with(|| match (a.due_date, b.due_date) {
                (Some(da), Some(db)) => da.cmp(&db),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then_with(|| a.created_at.cmp(&b.created_at))
    });

    Ok(items)
}

pub fn get(conn: &Connection, ctx: &Ctx, id: &str) -> Result<ProductionTaskDto, TaskError> {
    let now = now_ms();
    let sql = format!("{SELECT_TASKS_SQL} AND t.id = ?2");
    conn.query_row(&sql, params![ctx.workspace_id, id], |r| map_task_row(r, now))
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => TaskError::NotFound(id.to_string()),
            other => TaskError::Sqlite(other),
        })
}

pub fn create(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: CreateTaskInput,
) -> Result<ProductionTaskDto, TaskError> {
    let mut quotation_id = input
        .quotation_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let sale_id = input
        .sale_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut contact_id = input
        .contact_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let source_type = if let Some(ref sid) = sale_id {
        let (folio, s_icon, s_contact_id, s_customer): (
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = tx
            .query_row(
                "SELECT sale_note_folio, icon, contact_id, customer_name_snapshot
                 FROM sales
                 WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, sid],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => TaskError::NotFound(sid.clone()),
                other => TaskError::Sqlite(other),
            })?;

        let first_item_desc_and_qid: Option<(Option<String>, String)> = tx
            .query_row(
                "SELECT quotation_id, description
                 FROM sale_items
                 WHERE sale_id = ?1 AND deleted_at IS NULL
                 ORDER BY line_order ASC LIMIT 1",
                params![sid],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();

        if quotation_id.is_none() {
            quotation_id = first_item_desc_and_qid.as_ref().and_then(|(q, _)| q.clone());
        }
        if contact_id.is_none() {
            contact_id = s_contact_id;
        }
        if title.is_none() {
            let item_label = first_item_desc_and_qid
                .as_ref()
                .map(|(_, d)| d.as_str())
                .or(s_customer.as_deref());
            title = Some(match item_label {
                Some(lbl) if !lbl.is_empty() => format!("{folio} · {lbl}"),
                _ => folio,
            });
        }
        if icon.is_none() {
            icon = s_icon.or_else(|| Some("🧾".to_string()));
        }
        "sale"
    } else if let Some(ref qid) = quotation_id {
        let (q_title, q_icon, q_contact_id): (String, Option<String>, Option<String>) = tx
            .query_row(
                "SELECT title, icon, contact_id
                 FROM quotations
                 WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, qid],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => TaskError::NotFound(qid.clone()),
                other => TaskError::Sqlite(other),
            })?;

        if contact_id.is_none() {
            contact_id = q_contact_id;
        }
        if title.is_none() {
            title = Some(q_title);
        }
        if icon.is_none() {
            icon = q_icon.or_else(|| Some("🏭".to_string()));
        }
        "quotation"
    } else {
        if title.is_none() {
            return Err(TaskError::InvalidInput(
                "El título es obligatorio para una tarea manual".to_string(),
            ));
        }
        if icon.is_none() {
            icon = Some("📋".to_string());
        }
        "manual"
    };

    let final_title = title.ok_or_else(|| {
        TaskError::InvalidInput("El título del pedido no puede estar vacío".to_string())
    })?;
    let id = new_id();
    let meta = meta_values(ctx);
    let is_pinned = if input.is_pinned.unwrap_or(false) {
        1_i64
    } else {
        0_i64
    };
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    tx.execute(
        "INSERT INTO production_tasks (
            id, workspace_id, icon, title, notes, contact_id, quotation_id, sale_id,
            source_type, production_status, due_date, is_pinned, manual_boost,
            created_by_user_id, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            ?9, 'pending', ?10, ?11, 0,
            ?12, ?13, ?13, ?14, 1, ?15, 'pending'
        )",
        params![
            id,
            ctx.workspace_id,
            icon,
            final_title,
            notes,
            contact_id,
            quotation_id,
            sale_id,
            source_type,
            input.due_date,
            is_pinned,
            ctx.user_id,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let doc = get(tx, ctx, &id)?;
    record_outbox(tx, ctx, "production_tasks", &id, "INSERT", &doc, 1)?;
    Ok(doc)
}

pub fn update(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
    input: UpdateTaskInput,
) -> Result<ProductionTaskDto, TaskError> {
    let current = get(tx, ctx, id)?;
    let meta = meta_values(ctx);

    let next_title = match input.title.as_deref().map(str::trim) {
        Some(t) if t.is_empty() => {
            return Err(TaskError::InvalidInput(
                "El título no puede estar vacío".to_string(),
            ))
        }
        Some(t) => t.to_string(),
        None => current.title,
    };

    let next_status = match input.production_status.as_deref() {
        Some(st) => {
            if !VALID_STATUSES.contains(&st) {
                return Err(TaskError::InvalidInput(format!(
                    "Estado de producción inválido: {st}"
                )));
            }
            st.to_string()
        }
        None => current.production_status,
    };

    let next_contact_id = if input.clear_contact.unwrap_or(false) {
        None
    } else if input.contact_id.is_some() {
        input.contact_id.filter(|s| !s.trim().is_empty())
    } else {
        current.contact_id
    };

    let next_due_date = if input.clear_due_date.unwrap_or(false) {
        None
    } else if input.due_date.is_some() {
        input.due_date
    } else {
        current.due_date
    };

    let next_is_pinned = if input.is_pinned.unwrap_or(current.is_pinned) {
        1_i64
    } else {
        0_i64
    };
    let next_boost = input.manual_boost.unwrap_or(current.manual_boost);
    let next_icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or(current.icon);
    let next_notes = match input.notes {
        Some(n) => {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        }
        None => current.notes,
    };

    tx.execute(
        "UPDATE production_tasks
         SET icon = ?1,
             title = ?2,
             notes = ?3,
             contact_id = ?4,
             production_status = ?5,
             due_date = ?6,
             is_pinned = ?7,
             manual_boost = ?8,
             updated_at = ?9,
             hlc_timestamp = ?10,
             device_id = ?11,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?12 AND id = ?13 AND deleted_at IS NULL",
        params![
            next_icon,
            next_title,
            next_notes,
            next_contact_id,
            next_status,
            next_due_date,
            next_is_pinned,
            next_boost,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;

    let doc = get(tx, ctx, id)?;
    record_outbox(tx, ctx, "production_tasks", id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn delete(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), TaskError> {
    soft_delete(tx, ctx, "production_tasks", id)?;
    Ok(())
}

/// Automatically links any active production task pointing to `quotation_id`
/// (with no sale assigned yet) to the newly created `sale_id`.
pub fn link_sale_for_quotation(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    quotation_id: &str,
    sale_id: &str,
    contact_id: Option<&str>,
) -> Result<(), TaskError> {
    let meta = meta_values(ctx);
    let mut stmt = tx.prepare(
        "SELECT id, contact_id
         FROM production_tasks
         WHERE workspace_id = ?1
           AND quotation_id = ?2
           AND sale_id IS NULL
           AND deleted_at IS NULL",
    )?;
    let rows = stmt
        .query_map(params![ctx.workspace_id, quotation_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    for (task_id, existing_contact) in rows {
        let next_contact = contact_id.map(str::to_string).or(existing_contact);
        tx.execute(
            "UPDATE production_tasks
             SET sale_id = ?1,
                 source_type = 'sale',
                 contact_id = ?2,
                 updated_at = ?3,
                 hlc_timestamp = ?4,
                 device_id = ?5,
                 version = version + 1,
                 sync_status = 'pending'
             WHERE id = ?6 AND workspace_id = ?7",
            params![
                sale_id,
                next_contact,
                meta.now,
                meta.hlc,
                meta.device_id,
                task_id,
                ctx.workspace_id,
            ],
        )?;
        let doc = get(tx, ctx, &task_id)?;
        record_outbox(tx, ctx, "production_tasks", &task_id, "UPDATE", &doc, doc.version)?;
    }
    Ok(())
}

/// Links a specific production task to a newly created sale.
pub fn link_sale_by_task_id(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    task_id: &str,
    sale_id: &str,
    contact_id: Option<&str>,
) -> Result<ProductionTaskDto, TaskError> {
    let current = get(tx, ctx, task_id)?;
    let meta = meta_values(ctx);
    let next_contact = contact_id.map(str::to_string).or(current.contact_id);

    tx.execute(
        "UPDATE production_tasks
         SET sale_id = ?1,
             source_type = 'sale',
             contact_id = ?2,
             updated_at = ?3,
             hlc_timestamp = ?4,
             device_id = ?5,
             version = version + 1,
             sync_status = 'pending'
         WHERE id = ?6 AND workspace_id = ?7 AND deleted_at IS NULL",
        params![
            sale_id,
            next_contact,
            meta.now,
            meta.hlc,
            meta.device_id,
            task_id,
            ctx.workspace_id,
        ],
    )?;

    let doc = get(tx, ctx, task_id)?;
    record_outbox(tx, ctx, "production_tasks", task_id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn summary(conn: &Connection, ctx: &Ctx) -> Result<TaskQueueSummaryDto, TaskError> {
    let active = list(conn, ctx, false)?;
    let mut out = TaskQueueSummaryDto {
        total_active: active.len() as i64,
        paid_count: 0,
        in_progress_count: 0,
        overdue_or_urgent_count: 0,
        quotation_count: 0,
        sale_count: 0,
    };
    for t in &active {
        if t.has_payment {
            out.paid_count += 1;
        }
        if t.production_status == "in_progress" {
            out.in_progress_count += 1;
        }
        if t.due_urgency == "overdue" || t.due_urgency == "urgent" {
            out.overdue_or_urgent_count += 1;
        }
        if t.is_converted_to_sale {
            out.sale_count += 1;
        } else if t.quotation_id.is_some() {
            out.quotation_count += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pingu_database::{load_ctx, migrate, open_in_memory, seed_if_empty};
    use pingu_foundation::{RoundingMode, RoundingTarget};
    use pingu_quotations::{create as create_quotation, save as save_quotation, QuotationDraft};
    use pingu_sales::{add_payment, create_from_quotation};

    #[test]
    fn priority_rules_order_matches_specification() {
        let now = 1_700_000_000_000_i64;
        // Rule 1: Client orders count
        let (low_client, _) = compute_priority_score(false, "unpaid", false, None, now, 1, 0);
        let (high_client, _) = compute_priority_score(false, "unpaid", false, None, now, 10, 0);
        assert!(high_client > low_client);

        // Rule 2: Converted to Sale > Quotation
        let (sale_unpaid, _) = compute_priority_score(false, "unpaid", true, None, now, 0, 0);
        assert!(sale_unpaid > high_client);

        // Rule 4: Delivery due date boosts priority by urgency
        let (sale_urgent, urg) = compute_priority_score(
            false,
            "unpaid",
            true,
            Some(now + 3_600_000),
            now,
            0,
            0,
        );
        assert_eq!(urg, "urgent");
        assert!(sale_urgent > sale_unpaid);

        // Rule 3: Payment recorded jumps to maximum automatic priority
        let (sale_paid, _) = compute_priority_score(false, "paid", true, None, now, 0, 0);
        assert!(sale_paid > sale_urgent);

        // Manual pin beats everything
        let (pinned, _) = compute_priority_score(true, "unpaid", false, None, now, 0, 0);
        assert!(pinned > sale_paid);
    }

    #[test]
    fn quotation_to_sale_and_payment_lifecycle_elevates_priority() {
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        seed_if_empty(&mut conn).unwrap();
        let ctx = load_ctx(&conn).unwrap();

        let tx = conn.transaction().unwrap();
        let q1 = create_quotation(&tx, &ctx, "production", None).unwrap();
        save_quotation(
            &tx,
            &ctx,
            QuotationDraft {
                id: q1.id.clone(),
                quotation_type: "production".to_string(),
                icon: Some("🏭".to_string()),
                title: "Llavero Personalizado".to_string(),
                description: None,
                contact_id: None,
                category_id: None,
                is_template: false,
                status: "ready".to_string(),
                batch_qty_scaled: 10_000,
                batch_unit_label: "pieza".to_string(),
                profit_margin_bps: 10_000,
                tax_rate_bps: 1600,
                rounding_mode: RoundingMode::None,
                rounding_step_scaled: 10_000,
                rounding_target: RoundingTarget::WithTax,
                valid_until: None,
                terms_and_notes: None,
                internal_notes: None,
                image_path: None,
                product_lines: vec![],
                materials: vec![],
                supplies: vec![],
                labor_lines: vec![pingu_quotations::QuotationLaborLineDraft {
                    id: None,
                    rate_id: None,
                    description: "Diseño".to_string(),
                    billing_mode: "fixed".to_string(),
                    duration_minutes: 0,
                    qty_scaled: 10_000,
                    unit_rate_scaled: 1_000_000,
                }],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();

        let q2 = create_quotation(&tx, &ctx, "production", None).unwrap();
        save_quotation(
            &tx,
            &ctx,
            QuotationDraft {
                id: q2.id.clone(),
                quotation_type: "production".to_string(),
                icon: Some("🏭".to_string()),
                title: "Taza Sublimada".to_string(),
                description: None,
                contact_id: None,
                category_id: None,
                is_template: false,
                status: "ready".to_string(),
                batch_qty_scaled: 10_000,
                batch_unit_label: "pieza".to_string(),
                profit_margin_bps: 10_000,
                tax_rate_bps: 1600,
                rounding_mode: RoundingMode::None,
                rounding_step_scaled: 10_000,
                rounding_target: RoundingTarget::WithTax,
                valid_until: None,
                terms_and_notes: None,
                internal_notes: None,
                image_path: None,
                product_lines: vec![],
                materials: vec![],
                supplies: vec![],
                labor_lines: vec![pingu_quotations::QuotationLaborLineDraft {
                    id: None,
                    rate_id: None,
                    description: "Sublimación".to_string(),
                    billing_mode: "fixed".to_string(),
                    duration_minutes: 0,
                    qty_scaled: 10_000,
                    unit_rate_scaled: 1_000_000,
                }],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();

        // Task 1: from quotation q1 (with urgent due date)
        let t1 = create(
            &tx,
            &ctx,
            CreateTaskInput {
                quotation_id: Some(q1.id.clone()),
                due_date: Some(now_ms() + 12 * 3_600_000),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(t1.source_type, "quotation");
        assert!(!t1.is_converted_to_sale);

        // Task 2: from quotation q2 (no due date)
        let t2 = create(
            &tx,
            &ctx,
            CreateTaskInput {
                quotation_id: Some(q2.id.clone()),
                ..Default::default()
            },
        )
        .unwrap();

        // Initially t1 > t2 because of due date
        let queue_before = list(&tx, &ctx, false).unwrap();
        assert_eq!(queue_before[0].id, t1.id);

        // Convert q2 to sale and auto-link task 2
        let sale2 = create_from_quotation(&tx, &ctx, &q2.id, 10_000, None).unwrap();
        link_sale_for_quotation(&tx, &ctx, &q2.id, &sale2.id, None).unwrap();

        // Add payment to sale2 -> t2 jumps to #1 with max automatic priority
        add_payment(&tx, &ctx, &sale2.id, sale2.total_with_tax_scaled, "cash", None, None)
            .unwrap();

        let queue_after = list(&tx, &ctx, false).unwrap();
        assert_eq!(queue_after[0].id, t2.id);
        assert!(queue_after[0].is_converted_to_sale);
        assert!(queue_after[0].has_payment);
        assert_eq!(queue_after[0].payment_state, "paid");

        tx.commit().unwrap();
    }
}
