use std::collections::HashSet;

use pingu_database::{record_outbox, Ctx, DbError};
use pingu_foundation::{new_id, now_ms, Hlc};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::protocol::PulledEventDto;

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Unsupported table: {0}")]
    UnsupportedTable(String),
    #[error("Malformed payload for {0}: {1}")]
    Malformed(String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyOutcome {
    Applied,
    SkippedEcho,
    SkippedOlder,
    ConflictRecorded,
}

pub fn is_parent_owned_child_table(table_name: &str) -> bool {
    matches!(
        table_name,
        "quotation_product_lines"
            | "quotation_materials"
            | "quotation_supplies"
            | "quotation_labor_lines"
            | "quotation_machine_lines"
            | "quotation_external_services"
            | "sale_items"
    )
}

pub fn is_synced_entity_table(table_name: &str) -> bool {
    matches!(
        table_name,
        "workspaces"
            | "categories"
            | "contacts"
            | "catalog_items"
            | "machines"
            | "labor_and_process_rates"
            | "quotations"
            | "sales"
            | "sale_payments"
            | "document_files"
    )
}

pub fn table_sync_order_rank(table_name: &str) -> u8 {
    match table_name {
        "workspaces" => 0,
        "categories" => 1,
        "contacts" => 2,
        "catalog_items" => 3,
        "machines" => 4,
        "labor_and_process_rates" => 5,
        "quotations" => 6,
        "sales" => 7,
        "sale_payments" => 8,
        "document_files" => 9,
        _ => 10,
    }
}

pub fn extract_document_file_ref(
    table_name: &str,
    payload: &Value,
) -> Option<(String, String, String, String)> {
    if table_name != "document_files" {
        return None;
    }
    if payload.get("deleted_at").and_then(|v| v.as_i64()).is_some() {
        return None;
    }
    let id = payload.get("id")?.as_str()?.trim().to_string();
    let local_rel_path = payload.get("local_rel_path")?.as_str()?.trim().to_string();
    let cloud_key_hint = payload.get("cloud_key_hint")?.as_str()?.trim().to_string();
    let mime_type = payload
        .get("mime_type")
        .and_then(|v| v.as_str())
        .unwrap_or("application/octet-stream")
        .to_string();
    if id.is_empty() || local_rel_path.is_empty() || cloud_key_hint.is_empty() {
        return None;
    }
    Some((id, local_rel_path, cloud_key_hint, mime_type))
}

pub fn extract_image_filename(table_name: &str, payload: &Value) -> Option<String> {
    if table_name != "quotations" && table_name != "sales" {
        return None;
    }
    let rel = payload.get("image_path")?.as_str()?.trim();
    let filename = rel.strip_prefix("attachments/")?;
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
    {
        return None;
    }
    Some(filename.to_string())
}

// ---------- Canonical Snapshot Structs (match SQLite columns 1:1) ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WorkspaceSnap {
    id: String,
    name: String,
    business_display_name: Option<String>,
    tax_id: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    logo_blob_id: Option<String>,
    base_currency: String,
    electricity_kwh_cost_scaled: i64,
    default_waste_bps: i64,
    default_tax_rate_bps: i64,
    default_profit_margin_bps: i64,
    default_rounding_mode: String,
    default_rounding_step_scaled: i64,
    default_rounding_target: String,
    note_footer_text: Option<String>,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CategorySnap {
    id: String,
    workspace_id: String,
    parent_id: Option<String>,
    name: String,
    applies_to: String,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DocumentFileSnap {
    id: String,
    workspace_id: String,
    module_code: String,
    document_id: String,
    relative_folder: String,
    file_name: String,
    mime_type: String,
    size_bytes: i64,
    sha256_hash: String,
    local_rel_path: String,
    cloud_key_hint: String,
    transfer_status: String,
    notes: Option<String>,
    created_by_user_id: String,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ContactSnap {
    id: String,
    workspace_id: String,
    contact_type: String,
    icon: Option<String>,
    display_name: String,
    legal_name: Option<String>,
    tax_id: Option<String>,
    tax_regime: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    notes: Option<String>,
    is_active: i64,
    created_by_user_id: String,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CatalogItemSnap {
    id: String,
    workspace_id: String,
    category_id: Option<String>,
    supplier_contact_id: Option<String>,
    item_kind: String,
    icon: Option<String>,
    sku: Option<String>,
    barcode: Option<String>,
    name: String,
    description: Option<String>,
    purchase_unit_id: String,
    purchase_pack_qty_scaled: i64,
    purchase_cost_scaled: i64,
    default_usage_unit_id: String,
    pricing_mode: String,
    default_profit_margin_bps: i64,
    tax_rate_bps: i64,
    sale_price_without_tax_scaled: i64,
    sale_price_with_tax_scaled: i64,
    source_quotation_id: Option<String>,
    track_inventory: i64,
    min_stock_scaled: i64,
    image_blob_id: Option<String>,
    is_active: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MachineSnap {
    id: String,
    workspace_id: String,
    icon: Option<String>,
    name: String,
    model: Option<String>,
    power_watts: i64,
    kwh_cost_override_scaled: Option<i64>,
    depreciation_per_hour_scaled: i64,
    maintenance_per_hour_scaled: i64,
    notes: Option<String>,
    is_active: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LaborRateSnap {
    id: String,
    workspace_id: String,
    rate_kind: String,
    icon: Option<String>,
    name: String,
    billing_mode: String,
    rate_cost_scaled: i64,
    default_price_scaled: i64,
    notes: Option<String>,
    is_active: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QProductLineSnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    catalog_item_id: Option<String>,
    description: String,
    qty_scaled: i64,
    unit_cost_snapshot: i64,
    tax_rate_bps: i64,
    unit_price_without_tax_scaled: i64,
    unit_price_with_tax_scaled: i64,
    discount_bps: i64,
    line_subtotal_without_tax_scaled: i64,
    line_tax_scaled: i64,
    line_total_with_tax_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QMaterialSnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    catalog_item_id: Option<String>,
    name_snapshot: String,
    usage_unit_id: String,
    qty_used_scaled: i64,
    waste_bps: i64,
    unit_cost_in_usage_unit_scaled: i64,
    line_cost_total_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QSupplySnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    catalog_item_id: Option<String>,
    name_snapshot: String,
    usage_unit_id: String,
    qty_used_scaled: i64,
    unit_cost_scaled: i64,
    line_cost_total_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QLaborLineSnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    rate_id: Option<String>,
    description: String,
    billing_mode: String,
    duration_minutes: i64,
    qty_scaled: i64,
    unit_rate_scaled: i64,
    line_total_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QMachineLineSnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    machine_id: Option<String>,
    machine_name_snapshot: String,
    usage_minutes: i64,
    power_watts_snapshot: i64,
    kwh_cost_snapshot_scaled: i64,
    energy_cost_scaled: i64,
    wear_cost_scaled: i64,
    line_cost_total_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QExternalServiceSnap {
    id: String,
    workspace_id: String,
    quotation_id: String,
    line_order: i64,
    rate_id: Option<String>,
    supplier_contact_id: Option<String>,
    description: String,
    qty_scaled: i64,
    unit_cost_scaled: i64,
    line_cost_total_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QuotationSnap {
    id: String,
    workspace_id: String,
    folio: String,
    quotation_type: String,
    icon: Option<String>,
    title: String,
    description: Option<String>,
    contact_id: Option<String>,
    category_id: Option<String>,
    is_template: i64,
    status: String,
    batch_qty_scaled: i64,
    batch_unit_label: String,
    products_subtotal_scaled: i64,
    materials_cost_scaled: i64,
    supplies_cost_scaled: i64,
    labor_cost_scaled: i64,
    machine_energy_cost_scaled: i64,
    machine_wear_cost_scaled: i64,
    external_services_cost_scaled: i64,
    direct_cost_total_scaled: i64,
    profit_margin_bps: i64,
    profit_amount_scaled: i64,
    subtotal_before_disc_scaled: i64,
    discount_total_scaled: i64,
    tax_rate_bps: i64,
    rounding_mode: String,
    rounding_step_scaled: i64,
    rounding_target: String,
    calculated_total_with_tax_scaled: i64,
    rounding_adjustment_scaled: i64,
    subtotal_without_tax_scaled: i64,
    tax_total_scaled: i64,
    total_with_tax_scaled: i64,
    unit_cost_scaled: i64,
    unit_price_without_tax_scaled: i64,
    unit_price_with_tax_scaled: i64,
    published_catalog_item_id: Option<String>,
    valid_until: Option<i64>,
    terms_and_notes: Option<String>,
    internal_notes: Option<String>,
    image_path: Option<String>,
    created_by_user_id: String,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
    #[serde(default)]
    product_lines: Vec<QProductLineSnap>,
    #[serde(default)]
    materials: Vec<QMaterialSnap>,
    #[serde(default)]
    supplies: Vec<QSupplySnap>,
    #[serde(default)]
    labor_lines: Vec<QLaborLineSnap>,
    #[serde(default)]
    machine_lines: Vec<QMachineLineSnap>,
    #[serde(default)]
    external_services: Vec<QExternalServiceSnap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SaleItemSnap {
    id: String,
    workspace_id: String,
    sale_id: String,
    line_order: i64,
    source_type: String,
    quotation_id: Option<String>,
    quotation_type_snapshot: Option<String>,
    catalog_item_id: Option<String>,
    description: String,
    qty_scaled: i64,
    unit_cost_snapshot_scaled: i64,
    tax_rate_bps: i64,
    unit_price_without_tax_scaled: i64,
    unit_price_with_tax_scaled: i64,
    discount_bps: i64,
    line_cost_total_scaled: i64,
    line_subtotal_without_tax_scaled: i64,
    line_tax_scaled: i64,
    line_total_with_tax_scaled: i64,
    line_profit_scaled: i64,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SalePaymentSnap {
    id: String,
    workspace_id: String,
    sale_id: String,
    payment_direction: String,
    payment_method: String,
    amount_scaled: i64,
    reference_number: Option<String>,
    paid_at: i64,
    notes: Option<String>,
    created_by_user_id: String,
    created_at: i64,
    hlc_timestamp: String,
    device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SaleSnap {
    id: String,
    workspace_id: String,
    sale_note_folio: String,
    icon: Option<String>,
    contact_id: Option<String>,
    customer_name_snapshot: Option<String>,
    sale_date: i64,
    status: String,
    total_cost_scaled: i64,
    subtotal_without_tax_scaled: i64,
    discount_total_scaled: i64,
    tax_total_scaled: i64,
    rounding_adjustment_scaled: i64,
    total_with_tax_scaled: i64,
    gross_profit_scaled: i64,
    paid_total_scaled: i64,
    invoicing_status: String,
    external_invoice_ref: Option<String>,
    notes_for_customer: Option<String>,
    internal_notes: Option<String>,
    image_path: Option<String>,
    created_by_user_id: String,
    created_at: i64,
    updated_at: i64,
    deleted_at: Option<i64>,
    hlc_timestamp: String,
    version: i64,
    device_id: String,
    #[serde(default)]
    items: Vec<SaleItemSnap>,
    #[serde(default)]
    payments: Vec<SalePaymentSnap>,
}

// ---------- Canonical Reader ----------

pub fn read_canonical_record(
    conn: &Connection,
    workspace_id: &str,
    table_name: &str,
    record_id: &str,
) -> Result<Option<Value>, SnapshotError> {
    match table_name {
        "workspaces" => {
            let snap: Option<WorkspaceSnap> = conn
                .query_row(
                    "SELECT id, name, business_display_name, tax_id, phone, address, logo_blob_id,
                            base_currency, electricity_kwh_cost_scaled, default_waste_bps,
                            default_tax_rate_bps, default_profit_margin_bps, default_rounding_mode,
                            default_rounding_step_scaled, default_rounding_target, note_footer_text,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM workspaces WHERE id = ?1",
                    params![workspace_id],
                    |r| {
                        Ok(WorkspaceSnap {
                            id: r.get(0)?,
                            name: r.get(1)?,
                            business_display_name: r.get(2)?,
                            tax_id: r.get(3)?,
                            phone: r.get(4)?,
                            address: r.get(5)?,
                            logo_blob_id: r.get(6)?,
                            base_currency: r.get(7)?,
                            electricity_kwh_cost_scaled: r.get(8)?,
                            default_waste_bps: r.get(9)?,
                            default_tax_rate_bps: r.get(10)?,
                            default_profit_margin_bps: r.get(11)?,
                            default_rounding_mode: r.get(12)?,
                            default_rounding_step_scaled: r.get(13)?,
                            default_rounding_target: r.get(14)?,
                            note_footer_text: r.get(15)?,
                            created_at: r.get(16)?,
                            updated_at: r.get(17)?,
                            deleted_at: r.get(18)?,
                            hlc_timestamp: r.get(19)?,
                            version: r.get(20)?,
                            device_id: r.get(21)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "categories" => {
            let snap: Option<CategorySnap> = conn
                .query_row(
                    "SELECT id, workspace_id, parent_id, name, applies_to,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM categories WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(CategorySnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            parent_id: r.get(2)?,
                            name: r.get(3)?,
                            applies_to: r.get(4)?,
                            created_at: r.get(5)?,
                            updated_at: r.get(6)?,
                            deleted_at: r.get(7)?,
                            hlc_timestamp: r.get(8)?,
                            version: r.get(9)?,
                            device_id: r.get(10)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "contacts" => {
            let snap: Option<ContactSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, contact_type, icon, display_name, legal_name, tax_id,
                            tax_regime, email, phone, address, notes, is_active, created_by_user_id,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM contacts WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(ContactSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            contact_type: r.get(2)?,
                            icon: r.get(3)?,
                            display_name: r.get(4)?,
                            legal_name: r.get(5)?,
                            tax_id: r.get(6)?,
                            tax_regime: r.get(7)?,
                            email: r.get(8)?,
                            phone: r.get(9)?,
                            address: r.get(10)?,
                            notes: r.get(11)?,
                            is_active: r.get(12)?,
                            created_by_user_id: r.get(13)?,
                            created_at: r.get(14)?,
                            updated_at: r.get(15)?,
                            deleted_at: r.get(16)?,
                            hlc_timestamp: r.get(17)?,
                            version: r.get(18)?,
                            device_id: r.get(19)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "catalog_items" => {
            let snap: Option<CatalogItemSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, category_id, supplier_contact_id, item_kind, icon,
                            sku, barcode, name, description, purchase_unit_id,
                            purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
                            pricing_mode, default_profit_margin_bps, tax_rate_bps,
                            sale_price_without_tax_scaled, sale_price_with_tax_scaled,
                            source_quotation_id, track_inventory, min_stock_scaled, image_blob_id,
                            is_active, created_at, updated_at, deleted_at, hlc_timestamp,
                            version, device_id
                     FROM catalog_items WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(CatalogItemSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            category_id: r.get(2)?,
                            supplier_contact_id: r.get(3)?,
                            item_kind: r.get(4)?,
                            icon: r.get(5)?,
                            sku: r.get(6)?,
                            barcode: r.get(7)?,
                            name: r.get(8)?,
                            description: r.get(9)?,
                            purchase_unit_id: r.get(10)?,
                            purchase_pack_qty_scaled: r.get(11)?,
                            purchase_cost_scaled: r.get(12)?,
                            default_usage_unit_id: r.get(13)?,
                            pricing_mode: r.get(14)?,
                            default_profit_margin_bps: r.get(15)?,
                            tax_rate_bps: r.get(16)?,
                            sale_price_without_tax_scaled: r.get(17)?,
                            sale_price_with_tax_scaled: r.get(18)?,
                            source_quotation_id: r.get(19)?,
                            track_inventory: r.get(20)?,
                            min_stock_scaled: r.get(21)?,
                            image_blob_id: r.get(22)?,
                            is_active: r.get(23)?,
                            created_at: r.get(24)?,
                            updated_at: r.get(25)?,
                            deleted_at: r.get(26)?,
                            hlc_timestamp: r.get(27)?,
                            version: r.get(28)?,
                            device_id: r.get(29)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "machines" => {
            let snap: Option<MachineSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, icon, name, model, power_watts,
                            kwh_cost_override_scaled, depreciation_per_hour_scaled,
                            maintenance_per_hour_scaled, notes, is_active, created_at,
                            updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM machines WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(MachineSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            icon: r.get(2)?,
                            name: r.get(3)?,
                            model: r.get(4)?,
                            power_watts: r.get(5)?,
                            kwh_cost_override_scaled: r.get(6)?,
                            depreciation_per_hour_scaled: r.get(7)?,
                            maintenance_per_hour_scaled: r.get(8)?,
                            notes: r.get(9)?,
                            is_active: r.get(10)?,
                            created_at: r.get(11)?,
                            updated_at: r.get(12)?,
                            deleted_at: r.get(13)?,
                            hlc_timestamp: r.get(14)?,
                            version: r.get(15)?,
                            device_id: r.get(16)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "labor_and_process_rates" => {
            let snap: Option<LaborRateSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, rate_kind, icon, name, billing_mode,
                            rate_cost_scaled, default_price_scaled, notes, is_active,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM labor_and_process_rates WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(LaborRateSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            rate_kind: r.get(2)?,
                            icon: r.get(3)?,
                            name: r.get(4)?,
                            billing_mode: r.get(5)?,
                            rate_cost_scaled: r.get(6)?,
                            default_price_scaled: r.get(7)?,
                            notes: r.get(8)?,
                            is_active: r.get(9)?,
                            created_at: r.get(10)?,
                            updated_at: r.get(11)?,
                            deleted_at: r.get(12)?,
                            hlc_timestamp: r.get(13)?,
                            version: r.get(14)?,
                            device_id: r.get(15)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "quotations" => {
            let Some(mut q) = conn
                .query_row(
                    "SELECT id, workspace_id, folio, quotation_type, icon, title, description,
                            contact_id, category_id, is_template, status, batch_qty_scaled,
                            batch_unit_label, products_subtotal_scaled, materials_cost_scaled,
                            supplies_cost_scaled, labor_cost_scaled, machine_energy_cost_scaled,
                            machine_wear_cost_scaled, external_services_cost_scaled,
                            direct_cost_total_scaled, profit_margin_bps, profit_amount_scaled,
                            subtotal_before_disc_scaled, discount_total_scaled, tax_rate_bps,
                            rounding_mode, rounding_step_scaled, rounding_target,
                            calculated_total_with_tax_scaled, rounding_adjustment_scaled,
                            subtotal_without_tax_scaled, tax_total_scaled, total_with_tax_scaled,
                            unit_cost_scaled, unit_price_without_tax_scaled,
                            unit_price_with_tax_scaled, published_catalog_item_id, valid_until,
                            terms_and_notes, internal_notes, image_path, created_by_user_id,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM quotations WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(QuotationSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            folio: r.get(2)?,
                            quotation_type: r.get(3)?,
                            icon: r.get(4)?,
                            title: r.get(5)?,
                            description: r.get(6)?,
                            contact_id: r.get(7)?,
                            category_id: r.get(8)?,
                            is_template: r.get(9)?,
                            status: r.get(10)?,
                            batch_qty_scaled: r.get(11)?,
                            batch_unit_label: r.get(12)?,
                            products_subtotal_scaled: r.get(13)?,
                            materials_cost_scaled: r.get(14)?,
                            supplies_cost_scaled: r.get(15)?,
                            labor_cost_scaled: r.get(16)?,
                            machine_energy_cost_scaled: r.get(17)?,
                            machine_wear_cost_scaled: r.get(18)?,
                            external_services_cost_scaled: r.get(19)?,
                            direct_cost_total_scaled: r.get(20)?,
                            profit_margin_bps: r.get(21)?,
                            profit_amount_scaled: r.get(22)?,
                            subtotal_before_disc_scaled: r.get(23)?,
                            discount_total_scaled: r.get(24)?,
                            tax_rate_bps: r.get(25)?,
                            rounding_mode: r.get(26)?,
                            rounding_step_scaled: r.get(27)?,
                            rounding_target: r.get(28)?,
                            calculated_total_with_tax_scaled: r.get(29)?,
                            rounding_adjustment_scaled: r.get(30)?,
                            subtotal_without_tax_scaled: r.get(31)?,
                            tax_total_scaled: r.get(32)?,
                            total_with_tax_scaled: r.get(33)?,
                            unit_cost_scaled: r.get(34)?,
                            unit_price_without_tax_scaled: r.get(35)?,
                            unit_price_with_tax_scaled: r.get(36)?,
                            published_catalog_item_id: r.get(37)?,
                            valid_until: r.get(38)?,
                            terms_and_notes: r.get(39)?,
                            internal_notes: r.get(40)?,
                            image_path: r.get(41)?,
                            created_by_user_id: r.get(42)?,
                            created_at: r.get(43)?,
                            updated_at: r.get(44)?,
                            deleted_at: r.get(45)?,
                            hlc_timestamp: r.get(46)?,
                            version: r.get(47)?,
                            device_id: r.get(48)?,
                            product_lines: vec![],
                            materials: vec![],
                            supplies: vec![],
                            labor_lines: vec![],
                            machine_lines: vec![],
                            external_services: vec![],
                        })
                    },
                )
                .optional()?
            else {
                return Ok(None);
            };

            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, catalog_item_id,
                            description, qty_scaled, unit_cost_snapshot, tax_rate_bps,
                            unit_price_without_tax_scaled, unit_price_with_tax_scaled,
                            discount_bps, line_subtotal_without_tax_scaled, line_tax_scaled,
                            line_total_with_tax_scaled, created_at, updated_at, deleted_at,
                            hlc_timestamp, version, device_id
                     FROM quotation_product_lines
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.product_lines = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QProductLineSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            catalog_item_id: r.get(4)?,
                            description: r.get(5)?,
                            qty_scaled: r.get(6)?,
                            unit_cost_snapshot: r.get(7)?,
                            tax_rate_bps: r.get(8)?,
                            unit_price_without_tax_scaled: r.get(9)?,
                            unit_price_with_tax_scaled: r.get(10)?,
                            discount_bps: r.get(11)?,
                            line_subtotal_without_tax_scaled: r.get(12)?,
                            line_tax_scaled: r.get(13)?,
                            line_total_with_tax_scaled: r.get(14)?,
                            created_at: r.get(15)?,
                            updated_at: r.get(16)?,
                            deleted_at: r.get(17)?,
                            hlc_timestamp: r.get(18)?,
                            version: r.get(19)?,
                            device_id: r.get(20)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, catalog_item_id,
                            name_snapshot, usage_unit_id, qty_used_scaled, waste_bps,
                            unit_cost_in_usage_unit_scaled, line_cost_total_scaled,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM quotation_materials
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.materials = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QMaterialSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            catalog_item_id: r.get(4)?,
                            name_snapshot: r.get(5)?,
                            usage_unit_id: r.get(6)?,
                            qty_used_scaled: r.get(7)?,
                            waste_bps: r.get(8)?,
                            unit_cost_in_usage_unit_scaled: r.get(9)?,
                            line_cost_total_scaled: r.get(10)?,
                            created_at: r.get(11)?,
                            updated_at: r.get(12)?,
                            deleted_at: r.get(13)?,
                            hlc_timestamp: r.get(14)?,
                            version: r.get(15)?,
                            device_id: r.get(16)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, catalog_item_id,
                            name_snapshot, usage_unit_id, qty_used_scaled, unit_cost_scaled,
                            line_cost_total_scaled, created_at, updated_at, deleted_at,
                            hlc_timestamp, version, device_id
                     FROM quotation_supplies
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.supplies = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QSupplySnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            catalog_item_id: r.get(4)?,
                            name_snapshot: r.get(5)?,
                            usage_unit_id: r.get(6)?,
                            qty_used_scaled: r.get(7)?,
                            unit_cost_scaled: r.get(8)?,
                            line_cost_total_scaled: r.get(9)?,
                            created_at: r.get(10)?,
                            updated_at: r.get(11)?,
                            deleted_at: r.get(12)?,
                            hlc_timestamp: r.get(13)?,
                            version: r.get(14)?,
                            device_id: r.get(15)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, rate_id, description,
                            billing_mode, duration_minutes, qty_scaled, unit_rate_scaled,
                            line_total_scaled, created_at, updated_at, deleted_at,
                            hlc_timestamp, version, device_id
                     FROM quotation_labor_lines
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.labor_lines = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QLaborLineSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            rate_id: r.get(4)?,
                            description: r.get(5)?,
                            billing_mode: r.get(6)?,
                            duration_minutes: r.get(7)?,
                            qty_scaled: r.get(8)?,
                            unit_rate_scaled: r.get(9)?,
                            line_total_scaled: r.get(10)?,
                            created_at: r.get(11)?,
                            updated_at: r.get(12)?,
                            deleted_at: r.get(13)?,
                            hlc_timestamp: r.get(14)?,
                            version: r.get(15)?,
                            device_id: r.get(16)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, machine_id,
                            machine_name_snapshot, usage_minutes, power_watts_snapshot,
                            kwh_cost_snapshot_scaled, energy_cost_scaled, wear_cost_scaled,
                            line_cost_total_scaled, created_at, updated_at, deleted_at,
                            hlc_timestamp, version, device_id
                     FROM quotation_machine_lines
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.machine_lines = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QMachineLineSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            machine_id: r.get(4)?,
                            machine_name_snapshot: r.get(5)?,
                            usage_minutes: r.get(6)?,
                            power_watts_snapshot: r.get(7)?,
                            kwh_cost_snapshot_scaled: r.get(8)?,
                            energy_cost_scaled: r.get(9)?,
                            wear_cost_scaled: r.get(10)?,
                            line_cost_total_scaled: r.get(11)?,
                            created_at: r.get(12)?,
                            updated_at: r.get(13)?,
                            deleted_at: r.get(14)?,
                            hlc_timestamp: r.get(15)?,
                            version: r.get(16)?,
                            device_id: r.get(17)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, quotation_id, line_order, rate_id,
                            supplier_contact_id, description, qty_scaled, unit_cost_scaled,
                            line_cost_total_scaled, created_at, updated_at, deleted_at,
                            hlc_timestamp, version, device_id
                     FROM quotation_external_services
                     WHERE quotation_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                q.external_services = stmt
                    .query_map(params![record_id], |r| {
                        Ok(QExternalServiceSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            quotation_id: r.get(2)?,
                            line_order: r.get(3)?,
                            rate_id: r.get(4)?,
                            supplier_contact_id: r.get(5)?,
                            description: r.get(6)?,
                            qty_scaled: r.get(7)?,
                            unit_cost_scaled: r.get(8)?,
                            line_cost_total_scaled: r.get(9)?,
                            created_at: r.get(10)?,
                            updated_at: r.get(11)?,
                            deleted_at: r.get(12)?,
                            hlc_timestamp: r.get(13)?,
                            version: r.get(14)?,
                            device_id: r.get(15)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            Ok(Some(serde_json::to_value(q)?))
        }
        "sales" => {
            let Some(mut s) = conn
                .query_row(
                    "SELECT id, workspace_id, sale_note_folio, icon, contact_id,
                            customer_name_snapshot, sale_date, status, total_cost_scaled,
                            subtotal_without_tax_scaled, discount_total_scaled, tax_total_scaled,
                            rounding_adjustment_scaled, total_with_tax_scaled, gross_profit_scaled,
                            paid_total_scaled, invoicing_status, external_invoice_ref,
                            notes_for_customer, internal_notes, image_path, created_by_user_id,
                            created_at, updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM sales WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(SaleSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            sale_note_folio: r.get(2)?,
                            icon: r.get(3)?,
                            contact_id: r.get(4)?,
                            customer_name_snapshot: r.get(5)?,
                            sale_date: r.get(6)?,
                            status: r.get(7)?,
                            total_cost_scaled: r.get(8)?,
                            subtotal_without_tax_scaled: r.get(9)?,
                            discount_total_scaled: r.get(10)?,
                            tax_total_scaled: r.get(11)?,
                            rounding_adjustment_scaled: r.get(12)?,
                            total_with_tax_scaled: r.get(13)?,
                            gross_profit_scaled: r.get(14)?,
                            paid_total_scaled: r.get(15)?,
                            invoicing_status: r.get(16)?,
                            external_invoice_ref: r.get(17)?,
                            notes_for_customer: r.get(18)?,
                            internal_notes: r.get(19)?,
                            image_path: r.get(20)?,
                            created_by_user_id: r.get(21)?,
                            created_at: r.get(22)?,
                            updated_at: r.get(23)?,
                            deleted_at: r.get(24)?,
                            hlc_timestamp: r.get(25)?,
                            version: r.get(26)?,
                            device_id: r.get(27)?,
                            items: vec![],
                            payments: vec![],
                        })
                    },
                )
                .optional()?
            else {
                return Ok(None);
            };

            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, sale_id, line_order, source_type, quotation_id,
                            quotation_type_snapshot, catalog_item_id, description, qty_scaled,
                            unit_cost_snapshot_scaled, tax_rate_bps,
                            unit_price_without_tax_scaled, unit_price_with_tax_scaled,
                            discount_bps, line_cost_total_scaled,
                            line_subtotal_without_tax_scaled, line_tax_scaled,
                            line_total_with_tax_scaled, line_profit_scaled, created_at,
                            updated_at, deleted_at, hlc_timestamp, version, device_id
                     FROM sale_items WHERE sale_id = ?1 AND deleted_at IS NULL ORDER BY line_order ASC",
                )?;
                s.items = stmt
                    .query_map(params![record_id], |r| {
                        Ok(SaleItemSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            sale_id: r.get(2)?,
                            line_order: r.get(3)?,
                            source_type: r.get(4)?,
                            quotation_id: r.get(5)?,
                            quotation_type_snapshot: r.get(6)?,
                            catalog_item_id: r.get(7)?,
                            description: r.get(8)?,
                            qty_scaled: r.get(9)?,
                            unit_cost_snapshot_scaled: r.get(10)?,
                            tax_rate_bps: r.get(11)?,
                            unit_price_without_tax_scaled: r.get(12)?,
                            unit_price_with_tax_scaled: r.get(13)?,
                            discount_bps: r.get(14)?,
                            line_cost_total_scaled: r.get(15)?,
                            line_subtotal_without_tax_scaled: r.get(16)?,
                            line_tax_scaled: r.get(17)?,
                            line_total_with_tax_scaled: r.get(18)?,
                            line_profit_scaled: r.get(19)?,
                            created_at: r.get(20)?,
                            updated_at: r.get(21)?,
                            deleted_at: r.get(22)?,
                            hlc_timestamp: r.get(23)?,
                            version: r.get(24)?,
                            device_id: r.get(25)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, sale_id, payment_direction, payment_method,
                            amount_scaled, reference_number, paid_at, notes,
                            created_by_user_id, created_at, hlc_timestamp, device_id
                     FROM sale_payments WHERE sale_id = ?1 ORDER BY paid_at ASC",
                )?;
                s.payments = stmt
                    .query_map(params![record_id], |r| {
                        Ok(SalePaymentSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            sale_id: r.get(2)?,
                            payment_direction: r.get(3)?,
                            payment_method: r.get(4)?,
                            amount_scaled: r.get(5)?,
                            reference_number: r.get(6)?,
                            paid_at: r.get(7)?,
                            notes: r.get(8)?,
                            created_by_user_id: r.get(9)?,
                            created_at: r.get(10)?,
                            hlc_timestamp: r.get(11)?,
                            device_id: r.get(12)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            Ok(Some(serde_json::to_value(s)?))
        }
        "sale_payments" => {
            let snap: Option<SalePaymentSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, sale_id, payment_direction, payment_method,
                            amount_scaled, reference_number, paid_at, notes,
                            created_by_user_id, created_at, hlc_timestamp, device_id
                     FROM sale_payments WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(SalePaymentSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            sale_id: r.get(2)?,
                            payment_direction: r.get(3)?,
                            payment_method: r.get(4)?,
                            amount_scaled: r.get(5)?,
                            reference_number: r.get(6)?,
                            paid_at: r.get(7)?,
                            notes: r.get(8)?,
                            created_by_user_id: r.get(9)?,
                            created_at: r.get(10)?,
                            hlc_timestamp: r.get(11)?,
                            device_id: r.get(12)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        "document_files" => {
            let snap: Option<DocumentFileSnap> = conn
                .query_row(
                    "SELECT id, workspace_id, module_code, document_id, relative_folder, file_name,
                            mime_type, size_bytes, sha256_hash, local_rel_path, cloud_key_hint,
                            transfer_status, notes, created_by_user_id, created_at, updated_at,
                            deleted_at, hlc_timestamp, version, device_id
                     FROM document_files WHERE workspace_id = ?1 AND id = ?2",
                    params![workspace_id, record_id],
                    |r| {
                        Ok(DocumentFileSnap {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            module_code: r.get(2)?,
                            document_id: r.get(3)?,
                            relative_folder: r.get(4)?,
                            file_name: r.get(5)?,
                            mime_type: r.get(6)?,
                            size_bytes: r.get(7)?,
                            sha256_hash: r.get(8)?,
                            local_rel_path: r.get(9)?,
                            cloud_key_hint: r.get(10)?,
                            transfer_status: r.get(11)?,
                            notes: r.get(12)?,
                            created_by_user_id: r.get(13)?,
                            created_at: r.get(14)?,
                            updated_at: r.get(15)?,
                            deleted_at: r.get(16)?,
                            hlc_timestamp: r.get(17)?,
                            version: r.get(18)?,
                            device_id: r.get(19)?,
                        })
                    },
                )
                .optional()?;
            Ok(snap.map(serde_json::to_value).transpose()?)
        }
        other => Err(SnapshotError::UnsupportedTable(other.to_string())),
    }
}

// ---------- Enqueue Full Workspace for Initial Cloud Upload ----------

pub fn enqueue_full_workspace(tx: &Transaction<'_>, ctx: &Ctx) -> Result<usize, SnapshotError> {
    let tables = [
        "workspaces",
        "categories",
        "contacts",
        "catalog_items",
        "machines",
        "labor_and_process_rates",
        "quotations",
        "sales",
        "document_files",
    ];
    let mut count = 0usize;

    for table in tables {
        let mut stmt = tx.prepare(&format!(
            "SELECT id, version FROM {table} WHERE {} ORDER BY created_at ASC",
            if table == "workspaces" {
                "id = ?1"
            } else {
                "workspace_id = ?1"
            }
        ))?;
        let ids: Vec<(String, i64)> = stmt
            .query_map(params![ctx.workspace_id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);

        for (id, version) in ids {
            let pending_exists: i64 = tx.query_row(
                "SELECT COUNT(*) FROM sync_outbox
                 WHERE workspace_id = ?1 AND table_name = ?2 AND record_id = ?3 AND status = 'pending'",
                params![ctx.workspace_id, table, id],
                |r| r.get(0),
            )?;
            if pending_exists > 0 {
                continue;
            }
            if let Some(snap) = read_canonical_record(tx, &ctx.workspace_id, table, &id)? {
                record_outbox(tx, ctx, table, &id, "UPDATE", &snap, version)?;
                count += 1;
            }
        }
    }

    Ok(count)
}

// ---------- Remote Event Applier ----------

fn resolve_user_id(tx: &Transaction<'_>, ctx: &Ctx, candidate: &str) -> Result<String, rusqlite::Error> {
    let exists: Option<String> = tx
        .query_row(
            "SELECT id FROM users WHERE workspace_id = ?1 AND id = ?2",
            params![ctx.workspace_id, candidate],
            |r| r.get(0),
        )
        .optional()?;
    Ok(exists.unwrap_or_else(|| ctx.user_id.clone()))
}

fn opt_existing_fk(
    tx: &Transaction<'_>,
    table: &str,
    candidate: &Option<String>,
) -> Result<Option<String>, rusqlite::Error> {
    let Some(id) = candidate.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let valid_table = matches!(
        table,
        "categories"
            | "contacts"
            | "catalog_items"
            | "machines"
            | "labor_and_process_rates"
            | "quotations"
            | "sales"
            | "sync_blobs"
    );
    if !valid_table {
        return Ok(None);
    }
    let exists: Option<i64> = tx
        .query_row(&format!("SELECT 1 FROM {table} WHERE id = ?1"), params![id], |r| r.get(0))
        .optional()?;
    Ok(if exists.is_some() {
        Some(id.to_string())
    } else {
        None
    })
}

fn resolve_unit_id(tx: &Transaction<'_>, candidate: &str) -> Result<String, rusqlite::Error> {
    let trimmed = candidate.trim();
    if !trimmed.is_empty() {
        let exists: Option<String> = tx
            .query_row(
                "SELECT id FROM units_of_measure WHERE id = ?1",
                params![trimmed],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(id) = exists {
            return Ok(id);
        }
    }
    Ok("unit".to_string())
}

fn check_local_state(
    tx: &Transaction<'_>,
    workspace_id: &str,
    table_name: &str,
    record_id: &str,
) -> Result<Option<(String, String)>, rusqlite::Error> {
    let sql = if table_name == "workspaces" {
        "SELECT sync_status, hlc_timestamp FROM workspaces WHERE id = ?1".to_string()
    } else {
        format!("SELECT sync_status, hlc_timestamp FROM {table_name} WHERE workspace_id = ?1 AND id = ?2")
    };
    if table_name == "workspaces" {
        tx.query_row(&sql, params![workspace_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
    } else {
        tx.query_row(&sql, params![workspace_id, record_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
    }
}

fn record_conflict(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    event: &PulledEventDto,
    local_hlc: String,
) -> Result<(), SnapshotError> {
    // Avoid duplicating an already open conflict on the same record & remote_hlc
    let existing: Option<String> = tx
        .query_row(
            "SELECT id FROM sync_conflicts
             WHERE workspace_id = ?1 AND table_name = ?2 AND record_id = ?3
               AND resolution_status = 'open'",
            params![ctx.workspace_id, event.table_name, event.record_id],
            |r| r.get(0),
        )
        .optional()?;

    let local_snap = read_canonical_record(tx, &ctx.workspace_id, &event.table_name, &event.record_id)?
        .unwrap_or_else(|| serde_json::json!({ "id": event.record_id }));
    let local_json = serde_json::to_string(&local_snap)?;
    let remote_json = serde_json::to_string(&event.payload)?;
    let reason = format!(
        "Edición concurrente desde '{}'",
        event.origin_device_name
    );

    if let Some(cid) = existing {
        tx.execute(
            "UPDATE sync_conflicts
             SET local_payload_json = ?1,
                 remote_payload_json = ?2,
                 local_hlc = ?3,
                 remote_hlc = ?4,
                 conflict_reason = ?5
             WHERE id = ?6",
            params![
                local_json,
                remote_json,
                local_hlc,
                event.hlc_timestamp,
                reason,
                cid,
            ],
        )?;
    } else {
        tx.execute(
            "INSERT INTO sync_conflicts (
                id, workspace_id, table_name, record_id,
                local_payload_json, remote_payload_json,
                local_hlc, remote_hlc, conflict_reason,
                resolution_status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'open', ?10)",
            params![
                new_id(),
                ctx.workspace_id,
                event.table_name,
                event.record_id,
                local_json,
                remote_json,
                local_hlc,
                event.hlc_timestamp,
                reason,
                now_ms(),
            ],
        )?;
    }
    Ok(())
}

pub fn apply_remote_event(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    event: &PulledEventDto,
    force_overwrite: bool,
) -> Result<ApplyOutcome, SnapshotError> {
    if !force_overwrite && event.origin_device_id == ctx.device_id {
        return Ok(ApplyOutcome::SkippedEcho);
    }

    Hlc::observe(&event.hlc_timestamp);

    let table = event.table_name.as_str();
    if !is_synced_entity_table(table) {
        return Err(SnapshotError::UnsupportedTable(event.table_name.clone()));
    }

    // Conflict / LWW guard
    if !force_overwrite {
        if let Some((local_sync_status, local_hlc)) =
            check_local_state(tx, &ctx.workspace_id, table, &event.record_id)?
        {
            if table == "sale_payments" {
                // Append-only payments never overwrite
                return Ok(ApplyOutcome::SkippedOlder);
            }
            if local_sync_status == "pending" && local_hlc != event.hlc_timestamp {
                // Workspace settings: apply LWW cleanly if no conflict UI needed? Actually recording conflict for user docs
                // (quotations, sales, contacts, catalog_items, machines, labor_and_process_rates) and LWW for workspaces.
                if table == "workspaces" {
                    if local_hlc >= event.hlc_timestamp {
                        return Ok(ApplyOutcome::SkippedOlder);
                    }
                } else {
                    record_conflict(tx, ctx, event, local_hlc)?;
                    return Ok(ApplyOutcome::ConflictRecorded);
                }
            } else if local_sync_status != "pending" && local_hlc >= event.hlc_timestamp {
                return Ok(ApplyOutcome::SkippedOlder);
            }
        }
    }

    // Soft delete handling
    if event.operation == "DELETE" {
        if table == "workspaces" || table == "sale_payments" {
            return Ok(ApplyOutcome::SkippedOlder);
        }
        let deleted_at = event
            .payload
            .get("deletedAt")
            .or_else(|| event.payload.get("deleted_at"))
            .and_then(|v| v.as_i64())
            .unwrap_or_else(now_ms);
        let sql = format!(
            "UPDATE {table}
             SET deleted_at = ?1,
                 updated_at = MAX(updated_at, ?1),
                 hlc_timestamp = ?2,
                 version = MAX(version, ?3),
                 device_id = ?4,
                 sync_status = 'synced'
             WHERE workspace_id = ?5 AND id = ?6"
        );
        tx.execute(
            &sql,
            params![
                deleted_at,
                event.hlc_timestamp,
                event.base_version,
                event.origin_device_id,
                ctx.workspace_id,
                event.record_id
            ],
        )?;
        return Ok(ApplyOutcome::Applied);
    }

    match table {
        "workspaces" => {
            let s: WorkspaceSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("workspaces".into(), e.to_string()))?;
            tx.execute(
                "UPDATE workspaces
                 SET name = ?1,
                     business_display_name = ?2,
                     tax_id = ?3,
                     phone = ?4,
                     address = ?5,
                     logo_blob_id = ?6,
                     base_currency = ?7,
                     electricity_kwh_cost_scaled = ?8,
                     default_waste_bps = ?9,
                     default_tax_rate_bps = ?10,
                     default_profit_margin_bps = ?11,
                     default_rounding_mode = ?12,
                     default_rounding_step_scaled = ?13,
                     default_rounding_target = ?14,
                     note_footer_text = ?15,
                     updated_at = ?16,
                     hlc_timestamp = ?17,
                     version = ?18,
                     device_id = ?19,
                     sync_status = 'synced'
                 WHERE id = ?20",
                params![
                    s.name,
                    s.business_display_name,
                    s.tax_id,
                    s.phone,
                    s.address,
                    s.logo_blob_id,
                    s.base_currency,
                    s.electricity_kwh_cost_scaled,
                    s.default_waste_bps,
                    s.default_tax_rate_bps,
                    s.default_profit_margin_bps,
                    s.default_rounding_mode,
                    s.default_rounding_step_scaled,
                    s.default_rounding_target,
                    s.note_footer_text,
                    s.updated_at,
                    event.hlc_timestamp,
                    s.version,
                    s.device_id,
                    ctx.workspace_id,
                ],
            )?;
        }
        "categories" => {
            let s: CategorySnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("categories".into(), e.to_string()))?;
            let parent_id = if s.parent_id.as_deref() == Some(s.id.as_str()) {
                None
            } else {
                opt_existing_fk(tx, "categories", &s.parent_id)?
            };
            tx.execute(
                "INSERT INTO categories (
                    id, workspace_id, parent_id, name, applies_to,
                    created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'synced')
                 ON CONFLICT(id) DO UPDATE SET
                    parent_id = excluded.parent_id,
                    name = excluded.name,
                    applies_to = excluded.applies_to,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    parent_id,
                    s.name,
                    s.applies_to,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;
        }
        "contacts" => {
            let s: ContactSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("contacts".into(), e.to_string()))?;
            let user_id = resolve_user_id(tx, ctx, &s.created_by_user_id)?;
            tx.execute(
                "INSERT INTO contacts (
                    id, workspace_id, contact_type, icon, display_name, legal_name, tax_id,
                    tax_regime, email, phone, address, notes, is_active, created_by_user_id,
                    created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, 'synced')
                 ON CONFLICT(id) DO UPDATE SET
                    contact_type = excluded.contact_type,
                    icon = excluded.icon,
                    display_name = excluded.display_name,
                    legal_name = excluded.legal_name,
                    tax_id = excluded.tax_id,
                    tax_regime = excluded.tax_regime,
                    email = excluded.email,
                    phone = excluded.phone,
                    address = excluded.address,
                    notes = excluded.notes,
                    is_active = excluded.is_active,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    s.contact_type,
                    s.icon,
                    s.display_name,
                    s.legal_name,
                    s.tax_id,
                    s.tax_regime,
                    s.email,
                    s.phone,
                    s.address,
                    s.notes,
                    s.is_active,
                    user_id,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;
        }
        "catalog_items" => {
            let s: CatalogItemSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("catalog_items".into(), e.to_string()))?;
            let category_id = opt_existing_fk(tx, "categories", &s.category_id)?;
            let supplier_contact_id = opt_existing_fk(tx, "contacts", &s.supplier_contact_id)?;
            let image_blob_id = opt_existing_fk(tx, "sync_blobs", &s.image_blob_id)?;
            let purchase_unit_id = resolve_unit_id(tx, &s.purchase_unit_id)?;
            let default_usage_unit_id = resolve_unit_id(tx, &s.default_usage_unit_id)?;
            tx.execute(
                "INSERT INTO catalog_items (
                    id, workspace_id, category_id, supplier_contact_id, item_kind, icon, sku,
                    barcode, name, description, purchase_unit_id, purchase_pack_qty_scaled,
                    purchase_cost_scaled, default_usage_unit_id, pricing_mode,
                    default_profit_margin_bps, tax_rate_bps, sale_price_without_tax_scaled,
                    sale_price_with_tax_scaled, source_quotation_id, track_inventory,
                    min_stock_scaled, image_blob_id, is_active, created_at, updated_at,
                    deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, 'synced')
                 ON CONFLICT(id) DO UPDATE SET
                    category_id = excluded.category_id,
                    supplier_contact_id = excluded.supplier_contact_id,
                    item_kind = excluded.item_kind,
                    icon = excluded.icon,
                    sku = excluded.sku,
                    barcode = excluded.barcode,
                    name = excluded.name,
                    description = excluded.description,
                    purchase_unit_id = excluded.purchase_unit_id,
                    purchase_pack_qty_scaled = excluded.purchase_pack_qty_scaled,
                    purchase_cost_scaled = excluded.purchase_cost_scaled,
                    default_usage_unit_id = excluded.default_usage_unit_id,
                    pricing_mode = excluded.pricing_mode,
                    default_profit_margin_bps = excluded.default_profit_margin_bps,
                    tax_rate_bps = excluded.tax_rate_bps,
                    sale_price_without_tax_scaled = excluded.sale_price_without_tax_scaled,
                    sale_price_with_tax_scaled = excluded.sale_price_with_tax_scaled,
                    source_quotation_id = excluded.source_quotation_id,
                    track_inventory = excluded.track_inventory,
                    min_stock_scaled = excluded.min_stock_scaled,
                    image_blob_id = excluded.image_blob_id,
                    is_active = excluded.is_active,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    category_id,
                    supplier_contact_id,
                    s.item_kind,
                    s.icon,
                    s.sku,
                    s.barcode,
                    s.name,
                    s.description,
                    purchase_unit_id,
                    s.purchase_pack_qty_scaled,
                    s.purchase_cost_scaled,
                    default_usage_unit_id,
                    s.pricing_mode,
                    s.default_profit_margin_bps,
                    s.tax_rate_bps,
                    s.sale_price_without_tax_scaled,
                    s.sale_price_with_tax_scaled,
                    s.source_quotation_id,
                    s.track_inventory,
                    s.min_stock_scaled,
                    image_blob_id,
                    s.is_active,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;
        }
        "machines" => {
            let s: MachineSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("machines".into(), e.to_string()))?;
            tx.execute(
                "INSERT INTO machines (
                    id, workspace_id, icon, name, model, power_watts, kwh_cost_override_scaled,
                    depreciation_per_hour_scaled, maintenance_per_hour_scaled, notes, is_active,
                    created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 'synced')
                 ON CONFLICT(id) DO UPDATE SET
                    icon = excluded.icon,
                    name = excluded.name,
                    model = excluded.model,
                    power_watts = excluded.power_watts,
                    kwh_cost_override_scaled = excluded.kwh_cost_override_scaled,
                    depreciation_per_hour_scaled = excluded.depreciation_per_hour_scaled,
                    maintenance_per_hour_scaled = excluded.maintenance_per_hour_scaled,
                    notes = excluded.notes,
                    is_active = excluded.is_active,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    s.icon,
                    s.name,
                    s.model,
                    s.power_watts,
                    s.kwh_cost_override_scaled,
                    s.depreciation_per_hour_scaled,
                    s.maintenance_per_hour_scaled,
                    s.notes,
                    s.is_active,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;
        }
        "labor_and_process_rates" => {
            let s: LaborRateSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("labor_and_process_rates".into(), e.to_string()))?;
            tx.execute(
                "INSERT INTO labor_and_process_rates (
                    id, workspace_id, rate_kind, icon, name, billing_mode, rate_cost_scaled,
                    default_price_scaled, notes, is_active, created_at, updated_at, deleted_at,
                    hlc_timestamp, version, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 'synced')
                 ON CONFLICT(id) DO UPDATE SET
                    rate_kind = excluded.rate_kind,
                    icon = excluded.icon,
                    name = excluded.name,
                    billing_mode = excluded.billing_mode,
                    rate_cost_scaled = excluded.rate_cost_scaled,
                    default_price_scaled = excluded.default_price_scaled,
                    notes = excluded.notes,
                    is_active = excluded.is_active,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    s.rate_kind,
                    s.icon,
                    s.name,
                    s.billing_mode,
                    s.rate_cost_scaled,
                    s.default_price_scaled,
                    s.notes,
                    s.is_active,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;
        }
        "quotations" => {
            let s: QuotationSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("quotations".into(), e.to_string()))?;
            let user_id = resolve_user_id(tx, ctx, &s.created_by_user_id)?;
            let contact_id = opt_existing_fk(tx, "contacts", &s.contact_id)?;
            let category_id = opt_existing_fk(tx, "categories", &s.category_id)?;
            let published_catalog_item_id =
                opt_existing_fk(tx, "catalog_items", &s.published_catalog_item_id)?;
            tx.execute(
                "INSERT INTO quotations (
                    id, workspace_id, folio, quotation_type, icon, title, description,
                    contact_id, category_id, is_template, status, batch_qty_scaled,
                    batch_unit_label, products_subtotal_scaled, materials_cost_scaled,
                    supplies_cost_scaled, labor_cost_scaled, machine_energy_cost_scaled,
                    machine_wear_cost_scaled, external_services_cost_scaled,
                    direct_cost_total_scaled, profit_margin_bps, profit_amount_scaled,
                    subtotal_before_disc_scaled, discount_total_scaled, tax_rate_bps,
                    rounding_mode, rounding_step_scaled, rounding_target,
                    calculated_total_with_tax_scaled, rounding_adjustment_scaled,
                    subtotal_without_tax_scaled, tax_total_scaled, total_with_tax_scaled,
                    unit_cost_scaled, unit_price_without_tax_scaled,
                    unit_price_with_tax_scaled, published_catalog_item_id, valid_until,
                    terms_and_notes, internal_notes, image_path, created_by_user_id,
                    created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29,
                    ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39, ?40, ?41, ?42, ?43,
                    ?44, ?45, ?46, ?47, ?48, ?49, 'synced'
                 )
                 ON CONFLICT(id) DO UPDATE SET
                    folio = excluded.folio,
                    quotation_type = excluded.quotation_type,
                    icon = excluded.icon,
                    title = excluded.title,
                    description = excluded.description,
                    contact_id = excluded.contact_id,
                    category_id = excluded.category_id,
                    is_template = excluded.is_template,
                    status = excluded.status,
                    batch_qty_scaled = excluded.batch_qty_scaled,
                    batch_unit_label = excluded.batch_unit_label,
                    products_subtotal_scaled = excluded.products_subtotal_scaled,
                    materials_cost_scaled = excluded.materials_cost_scaled,
                    supplies_cost_scaled = excluded.supplies_cost_scaled,
                    labor_cost_scaled = excluded.labor_cost_scaled,
                    machine_energy_cost_scaled = excluded.machine_energy_cost_scaled,
                    machine_wear_cost_scaled = excluded.machine_wear_cost_scaled,
                    external_services_cost_scaled = excluded.external_services_cost_scaled,
                    direct_cost_total_scaled = excluded.direct_cost_total_scaled,
                    profit_margin_bps = excluded.profit_margin_bps,
                    profit_amount_scaled = excluded.profit_amount_scaled,
                    subtotal_before_disc_scaled = excluded.subtotal_before_disc_scaled,
                    discount_total_scaled = excluded.discount_total_scaled,
                    tax_rate_bps = excluded.tax_rate_bps,
                    rounding_mode = excluded.rounding_mode,
                    rounding_step_scaled = excluded.rounding_step_scaled,
                    rounding_target = excluded.rounding_target,
                    calculated_total_with_tax_scaled = excluded.calculated_total_with_tax_scaled,
                    rounding_adjustment_scaled = excluded.rounding_adjustment_scaled,
                    subtotal_without_tax_scaled = excluded.subtotal_without_tax_scaled,
                    tax_total_scaled = excluded.tax_total_scaled,
                    total_with_tax_scaled = excluded.total_with_tax_scaled,
                    unit_cost_scaled = excluded.unit_cost_scaled,
                    unit_price_without_tax_scaled = excluded.unit_price_without_tax_scaled,
                    unit_price_with_tax_scaled = excluded.unit_price_with_tax_scaled,
                    published_catalog_item_id = excluded.published_catalog_item_id,
                    valid_until = excluded.valid_until,
                    terms_and_notes = excluded.terms_and_notes,
                    internal_notes = excluded.internal_notes,
                    image_path = excluded.image_path,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    s.folio,
                    s.quotation_type,
                    s.icon,
                    s.title,
                    s.description,
                    contact_id,
                    category_id,
                    s.is_template,
                    s.status,
                    s.batch_qty_scaled,
                    s.batch_unit_label,
                    s.products_subtotal_scaled,
                    s.materials_cost_scaled,
                    s.supplies_cost_scaled,
                    s.labor_cost_scaled,
                    s.machine_energy_cost_scaled,
                    s.machine_wear_cost_scaled,
                    s.external_services_cost_scaled,
                    s.direct_cost_total_scaled,
                    s.profit_margin_bps,
                    s.profit_amount_scaled,
                    s.subtotal_before_disc_scaled,
                    s.discount_total_scaled,
                    s.tax_rate_bps,
                    s.rounding_mode,
                    s.rounding_step_scaled,
                    s.rounding_target,
                    s.calculated_total_with_tax_scaled,
                    s.rounding_adjustment_scaled,
                    s.subtotal_without_tax_scaled,
                    s.tax_total_scaled,
                    s.total_with_tax_scaled,
                    s.unit_cost_scaled,
                    s.unit_price_without_tax_scaled,
                    s.unit_price_with_tax_scaled,
                    published_catalog_item_id,
                    s.valid_until,
                    s.terms_and_notes,
                    s.internal_notes,
                    s.image_path,
                    user_id,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;

            // Child 1: product lines
            apply_child_soft_prune(
                tx,
                "quotation_product_lines",
                "quotation_id",
                &s.id,
                &s.product_lines.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for l in &s.product_lines {
                let catalog_item_id = opt_existing_fk(tx, "catalog_items", &l.catalog_item_id)?;
                tx.execute(
                    "INSERT INTO quotation_product_lines (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        description, qty_scaled, unit_cost_snapshot, tax_rate_bps,
                        unit_price_without_tax_scaled, unit_price_with_tax_scaled,
                        discount_bps, line_subtotal_without_tax_scaled, line_tax_scaled,
                        line_total_with_tax_scaled, created_at, updated_at, deleted_at,
                        hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        catalog_item_id = excluded.catalog_item_id,
                        description = excluded.description,
                        qty_scaled = excluded.qty_scaled,
                        unit_cost_snapshot = excluded.unit_cost_snapshot,
                        tax_rate_bps = excluded.tax_rate_bps,
                        unit_price_without_tax_scaled = excluded.unit_price_without_tax_scaled,
                        unit_price_with_tax_scaled = excluded.unit_price_with_tax_scaled,
                        discount_bps = excluded.discount_bps,
                        line_subtotal_without_tax_scaled = excluded.line_subtotal_without_tax_scaled,
                        line_tax_scaled = excluded.line_tax_scaled,
                        line_total_with_tax_scaled = excluded.line_total_with_tax_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        l.id,
                        ctx.workspace_id,
                        s.id,
                        l.line_order,
                        catalog_item_id,
                        l.description,
                        l.qty_scaled,
                        l.unit_cost_snapshot,
                        l.tax_rate_bps,
                        l.unit_price_without_tax_scaled,
                        l.unit_price_with_tax_scaled,
                        l.discount_bps,
                        l.line_subtotal_without_tax_scaled,
                        l.line_tax_scaled,
                        l.line_total_with_tax_scaled,
                        l.created_at,
                        l.updated_at,
                        l.deleted_at,
                        l.hlc_timestamp,
                        l.version,
                        l.device_id,
                    ],
                )?;
            }

            // Child 2: materials
            apply_child_soft_prune(
                tx,
                "quotation_materials",
                "quotation_id",
                &s.id,
                &s.materials.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for m in &s.materials {
                let catalog_item_id = opt_existing_fk(tx, "catalog_items", &m.catalog_item_id)?;
                let usage_unit_id = resolve_unit_id(tx, &m.usage_unit_id)?;
                tx.execute(
                    "INSERT INTO quotation_materials (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        name_snapshot, usage_unit_id, qty_used_scaled, waste_bps,
                        unit_cost_in_usage_unit_scaled, line_cost_total_scaled,
                        created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        catalog_item_id = excluded.catalog_item_id,
                        name_snapshot = excluded.name_snapshot,
                        usage_unit_id = excluded.usage_unit_id,
                        qty_used_scaled = excluded.qty_used_scaled,
                        waste_bps = excluded.waste_bps,
                        unit_cost_in_usage_unit_scaled = excluded.unit_cost_in_usage_unit_scaled,
                        line_cost_total_scaled = excluded.line_cost_total_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        m.id,
                        ctx.workspace_id,
                        s.id,
                        m.line_order,
                        catalog_item_id,
                        m.name_snapshot,
                        usage_unit_id,
                        m.qty_used_scaled,
                        m.waste_bps,
                        m.unit_cost_in_usage_unit_scaled,
                        m.line_cost_total_scaled,
                        m.created_at,
                        m.updated_at,
                        m.deleted_at,
                        m.hlc_timestamp,
                        m.version,
                        m.device_id,
                    ],
                )?;
            }

            // Child 3: supplies
            apply_child_soft_prune(
                tx,
                "quotation_supplies",
                "quotation_id",
                &s.id,
                &s.supplies.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for sup in &s.supplies {
                let catalog_item_id = opt_existing_fk(tx, "catalog_items", &sup.catalog_item_id)?;
                let usage_unit_id = resolve_unit_id(tx, &sup.usage_unit_id)?;
                tx.execute(
                    "INSERT INTO quotation_supplies (
                        id, workspace_id, quotation_id, line_order, catalog_item_id,
                        name_snapshot, usage_unit_id, qty_used_scaled, unit_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, deleted_at,
                        hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        catalog_item_id = excluded.catalog_item_id,
                        name_snapshot = excluded.name_snapshot,
                        usage_unit_id = excluded.usage_unit_id,
                        qty_used_scaled = excluded.qty_used_scaled,
                        unit_cost_scaled = excluded.unit_cost_scaled,
                        line_cost_total_scaled = excluded.line_cost_total_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        sup.id,
                        ctx.workspace_id,
                        s.id,
                        sup.line_order,
                        catalog_item_id,
                        sup.name_snapshot,
                        usage_unit_id,
                        sup.qty_used_scaled,
                        sup.unit_cost_scaled,
                        sup.line_cost_total_scaled,
                        sup.created_at,
                        sup.updated_at,
                        sup.deleted_at,
                        sup.hlc_timestamp,
                        sup.version,
                        sup.device_id,
                    ],
                )?;
            }

            // Child 4: labor
            apply_child_soft_prune(
                tx,
                "quotation_labor_lines",
                "quotation_id",
                &s.id,
                &s.labor_lines.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for l in &s.labor_lines {
                let rate_id = opt_existing_fk(tx, "labor_and_process_rates", &l.rate_id)?;
                tx.execute(
                    "INSERT INTO quotation_labor_lines (
                        id, workspace_id, quotation_id, line_order, rate_id, description,
                        billing_mode, duration_minutes, qty_scaled, unit_rate_scaled,
                        line_total_scaled, created_at, updated_at, deleted_at,
                        hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        rate_id = excluded.rate_id,
                        description = excluded.description,
                        billing_mode = excluded.billing_mode,
                        duration_minutes = excluded.duration_minutes,
                        qty_scaled = excluded.qty_scaled,
                        unit_rate_scaled = excluded.unit_rate_scaled,
                        line_total_scaled = excluded.line_total_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        l.id,
                        ctx.workspace_id,
                        s.id,
                        l.line_order,
                        rate_id,
                        l.description,
                        l.billing_mode,
                        l.duration_minutes,
                        l.qty_scaled,
                        l.unit_rate_scaled,
                        l.line_total_scaled,
                        l.created_at,
                        l.updated_at,
                        l.deleted_at,
                        l.hlc_timestamp,
                        l.version,
                        l.device_id,
                    ],
                )?;
            }

            // Child 5: machine lines
            apply_child_soft_prune(
                tx,
                "quotation_machine_lines",
                "quotation_id",
                &s.id,
                &s.machine_lines.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for m in &s.machine_lines {
                let machine_id = opt_existing_fk(tx, "machines", &m.machine_id)?;
                tx.execute(
                    "INSERT INTO quotation_machine_lines (
                        id, workspace_id, quotation_id, line_order, machine_id,
                        machine_name_snapshot, usage_minutes, power_watts_snapshot,
                        kwh_cost_snapshot_scaled, energy_cost_scaled, wear_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, deleted_at,
                        hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        machine_id = excluded.machine_id,
                        machine_name_snapshot = excluded.machine_name_snapshot,
                        usage_minutes = excluded.usage_minutes,
                        power_watts_snapshot = excluded.power_watts_snapshot,
                        kwh_cost_snapshot_scaled = excluded.kwh_cost_snapshot_scaled,
                        energy_cost_scaled = excluded.energy_cost_scaled,
                        wear_cost_scaled = excluded.wear_cost_scaled,
                        line_cost_total_scaled = excluded.line_cost_total_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        m.id,
                        ctx.workspace_id,
                        s.id,
                        m.line_order,
                        machine_id,
                        m.machine_name_snapshot,
                        m.usage_minutes,
                        m.power_watts_snapshot,
                        m.kwh_cost_snapshot_scaled,
                        m.energy_cost_scaled,
                        m.wear_cost_scaled,
                        m.line_cost_total_scaled,
                        m.created_at,
                        m.updated_at,
                        m.deleted_at,
                        m.hlc_timestamp,
                        m.version,
                        m.device_id,
                    ],
                )?;
            }

            // Child 6: external services
            apply_child_soft_prune(
                tx,
                "quotation_external_services",
                "quotation_id",
                &s.id,
                &s.external_services.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for ext in &s.external_services {
                let rate_id = opt_existing_fk(tx, "labor_and_process_rates", &ext.rate_id)?;
                let supplier_contact_id = opt_existing_fk(tx, "contacts", &ext.supplier_contact_id)?;
                tx.execute(
                    "INSERT INTO quotation_external_services (
                        id, workspace_id, quotation_id, line_order, rate_id,
                        supplier_contact_id, description, qty_scaled, unit_cost_scaled,
                        line_cost_total_scaled, created_at, updated_at, deleted_at,
                        hlc_timestamp, version, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 'synced')
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        rate_id = excluded.rate_id,
                        supplier_contact_id = excluded.supplier_contact_id,
                        description = excluded.description,
                        qty_scaled = excluded.qty_scaled,
                        unit_cost_scaled = excluded.unit_cost_scaled,
                        line_cost_total_scaled = excluded.line_cost_total_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        ext.id,
                        ctx.workspace_id,
                        s.id,
                        ext.line_order,
                        rate_id,
                        supplier_contact_id,
                        ext.description,
                        ext.qty_scaled,
                        ext.unit_cost_scaled,
                        ext.line_cost_total_scaled,
                        ext.created_at,
                        ext.updated_at,
                        ext.deleted_at,
                        ext.hlc_timestamp,
                        ext.version,
                        ext.device_id,
                    ],
                )?;
            }
        }
        "sales" => {
            let s: SaleSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("sales".into(), e.to_string()))?;
            let user_id = resolve_user_id(tx, ctx, &s.created_by_user_id)?;
            let contact_id = opt_existing_fk(tx, "contacts", &s.contact_id)?;
            tx.execute(
                "INSERT INTO sales (
                    id, workspace_id, sale_note_folio, icon, contact_id,
                    customer_name_snapshot, sale_date, status, total_cost_scaled,
                    subtotal_without_tax_scaled, discount_total_scaled, tax_total_scaled,
                    rounding_adjustment_scaled, total_with_tax_scaled, gross_profit_scaled,
                    paid_total_scaled, invoicing_status, external_invoice_ref,
                    notes_for_customer, internal_notes, image_path, created_by_user_id,
                    created_at, updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14,
                    ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, 'synced'
                 )
                 ON CONFLICT(id) DO UPDATE SET
                    sale_note_folio = excluded.sale_note_folio,
                    icon = excluded.icon,
                    contact_id = excluded.contact_id,
                    customer_name_snapshot = excluded.customer_name_snapshot,
                    sale_date = excluded.sale_date,
                    status = excluded.status,
                    total_cost_scaled = excluded.total_cost_scaled,
                    subtotal_without_tax_scaled = excluded.subtotal_without_tax_scaled,
                    discount_total_scaled = excluded.discount_total_scaled,
                    tax_total_scaled = excluded.tax_total_scaled,
                    rounding_adjustment_scaled = excluded.rounding_adjustment_scaled,
                    total_with_tax_scaled = excluded.total_with_tax_scaled,
                    gross_profit_scaled = excluded.gross_profit_scaled,
                    paid_total_scaled = excluded.paid_total_scaled,
                    invoicing_status = excluded.invoicing_status,
                    external_invoice_ref = excluded.external_invoice_ref,
                    notes_for_customer = excluded.notes_for_customer,
                    internal_notes = excluded.internal_notes,
                    image_path = excluded.image_path,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    s.id,
                    ctx.workspace_id,
                    s.sale_note_folio,
                    s.icon,
                    contact_id,
                    s.customer_name_snapshot,
                    s.sale_date,
                    s.status,
                    s.total_cost_scaled,
                    s.subtotal_without_tax_scaled,
                    s.discount_total_scaled,
                    s.tax_total_scaled,
                    s.rounding_adjustment_scaled,
                    s.total_with_tax_scaled,
                    s.gross_profit_scaled,
                    s.paid_total_scaled,
                    s.invoicing_status,
                    s.external_invoice_ref,
                    s.notes_for_customer,
                    s.internal_notes,
                    s.image_path,
                    user_id,
                    s.created_at,
                    s.updated_at,
                    s.deleted_at,
                    s.hlc_timestamp,
                    s.version,
                    s.device_id,
                ],
            )?;

            apply_child_soft_prune(
                tx,
                "sale_items",
                "sale_id",
                &s.id,
                &s.items.iter().map(|x| x.id.clone()).collect(),
                s.updated_at,
                &s.hlc_timestamp,
                &s.device_id,
            )?;
            for it in &s.items {
                let quotation_id = opt_existing_fk(tx, "quotations", &it.quotation_id)?;
                let catalog_item_id = opt_existing_fk(tx, "catalog_items", &it.catalog_item_id)?;
                tx.execute(
                    "INSERT INTO sale_items (
                        id, workspace_id, sale_id, line_order, source_type, quotation_id,
                        quotation_type_snapshot, catalog_item_id, description, qty_scaled,
                        unit_cost_snapshot_scaled, tax_rate_bps,
                        unit_price_without_tax_scaled, unit_price_with_tax_scaled,
                        discount_bps, line_cost_total_scaled,
                        line_subtotal_without_tax_scaled, line_tax_scaled,
                        line_total_with_tax_scaled, line_profit_scaled, created_at,
                        updated_at, deleted_at, hlc_timestamp, version, device_id, sync_status
                     ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                        ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, 'synced'
                     )
                     ON CONFLICT(id) DO UPDATE SET
                        line_order = excluded.line_order,
                        source_type = excluded.source_type,
                        quotation_id = excluded.quotation_id,
                        quotation_type_snapshot = excluded.quotation_type_snapshot,
                        catalog_item_id = excluded.catalog_item_id,
                        description = excluded.description,
                        qty_scaled = excluded.qty_scaled,
                        unit_cost_snapshot_scaled = excluded.unit_cost_snapshot_scaled,
                        tax_rate_bps = excluded.tax_rate_bps,
                        unit_price_without_tax_scaled = excluded.unit_price_without_tax_scaled,
                        unit_price_with_tax_scaled = excluded.unit_price_with_tax_scaled,
                        discount_bps = excluded.discount_bps,
                        line_cost_total_scaled = excluded.line_cost_total_scaled,
                        line_subtotal_without_tax_scaled = excluded.line_subtotal_without_tax_scaled,
                        line_tax_scaled = excluded.line_tax_scaled,
                        line_total_with_tax_scaled = excluded.line_total_with_tax_scaled,
                        line_profit_scaled = excluded.line_profit_scaled,
                        updated_at = excluded.updated_at,
                        deleted_at = excluded.deleted_at,
                        hlc_timestamp = excluded.hlc_timestamp,
                        version = excluded.version,
                        device_id = excluded.device_id,
                        sync_status = 'synced'",
                    params![
                        it.id,
                        ctx.workspace_id,
                        s.id,
                        it.line_order,
                        it.source_type,
                        quotation_id,
                        it.quotation_type_snapshot,
                        catalog_item_id,
                        it.description,
                        it.qty_scaled,
                        it.unit_cost_snapshot_scaled,
                        it.tax_rate_bps,
                        it.unit_price_without_tax_scaled,
                        it.unit_price_with_tax_scaled,
                        it.discount_bps,
                        it.line_cost_total_scaled,
                        it.line_subtotal_without_tax_scaled,
                        it.line_tax_scaled,
                        it.line_total_with_tax_scaled,
                        it.line_profit_scaled,
                        it.created_at,
                        it.updated_at,
                        it.deleted_at,
                        it.hlc_timestamp,
                        it.version,
                        it.device_id,
                    ],
                )?;
            }

            // Append-only payments
            for p in &s.payments {
                let p_user = resolve_user_id(tx, ctx, &p.created_by_user_id)?;
                tx.execute(
                    "INSERT OR IGNORE INTO sale_payments (
                        id, workspace_id, sale_id, payment_direction, payment_method,
                        amount_scaled, reference_number, paid_at, notes,
                        created_by_user_id, created_at, hlc_timestamp, device_id, sync_status
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'synced')",
                    params![
                        p.id,
                        ctx.workspace_id,
                        s.id,
                        p.payment_direction,
                        p.payment_method,
                        p.amount_scaled,
                        p.reference_number,
                        p.paid_at,
                        p.notes,
                        p_user,
                        p.created_at,
                        p.hlc_timestamp,
                        p.device_id,
                    ],
                )?;
            }
            recompute_sale_paid_status(tx, &s.id, &s.hlc_timestamp)?;
        }
        "sale_payments" => {
            let p: SalePaymentSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("sale_payments".into(), e.to_string()))?;
            if opt_existing_fk(tx, "sales", &Some(p.sale_id.clone()))?.is_none() {
                return Ok(ApplyOutcome::SkippedOlder);
            }
            let p_user = resolve_user_id(tx, ctx, &p.created_by_user_id)?;
            tx.execute(
                "INSERT OR IGNORE INTO sale_payments (
                    id, workspace_id, sale_id, payment_direction, payment_method,
                    amount_scaled, reference_number, paid_at, notes,
                    created_by_user_id, created_at, hlc_timestamp, device_id, sync_status
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'synced')",
                params![
                    p.id,
                    ctx.workspace_id,
                    p.sale_id,
                    p.payment_direction,
                    p.payment_method,
                    p.amount_scaled,
                    p.reference_number,
                    p.paid_at,
                    p.notes,
                    p_user,
                    p.created_at,
                    p.hlc_timestamp,
                    p.device_id,
                ],
            )?;
            recompute_sale_paid_status(tx, &p.sale_id, &event.hlc_timestamp)?;
        }
        "document_files" => {
            let f: DocumentFileSnap = serde_json::from_value(event.payload.clone())
                .map_err(|e| SnapshotError::Malformed("document_files".into(), e.to_string()))?;
            let user_id = resolve_user_id(tx, ctx, &f.created_by_user_id)?;
            let eff_status = if f.deleted_at.is_some() {
                f.transfer_status.clone()
            } else {
                "pending_download".to_string()
            };
            tx.execute(
                "INSERT INTO document_files (
                    id, workspace_id, module_code, document_id, relative_folder, file_name,
                    mime_type, size_bytes, sha256_hash, local_rel_path, cloud_key_hint,
                    transfer_status, notes, created_by_user_id, created_at, updated_at,
                    deleted_at, hlc_timestamp, version, device_id, sync_status
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6,
                    ?7, ?8, ?9, ?10, ?11,
                    ?12, ?13, ?14, ?15, ?16,
                    ?17, ?18, ?19, ?20, 'synced'
                 )
                 ON CONFLICT(id) DO UPDATE SET
                    module_code = excluded.module_code,
                    document_id = excluded.document_id,
                    relative_folder = excluded.relative_folder,
                    file_name = excluded.file_name,
                    mime_type = excluded.mime_type,
                    size_bytes = excluded.size_bytes,
                    sha256_hash = excluded.sha256_hash,
                    local_rel_path = excluded.local_rel_path,
                    cloud_key_hint = excluded.cloud_key_hint,
                    transfer_status = CASE
                        WHEN excluded.deleted_at IS NOT NULL THEN excluded.transfer_status
                        WHEN document_files.sha256_hash = excluded.sha256_hash AND document_files.transfer_status = 'synced' THEN 'synced'
                        ELSE 'pending_download'
                    END,
                    notes = excluded.notes,
                    updated_at = excluded.updated_at,
                    deleted_at = excluded.deleted_at,
                    hlc_timestamp = excluded.hlc_timestamp,
                    version = excluded.version,
                    device_id = excluded.device_id,
                    sync_status = 'synced'",
                params![
                    f.id,
                    ctx.workspace_id,
                    f.module_code,
                    f.document_id,
                    f.relative_folder,
                    f.file_name,
                    f.mime_type,
                    f.size_bytes,
                    f.sha256_hash,
                    f.local_rel_path,
                    f.cloud_key_hint,
                    eff_status,
                    f.notes,
                    user_id,
                    f.created_at,
                    f.updated_at,
                    f.deleted_at,
                    f.hlc_timestamp,
                    f.version,
                    f.device_id,
                ],
            )?;
        }
        other => return Err(SnapshotError::UnsupportedTable(other.to_string())),
    }

    Ok(ApplyOutcome::Applied)
}

fn recompute_sale_paid_status(
    tx: &Transaction<'_>,
    sale_id: &str,
    hlc: &str,
) -> Result<(), rusqlite::Error> {
    let paid_total: i64 = tx.query_row(
        "SELECT COALESCE(SUM(CASE WHEN payment_direction = 'in' THEN amount_scaled ELSE -amount_scaled END), 0)
         FROM sale_payments WHERE sale_id = ?1",
        params![sale_id],
        |r| r.get(0),
    )?;

    let row: Option<(String, i64)> = tx
        .query_row(
            "SELECT status, total_with_tax_scaled FROM sales WHERE id = ?1",
            params![sale_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;

    let Some((current_status, total_with_tax)) = row else {
        return Ok(());
    };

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
             hlc_timestamp = MAX(hlc_timestamp, ?3),
             sync_status = 'synced'
         WHERE id = ?4",
        params![paid_total, next_status, hlc, sale_id],
    )?;
    Ok(())
}

fn apply_child_soft_prune(
    tx: &Transaction<'_>,
    table: &str,
    fk_col: &str,
    parent_id: &str,
    keep_ids: &HashSet<String>,
    ts: i64,
    hlc: &str,
    device_id: &str,
) -> Result<(), rusqlite::Error> {
    let mut stmt = tx.prepare(&format!(
        "SELECT id FROM {table} WHERE {fk_col} = ?1 AND deleted_at IS NULL"
    ))?;
    let existing: Vec<String> = stmt
        .query_map(params![parent_id], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    for oid in existing {
        if !keep_ids.contains(&oid) {
            tx.execute(
                &format!(
                    "UPDATE {table}
                     SET deleted_at = ?1, updated_at = ?1, hlc_timestamp = ?2, device_id = ?3, sync_status = 'synced'
                     WHERE id = ?4"
                ),
                params![ts, hlc, device_id, oid],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pingu_database::{load_ctx, migrate, open_in_memory, seed_if_empty};

    #[test]
    fn apply_remote_event_sanitizes_dangling_fks_and_preserves_valid_ones() {
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        seed_if_empty(&mut conn).unwrap();
        let ctx = load_ctx(&conn).unwrap();

        let tx = conn.transaction().unwrap();

        // 1) Existing contact to verify valid FK is preserved
        let valid_contact_id = new_id();
        let contact_ev = PulledEventDto {
            seq: 1,
            outbox_id: new_id(),
            table_name: "contacts".to_string(),
            record_id: valid_contact_id.clone(),
            operation: "INSERT".to_string(),
            payload: serde_json::json!({
                "id": valid_contact_id,
                "workspace_id": ctx.workspace_id,
                "contact_type": "customer",
                "icon": "👤",
                "display_name": "Cliente Existente",
                "legal_name": null,
                "tax_id": null,
                "tax_regime": null,
                "email": null,
                "phone": null,
                "address": null,
                "notes": null,
                "is_active": 1,
                "created_by_user_id": "missing-user",
                "created_at": 1000,
                "updated_at": 1000,
                "deleted_at": null,
                "hlc_timestamp": "0001-remote",
                "version": 1,
                "device_id": "remote-dev"
            }),
            base_version: 1,
            hlc_timestamp: "0001-remote".to_string(),
            origin_device_id: "remote-dev".to_string(),
            origin_device_name: "Remote PC".to_string(),
        };
        assert_eq!(
            apply_remote_event(&tx, &ctx, &contact_ev, false).unwrap(),
            ApplyOutcome::Applied
        );

        // 2) Catalog item with dangling image_blob_id (sync_blobs is unsynced) and missing category_id
        let item_id = new_id();
        let item_ev = PulledEventDto {
            seq: 2,
            outbox_id: new_id(),
            table_name: "catalog_items".to_string(),
            record_id: item_id.clone(),
            operation: "INSERT".to_string(),
            payload: serde_json::json!({
                "id": item_id,
                "workspace_id": ctx.workspace_id,
                "category_id": "missing-cat",
                "supplier_contact_id": "missing-supplier",
                "item_kind": "product",
                "icon": "📦",
                "sku": null,
                "barcode": null,
                "name": "Producto Remoto",
                "description": null,
                "purchase_unit_id": "unknown-unit",
                "purchase_pack_qty_scaled": 10000,
                "purchase_cost_scaled": 100000,
                "default_usage_unit_id": "g",
                "pricing_mode": "cost_plus_margin",
                "default_profit_margin_bps": 10000,
                "tax_rate_bps": 1600,
                "sale_price_without_tax_scaled": 200000,
                "sale_price_with_tax_scaled": 232000,
                "source_quotation_id": null,
                "track_inventory": 0,
                "min_stock_scaled": 0,
                "image_blob_id": "unsynced-blob-id",
                "is_active": 1,
                "created_at": 1001,
                "updated_at": 1001,
                "deleted_at": null,
                "hlc_timestamp": "0002-remote",
                "version": 1,
                "device_id": "remote-dev"
            }),
            base_version: 1,
            hlc_timestamp: "0002-remote".to_string(),
            origin_device_id: "remote-dev".to_string(),
            origin_device_name: "Remote PC".to_string(),
        };
        assert_eq!(
            apply_remote_event(&tx, &ctx, &item_ev, false).unwrap(),
            ApplyOutcome::Applied
        );

        let (stored_blob, stored_unit): (Option<String>, String) = tx
            .query_row(
                "SELECT image_blob_id, purchase_unit_id FROM catalog_items WHERE id = ?1",
                params![item_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(stored_blob, None);
        assert_eq!(stored_unit, "unit");

        // 3) Quotation preserving valid contact_id while sanitizing missing machine_id in child line
        let q_id = new_id();
        let ml_id = new_id();
        let q_payload: Value = serde_json::from_str(&format!(
            r#"{{
                "id": "{q_id}",
                "workspace_id": "{ws_id}",
                "folio": "COT-R01-000001",
                "quotation_type": "production",
                "icon": "🏭",
                "title": "Cotización Remota",
                "description": null,
                "contact_id": "{valid_contact_id}",
                "category_id": "missing-cat",
                "is_template": 0,
                "status": "ready",
                "batch_qty_scaled": 10000,
                "batch_unit_label": "pieza",
                "products_subtotal_scaled": 0,
                "materials_cost_scaled": 0,
                "supplies_cost_scaled": 0,
                "labor_cost_scaled": 0,
                "machine_energy_cost_scaled": 0,
                "machine_wear_cost_scaled": 0,
                "external_services_cost_scaled": 0,
                "direct_cost_total_scaled": 0,
                "profit_margin_bps": 10000,
                "profit_amount_scaled": 0,
                "subtotal_before_disc_scaled": 0,
                "discount_total_scaled": 0,
                "tax_rate_bps": 1600,
                "rounding_mode": "none",
                "rounding_step_scaled": 10000,
                "rounding_target": "with_tax",
                "calculated_total_with_tax_scaled": 0,
                "rounding_adjustment_scaled": 0,
                "subtotal_without_tax_scaled": 0,
                "tax_total_scaled": 0,
                "total_with_tax_scaled": 0,
                "unit_cost_scaled": 0,
                "unit_price_without_tax_scaled": 0,
                "unit_price_with_tax_scaled": 0,
                "published_catalog_item_id": "missing-published-item",
                "valid_until": null,
                "terms_and_notes": null,
                "internal_notes": null,
                "image_path": null,
                "created_by_user_id": "missing-user",
                "created_at": 1002,
                "updated_at": 1002,
                "deleted_at": null,
                "hlc_timestamp": "0003-remote",
                "version": 1,
                "device_id": "remote-dev",
                "product_lines": [],
                "materials": [],
                "supplies": [],
                "labor_lines": [],
                "machine_lines": [{{
                    "id": "{ml_id}",
                    "workspace_id": "{ws_id}",
                    "quotation_id": "{q_id}",
                    "line_order": 1,
                    "machine_id": "missing-machine",
                    "machine_name_snapshot": "Impresora",
                    "usage_minutes": 60,
                    "power_watts_snapshot": 150,
                    "kwh_cost_snapshot_scaled": 30000,
                    "energy_cost_scaled": 4500,
                    "wear_cost_scaled": 0,
                    "line_cost_total_scaled": 4500,
                    "created_at": 1002,
                    "updated_at": 1002,
                    "deleted_at": null,
                    "hlc_timestamp": "0003-remote",
                    "version": 1,
                    "device_id": "remote-dev"
                }}],
                "external_services": []
            }}"#,
            ws_id = ctx.workspace_id
        ))
        .unwrap();
        let q_ev = PulledEventDto {
            seq: 3,
            outbox_id: new_id(),
            table_name: "quotations".to_string(),
            record_id: q_id.clone(),
            operation: "INSERT".to_string(),
            payload: q_payload,
            base_version: 1,
            hlc_timestamp: "0003-remote".to_string(),
            origin_device_id: "remote-dev".to_string(),
            origin_device_name: "Remote PC".to_string(),
        };
        assert_eq!(
            apply_remote_event(&tx, &ctx, &q_ev, false).unwrap(),
            ApplyOutcome::Applied
        );

        let stored_q_contact: Option<String> = tx
            .query_row(
                "SELECT contact_id FROM quotations WHERE id = ?1",
                params![q_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stored_q_contact, Some(valid_contact_id));

        // 4) Orphaned sale_payment for missing sale_id is skipped cleanly instead of FK failure
        let orphan_pay_ev = PulledEventDto {
            seq: 4,
            outbox_id: new_id(),
            table_name: "sale_payments".to_string(),
            record_id: new_id(),
            operation: "INSERT".to_string(),
            payload: serde_json::json!({
                "id": new_id(),
                "workspace_id": ctx.workspace_id,
                "sale_id": "missing-sale",
                "payment_direction": "in",
                "payment_method": "cash",
                "amount_scaled": 500000,
                "reference_number": null,
                "paid_at": 1003,
                "notes": null,
                "created_by_user_id": "missing-user",
                "created_at": 1003,
                "hlc_timestamp": "0004-remote",
                "device_id": "remote-dev"
            }),
            base_version: 1,
            hlc_timestamp: "0004-remote".to_string(),
            origin_device_id: "remote-dev".to_string(),
            origin_device_name: "Remote PC".to_string(),
        };
        assert_eq!(
            apply_remote_event(&tx, &ctx, &orphan_pay_ev, false).unwrap(),
            ApplyOutcome::SkippedOlder
        );

        tx.commit().unwrap();
    }
}
