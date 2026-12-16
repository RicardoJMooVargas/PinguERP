use pingu_database::{meta_values, next_folio, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::{mul_scaled, new_id, now_ms, round_div, DocRef};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaleError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Sale not found: {0}")]
    NotFound(String),
    #[error("Quotation not found: {0}")]
    QuotationNotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleSummaryDto {
    pub id: String,
    pub sale_note_folio: String,
    pub icon: String,
    pub contact_id: Option<String>,
    pub customer_name_snapshot: Option<String>,
    pub sale_date: i64,
    pub status: String,
    pub invoicing_status: String,
    pub total_cost_scaled: i64,
    pub subtotal_without_tax_scaled: i64,
    pub tax_total_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub gross_profit_scaled: i64,
    pub paid_total_scaled: i64,
    pub balance_due_scaled: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleItemDto {
    pub id: String,
    pub line_order: i64,
    pub source_type: String,
    pub quotation_id: Option<String>,
    pub quotation_ref: Option<DocRef>,
    pub quotation_type_snapshot: Option<String>,
    pub catalog_item_id: Option<String>,
    pub description: String,
    pub qty_scaled: i64,
    pub unit_cost_snapshot_scaled: i64,
    pub tax_rate_bps: i64,
    pub unit_price_without_tax_scaled: i64,
    pub unit_price_with_tax_scaled: i64,
    pub discount_bps: i64,
    pub line_cost_total_scaled: i64,
    pub line_subtotal_without_tax_scaled: i64,
    pub line_tax_scaled: i64,
    pub line_total_with_tax_scaled: i64,
    pub line_profit_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SalePaymentDto {
    pub id: String,
    pub payment_direction: String,
    pub payment_method: String,
    pub amount_scaled: i64,
    pub reference_number: Option<String>,
    pub paid_at: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleDoc {
    pub id: String,
    pub sale_note_folio: String,
    pub icon: String,
    pub contact_id: Option<String>,
    pub customer_name_snapshot: Option<String>,
    pub sale_date: i64,
    pub status: String,
    pub total_cost_scaled: i64,
    pub subtotal_without_tax_scaled: i64,
    pub discount_total_scaled: i64,
    pub tax_total_scaled: i64,
    pub rounding_adjustment_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub gross_profit_scaled: i64,
    pub effective_margin_bps: i64,
    pub paid_total_scaled: i64,
    pub balance_due_scaled: i64,
    pub invoicing_status: String,
    pub external_invoice_ref: Option<String>,
    pub notes_for_customer: Option<String>,
    pub internal_notes: Option<String>,
    pub image_path: Option<String>,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub items: Vec<SaleItemDto>,
    pub payments: Vec<SalePaymentDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaleMetaUpdate {
    pub icon: Option<String>,
    pub status: Option<String>,
    pub invoicing_status: Option<String>,
    pub contact_id: Option<String>,
    pub clear_contact: Option<bool>,
    pub notes_for_customer: Option<String>,
    pub internal_notes: Option<String>,
    #[serde(default)]
    pub image_path: Option<String>,
    #[serde(default)]
    pub clear_image: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SalesKpiSummaryDto {
    pub revenue_without_tax_scaled: i64,
    pub tax_total_scaled: i64,
    pub revenue_with_tax_scaled: i64,
    pub gross_profit_scaled: i64,
    pub receivables_scaled: i64,
    pub count: i64,
}

pub fn list(
    conn: &Connection,
    ctx: &Ctx,
    status: Option<&str>,
) -> Result<Vec<SaleSummaryDto>, SaleError> {
    let base = "SELECT id, sale_note_folio, icon, contact_id, customer_name_snapshot,
                       sale_date, status, invoicing_status,
                       total_cost_scaled, subtotal_without_tax_scaled, tax_total_scaled,
                       total_with_tax_scaled, gross_profit_scaled, paid_total_scaled, updated_at
                FROM sales
                WHERE workspace_id = ?1 AND deleted_at IS NULL";
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<SaleSummaryDto> {
        let icon: Option<String> = r.get(2)?;
        let total: i64 = r.get(11)?;
        let paid: i64 = r.get(13)?;
        Ok(SaleSummaryDto {
            id: r.get(0)?,
            sale_note_folio: r.get(1)?,
            icon: icon.unwrap_or_else(|| "🧾".to_string()),
            contact_id: r.get(3)?,
            customer_name_snapshot: r.get(4)?,
            sale_date: r.get(5)?,
            status: r.get(6)?,
            invoicing_status: r.get(7)?,
            total_cost_scaled: r.get(8)?,
            subtotal_without_tax_scaled: r.get(9)?,
            tax_total_scaled: r.get(10)?,
            total_with_tax_scaled: total,
            gross_profit_scaled: r.get(12)?,
            paid_total_scaled: paid,
            balance_due_scaled: (total - paid).max(0),
            updated_at: r.get(14)?,
        })
    };

    let rows = if let Some(st) = status {
        let mut stmt = conn.prepare(&format!("{base} AND status = ?2 ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id, st], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let mut stmt = conn.prepare(&format!("{base} ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

pub fn get(conn: &Connection, ctx: &Ctx, id: &str) -> Result<SaleDoc, SaleError> {
    let mut doc = conn
        .query_row(
            "SELECT id, sale_note_folio, icon, contact_id, customer_name_snapshot,
                    sale_date, status, total_cost_scaled, subtotal_without_tax_scaled,
                    discount_total_scaled, tax_total_scaled, rounding_adjustment_scaled,
                    total_with_tax_scaled, gross_profit_scaled, paid_total_scaled,
                    invoicing_status, external_invoice_ref, notes_for_customer,
                    internal_notes, version, created_at, updated_at, image_path
             FROM sales
             WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, id],
            |r| {
                let icon: Option<String> = r.get(2)?;
                let cost: i64 = r.get(7)?;
                let total: i64 = r.get(12)?;
                let profit: i64 = r.get(13)?;
                let paid: i64 = r.get(14)?;
                let effective_margin_bps = if cost > 0 {
                    round_div((profit as i128) * 10_000, cost as i128)
                } else {
                    0
                };
                Ok(SaleDoc {
                    id: r.get(0)?,
                    sale_note_folio: r.get(1)?,
                    icon: icon.unwrap_or_else(|| "🧾".to_string()),
                    contact_id: r.get(3)?,
                    customer_name_snapshot: r.get(4)?,
                    sale_date: r.get(5)?,
                    status: r.get(6)?,
                    total_cost_scaled: cost,
                    subtotal_without_tax_scaled: r.get(8)?,
                    discount_total_scaled: r.get(9)?,
                    tax_total_scaled: r.get(10)?,
                    rounding_adjustment_scaled: r.get(11)?,
                    total_with_tax_scaled: total,
                    gross_profit_scaled: profit,
                    effective_margin_bps,
                    paid_total_scaled: paid,
                    balance_due_scaled: (total - paid).max(0),
                    invoicing_status: r.get(15)?,
                    external_invoice_ref: r.get(16)?,
                    notes_for_customer: r.get(17)?,
                    internal_notes: r.get(18)?,
                    image_path: r.get(22)?,
                    version: r.get(19)?,
                    created_at: r.get(20)?,
                    updated_at: r.get(21)?,
                    items: vec![],
                    payments: vec![],
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => SaleError::NotFound(id.to_string()),
            other => SaleError::Sqlite(other),
        })?;

    // Items with quotation DocRef
    {
        let mut stmt = conn.prepare(
            "SELECT si.id, si.line_order, si.source_type, si.quotation_id,
                    si.quotation_type_snapshot, si.catalog_item_id, si.description,
                    si.qty_scaled, si.unit_cost_snapshot_scaled, si.tax_rate_bps,
                    si.unit_price_without_tax_scaled, si.unit_price_with_tax_scaled,
                    si.discount_bps, si.line_cost_total_scaled,
                    si.line_subtotal_without_tax_scaled, si.line_tax_scaled,
                    si.line_total_with_tax_scaled, si.line_profit_scaled,
                    q.icon, q.title, q.folio, q.updated_at
             FROM sale_items si
             LEFT JOIN quotations q ON q.id = si.quotation_id AND q.deleted_at IS NULL
             WHERE si.sale_id = ?1 AND si.deleted_at IS NULL
             ORDER BY si.line_order ASC",
        )?;
        doc.items = stmt
            .query_map(params![id], |r| {
                let qid: Option<String> = r.get(3)?;
                let qtype: Option<String> = r.get(4)?;
                let q_title: Option<String> = r.get(19)?;
                let quotation_ref = match (qid.as_ref(), q_title) {
                    (Some(ref_id), Some(title)) => {
                        let q_icon: Option<String> = r.get(18)?;
                        let fallback = match qtype.as_deref() {
                            Some("production") => "🏭",
                            Some("service") => "🛠️",
                            _ => "🛒",
                        };
                        Some(DocRef {
                            module: "quotations".to_string(),
                            kind: qtype.clone(),
                            id: ref_id.clone(),
                            icon: q_icon.unwrap_or_else(|| fallback.to_string()),
                            title,
                            subtitle: r.get(20)?,
                            updated_at: r.get::<_, Option<i64>>(21)?.unwrap_or(0),
                        })
                    }
                    _ => None,
                };
                Ok(SaleItemDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    source_type: r.get(2)?,
                    quotation_id: qid,
                    quotation_ref,
                    quotation_type_snapshot: qtype,
                    catalog_item_id: r.get(5)?,
                    description: r.get(6)?,
                    qty_scaled: r.get(7)?,
                    unit_cost_snapshot_scaled: r.get(8)?,
                    tax_rate_bps: r.get(9)?,
                    unit_price_without_tax_scaled: r.get(10)?,
                    unit_price_with_tax_scaled: r.get(11)?,
                    discount_bps: r.get(12)?,
                    line_cost_total_scaled: r.get(13)?,
                    line_subtotal_without_tax_scaled: r.get(14)?,
                    line_tax_scaled: r.get(15)?,
                    line_total_with_tax_scaled: r.get(16)?,
                    line_profit_scaled: r.get(17)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Payments
    {
        let mut stmt = conn.prepare(
            "SELECT id, payment_direction, payment_method, amount_scaled,
                    reference_number, paid_at, notes
             FROM sale_payments
             WHERE sale_id = ?1
             ORDER BY paid_at DESC, created_at DESC",
        )?;
        doc.payments = stmt
            .query_map(params![id], |r| {
                Ok(SalePaymentDto {
                    id: r.get(0)?,
                    payment_direction: r.get(1)?,
                    payment_method: r.get(2)?,
                    amount_scaled: r.get(3)?,
                    reference_number: r.get(4)?,
                    paid_at: r.get(5)?,
                    notes: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    Ok(doc)
}

fn recompute_sale_totals(tx: &Transaction<'_>, ctx: &Ctx, sale_id: &str) -> Result<(), SaleError> {
    let (cost_sum, net_sum, tax_sum, total_sum, profit_sum): (i64, i64, i64, i64, i64) = tx
        .query_row(
            "SELECT COALESCE(SUM(line_cost_total_scaled), 0),
                    COALESCE(SUM(line_subtotal_without_tax_scaled), 0),
                    COALESCE(SUM(line_tax_scaled), 0),
                    COALESCE(SUM(line_total_with_tax_scaled), 0),
                    COALESCE(SUM(line_profit_scaled), 0)
             FROM sale_items
             WHERE sale_id = ?1 AND deleted_at IS NULL",
            params![sale_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;

    let (current_status, paid_total): (String, i64) = tx.query_row(
        "SELECT status, paid_total_scaled FROM sales WHERE id = ?1",
        params![sale_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    let next_status = if current_status == "delivered" || current_status == "cancelled" {
        current_status
    } else if total_sum > 0 && paid_total >= total_sum {
        "paid".to_string()
    } else if paid_total > 0 {
        "partial_paid".to_string()
    } else {
        "open".to_string()
    };

    let meta = meta_values(ctx);
    tx.execute(
        "UPDATE sales
         SET total_cost_scaled = ?1,
             subtotal_without_tax_scaled = ?2,
             tax_total_scaled = ?3,
             total_with_tax_scaled = ?4,
             gross_profit_scaled = ?5,
             status = ?6,
             updated_at = ?7,
             hlc_timestamp = ?8,
             device_id = ?9,
             version = version + 1,
             sync_status = 'pending'
         WHERE id = ?10",
        params![
            cost_sum,
            net_sum,
            tax_sum,
            total_sum,
            profit_sum,
            next_status,
            meta.now,
            meta.hlc,
            meta.device_id,
            sale_id,
        ],
    )?;
    Ok(())
}

pub fn create_from_quotation(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    quotation_id: &str,
    qty_scaled: i64,
    contact_id: Option<&str>,
) -> Result<SaleDoc, SaleError> {
    let sale_id = new_id();
    let folio = next_folio(tx, ctx, "sale_note")?;
    let meta = meta_values(ctx);

    let customer_name_snapshot: Option<String> = match contact_id {
        Some(cid) => tx
            .query_row(
                "SELECT display_name FROM contacts WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, cid],
                |r| r.get(0),
            )
            .ok(),
        None => Some("Público en general".to_string()),
    };

    let inherited_image_path: Option<String> = tx
        .query_row(
            "SELECT image_path FROM quotations WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, quotation_id],
            |r| r.get(0),
        )
        .ok()
        .flatten();

    tx.execute(
        "INSERT INTO sales (
            id, workspace_id, sale_note_folio, icon, contact_id, customer_name_snapshot,
            sale_date, status, invoicing_status, image_path, created_by_user_id,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, '🧾', ?4, ?5,
            ?6, 'open', 'not_invoiced', ?7, ?8,
            ?6, ?6, ?9, 1, ?10, 'pending'
        )",
        params![
            sale_id,
            ctx.workspace_id,
            folio,
            contact_id,
            customer_name_snapshot,
            meta.now,
            inherited_image_path,
            ctx.user_id,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    add_item_from_quotation(tx, ctx, &sale_id, quotation_id, qty_scaled)
}

pub fn add_item_from_quotation(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    sale_id: &str,
    quotation_id: &str,
    qty_scaled: i64,
) -> Result<SaleDoc, SaleError> {
    let (title, qtype, unit_cost, unit_net, unit_with_tax, tax_bps): (
        String,
        String,
        i64,
        i64,
        i64,
        i64,
    ) = tx
        .query_row(
            "SELECT title, quotation_type, unit_cost_scaled,
                    unit_price_without_tax_scaled, unit_price_with_tax_scaled, tax_rate_bps
             FROM quotations
             WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, quotation_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                SaleError::QuotationNotFound(quotation_id.to_string())
            }
            other => SaleError::Sqlite(other),
        })?;

    let next_order: i64 = tx.query_row(
        "SELECT COALESCE(MAX(line_order), 0) + 1 FROM sale_items WHERE sale_id = ?1 AND deleted_at IS NULL",
        params![sale_id],
        |r| r.get(0),
    )?;

    let line_net = mul_scaled(qty_scaled, unit_net);
    let line_total = mul_scaled(qty_scaled, unit_with_tax);
    let line_tax = line_total - line_net;
    let line_cost = mul_scaled(qty_scaled, unit_cost);
    let line_profit = line_net - line_cost;

    let item_id = new_id();
    let meta = meta_values(ctx);

    tx.execute(
        "INSERT INTO sale_items (
            id, workspace_id, sale_id, line_order, source_type,
            quotation_id, quotation_type_snapshot, description, qty_scaled,
            unit_cost_snapshot_scaled, tax_rate_bps,
            unit_price_without_tax_scaled, unit_price_with_tax_scaled, discount_bps,
            line_cost_total_scaled, line_subtotal_without_tax_scaled, line_tax_scaled,
            line_total_with_tax_scaled, line_profit_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, 'quotation',
            ?5, ?6, ?7, ?8,
            ?9, ?10,
            ?11, ?12, 0,
            ?13, ?14, ?15,
            ?16, ?17,
            ?18, ?18, ?19, 1, ?20, 'pending'
        )",
        params![
            item_id,
            ctx.workspace_id,
            sale_id,
            next_order,
            quotation_id,
            qtype,
            title,
            qty_scaled,
            unit_cost,
            tax_bps,
            unit_net,
            unit_with_tax,
            line_cost,
            line_net,
            line_tax,
            line_total,
            line_profit,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let item_payload = serde_json::json!({
        "id": item_id,
        "saleId": sale_id,
        "quotationId": quotation_id,
        "qtyScaled": qty_scaled
    });
    record_outbox(tx, ctx, "sale_items", &item_id, "INSERT", &item_payload, 1)?;

    recompute_sale_totals(tx, ctx, sale_id)?;
    let doc = get(tx, ctx, sale_id)?;
    record_outbox(tx, ctx, "sales", sale_id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn add_payment(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    sale_id: &str,
    amount_scaled: i64,
    payment_method: &str,
    reference_number: Option<&str>,
    notes: Option<&str>,
) -> Result<SaleDoc, SaleError> {
    let meta = meta_values(ctx);
    let pay_id = new_id();
    let paid_at = now_ms();

    tx.execute(
        "INSERT INTO sale_payments (
            id, workspace_id, sale_id, payment_direction, payment_method,
            amount_scaled, reference_number, paid_at, notes,
            created_by_user_id, created_at, hlc_timestamp, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, 'in', ?4,
            ?5, ?6, ?7, ?8,
            ?9, ?10, ?11, ?12, 'pending'
        )",
        params![
            pay_id,
            ctx.workspace_id,
            sale_id,
            payment_method,
            amount_scaled,
            reference_number,
            paid_at,
            notes,
            ctx.user_id,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let pay_payload = serde_json::json!({
        "id": pay_id,
        "saleId": sale_id,
        "amountScaled": amount_scaled,
        "paymentMethod": payment_method
    });
    record_outbox(tx, ctx, "sale_payments", &pay_id, "INSERT", &pay_payload, 1)?;

    let paid_total: i64 = tx.query_row(
        "SELECT COALESCE(SUM(CASE WHEN payment_direction = 'in' THEN amount_scaled ELSE -amount_scaled END), 0)
         FROM sale_payments WHERE sale_id = ?1",
        params![sale_id],
        |r| r.get(0),
    )?;

    let (current_status, total_with_tax): (String, i64) = tx
        .query_row(
            "SELECT status, total_with_tax_scaled FROM sales WHERE id = ?1 AND deleted_at IS NULL",
            params![sale_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => SaleError::NotFound(sale_id.to_string()),
            other => SaleError::Sqlite(other),
        })?;

    let next_status = if current_status == "delivered" || current_status == "cancelled" {
        current_status
    } else if total_with_tax > 0 && paid_total >= total_with_tax {
        "paid".to_string()
    } else if paid_total > 0 {
        "partial_paid".to_string()
    } else {
        "open".to_string()
    };

    tx.execute(
        "UPDATE sales
         SET paid_total_scaled = ?1,
             status = ?2,
             updated_at = ?3,
             hlc_timestamp = ?4,
             device_id = ?5,
             version = version + 1,
             sync_status = 'pending'
         WHERE id = ?6",
        params![
            paid_total,
            next_status,
            meta.now,
            meta.hlc,
            meta.device_id,
            sale_id,
        ],
    )?;

    let doc = get(tx, ctx, sale_id)?;
    record_outbox(tx, ctx, "sales", sale_id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn update_meta(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    sale_id: &str,
    upd: SaleMetaUpdate,
) -> Result<SaleDoc, SaleError> {
    let current = get(tx, ctx, sale_id)?;
    let meta = meta_values(ctx);

    let next_contact_id = if upd.clear_contact.unwrap_or(false) {
        None
    } else if upd.contact_id.is_some() {
        upd.contact_id
    } else {
        current.contact_id
    };
    let next_customer_name: Option<String> = match next_contact_id.as_deref() {
        Some(cid) => tx
            .query_row(
                "SELECT display_name FROM contacts WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, cid],
                |r| r.get(0),
            )
            .ok(),
        None => Some("Público en general".to_string()),
    };

    let next_image_path = if upd.clear_image.unwrap_or(false) {
        None
    } else if upd.image_path.is_some() {
        upd.image_path
    } else {
        current.image_path
    };

    tx.execute(
        "UPDATE sales
         SET icon = COALESCE(?1, icon),
             status = COALESCE(?2, status),
             invoicing_status = COALESCE(?3, invoicing_status),
             contact_id = ?4,
             customer_name_snapshot = ?5,
             notes_for_customer = COALESCE(?6, notes_for_customer),
             internal_notes = COALESCE(?7, internal_notes),
             image_path = ?8,
             updated_at = ?9,
             hlc_timestamp = ?10,
             device_id = ?11,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?12 AND id = ?13 AND deleted_at IS NULL",
        params![
            upd.icon,
            upd.status,
            upd.invoicing_status,
            next_contact_id,
            next_customer_name,
            upd.notes_for_customer,
            upd.internal_notes,
            next_image_path,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            sale_id,
        ],
    )?;

    let doc = get(tx, ctx, sale_id)?;
    record_outbox(tx, ctx, "sales", sale_id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn delete(tx: &Transaction<'_>, ctx: &Ctx, sale_id: &str) -> Result<(), SaleError> {
    soft_delete(tx, ctx, "sales", sale_id)?;
    Ok(())
}

pub fn summary(
    conn: &Connection,
    ctx: &Ctx,
    from_ms: i64,
    to_ms: i64,
) -> Result<SalesKpiSummaryDto, SaleError> {
    let dto = conn.query_row(
        "SELECT COALESCE(SUM(subtotal_without_tax_scaled), 0),
                COALESCE(SUM(tax_total_scaled), 0),
                COALESCE(SUM(total_with_tax_scaled), 0),
                COALESCE(SUM(gross_profit_scaled), 0),
                COALESCE(SUM(MAX(0, total_with_tax_scaled - paid_total_scaled)), 0),
                COUNT(*)
         FROM sales
         WHERE workspace_id = ?1
           AND deleted_at IS NULL
           AND status != 'cancelled'
           AND sale_date >= ?2
           AND sale_date <= ?3",
        params![ctx.workspace_id, from_ms, to_ms],
        |r| {
            Ok(SalesKpiSummaryDto {
                revenue_without_tax_scaled: r.get(0)?,
                tax_total_scaled: r.get(1)?,
                revenue_with_tax_scaled: r.get(2)?,
                gross_profit_scaled: r.get(3)?,
                receivables_scaled: r.get(4)?,
                count: r.get(5)?,
            })
        },
    )?;
    Ok(dto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pingu_database::{load_ctx, migrate, open_in_memory, seed_if_empty};
    use pingu_foundation::{RoundingMode, RoundingTarget};
    use pingu_quotations::{
        create as create_quotation, save as save_quotation, QuotationDraft,
        QuotationLaborLineDraft, QuotationMachineLineDraft, QuotationMaterialDraft,
    };

    #[test]
    fn quotation_to_sale_and_payment_flow() {
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        seed_if_empty(&mut conn).unwrap();
        let ctx = load_ctx(&conn).unwrap();

        let tx = conn.transaction().unwrap();
        let created = create_quotation(&tx, &ctx, "production", None).unwrap();
        let draft = QuotationDraft {
            id: created.id.clone(),
            quotation_type: "production".to_string(),
            icon: Some("🏭".to_string()),
            title: "Figura Dragón".to_string(),
            description: None,
            contact_id: None,
            category_id: None,
            is_template: true,
            status: "ready".to_string(),
            batch_qty_scaled: 10_000,
            batch_unit_label: "pieza".to_string(),
            profit_margin_bps: 10_000,
            tax_rate_bps: 1600,
            rounding_mode: RoundingMode::Ceil,
            rounding_step_scaled: 50_000,
            rounding_target: RoundingTarget::WithTax,
            valid_until: None,
            terms_and_notes: None,
            internal_notes: None,
            image_path: None,
            product_lines: vec![],
            materials: vec![QuotationMaterialDraft {
                id: None,
                catalog_item_id: None,
                name_snapshot: "PLA Negro".to_string(),
                usage_unit_id: "g".to_string(),
                qty_used_scaled: 850_000,
                waste_bps: 500,
                unit_cost_in_usage_unit_scaled: 2990,
            }],
            supplies: vec![],
            labor_lines: vec![QuotationLaborLineDraft {
                id: None,
                rate_id: None,
                description: "Armado".to_string(),
                billing_mode: "hourly".to_string(),
                duration_minutes: 30,
                qty_scaled: 10_000,
                unit_rate_scaled: 1_000_000,
            }],
            machine_lines: vec![QuotationMachineLineDraft {
                id: None,
                machine_id: None,
                machine_name_snapshot: "Impresora 3D".to_string(),
                usage_minutes: 240,
                power_watts_snapshot: 150,
                kwh_cost_snapshot_scaled: 30_000,
                depreciation_per_hour_scaled: 0,
                maintenance_per_hour_scaled: 0,
            }],
            external_services: vec![],
        };
        let saved_q = save_quotation(&tx, &ctx, draft).unwrap();
        assert_eq!(saved_q.total_with_tax_scaled, 1_850_000);

        // Create sale with qty = 2.0000 (20_000)
        let sale = create_from_quotation(&tx, &ctx, &saved_q.id, 20_000, None).unwrap();
        assert_eq!(sale.total_with_tax_scaled, 3_700_000);
        assert_eq!(sale.total_cost_scaled, 784_858 * 2);
        assert_eq!(sale.status, "open");
        assert_eq!(sale.balance_due_scaled, 3_700_000);

        // Add partial payment of $100.00 (1_000_000)
        let sale_partial = add_payment(&tx, &ctx, &sale.id, 1_000_000, "cash", None, None).unwrap();
        assert_eq!(sale_partial.status, "partial_paid");
        assert_eq!(sale_partial.paid_total_scaled, 1_000_000);
        assert_eq!(sale_partial.balance_due_scaled, 2_700_000);

        // Pay remaining $270.00 (2_700_000)
        let sale_paid = add_payment(&tx, &ctx, &sale.id, 2_700_000, "transfer", Some("REF-1"), None).unwrap();
        assert_eq!(sale_paid.status, "paid");
        assert_eq!(sale_paid.paid_total_scaled, 3_700_000);
        assert_eq!(sale_paid.balance_due_scaled, 0);

        tx.commit().unwrap();
    }
}
