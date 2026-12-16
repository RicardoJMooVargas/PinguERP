use pingu_foundation::{new_id, now_ms, Hlc};
use rusqlite::{params, Connection};

use crate::{helpers::Ctx, DbError};

pub fn seed_if_empty(conn: &mut Connection) -> Result<(), DbError> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM workspaces", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction()?;
    let now = now_ms();
    let ws_id = new_id();
    let device_id = new_id();
    let hlc = Hlc::next(&device_id);
    let user_id = new_id();
    let role_id = new_id();

    tx.execute(
        "INSERT INTO workspaces (
            id, name, business_display_name, base_currency,
            electricity_kwh_cost_scaled, default_waste_bps, default_tax_rate_bps,
            default_profit_margin_bps, default_rounding_mode, default_rounding_step_scaled,
            default_rounding_target, note_footer_text, sync_mode, onboarding_completed,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, 'Mi Negocio', 'Mi Negocio', 'MXN',
            30000, 500, 1600,
            10000, 'none', 10000,
            'with_tax', 'Gracias por su preferencia.', 'local_only', 0,
            ?2, ?2, ?3, 1, ?4, 'local_only'
        )",
        params![ws_id, now, hlc, device_id],
    )?;

    let (platform, default_device_name) = if cfg!(target_os = "android") {
        ("android", "Dispositivo Android")
    } else if cfg!(target_os = "linux") {
        ("linux", "PC Linux")
    } else {
        ("windows", "PC Windows")
    };

    tx.execute(
        "INSERT INTO devices (
            id, workspace_id, short_code, name, platform, is_current, last_seen_at, created_at
        ) VALUES (?1, ?2, 'D01', ?3, ?4, 1, ?5, ?5)",
        params![device_id, ws_id, default_device_name, platform, now],
    )?;

    tx.execute(
        "INSERT OR IGNORE INTO sync_state (workspace_id, is_syncing) VALUES (?1, 0)",
        params![ws_id],
    )?;

    tx.execute(
        "INSERT INTO users (
            id, workspace_id, username, full_name, password_hash, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'admin', 'Propietario', '!', 1, ?3, ?3, ?4, 1, ?5, 'local_only')",
        params![user_id, ws_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO roles (
            id, workspace_id, code, name, description, is_system,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'owner', 'Propietario', 'Acceso completo local', 1, ?3, ?3, ?4, 1, ?5, 'local_only')",
        params![role_id, ws_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO user_role_assignments (
            id, workspace_id, user_id, role_id,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, 1, ?7, 'local_only')",
        params![new_id(), ws_id, user_id, role_id, now, hlc, device_id],
    )?;

    // Units of measure (code as id)
    let units: &[(&str, &str, &str, i64)] = &[
        ("g", "Gramo", "mass", 10_000),
        ("kg", "Kilogramo", "mass", 10_000_000),
        ("oz", "Onza", "mass", 283_495),
        ("lb", "Libra", "mass", 4_535_924),
        ("ml", "Mililitro", "volume", 10_000),
        ("l", "Litro", "volume", 10_000_000),
        ("mm", "Milímetro", "length", 10_000),
        ("cm", "Centímetro", "length", 100_000),
        ("m", "Metro", "length", 10_000_000),
        ("min", "Minuto", "time", 10_000),
        ("hr", "Hora", "time", 600_000),
        ("unit", "Pieza / Unidad", "count", 10_000),
    ];
    for (code, name, dim, factor) in units {
        tx.execute(
            "INSERT INTO units_of_measure (id, code, name, dimension, to_base_factor_scaled, is_system)
             VALUES (?1, ?1, ?2, ?3, ?4, 1)",
            params![code, name, dim, factor],
        )?;
    }

    // Document sequences
    let q_seq_id = new_id();
    tx.execute(
        "INSERT INTO document_sequences (id, workspace_id, device_id, doc_type, prefix, next_number, padding, updated_at)
         VALUES (?1, ?2, ?3, 'quotation', 'COT-D01-', 2, 6, ?4)",
        params![q_seq_id, ws_id, device_id, now],
    )?;
    tx.execute(
        "INSERT INTO document_sequences (id, workspace_id, device_id, doc_type, prefix, next_number, padding, updated_at)
         VALUES (?1, ?2, ?3, 'sale_note', 'NOTA-D01-', 1, 6, ?4)",
        params![new_id(), ws_id, device_id, now],
    )?;

    // Demo catalog items
    let mat_id = new_id();
    tx.execute(
        "INSERT INTO catalog_items (
            id, workspace_id, item_kind, icon, name,
            purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
            pricing_mode, default_profit_margin_bps, tax_rate_bps,
            sale_price_without_tax_scaled, sale_price_with_tax_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, 'material', '🧵', 'Filamento PLA Negro 1kg',
            'kg', 10000, 2990000, 'g',
            'cost_plus_margin', 10000, 1600,
            0, 0,
            ?3, ?3, ?4, 1, ?5, 'pending'
        )",
        params![mat_id, ws_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO catalog_items (
            id, workspace_id, item_kind, icon, name,
            purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
            pricing_mode, default_profit_margin_bps, tax_rate_bps,
            sale_price_without_tax_scaled, sale_price_with_tax_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, 'supply', '📦', 'Caja de cartón chica',
            'unit', 10000, 80000, 'unit',
            'cost_plus_margin', 10000, 1600,
            0, 0,
            ?3, ?3, ?4, 1, ?5, 'pending'
        )",
        params![new_id(), ws_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO catalog_items (
            id, workspace_id, item_kind, icon, name,
            purchase_unit_id, purchase_pack_qty_scaled, purchase_cost_scaled, default_usage_unit_id,
            pricing_mode, default_profit_margin_bps, tax_rate_bps,
            sale_price_without_tax_scaled, sale_price_with_tax_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, 'product', '☕', 'Taza Blanca 11oz',
            'unit', 10000, 350000, 'unit',
            'cost_plus_margin', 10000, 1600,
            700000, 812000,
            ?3, ?3, ?4, 1, ?5, 'pending'
        )",
        params![new_id(), ws_id, now, hlc, device_id],
    )?;

    // Demo machine
    let machine_id = new_id();
    tx.execute(
        "INSERT INTO machines (
            id, workspace_id, icon, name, power_watts,
            depreciation_per_hour_scaled, maintenance_per_hour_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, '🖨️', 'Impresora 3D', 150, 20000, 0, ?3, ?3, ?4, 1, ?5, 'pending')",
        params![machine_id, ws_id, now, hlc, device_id],
    )?;

    // Demo labor & post-process rates
    let labor_rate_id = new_id();
    tx.execute(
        "INSERT INTO labor_and_process_rates (
            id, workspace_id, rate_kind, icon, name, billing_mode,
            rate_cost_scaled, default_price_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'labor', '🔧', 'Armado y lijado', 'hourly', 1000000, 2000000, ?3, ?3, ?4, 1, ?5, 'pending')",
        params![labor_rate_id, ws_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO labor_and_process_rates (
            id, workspace_id, rate_kind, icon, name, billing_mode,
            rate_cost_scaled, default_price_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'post_process', '🎨', 'Pintado a mano', 'fixed', 1500000, 3000000, ?3, ?3, ?4, 1, ?5, 'pending')",
        params![new_id(), ws_id, now, hlc, device_id],
    )?;

    // Demo customer contact
    tx.execute(
        "INSERT INTO contacts (
            id, workspace_id, contact_type, icon, display_name,
            created_by_user_id, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'customer', '👤', 'Cliente Mostrador', ?3, ?4, ?4, ?5, 1, ?6, 'pending')",
        params![new_id(), ws_id, user_id, now, hlc, device_id],
    )?;

    // Demo production quotation
    let demo_q_id = new_id();
    tx.execute(
        "INSERT INTO quotations (
            id, workspace_id, folio, quotation_type, icon, title, description,
            contact_id, is_template, status, batch_qty_scaled, batch_unit_label,
            materials_cost_scaled, labor_cost_scaled, machine_energy_cost_scaled,
            machine_wear_cost_scaled, direct_cost_total_scaled,
            profit_margin_bps, profit_amount_scaled, subtotal_before_disc_scaled,
            discount_total_scaled, tax_rate_bps, rounding_mode, rounding_step_scaled,
            rounding_target, calculated_total_with_tax_scaled, rounding_adjustment_scaled,
            subtotal_without_tax_scaled, tax_total_scaled, total_with_tax_scaled,
            unit_cost_scaled, unit_price_without_tax_scaled, unit_price_with_tax_scaled,
            created_by_user_id, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, 'COT-D01-000001', 'production', '🐉', 'Figura Dragón 15cm',
            'Impresión 3D en PLA con armado y lijado de soportes',
            NULL, 1, 'ready', 10000, 'pieza',
            266858, 500000, 18000,
            80000, 864858,
            10000, 864858, 1729716,
            0, 1600, 'none', 10000,
            'with_tax', 2006471, 0,
            1729716, 276755, 2006471,
            864858, 1729716, 2006471,
            ?3, ?4, ?4, ?5, 1, ?6, 'pending'
        )",
        params![demo_q_id, ws_id, user_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO quotation_materials (
            id, workspace_id, quotation_id, line_order, catalog_item_id,
            name_snapshot, usage_unit_id, qty_used_scaled, waste_bps,
            unit_cost_in_usage_unit_scaled, line_cost_total_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, 1, ?4,
            'Filamento PLA Negro 1kg', 'g', 850000, 500,
            2990, 266858,
            ?5, ?5, ?6, 1, ?7, 'pending'
        )",
        params![new_id(), ws_id, demo_q_id, mat_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO quotation_labor_lines (
            id, workspace_id, quotation_id, line_order, rate_id,
            description, billing_mode, duration_minutes, qty_scaled,
            unit_rate_scaled, line_total_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, 1, ?4,
            'Armado y lijado', 'hourly', 30, 10000,
            1000000, 500000,
            ?5, ?5, ?6, 1, ?7, 'pending'
        )",
        params![new_id(), ws_id, demo_q_id, labor_rate_id, now, hlc, device_id],
    )?;

    tx.execute(
        "INSERT INTO quotation_machine_lines (
            id, workspace_id, quotation_id, line_order, machine_id,
            machine_name_snapshot, usage_minutes, power_watts_snapshot,
            kwh_cost_snapshot_scaled, energy_cost_scaled, wear_cost_scaled,
            line_cost_total_scaled,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, 1, ?4,
            'Impresora 3D', 240, 150,
            30000, 18000, 80000,
            98000,
            ?5, ?5, ?6, 1, ?7, 'pending'
        )",
        params![new_id(), ws_id, demo_q_id, machine_id, now, hlc, device_id],
    )?;

    tx.commit()?;
    Ok(())
}

pub fn load_ctx(conn: &Connection) -> Result<Ctx, DbError> {
    let workspace_id: String = conn
        .query_row(
            "SELECT id FROM workspaces WHERE deleted_at IS NULL LIMIT 1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| DbError::NotSeeded("workspace missing".into()))?;
    let device_id: String = conn
        .query_row(
            "SELECT id FROM devices WHERE workspace_id = ?1 AND is_current = 1 LIMIT 1",
            params![workspace_id],
            |r| r.get(0),
        )
        .map_err(|_| DbError::NotSeeded("current device missing".into()))?;
    let user_id: String = conn
        .query_row(
            "SELECT id FROM users WHERE workspace_id = ?1 AND deleted_at IS NULL LIMIT 1",
            params![workspace_id],
            |r| r.get(0),
        )
        .map_err(|_| DbError::NotSeeded("user missing".into()))?;
    Ok(Ctx {
        workspace_id,
        device_id,
        user_id,
    })
}
