pub mod calc;

use std::collections::HashSet;

use pingu_database::{meta_values, next_folio, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::{
    new_id, round_div, DocRef, RoundingMode, RoundingTarget, SCALE,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use calc::{
    calculate, CalcExternalServiceInput, CalcInput, CalcLaborLineInput, CalcMachineLineInput,
    CalcMaterialLineInput, CalcProductLineInput, CalcResult, CalcSupplyLineInput,
};

#[derive(Debug, Error)]
pub enum QuotationError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Quotation not found: {0}")]
    NotFound(String),
    #[error("Only production quotations can be published as products")]
    InvalidPublishType,
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub applies_to: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSummaryDto {
    pub id: String,
    pub folio: String,
    pub quotation_type: String,
    pub icon: String,
    pub title: String,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub is_template: bool,
    pub status: String,
    pub batch_qty_scaled: i64,
    pub batch_unit_label: String,
    pub subtotal_without_tax_scaled: i64,
    pub tax_total_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub unit_price_with_tax_scaled: i64,
    pub profit_amount_scaled: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationProductLineDto {
    pub id: String,
    pub line_order: i64,
    pub catalog_item_id: Option<String>,
    pub description: String,
    pub qty_scaled: i64,
    pub unit_cost_snapshot: i64,
    pub tax_rate_bps: i64,
    pub unit_price_without_tax_scaled: i64,
    pub unit_price_with_tax_scaled: i64,
    pub discount_bps: i64,
    pub line_subtotal_without_tax_scaled: i64,
    pub line_tax_scaled: i64,
    pub line_total_with_tax_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationMaterialDto {
    pub id: String,
    pub line_order: i64,
    pub catalog_item_id: Option<String>,
    pub name_snapshot: String,
    pub usage_unit_id: String,
    pub qty_used_scaled: i64,
    pub waste_bps: i64,
    pub unit_cost_in_usage_unit_scaled: i64,
    pub line_cost_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSupplyDto {
    pub id: String,
    pub line_order: i64,
    pub catalog_item_id: Option<String>,
    pub name_snapshot: String,
    pub usage_unit_id: String,
    pub qty_used_scaled: i64,
    pub unit_cost_scaled: i64,
    pub line_cost_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationLaborLineDto {
    pub id: String,
    pub line_order: i64,
    pub rate_id: Option<String>,
    pub description: String,
    pub billing_mode: String,
    pub duration_minutes: i64,
    pub qty_scaled: i64,
    pub unit_rate_scaled: i64,
    pub line_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationMachineLineDto {
    pub id: String,
    pub line_order: i64,
    pub machine_id: Option<String>,
    pub machine_name_snapshot: String,
    pub usage_minutes: i64,
    pub power_watts_snapshot: i64,
    pub kwh_cost_snapshot_scaled: i64,
    pub depreciation_per_hour_scaled: i64,
    pub maintenance_per_hour_scaled: i64,
    pub energy_cost_scaled: i64,
    pub wear_cost_scaled: i64,
    pub line_cost_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationExternalServiceDto {
    pub id: String,
    pub line_order: i64,
    pub rate_id: Option<String>,
    pub supplier_contact_id: Option<String>,
    pub description: String,
    pub qty_scaled: i64,
    pub unit_cost_scaled: i64,
    pub line_cost_total_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationDoc {
    pub id: String,
    pub folio: String,
    pub quotation_type: String,
    pub icon: String,
    pub title: String,
    pub description: Option<String>,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub is_template: bool,
    pub status: String,
    pub batch_qty_scaled: i64,
    pub batch_unit_label: String,

    pub products_subtotal_scaled: i64,
    pub materials_cost_scaled: i64,
    pub supplies_cost_scaled: i64,
    pub labor_cost_scaled: i64,
    pub machine_energy_cost_scaled: i64,
    pub machine_wear_cost_scaled: i64,
    pub external_services_cost_scaled: i64,
    pub direct_cost_total_scaled: i64,

    pub profit_margin_bps: i64,
    pub effective_margin_bps: i64,
    pub profit_amount_scaled: i64,
    pub subtotal_before_disc_scaled: i64,
    pub discount_total_scaled: i64,
    pub tax_rate_bps: i64,
    pub rounding_mode: RoundingMode,
    pub rounding_step_scaled: i64,
    pub rounding_target: RoundingTarget,
    pub calculated_total_with_tax_scaled: i64,
    pub rounding_adjustment_scaled: i64,
    pub subtotal_without_tax_scaled: i64,
    pub tax_total_scaled: i64,
    pub total_with_tax_scaled: i64,
    pub unit_cost_scaled: i64,
    pub unit_price_without_tax_scaled: i64,
    pub unit_price_with_tax_scaled: i64,

    pub published_catalog_item_id: Option<String>,
    pub published_product_name: Option<String>,
    pub valid_until: Option<i64>,
    pub terms_and_notes: Option<String>,
    pub internal_notes: Option<String>,
    pub image_path: Option<String>,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,

    pub product_lines: Vec<QuotationProductLineDto>,
    pub materials: Vec<QuotationMaterialDto>,
    pub supplies: Vec<QuotationSupplyDto>,
    pub labor_lines: Vec<QuotationLaborLineDto>,
    pub machine_lines: Vec<QuotationMachineLineDto>,
    pub external_services: Vec<QuotationExternalServiceDto>,
    pub sales: Vec<DocRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationProductLineDraft {
    pub id: Option<String>,
    pub catalog_item_id: Option<String>,
    pub description: String,
    pub qty_scaled: i64,
    pub unit_cost_snapshot: i64,
    pub tax_rate_bps: i64,
    pub unit_price_without_tax_scaled: i64,
    pub discount_bps: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationMaterialDraft {
    pub id: Option<String>,
    pub catalog_item_id: Option<String>,
    pub name_snapshot: String,
    pub usage_unit_id: String,
    pub qty_used_scaled: i64,
    pub waste_bps: i64,
    pub unit_cost_in_usage_unit_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationSupplyDraft {
    pub id: Option<String>,
    pub catalog_item_id: Option<String>,
    pub name_snapshot: String,
    pub usage_unit_id: String,
    pub qty_used_scaled: i64,
    pub unit_cost_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationLaborLineDraft {
    pub id: Option<String>,
    pub rate_id: Option<String>,
    pub description: String,
    pub billing_mode: String,
    pub duration_minutes: i64,
    pub qty_scaled: i64,
    pub unit_rate_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationMachineLineDraft {
    pub id: Option<String>,
    pub machine_id: Option<String>,
    pub machine_name_snapshot: String,
    pub usage_minutes: i64,
    pub power_watts_snapshot: i64,
    pub kwh_cost_snapshot_scaled: i64,
    pub depreciation_per_hour_scaled: i64,
    pub maintenance_per_hour_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationExternalServiceDraft {
    pub id: Option<String>,
    pub rate_id: Option<String>,
    pub supplier_contact_id: Option<String>,
    pub description: String,
    pub qty_scaled: i64,
    pub unit_cost_scaled: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotationDraft {
    pub id: String,
    pub quotation_type: String,
    pub icon: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub contact_id: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    pub is_template: bool,
    pub status: String,
    pub batch_qty_scaled: i64,
    pub batch_unit_label: String,
    pub profit_margin_bps: i64,
    pub tax_rate_bps: i64,
    pub rounding_mode: RoundingMode,
    pub rounding_step_scaled: i64,
    pub rounding_target: RoundingTarget,
    pub valid_until: Option<i64>,
    pub terms_and_notes: Option<String>,
    pub internal_notes: Option<String>,
    #[serde(default)]
    pub image_path: Option<String>,
    pub product_lines: Vec<QuotationProductLineDraft>,
    pub materials: Vec<QuotationMaterialDraft>,
    pub supplies: Vec<QuotationSupplyDraft>,
    pub labor_lines: Vec<QuotationLaborLineDraft>,
    pub machine_lines: Vec<QuotationMachineLineDraft>,
    pub external_services: Vec<QuotationExternalServiceDraft>,
}

pub fn default_icon_for_type(qtype: &str) -> &'static str {
    match qtype {
        "production" => "🏭",
        "service" => "🛠️",
        _ => "🛒",
    }
}

pub fn calc_preview(draft: &QuotationDraft) -> CalcResult {
    let input = CalcInput {
        quotation_type: draft.quotation_type.clone(),
        batch_qty_scaled: draft.batch_qty_scaled,
        profit_margin_bps: draft.profit_margin_bps,
        tax_rate_bps: draft.tax_rate_bps,
        rounding_mode: draft.rounding_mode,
        rounding_step_scaled: draft.rounding_step_scaled,
        rounding_target: draft.rounding_target,
        product_lines: draft
            .product_lines
            .iter()
            .map(|l| CalcProductLineInput {
                qty_scaled: l.qty_scaled,
                unit_cost_snapshot: l.unit_cost_snapshot,
                tax_rate_bps: l.tax_rate_bps,
                unit_price_without_tax_scaled: l.unit_price_without_tax_scaled,
                discount_bps: l.discount_bps,
            })
            .collect(),
        materials: draft
            .materials
            .iter()
            .map(|m| CalcMaterialLineInput {
                qty_used_scaled: m.qty_used_scaled,
                waste_bps: m.waste_bps,
                unit_cost_in_usage_unit_scaled: m.unit_cost_in_usage_unit_scaled,
            })
            .collect(),
        supplies: draft
            .supplies
            .iter()
            .map(|s| CalcSupplyLineInput {
                qty_used_scaled: s.qty_used_scaled,
                unit_cost_scaled: s.unit_cost_scaled,
            })
            .collect(),
        labor_lines: draft
            .labor_lines
            .iter()
            .map(|l| CalcLaborLineInput {
                billing_mode: l.billing_mode.clone(),
                duration_minutes: l.duration_minutes,
                qty_scaled: l.qty_scaled,
                unit_rate_scaled: l.unit_rate_scaled,
            })
            .collect(),
        machine_lines: draft
            .machine_lines
            .iter()
            .map(|m| CalcMachineLineInput {
                usage_minutes: m.usage_minutes,
                power_watts_snapshot: m.power_watts_snapshot,
                kwh_cost_snapshot_scaled: m.kwh_cost_snapshot_scaled,
                depreciation_per_hour_scaled: m.depreciation_per_hour_scaled,
                maintenance_per_hour_scaled: m.maintenance_per_hour_scaled,
            })
            .collect(),
        external_services: draft
            .external_services
            .iter()
            .map(|e| CalcExternalServiceInput {
                qty_scaled: e.qty_scaled,
                unit_cost_scaled: e.unit_cost_scaled,
            })
            .collect(),
    };
    calculate(&input)
}

pub fn list_categories(conn: &Connection, ctx: &Ctx) -> Result<Vec<CategoryDto>, QuotationError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, applies_to, updated_at
         FROM categories
         WHERE workspace_id = ?1 AND deleted_at IS NULL
         ORDER BY LOWER(name) ASC",
    )?;
    let rows = stmt
        .query_map(params![ctx.workspace_id], |r| {
            Ok(CategoryDto {
                id: r.get(0)?,
                name: r.get(1)?,
                applies_to: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn create_category(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    name: &str,
    applies_to: Option<&str>,
) -> Result<CategoryDto, QuotationError> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(QuotationError::InvalidInput(
            "El nombre de la categoría no puede estar vacío.".into(),
        ));
    }
    if let Some(existing) = tx
        .query_row(
            "SELECT id, name, applies_to, updated_at
             FROM categories
             WHERE workspace_id = ?1 AND LOWER(name) = LOWER(?2) AND deleted_at IS NULL
             LIMIT 1",
            params![ctx.workspace_id, clean],
            |r| {
                Ok(CategoryDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    applies_to: r.get(2)?,
                    updated_at: r.get(3)?,
                })
            },
        )
        .optional()?
    {
        return Ok(existing);
    }

    let eff_applies = match applies_to.unwrap_or("all") {
        v @ ("all" | "product" | "material" | "supply" | "service" | "production") => v,
        _ => "all",
    };
    let id = new_id();
    let meta = meta_values(ctx);
    tx.execute(
        "INSERT INTO categories (
            id, workspace_id, parent_id, name, applies_to,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?5, ?6, 1, ?7, 'pending')",
        params![
            id,
            ctx.workspace_id,
            clean,
            eff_applies,
            meta.now,
            meta.hlc,
            meta.device_id
        ],
    )?;

    let dto = CategoryDto {
        id: id.clone(),
        name: clean.to_string(),
        applies_to: eff_applies.to_string(),
        updated_at: meta.now,
    };
    record_outbox(tx, ctx, "categories", &id, "INSERT", &dto, 1)?;
    Ok(dto)
}

pub fn delete_category(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), QuotationError> {
    let meta = meta_values(ctx);
    tx.execute(
        "UPDATE quotations
         SET category_id = NULL, updated_at = ?1, hlc_timestamp = ?2, device_id = ?3,
             version = version + 1, sync_status = 'pending'
         WHERE workspace_id = ?4 AND category_id = ?5 AND deleted_at IS NULL",
        params![meta.now, meta.hlc, meta.device_id, ctx.workspace_id, id],
    )?;
    tx.execute(
        "UPDATE catalog_items
         SET category_id = NULL
         WHERE workspace_id = ?1 AND category_id = ?2 AND deleted_at IS NULL",
        params![ctx.workspace_id, id],
    )?;
    soft_delete(tx, ctx, "categories", id)?;
    Ok(())
}

pub fn list(
    conn: &Connection,
    ctx: &Ctx,
    qtype: Option<&str>,
) -> Result<Vec<QuotationSummaryDto>, QuotationError> {
    let base = "SELECT q.id, q.folio, q.quotation_type, q.icon, q.title,
                       q.contact_id, c.display_name, q.category_id, cat.name,
                       q.is_template, q.status,
                       q.batch_qty_scaled, q.batch_unit_label,
                       q.subtotal_without_tax_scaled, q.tax_total_scaled,
                       q.total_with_tax_scaled, q.unit_price_with_tax_scaled,
                       q.profit_amount_scaled, q.updated_at
                FROM quotations q
                LEFT JOIN contacts c ON c.id = q.contact_id AND c.deleted_at IS NULL
                LEFT JOIN categories cat ON cat.id = q.category_id AND cat.deleted_at IS NULL
                WHERE q.workspace_id = ?1 AND q.deleted_at IS NULL";
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<QuotationSummaryDto> {
        let qt: String = r.get(2)?;
        let icon: Option<String> = r.get(3)?;
        Ok(QuotationSummaryDto {
            id: r.get(0)?,
            folio: r.get(1)?,
            icon: icon.unwrap_or_else(|| default_icon_for_type(&qt).to_string()),
            quotation_type: qt,
            title: r.get(4)?,
            contact_id: r.get(5)?,
            contact_name: r.get(6)?,
            category_id: r.get(7)?,
            category_name: r.get(8)?,
            is_template: r.get::<_, i64>(9)? != 0,
            status: r.get(10)?,
            batch_qty_scaled: r.get(11)?,
            batch_unit_label: r.get(12)?,
            subtotal_without_tax_scaled: r.get(13)?,
            tax_total_scaled: r.get(14)?,
            total_with_tax_scaled: r.get(15)?,
            unit_price_with_tax_scaled: r.get(16)?,
            profit_amount_scaled: r.get(17)?,
            updated_at: r.get(18)?,
        })
    };

    let rows = if let Some(t) = qtype {
        let mut stmt = conn.prepare(&format!("{base} AND q.quotation_type = ?2 ORDER BY q.updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id, t], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let mut stmt = conn.prepare(&format!("{base} ORDER BY q.updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

pub fn get(conn: &Connection, ctx: &Ctx, id: &str) -> Result<QuotationDoc, QuotationError> {
    let mut doc = conn
        .query_row(
            "SELECT q.id, q.folio, q.quotation_type, q.icon, q.title, q.description,
                    q.contact_id, c.display_name, q.is_template, q.status,
                    q.batch_qty_scaled, q.batch_unit_label,
                    q.products_subtotal_scaled, q.materials_cost_scaled, q.supplies_cost_scaled,
                    q.labor_cost_scaled, q.machine_energy_cost_scaled, q.machine_wear_cost_scaled,
                    q.external_services_cost_scaled, q.direct_cost_total_scaled,
                    q.profit_margin_bps, q.profit_amount_scaled, q.subtotal_before_disc_scaled,
                    q.discount_total_scaled, q.tax_rate_bps, q.rounding_mode,
                    q.rounding_step_scaled, q.rounding_target,
                    q.calculated_total_with_tax_scaled, q.rounding_adjustment_scaled,
                    q.subtotal_without_tax_scaled, q.tax_total_scaled, q.total_with_tax_scaled,
                    q.unit_cost_scaled, q.unit_price_without_tax_scaled, q.unit_price_with_tax_scaled,
                    q.published_catalog_item_id, ci.name,
                    q.valid_until, q.terms_and_notes, q.internal_notes,
                    q.version, q.created_at, q.updated_at, q.image_path,
                    q.category_id, cat.name
             FROM quotations q
             LEFT JOIN contacts c ON c.id = q.contact_id AND c.deleted_at IS NULL
             LEFT JOIN categories cat ON cat.id = q.category_id AND cat.deleted_at IS NULL
             LEFT JOIN catalog_items ci ON ci.id = q.published_catalog_item_id AND ci.deleted_at IS NULL
             WHERE q.workspace_id = ?1 AND q.id = ?2 AND q.deleted_at IS NULL",
            params![ctx.workspace_id, id],
            |r| {
                let qt: String = r.get(2)?;
                let icon: Option<String> = r.get(3)?;
                let direct_cost: i64 = r.get(19)?;
                let profit_amt: i64 = r.get(21)?;
                let effective_margin_bps = if direct_cost > 0 {
                    round_div((profit_amt as i128) * 10_000, direct_cost as i128)
                } else {
                    0
                };
                let mode_str: String = r.get(25)?;
                let target_str: String = r.get(27)?;
                Ok(QuotationDoc {
                    id: r.get(0)?,
                    folio: r.get(1)?,
                    icon: icon.unwrap_or_else(|| default_icon_for_type(&qt).to_string()),
                    quotation_type: qt,
                    title: r.get(4)?,
                    description: r.get(5)?,
                    contact_id: r.get(6)?,
                    contact_name: r.get(7)?,
                    category_id: r.get(45)?,
                    category_name: r.get(46)?,
                    is_template: r.get::<_, i64>(8)? != 0,
                    status: r.get(9)?,
                    batch_qty_scaled: r.get(10)?,
                    batch_unit_label: r.get(11)?,
                    products_subtotal_scaled: r.get(12)?,
                    materials_cost_scaled: r.get(13)?,
                    supplies_cost_scaled: r.get(14)?,
                    labor_cost_scaled: r.get(15)?,
                    machine_energy_cost_scaled: r.get(16)?,
                    machine_wear_cost_scaled: r.get(17)?,
                    external_services_cost_scaled: r.get(18)?,
                    direct_cost_total_scaled: direct_cost,
                    profit_margin_bps: r.get(20)?,
                    effective_margin_bps,
                    profit_amount_scaled: profit_amt,
                    subtotal_before_disc_scaled: r.get(22)?,
                    discount_total_scaled: r.get(23)?,
                    tax_rate_bps: r.get(24)?,
                    rounding_mode: RoundingMode::from_db(&mode_str),
                    rounding_step_scaled: r.get(26)?,
                    rounding_target: RoundingTarget::from_db(&target_str),
                    calculated_total_with_tax_scaled: r.get(28)?,
                    rounding_adjustment_scaled: r.get(29)?,
                    subtotal_without_tax_scaled: r.get(30)?,
                    tax_total_scaled: r.get(31)?,
                    total_with_tax_scaled: r.get(32)?,
                    unit_cost_scaled: r.get(33)?,
                    unit_price_without_tax_scaled: r.get(34)?,
                    unit_price_with_tax_scaled: r.get(35)?,
                    published_catalog_item_id: r.get(36)?,
                    published_product_name: r.get(37)?,
                    valid_until: r.get(38)?,
                    terms_and_notes: r.get(39)?,
                    internal_notes: r.get(40)?,
                    image_path: r.get(44)?,
                    version: r.get(41)?,
                    created_at: r.get(42)?,
                    updated_at: r.get(43)?,
                    product_lines: vec![],
                    materials: vec![],
                    supplies: vec![],
                    labor_lines: vec![],
                    machine_lines: vec![],
                    external_services: vec![],
                    sales: vec![],
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => QuotationError::NotFound(id.to_string()),
            other => QuotationError::Sqlite(other),
        })?;

    // Product lines
    {
        let mut stmt = conn.prepare(
            "SELECT id, line_order, catalog_item_id, description, qty_scaled,
                    unit_cost_snapshot, tax_rate_bps, unit_price_without_tax_scaled,
                    unit_price_with_tax_scaled, discount_bps,
                    line_subtotal_without_tax_scaled, line_tax_scaled, line_total_with_tax_scaled
             FROM quotation_product_lines
             WHERE quotation_id = ?1 AND deleted_at IS NULL
             ORDER BY line_order ASC",
        )?;
        doc.product_lines = stmt
            .query_map(params![id], |r| {
                Ok(QuotationProductLineDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    catalog_item_id: r.get(2)?,
                    description: r.get(3)?,
                    qty_scaled: r.get(4)?,
                    unit_cost_snapshot: r.get(5)?,
                    tax_rate_bps: r.get(6)?,
                    unit_price_without_tax_scaled: r.get(7)?,
                    unit_price_with_tax_scaled: r.get(8)?,
                    discount_bps: r.get(9)?,
                    line_subtotal_without_tax_scaled: r.get(10)?,
                    line_tax_scaled: r.get(11)?,
                    line_total_with_tax_scaled: r.get(12)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Materials
    {
        let mut stmt = conn.prepare(
            "SELECT id, line_order, catalog_item_id, name_snapshot, usage_unit_id,
                    qty_used_scaled, waste_bps, unit_cost_in_usage_unit_scaled,
                    line_cost_total_scaled
             FROM quotation_materials
             WHERE quotation_id = ?1 AND deleted_at IS NULL
             ORDER BY line_order ASC",
        )?;
        doc.materials = stmt
            .query_map(params![id], |r| {
                Ok(QuotationMaterialDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    catalog_item_id: r.get(2)?,
                    name_snapshot: r.get(3)?,
                    usage_unit_id: r.get(4)?,
                    qty_used_scaled: r.get(5)?,
                    waste_bps: r.get(6)?,
                    unit_cost_in_usage_unit_scaled: r.get(7)?,
                    line_cost_total_scaled: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Supplies
    {
        let mut stmt = conn.prepare(
            "SELECT id, line_order, catalog_item_id, name_snapshot, usage_unit_id,
                    qty_used_scaled, unit_cost_scaled, line_cost_total_scaled
             FROM quotation_supplies
             WHERE quotation_id = ?1 AND deleted_at IS NULL
             ORDER BY line_order ASC",
        )?;
        doc.supplies = stmt
            .query_map(params![id], |r| {
                Ok(QuotationSupplyDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    catalog_item_id: r.get(2)?,
                    name_snapshot: r.get(3)?,
                    usage_unit_id: r.get(4)?,
                    qty_used_scaled: r.get(5)?,
                    unit_cost_scaled: r.get(6)?,
                    line_cost_total_scaled: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Labor
    {
        let mut stmt = conn.prepare(
            "SELECT id, line_order, rate_id, description, billing_mode,
                    duration_minutes, qty_scaled, unit_rate_scaled, line_total_scaled
             FROM quotation_labor_lines
             WHERE quotation_id = ?1 AND deleted_at IS NULL
             ORDER BY line_order ASC",
        )?;
        doc.labor_lines = stmt
            .query_map(params![id], |r| {
                Ok(QuotationLaborLineDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    rate_id: r.get(2)?,
                    description: r.get(3)?,
                    billing_mode: r.get(4)?,
                    duration_minutes: r.get(5)?,
                    qty_scaled: r.get(6)?,
                    unit_rate_scaled: r.get(7)?,
                    line_total_scaled: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Machines (joins machines table to retrieve depreciation/maintenance rates for live editing)
    {
        let mut stmt = conn.prepare(
            "SELECT qm.id, qm.line_order, qm.machine_id, qm.machine_name_snapshot,
                    qm.usage_minutes, qm.power_watts_snapshot, qm.kwh_cost_snapshot_scaled,
                    COALESCE(m.depreciation_per_hour_scaled, 0),
                    COALESCE(m.maintenance_per_hour_scaled, 0),
                    qm.energy_cost_scaled, qm.wear_cost_scaled, qm.line_cost_total_scaled
             FROM quotation_machine_lines qm
             LEFT JOIN machines m ON m.id = qm.machine_id
             WHERE qm.quotation_id = ?1 AND qm.deleted_at IS NULL
             ORDER BY qm.line_order ASC",
        )?;
        doc.machine_lines = stmt
            .query_map(params![id], |r| {
                Ok(QuotationMachineLineDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    machine_id: r.get(2)?,
                    machine_name_snapshot: r.get(3)?,
                    usage_minutes: r.get(4)?,
                    power_watts_snapshot: r.get(5)?,
                    kwh_cost_snapshot_scaled: r.get(6)?,
                    depreciation_per_hour_scaled: r.get(7)?,
                    maintenance_per_hour_scaled: r.get(8)?,
                    energy_cost_scaled: r.get(9)?,
                    wear_cost_scaled: r.get(10)?,
                    line_cost_total_scaled: r.get(11)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // External services
    {
        let mut stmt = conn.prepare(
            "SELECT id, line_order, rate_id, supplier_contact_id, description,
                    qty_scaled, unit_cost_scaled, line_cost_total_scaled
             FROM quotation_external_services
             WHERE quotation_id = ?1 AND deleted_at IS NULL
             ORDER BY line_order ASC",
        )?;
        doc.external_services = stmt
            .query_map(params![id], |r| {
                Ok(QuotationExternalServiceDto {
                    id: r.get(0)?,
                    line_order: r.get(1)?,
                    rate_id: r.get(2)?,
                    supplier_contact_id: r.get(3)?,
                    description: r.get(4)?,
                    qty_scaled: r.get(5)?,
                    unit_cost_scaled: r.get(6)?,
                    line_cost_total_scaled: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    // Linked sales
    {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT s.id, s.status, s.icon, s.sale_note_folio, s.customer_name_snapshot, s.updated_at
             FROM sale_items si
             JOIN sales s ON s.id = si.sale_id AND s.deleted_at IS NULL
             WHERE si.quotation_id = ?1 AND si.deleted_at IS NULL
             ORDER BY s.updated_at DESC",
        )?;
        doc.sales = stmt
            .query_map(params![id], |r| {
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
            })?
            .collect::<Result<Vec<_>, _>>()?;
    }

    Ok(doc)
}

pub fn create(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    quotation_type: &str,
    contact_id: Option<&str>,
) -> Result<QuotationDoc, QuotationError> {
    let (tax_bps, margin_bps, r_mode, r_step, r_target): (i64, i64, String, i64, String) = tx
        .query_row(
            "SELECT default_tax_rate_bps, default_profit_margin_bps,
                    default_rounding_mode, default_rounding_step_scaled, default_rounding_target
             FROM workspaces WHERE id = ?1",
            params![ctx.workspace_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;

    let id = new_id();
    let folio = next_folio(tx, ctx, "quotation")?;
    let meta = meta_values(ctx);
    let icon = default_icon_for_type(quotation_type);

    tx.execute(
        "INSERT INTO quotations (
            id, workspace_id, folio, quotation_type, icon, title,
            contact_id, is_template, status, batch_qty_scaled, batch_unit_label,
            profit_margin_bps, tax_rate_bps, rounding_mode, rounding_step_scaled, rounding_target,
            created_by_user_id, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, 'Sin título',
            ?6, 0, 'draft', 10000, 'pieza',
            ?7, ?8, ?9, ?10, ?11,
            ?12, ?13, ?13, ?14, 1, ?15, 'pending'
        )",
        params![
            id,
            ctx.workspace_id,
            folio,
            quotation_type,
            icon,
            contact_id,
            margin_bps,
            tax_bps,
            r_mode,
            r_step,
            r_target,
            ctx.user_id,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let doc = get(tx, ctx, &id)?;
    record_outbox(tx, ctx, "quotations", &id, "INSERT", &doc, 1)?;
    Ok(doc)
}

fn existing_child_ids(
    tx: &Transaction<'_>,
    table: &str,
    quotation_id: &str,
) -> Result<HashSet<String>, QuotationError> {
    let mut stmt = tx.prepare(&format!(
        "SELECT id FROM {table} WHERE quotation_id = ?1 AND deleted_at IS NULL"
    ))?;
    let ids = stmt
        .query_map(params![quotation_id], |r| r.get::<_, String>(0))?
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(ids)
}

pub fn save(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    draft: QuotationDraft,
) -> Result<QuotationDoc, QuotationError> {
    let calc = calc_preview(&draft);
    let meta = meta_values(ctx);
    let batch = if draft.quotation_type == "production" && draft.batch_qty_scaled > 0 {
        draft.batch_qty_scaled
    } else {
        SCALE
    };

    let affected = tx.execute(
        "UPDATE quotations
         SET quotation_type = ?1,
             icon = COALESCE(?2, icon),
             title = ?3,
             description = ?4,
             contact_id = ?5,
             is_template = ?6,
             status = ?7,
             batch_qty_scaled = ?8,
             batch_unit_label = ?9,
             products_subtotal_scaled = ?10,
             materials_cost_scaled = ?11,
             supplies_cost_scaled = ?12,
             labor_cost_scaled = ?13,
             machine_energy_cost_scaled = ?14,
             machine_wear_cost_scaled = ?15,
             external_services_cost_scaled = ?16,
             direct_cost_total_scaled = ?17,
             profit_margin_bps = ?18,
             profit_amount_scaled = ?19,
             subtotal_before_disc_scaled = ?20,
             discount_total_scaled = ?21,
             tax_rate_bps = ?22,
             rounding_mode = ?23,
             rounding_step_scaled = ?24,
             rounding_target = ?25,
             calculated_total_with_tax_scaled = ?26,
             rounding_adjustment_scaled = ?27,
             subtotal_without_tax_scaled = ?28,
             tax_total_scaled = ?29,
             total_with_tax_scaled = ?30,
             unit_cost_scaled = ?31,
             unit_price_without_tax_scaled = ?32,
             unit_price_with_tax_scaled = ?33,
             valid_until = ?34,
             terms_and_notes = ?35,
             internal_notes = ?36,
             image_path = ?37,
             updated_at = ?38,
             hlc_timestamp = ?39,
             device_id = ?40,
             version = version + 1,
             sync_status = 'pending',
             category_id = ?43
         WHERE workspace_id = ?41 AND id = ?42 AND deleted_at IS NULL",
        params![
            draft.quotation_type,
            draft.icon,
            draft.title,
            draft.description,
            draft.contact_id,
            if draft.is_template { 1 } else { 0 },
            draft.status,
            batch,
            draft.batch_unit_label,
            calc.products_subtotal_scaled,
            calc.materials_cost_scaled,
            calc.supplies_cost_scaled,
            calc.labor_cost_scaled,
            calc.machine_energy_cost_scaled,
            calc.machine_wear_cost_scaled,
            calc.external_services_cost_scaled,
            calc.direct_cost_total_scaled,
            draft.profit_margin_bps,
            calc.profit_amount_scaled,
            calc.subtotal_before_disc_scaled,
            calc.discount_total_scaled,
            draft.tax_rate_bps,
            draft.rounding_mode.as_str(),
            draft.rounding_step_scaled,
            draft.rounding_target.as_str(),
            calc.calculated_total_with_tax_scaled,
            calc.rounding_adjustment_scaled,
            calc.subtotal_without_tax_scaled,
            calc.tax_total_scaled,
            calc.total_with_tax_scaled,
            calc.unit_cost_scaled,
            calc.unit_price_without_tax_scaled,
            calc.unit_price_with_tax_scaled,
            draft.valid_until,
            draft.terms_and_notes,
            draft.internal_notes,
            draft.image_path,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            draft.id,
            draft.category_id,
        ],
    )?;
    if affected == 0 {
        return Err(QuotationError::NotFound(draft.id));
    }

    // 1) Product lines
    {
        let existing = existing_child_ids(tx, "quotation_product_lines", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (line, out)) in draft
            .product_lines
            .iter()
            .zip(calc.product_lines.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = line.id.as_ref().filter(|s| !s.is_empty() && existing.contains(*s)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_product_lines
                     SET line_order = ?1, catalog_item_id = ?2, description = ?3, qty_scaled = ?4,
                         unit_cost_snapshot = ?5, tax_rate_bps = ?6,
                         unit_price_without_tax_scaled = ?7, unit_price_with_tax_scaled = ?8,
                         discount_bps = ?9, line_subtotal_without_tax_scaled = ?10,
                         line_tax_scaled = ?11, line_total_with_tax_scaled = ?12,
                         updated_at = ?13, hlc_timestamp = ?14, device_id = ?15,
                         version = version + 1, sync_status = 'pending'
                     WHERE id = ?16",
                    params![
                        order,
                        line.catalog_item_id,
                        line.description,
                        line.qty_scaled,
                        line.unit_cost_snapshot,
                        line.tax_rate_bps,
                        line.unit_price_without_tax_scaled,
                        out.unit_price_with_tax_scaled,
                        line.discount_bps,
                        out.line_subtotal_without_tax_scaled,
                        out.line_tax_scaled,
                        out.line_total_with_tax_scaled,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_product_lines (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        description, qty_scaled, unit_cost_snapshot, tax_rate_bps,
                        unit_price_without_tax_scaled, unit_price_with_tax_scaled,
                        discount_bps, line_subtotal_without_tax_scaled, line_tax_scaled,
                        line_total_with_tax_scaled, created_at, updated_at, hlc_timestamp,
                        version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?16, ?17, 1, ?18, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        line.catalog_item_id,
                        line.description,
                        line.qty_scaled,
                        line.unit_cost_snapshot,
                        line.tax_rate_bps,
                        line.unit_price_without_tax_scaled,
                        out.unit_price_with_tax_scaled,
                        line.discount_bps,
                        out.line_subtotal_without_tax_scaled,
                        out.line_tax_scaled,
                        out.line_total_with_tax_scaled,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_product_lines", old_id)?;
        }
    }

    // 2) Materials
    {
        let existing = existing_child_ids(tx, "quotation_materials", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (m, &line_cost)) in draft
            .materials
            .iter()
            .zip(calc.material_line_costs.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = m.id.as_ref().filter(|s| !s.is_empty() && existing.contains(*s)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_materials
                     SET line_order = ?1, catalog_item_id = ?2, name_snapshot = ?3,
                         usage_unit_id = ?4, qty_used_scaled = ?5, waste_bps = ?6,
                         unit_cost_in_usage_unit_scaled = ?7, line_cost_total_scaled = ?8,
                         updated_at = ?9, hlc_timestamp = ?10, device_id = ?11,
                         version = version + 1, sync_status = 'pending'
                     WHERE id = ?12",
                    params![
                        order,
                        m.catalog_item_id,
                        m.name_snapshot,
                        m.usage_unit_id,
                        m.qty_used_scaled,
                        m.waste_bps,
                        m.unit_cost_in_usage_unit_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_materials (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        name_snapshot, usage_unit_id, qty_used_scaled, waste_bps,
                        unit_cost_in_usage_unit_scaled, line_cost_total_scaled,
                        created_at, updated_at, hlc_timestamp, version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?13, 1, ?14, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        m.catalog_item_id,
                        m.name_snapshot,
                        m.usage_unit_id,
                        m.qty_used_scaled,
                        m.waste_bps,
                        m.unit_cost_in_usage_unit_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_materials", old_id)?;
        }
    }

    // 3) Supplies
    {
        let existing = existing_child_ids(tx, "quotation_supplies", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (s, &line_cost)) in draft
            .supplies
            .iter()
            .zip(calc.supply_line_costs.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = s.id.as_ref().filter(|x| !x.is_empty() && existing.contains(*x)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_supplies
                     SET line_order = ?1, catalog_item_id = ?2, name_snapshot = ?3,
                         usage_unit_id = ?4, qty_used_scaled = ?5, unit_cost_scaled = ?6,
                         line_cost_total_scaled = ?7, updated_at = ?8, hlc_timestamp = ?9,
                         device_id = ?10, version = version + 1, sync_status = 'pending'
                     WHERE id = ?11",
                    params![
                        order,
                        s.catalog_item_id,
                        s.name_snapshot,
                        s.usage_unit_id,
                        s.qty_used_scaled,
                        s.unit_cost_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_supplies (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        name_snapshot, usage_unit_id, qty_used_scaled, unit_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, hlc_timestamp,
                        version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12, 1, ?13, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        s.catalog_item_id,
                        s.name_snapshot,
                        s.usage_unit_id,
                        s.qty_used_scaled,
                        s.unit_cost_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_supplies", old_id)?;
        }
    }

    // 4) Labor
    {
        let existing = existing_child_ids(tx, "quotation_labor_lines", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (l, &line_total)) in draft
            .labor_lines
            .iter()
            .zip(calc.labor_line_totals.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = l.id.as_ref().filter(|x| !x.is_empty() && existing.contains(*x)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_labor_lines
                     SET line_order = ?1, rate_id = ?2, description = ?3, billing_mode = ?4,
                         duration_minutes = ?5, qty_scaled = ?6, unit_rate_scaled = ?7,
                         line_total_scaled = ?8, updated_at = ?9, hlc_timestamp = ?10,
                         device_id = ?11, version = version + 1, sync_status = 'pending'
                     WHERE id = ?12",
                    params![
                        order,
                        l.rate_id,
                        l.description,
                        l.billing_mode,
                        l.duration_minutes,
                        l.qty_scaled,
                        l.unit_rate_scaled,
                        line_total,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_labor_lines (
                        id, workspace_id, quotation_id, line_order, rate_id, description,
                        billing_mode, duration_minutes, qty_scaled, unit_rate_scaled,
                        line_total_scaled, created_at, updated_at, hlc_timestamp,
                        version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?13, 1, ?14, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        l.rate_id,
                        l.description,
                        l.billing_mode,
                        l.duration_minutes,
                        l.qty_scaled,
                        l.unit_rate_scaled,
                        line_total,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_labor_lines", old_id)?;
        }
    }

    // 5) Machines
    {
        let existing = existing_child_ids(tx, "quotation_machine_lines", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (m, out)) in draft
            .machine_lines
            .iter()
            .zip(calc.machine_lines.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = m.id.as_ref().filter(|x| !x.is_empty() && existing.contains(*x)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_machine_lines
                     SET line_order = ?1, machine_id = ?2, machine_name_snapshot = ?3,
                         usage_minutes = ?4, power_watts_snapshot = ?5,
                         kwh_cost_snapshot_scaled = ?6, energy_cost_scaled = ?7,
                         wear_cost_scaled = ?8, line_cost_total_scaled = ?9,
                         updated_at = ?10, hlc_timestamp = ?11, device_id = ?12,
                         version = version + 1, sync_status = 'pending'
                     WHERE id = ?13",
                    params![
                        order,
                        m.machine_id,
                        m.machine_name_snapshot,
                        m.usage_minutes,
                        m.power_watts_snapshot,
                        m.kwh_cost_snapshot_scaled,
                        out.energy_cost_scaled,
                        out.wear_cost_scaled,
                        out.line_cost_total_scaled,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_machine_lines (
                        id, workspace_id, quotation_id, line_order, machine_id,
                        machine_name_snapshot, usage_minutes, power_watts_snapshot,
                        kwh_cost_snapshot_scaled, energy_cost_scaled, wear_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, hlc_timestamp,
                        version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13, ?14, 1, ?15, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        m.machine_id,
                        m.machine_name_snapshot,
                        m.usage_minutes,
                        m.power_watts_snapshot,
                        m.kwh_cost_snapshot_scaled,
                        out.energy_cost_scaled,
                        out.wear_cost_scaled,
                        out.line_cost_total_scaled,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_machine_lines", old_id)?;
        }
    }

    // 6) External services
    {
        let existing = existing_child_ids(tx, "quotation_external_services", &draft.id)?;
        let mut kept = HashSet::new();
        for (idx, (e, &line_cost)) in draft
            .external_services
            .iter()
            .zip(calc.external_service_costs.iter())
            .enumerate()
        {
            let order = (idx + 1) as i64;
            if let Some(lid) = e.id.as_ref().filter(|x| !x.is_empty() && existing.contains(*x)) {
                kept.insert(lid.clone());
                tx.execute(
                    "UPDATE quotation_external_services
                     SET line_order = ?1, rate_id = ?2, supplier_contact_id = ?3,
                         description = ?4, qty_scaled = ?5, unit_cost_scaled = ?6,
                         line_cost_total_scaled = ?7, updated_at = ?8, hlc_timestamp = ?9,
                         device_id = ?10, version = version + 1, sync_status = 'pending'
                     WHERE id = ?11",
                    params![
                        order,
                        e.rate_id,
                        e.supplier_contact_id,
                        e.description,
                        e.qty_scaled,
                        e.unit_cost_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                        lid,
                    ],
                )?;
            } else {
                let lid = new_id();
                tx.execute(
                    "INSERT INTO quotation_external_services (
                        id, workspace_id, quotation_id, line_order, rate_id,
                        supplier_contact_id, description, qty_scaled, unit_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, hlc_timestamp,
                        version, device_id, sync_status
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12, 1, ?13, 'pending')",
                    params![
                        lid,
                        ctx.workspace_id,
                        draft.id,
                        order,
                        e.rate_id,
                        e.supplier_contact_id,
                        e.description,
                        e.qty_scaled,
                        e.unit_cost_scaled,
                        line_cost,
                        meta.now,
                        meta.hlc,
                        meta.device_id,
                    ],
                )?;
            }
        }
        for old_id in existing.difference(&kept) {
            soft_delete(tx, ctx, "quotation_external_services", old_id)?;
        }
    }

    let doc = get(tx, ctx, &draft.id)?;
    record_outbox(tx, ctx, "quotations", &draft.id, "UPDATE", &doc, doc.version)?;
    Ok(doc)
}

pub fn duplicate(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
) -> Result<QuotationDoc, QuotationError> {
    let src = get(tx, ctx, id)?;
    let new_doc_id = new_id();
    let new_folio = next_folio(tx, ctx, "quotation")?;
    let meta = meta_values(ctx);
    let new_title = format!("{} (copia)", src.title);

    tx.execute(
        "INSERT INTO quotations (
            id, workspace_id, folio, quotation_type, icon, title, description,
            contact_id, category_id, is_template, status, batch_qty_scaled, batch_unit_label,
            profit_margin_bps, tax_rate_bps, rounding_mode, rounding_step_scaled, rounding_target,
            valid_until, terms_and_notes, internal_notes,
            created_by_user_id, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?24, ?9, 'draft', ?10, ?11,
            ?12, ?13, ?14, ?15, ?16,
            ?17, ?18, ?19,
            ?20, ?21, ?21, ?22, 1, ?23, 'pending'
        )",
        params![
            new_doc_id,
            ctx.workspace_id,
            new_folio,
            src.quotation_type,
            src.icon,
            new_title,
            src.description,
            src.contact_id,
            if src.is_template { 1 } else { 0 },
            src.batch_qty_scaled,
            src.batch_unit_label,
            src.profit_margin_bps,
            src.tax_rate_bps,
            src.rounding_mode.as_str(),
            src.rounding_step_scaled,
            src.rounding_target.as_str(),
            src.valid_until,
            src.terms_and_notes,
            src.internal_notes,
            ctx.user_id,
            meta.now,
            meta.hlc,
            meta.device_id,
            src.category_id,
        ],
    )?;

    let draft = QuotationDraft {
        id: new_doc_id,
        quotation_type: src.quotation_type,
        icon: Some(src.icon),
        title: new_title,
        description: src.description,
        contact_id: src.contact_id,
        category_id: src.category_id,
        is_template: src.is_template,
        status: "draft".to_string(),
        batch_qty_scaled: src.batch_qty_scaled,
        batch_unit_label: src.batch_unit_label,
        profit_margin_bps: src.profit_margin_bps,
        tax_rate_bps: src.tax_rate_bps,
        rounding_mode: src.rounding_mode,
        rounding_step_scaled: src.rounding_step_scaled,
        rounding_target: src.rounding_target,
        valid_until: src.valid_until,
        terms_and_notes: src.terms_and_notes,
        internal_notes: src.internal_notes,
        image_path: src.image_path,
        product_lines: src
            .product_lines
            .into_iter()
            .map(|l| QuotationProductLineDraft {
                id: None,
                catalog_item_id: l.catalog_item_id,
                description: l.description,
                qty_scaled: l.qty_scaled,
                unit_cost_snapshot: l.unit_cost_snapshot,
                tax_rate_bps: l.tax_rate_bps,
                unit_price_without_tax_scaled: l.unit_price_without_tax_scaled,
                discount_bps: l.discount_bps,
            })
            .collect(),
        materials: src
            .materials
            .into_iter()
            .map(|m| QuotationMaterialDraft {
                id: None,
                catalog_item_id: m.catalog_item_id,
                name_snapshot: m.name_snapshot,
                usage_unit_id: m.usage_unit_id,
                qty_used_scaled: m.qty_used_scaled,
                waste_bps: m.waste_bps,
                unit_cost_in_usage_unit_scaled: m.unit_cost_in_usage_unit_scaled,
            })
            .collect(),
        supplies: src
            .supplies
            .into_iter()
            .map(|s| QuotationSupplyDraft {
                id: None,
                catalog_item_id: s.catalog_item_id,
                name_snapshot: s.name_snapshot,
                usage_unit_id: s.usage_unit_id,
                qty_used_scaled: s.qty_used_scaled,
                unit_cost_scaled: s.unit_cost_scaled,
            })
            .collect(),
        labor_lines: src
            .labor_lines
            .into_iter()
            .map(|l| QuotationLaborLineDraft {
                id: None,
                rate_id: l.rate_id,
                description: l.description,
                billing_mode: l.billing_mode,
                duration_minutes: l.duration_minutes,
                qty_scaled: l.qty_scaled,
                unit_rate_scaled: l.unit_rate_scaled,
            })
            .collect(),
        machine_lines: src
            .machine_lines
            .into_iter()
            .map(|m| QuotationMachineLineDraft {
                id: None,
                machine_id: m.machine_id,
                machine_name_snapshot: m.machine_name_snapshot,
                usage_minutes: m.usage_minutes,
                power_watts_snapshot: m.power_watts_snapshot,
                kwh_cost_snapshot_scaled: m.kwh_cost_snapshot_scaled,
                depreciation_per_hour_scaled: m.depreciation_per_hour_scaled,
                maintenance_per_hour_scaled: m.maintenance_per_hour_scaled,
            })
            .collect(),
        external_services: src
            .external_services
            .into_iter()
            .map(|e| QuotationExternalServiceDraft {
                id: None,
                rate_id: e.rate_id,
                supplier_contact_id: e.supplier_contact_id,
                description: e.description,
                qty_scaled: e.qty_scaled,
                unit_cost_scaled: e.unit_cost_scaled,
            })
            .collect(),
    };
    save(tx, ctx, draft)
}

pub fn delete(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), QuotationError> {
    soft_delete(tx, ctx, "quotations", id)?;
    Ok(())
}

pub fn publish_as_product(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
) -> Result<QuotationDoc, QuotationError> {
    let doc = get(tx, ctx, id)?;
    if doc.quotation_type != "production" {
        return Err(QuotationError::InvalidPublishType);
    }

    let meta = meta_values(ctx);
    let prod_id = new_id();

    tx.execute(
        "INSERT INTO catalog_items (
            id, workspace_id, item_kind, icon, name, description,
            purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled,
            default_usage_unit_id, pricing_mode, default_profit_margin_bps,
            tax_rate_bps, sale_price_without_tax_scaled, sale_price_with_tax_scaled,
            source_quotation_id, track_inventory, min_stock_scaled, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, 'product', ?3, ?4, ?5,
            'unit', 10000, ?6,
            'unit', 'fixed_price', ?7,
            ?8, ?9, ?10,
            ?11, 0, 0, 1,
            ?12, ?12, ?13, 1, ?14, 'pending'
        )",
        params![
            prod_id,
            ctx.workspace_id,
            doc.icon,
            doc.title,
            doc.description,
            doc.unit_cost_scaled,
            doc.profit_margin_bps,
            doc.tax_rate_bps,
            doc.unit_price_without_tax_scaled,
            doc.unit_price_with_tax_scaled,
            doc.id,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let prod_payload = serde_json::json!({
        "id": prod_id,
        "name": doc.title,
        "itemKind": "product",
        "sourceQuotationId": doc.id
    });
    record_outbox(tx, ctx, "catalog_items", &prod_id, "INSERT", &prod_payload, 1)?;

    tx.execute(
        "UPDATE quotations
         SET published_catalog_item_id = ?1,
             updated_at = ?2,
             hlc_timestamp = ?3,
             device_id = ?4,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?5 AND id = ?6 AND deleted_at IS NULL",
        params![
            prod_id,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;

    let updated = get(tx, ctx, id)?;
    record_outbox(tx, ctx, "quotations", id, "UPDATE", &updated, updated.version)?;
    Ok(updated)
}
