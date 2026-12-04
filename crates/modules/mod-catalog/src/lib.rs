use pingu_database::{meta_values, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::{
    apply_bps, div_scaled, new_id, unit_cost_for_usage as calc_unit_cost, DocRef, UnitError,
};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Unit error: {0}")]
    Unit(#[from] UnitError),
    #[error("Catalog record not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemDto {
    pub id: String,
    pub item_kind: String,
    pub icon: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub supplier_contact_id: Option<String>,
    pub purchase_unit_id: String,
    pub purchase_pack_qty_scaled: i64,
    pub purchase_cost_scaled: i64,
    pub default_usage_unit_id: String,
    pub pricing_mode: String,
    pub default_profit_margin_bps: i64,
    pub tax_rate_bps: i64,
    pub sale_price_without_tax_scaled: i64,
    pub sale_price_with_tax_scaled: i64,
    pub source_quotation_id: Option<String>,
    pub track_inventory: bool,
    pub min_stock_scaled: i64,
    pub is_active: bool,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemDetailDto {
    #[serde(flatten)]
    pub item: CatalogItemDto,
    pub used_in: Vec<DocRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemInput {
    pub item_kind: String,
    pub icon: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub supplier_contact_id: Option<String>,
    pub purchase_unit_id: String,
    pub purchase_pack_qty_scaled: i64,
    pub purchase_cost_scaled: i64,
    pub default_usage_unit_id: String,
    pub pricing_mode: String,
    pub default_profit_margin_bps: i64,
    pub tax_rate_bps: i64,
    pub sale_price_without_tax_scaled: i64,
    pub track_inventory: Option<bool>,
    pub min_stock_scaled: Option<i64>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineDto {
    pub id: String,
    pub icon: String,
    pub name: String,
    pub model: Option<String>,
    pub power_watts: i64,
    pub kwh_cost_override_scaled: Option<i64>,
    pub depreciation_per_hour_scaled: i64,
    pub maintenance_per_hour_scaled: i64,
    pub notes: Option<String>,
    pub is_active: bool,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineInput {
    pub icon: Option<String>,
    pub name: String,
    pub model: Option<String>,
    pub power_watts: i64,
    pub kwh_cost_override_scaled: Option<i64>,
    pub depreciation_per_hour_scaled: i64,
    pub maintenance_per_hour_scaled: i64,
    pub notes: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaborRateDto {
    pub id: String,
    pub rate_kind: String,
    pub icon: String,
    pub name: String,
    pub billing_mode: String,
    pub rate_cost_scaled: i64,
    pub default_price_scaled: i64,
    pub notes: Option<String>,
    pub is_active: bool,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaborRateInput {
    pub rate_kind: String,
    pub icon: Option<String>,
    pub name: String,
    pub billing_mode: String,
    pub rate_cost_scaled: i64,
    pub default_price_scaled: i64,
    pub notes: Option<String>,
    pub is_active: Option<bool>,
}

fn default_item_icon(kind: &str) -> &'static str {
    match kind {
        "material" => "🧵",
        "supply" => "📦",
        "service" => "🛠️",
        _ => "🛍️",
    }
}

fn compute_product_prices(input: &CatalogItemInput) -> (i64, i64) {
    if input.item_kind != "product" {
        return (0, 0);
    }
    let net = if input.pricing_mode == "cost_plus_margin" {
        let base_cost = div_scaled(input.purchase_cost_scaled, input.purchase_pack_qty_scaled.max(1));
        base_cost + apply_bps(base_cost, input.default_profit_margin_bps)
    } else {
        input.sale_price_without_tax_scaled
    };
    let with_tax = net + apply_bps(net, input.tax_rate_bps);
    (net, with_tax)
}

fn map_item(r: &rusqlite::Row<'_>) -> rusqlite::Result<CatalogItemDto> {
    let kind: String = r.get(1)?;
    let icon: Option<String> = r.get(2)?;
    Ok(CatalogItemDto {
        id: r.get(0)?,
        icon: icon.unwrap_or_else(|| default_item_icon(&kind).to_string()),
        item_kind: kind,
        sku: r.get(3)?,
        barcode: r.get(4)?,
        name: r.get(5)?,
        description: r.get(6)?,
        supplier_contact_id: r.get(7)?,
        purchase_unit_id: r.get(8)?,
        purchase_pack_qty_scaled: r.get(9)?,
        purchase_cost_scaled: r.get(10)?,
        default_usage_unit_id: r.get(11)?,
        pricing_mode: r.get(12)?,
        default_profit_margin_bps: r.get(13)?,
        tax_rate_bps: r.get(14)?,
        sale_price_without_tax_scaled: r.get(15)?,
        sale_price_with_tax_scaled: r.get(16)?,
        source_quotation_id: r.get(17)?,
        track_inventory: r.get::<_, i64>(18)? != 0,
        min_stock_scaled: r.get(19)?,
        is_active: r.get::<_, i64>(20)? != 0,
        version: r.get(21)?,
        created_at: r.get(22)?,
        updated_at: r.get(23)?,
    })
}

pub fn list_items(
    conn: &Connection,
    ctx: &Ctx,
    kind: Option<&str>,
) -> Result<Vec<CatalogItemDto>, CatalogError> {
    let base_select = "SELECT id, item_kind, icon, sku, barcode, name, description, supplier_contact_id,
                purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
                pricing_mode, default_profit_margin_bps, tax_rate_bps,
                sale_price_without_tax_scaled, sale_price_with_tax_scaled, source_quotation_id,
                track_inventory, min_stock_scaled, is_active, version, created_at, updated_at
         FROM catalog_items
         WHERE workspace_id = ?1 AND deleted_at IS NULL";
    let items = if let Some(k) = kind {
        let mut stmt = conn.prepare(&format!("{base_select} AND item_kind = ?2 ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id, k], map_item)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let mut stmt = conn.prepare(&format!("{base_select} ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id], map_item)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(items)
}

fn get_item_base(conn: &Connection, ctx: &Ctx, id: &str) -> Result<CatalogItemDto, CatalogError> {
    conn.query_row(
        "SELECT id, item_kind, icon, sku, barcode, name, description, supplier_contact_id,
                purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
                pricing_mode, default_profit_margin_bps, tax_rate_bps,
                sale_price_without_tax_scaled, sale_price_with_tax_scaled, source_quotation_id,
                track_inventory, min_stock_scaled, is_active, version, created_at, updated_at
         FROM catalog_items
         WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
        params![ctx.workspace_id, id],
        map_item,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => CatalogError::NotFound(id.to_string()),
        other => CatalogError::Sqlite(other),
    })
}

pub fn get_item(
    conn: &Connection,
    ctx: &Ctx,
    id: &str,
) -> Result<CatalogItemDetailDto, CatalogError> {
    let item = get_item_base(conn, ctx, id)?;
    let mut stmt = conn.prepare(
        "SELECT DISTINCT q.id, q.quotation_type, q.icon, q.title, q.folio, q.updated_at
         FROM quotations q
         WHERE q.workspace_id = ?1 AND q.deleted_at IS NULL
           AND (
             EXISTS (SELECT 1 FROM quotation_product_lines pl WHERE pl.quotation_id = q.id AND pl.catalog_item_id = ?2 AND pl.deleted_at IS NULL)
             OR EXISTS (SELECT 1 FROM quotation_materials m WHERE m.quotation_id = q.id AND m.catalog_item_id = ?2 AND m.deleted_at IS NULL)
             OR EXISTS (SELECT 1 FROM quotation_supplies s WHERE s.quotation_id = q.id AND s.catalog_item_id = ?2 AND s.deleted_at IS NULL)
           )
         ORDER BY q.updated_at DESC",
    )?;
    let used_in = stmt
        .query_map(params![ctx.workspace_id, id], |r| {
            let qtype: String = r.get(1)?;
            let icon: Option<String> = r.get(2)?;
            let fallback = match qtype.as_str() {
                "production" => "🏭",
                "service" => "🛠️",
                _ => "🛒",
            };
            Ok(DocRef {
                module: "quotations".to_string(),
                kind: Some(qtype),
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| fallback.to_string()),
                title: r.get(3)?,
                subtitle: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CatalogItemDetailDto { item, used_in })
}

pub fn create_item(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: CatalogItemInput,
) -> Result<CatalogItemDetailDto, CatalogError> {
    let id = new_id();
    let meta = meta_values(ctx);
    let icon = input
        .icon
        .clone()
        .unwrap_or_else(|| default_item_icon(&input.item_kind).to_string());
    let (net, with_tax) = compute_product_prices(&input);

    tx.execute(
        "INSERT INTO catalog_items (
            id, workspace_id, supplier_contact_id, item_kind, icon, sku, barcode,
            name, description, purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled,
            default_usage_unit_id, pricing_mode, default_profit_margin_bps, tax_rate_bps,
            sale_price_without_tax_scaled, sale_price_with_tax_scaled,
            track_inventory, min_stock_scaled, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, ?10, ?11, ?12,
            ?13, ?14, ?15, ?16,
            ?17, ?18,
            ?19, ?20, ?21,
            ?22, ?22, ?23, 1, ?24, 'pending'
        )",
        params![
            id,
            ctx.workspace_id,
            input.supplier_contact_id,
            input.item_kind,
            icon,
            input.sku,
            input.barcode,
            input.name,
            input.description,
            input.purchase_unit_id,
            input.purchase_pack_qty_scaled,
            input.purchase_cost_scaled,
            input.default_usage_unit_id,
            input.pricing_mode,
            input.default_profit_margin_bps,
            input.tax_rate_bps,
            net,
            with_tax,
            if input.track_inventory.unwrap_or(false) { 1 } else { 0 },
            input.min_stock_scaled.unwrap_or(0),
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let detail = get_item(tx, ctx, &id)?;
    record_outbox(tx, ctx, "catalog_items", &id, "INSERT", &detail.item, 1)?;
    Ok(detail)
}

pub fn update_item(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
    input: CatalogItemInput,
) -> Result<CatalogItemDetailDto, CatalogError> {
    let meta = meta_values(ctx);
    let (net, with_tax) = compute_product_prices(&input);

    let affected = tx.execute(
        "UPDATE catalog_items
         SET supplier_contact_id = ?1,
             item_kind = ?2,
             icon = COALESCE(?3, icon),
             sku = ?4,
             barcode = ?5,
             name = ?6,
             description = ?7,
             purchase_unit_id = ?8,
             purchase_pack_qty_scaled = ?9,
             purchase_cost_scaled = ?10,
             default_usage_unit_id = ?11,
             pricing_mode = ?12,
             default_profit_margin_bps = ?13,
             tax_rate_bps = ?14,
             sale_price_without_tax_scaled = ?15,
             sale_price_with_tax_scaled = ?16,
             track_inventory = ?17,
             min_stock_scaled = ?18,
             is_active = ?19,
             updated_at = ?20,
             hlc_timestamp = ?21,
             device_id = ?22,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?23 AND id = ?24 AND deleted_at IS NULL",
        params![
            input.supplier_contact_id,
            input.item_kind,
            input.icon,
            input.sku,
            input.barcode,
            input.name,
            input.description,
            input.purchase_unit_id,
            input.purchase_pack_qty_scaled,
            input.purchase_cost_scaled,
            input.default_usage_unit_id,
            input.pricing_mode,
            input.default_profit_margin_bps,
            input.tax_rate_bps,
            net,
            with_tax,
            if input.track_inventory.unwrap_or(false) { 1 } else { 0 },
            input.min_stock_scaled.unwrap_or(0),
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;
    if affected == 0 {
        return Err(CatalogError::NotFound(id.to_string()));
    }
    let detail = get_item(tx, ctx, id)?;
    record_outbox(
        tx,
        ctx,
        "catalog_items",
        id,
        "UPDATE",
        &detail.item,
        detail.item.version,
    )?;
    Ok(detail)
}

pub fn delete_item(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), CatalogError> {
    soft_delete(tx, ctx, "catalog_items", id)?;
    Ok(())
}

pub fn unit_cost_for_usage(
    conn: &Connection,
    ctx: &Ctx,
    item_id: &str,
    usage_unit_id: &str,
) -> Result<i64, CatalogError> {
    let (purchase_cost, pack_qty, purchase_unit_id): (i64, i64, String) = conn
        .query_row(
            "SELECT purchase_cost_scaled, purchase_pack_qty_scaled, purchase_unit_id
             FROM catalog_items
             WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, item_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => CatalogError::NotFound(item_id.to_string()),
            other => CatalogError::Sqlite(other),
        })?;

    let (p_dim, p_factor): (String, i64) = conn.query_row(
        "SELECT dimension, to_base_factor_scaled FROM units_of_measure WHERE id = ?1",
        params![purchase_unit_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (u_dim, u_factor): (String, i64) = conn.query_row(
        "SELECT dimension, to_base_factor_scaled FROM units_of_measure WHERE id = ?1",
        params![usage_unit_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    if p_dim != u_dim {
        return Err(CatalogError::Unit(UnitError::IncompatibleDimensions(
            p_dim, u_dim,
        )));
    }
    Ok(calc_unit_cost(purchase_cost, pack_qty, p_factor, u_factor)?)
}

fn map_machine(r: &rusqlite::Row<'_>) -> rusqlite::Result<MachineDto> {
    let icon: Option<String> = r.get(1)?;
    Ok(MachineDto {
        id: r.get(0)?,
        icon: icon.unwrap_or_else(|| "🖨️".to_string()),
        name: r.get(2)?,
        model: r.get(3)?,
        power_watts: r.get(4)?,
        kwh_cost_override_scaled: r.get(5)?,
        depreciation_per_hour_scaled: r.get(6)?,
        maintenance_per_hour_scaled: r.get(7)?,
        notes: r.get(8)?,
        is_active: r.get::<_, i64>(9)? != 0,
        version: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
    })
}

pub fn list_machines(conn: &Connection, ctx: &Ctx) -> Result<Vec<MachineDto>, CatalogError> {
    let mut stmt = conn.prepare(
        "SELECT id, icon, name, model, power_watts, kwh_cost_override_scaled,
                depreciation_per_hour_scaled, maintenance_per_hour_scaled, notes,
                is_active, version, created_at, updated_at
         FROM machines
         WHERE workspace_id = ?1 AND deleted_at IS NULL
         ORDER BY updated_at DESC",
    )?;
    let rows = stmt
        .query_map(params![ctx.workspace_id], map_machine)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_machine(conn: &Connection, ctx: &Ctx, id: &str) -> Result<MachineDto, CatalogError> {
    conn.query_row(
        "SELECT id, icon, name, model, power_watts, kwh_cost_override_scaled,
                depreciation_per_hour_scaled, maintenance_per_hour_scaled, notes,
                is_active, version, created_at, updated_at
         FROM machines
         WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
        params![ctx.workspace_id, id],
        map_machine,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => CatalogError::NotFound(id.to_string()),
        other => CatalogError::Sqlite(other),
    })
}

pub fn create_machine(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: MachineInput,
) -> Result<MachineDto, CatalogError> {
    let id = new_id();
    let meta = meta_values(ctx);
    let icon = input.icon.unwrap_or_else(|| "🖨️".to_string());
    tx.execute(
        "INSERT INTO machines (
            id, workspace_id, icon, name, model, power_watts, kwh_cost_override_scaled,
            depreciation_per_hour_scaled, maintenance_per_hour_scaled, notes, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?13, 1, ?14, 'pending')",
        params![
            id,
            ctx.workspace_id,
            icon,
            input.name,
            input.model,
            input.power_watts,
            input.kwh_cost_override_scaled,
            input.depreciation_per_hour_scaled,
            input.maintenance_per_hour_scaled,
            input.notes,
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;
    let dto = get_machine(tx, ctx, &id)?;
    record_outbox(tx, ctx, "machines", &id, "INSERT", &dto, 1)?;
    Ok(dto)
}

pub fn update_machine(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
    input: MachineInput,
) -> Result<MachineDto, CatalogError> {
    let meta = meta_values(ctx);
    let affected = tx.execute(
        "UPDATE machines
         SET icon = COALESCE(?1, icon),
             name = ?2,
             model = ?3,
             power_watts = ?4,
             kwh_cost_override_scaled = ?5,
             depreciation_per_hour_scaled = ?6,
             maintenance_per_hour_scaled = ?7,
             notes = ?8,
             is_active = ?9,
             updated_at = ?10,
             hlc_timestamp = ?11,
             device_id = ?12,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?13 AND id = ?14 AND deleted_at IS NULL",
        params![
            input.icon,
            input.name,
            input.model,
            input.power_watts,
            input.kwh_cost_override_scaled,
            input.depreciation_per_hour_scaled,
            input.maintenance_per_hour_scaled,
            input.notes,
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;
    if affected == 0 {
        return Err(CatalogError::NotFound(id.to_string()));
    }
    let dto = get_machine(tx, ctx, id)?;
    record_outbox(tx, ctx, "machines", id, "UPDATE", &dto, dto.version)?;
    Ok(dto)
}

pub fn delete_machine(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), CatalogError> {
    soft_delete(tx, ctx, "machines", id)?;
    Ok(())
}

fn default_rate_icon(kind: &str) -> &'static str {
    match kind {
        "post_process" => "🎨",
        "service_task" => "🛠️",
        _ => "🔧",
    }
}

fn map_rate(r: &rusqlite::Row<'_>) -> rusqlite::Result<LaborRateDto> {
    let kind: String = r.get(1)?;
    let icon: Option<String> = r.get(2)?;
    Ok(LaborRateDto {
        id: r.get(0)?,
        icon: icon.unwrap_or_else(|| default_rate_icon(&kind).to_string()),
        rate_kind: kind,
        name: r.get(3)?,
        billing_mode: r.get(4)?,
        rate_cost_scaled: r.get(5)?,
        default_price_scaled: r.get(6)?,
        notes: r.get(7)?,
        is_active: r.get::<_, i64>(8)? != 0,
        version: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

pub fn list_rates(
    conn: &Connection,
    ctx: &Ctx,
    kind: Option<&str>,
) -> Result<Vec<LaborRateDto>, CatalogError> {
    let base = "SELECT id, rate_kind, icon, name, billing_mode, rate_cost_scaled,
                default_price_scaled, notes, is_active, version, created_at, updated_at
         FROM labor_and_process_rates
         WHERE workspace_id = ?1 AND deleted_at IS NULL";
    let rows = if let Some(k) = kind {
        let mut stmt = conn.prepare(&format!("{base} AND rate_kind = ?2 ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id, k], map_rate)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        let mut stmt = conn.prepare(&format!("{base} ORDER BY updated_at DESC"))?;
        stmt.query_map(params![ctx.workspace_id], map_rate)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

pub fn get_rate(conn: &Connection, ctx: &Ctx, id: &str) -> Result<LaborRateDto, CatalogError> {
    conn.query_row(
        "SELECT id, rate_kind, icon, name, billing_mode, rate_cost_scaled,
                default_price_scaled, notes, is_active, version, created_at, updated_at
         FROM labor_and_process_rates
         WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
        params![ctx.workspace_id, id],
        map_rate,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => CatalogError::NotFound(id.to_string()),
        other => CatalogError::Sqlite(other),
    })
}

pub fn create_rate(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: LaborRateInput,
) -> Result<LaborRateDto, CatalogError> {
    let id = new_id();
    let meta = meta_values(ctx);
    let icon = input
        .icon
        .unwrap_or_else(|| default_rate_icon(&input.rate_kind).to_string());
    tx.execute(
        "INSERT INTO labor_and_process_rates (
            id, workspace_id, rate_kind, icon, name, billing_mode,
            rate_cost_scaled, default_price_scaled, notes, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12, 1, ?13, 'pending')",
        params![
            id,
            ctx.workspace_id,
            input.rate_kind,
            icon,
            input.name,
            input.billing_mode,
            input.rate_cost_scaled,
            input.default_price_scaled,
            input.notes,
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;
    let dto = get_rate(tx, ctx, &id)?;
    record_outbox(tx, ctx, "labor_and_process_rates", &id, "INSERT", &dto, 1)?;
    Ok(dto)
}

pub fn update_rate(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
    input: LaborRateInput,
) -> Result<LaborRateDto, CatalogError> {
    let meta = meta_values(ctx);
    let affected = tx.execute(
        "UPDATE labor_and_process_rates
         SET rate_kind = ?1,
             icon = COALESCE(?2, icon),
             name = ?3,
             billing_mode = ?4,
             rate_cost_scaled = ?5,
             default_price_scaled = ?6,
             notes = ?7,
             is_active = ?8,
             updated_at = ?9,
             hlc_timestamp = ?10,
             device_id = ?11,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?12 AND id = ?13 AND deleted_at IS NULL",
        params![
            input.rate_kind,
            input.icon,
            input.name,
            input.billing_mode,
            input.rate_cost_scaled,
            input.default_price_scaled,
            input.notes,
            if input.is_active.unwrap_or(true) { 1 } else { 0 },
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;
    if affected == 0 {
        return Err(CatalogError::NotFound(id.to_string()));
    }
    let dto = get_rate(tx, ctx, id)?;
    record_outbox(
        tx,
        ctx,
        "labor_and_process_rates",
        id,
        "UPDATE",
        &dto,
        dto.version,
    )?;
    Ok(dto)
}

pub fn delete_rate(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), CatalogError> {
    soft_delete(tx, ctx, "labor_and_process_rates", id)?;
    Ok(())
}
