use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use pingu_database::{record_outbox, Ctx, DbError};

use crate::protocol::{DeviceInfoDto, SyncConfigDto, UpdateSyncConfigInput};

#[derive(Debug, Error)]
pub enum DeviceError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

pub fn list_devices(conn: &Connection, workspace_id: &str) -> Result<Vec<DeviceInfoDto>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, workspace_id, short_code, name, platform, is_current, last_seen_at, created_at
         FROM devices
         WHERE workspace_id = ?1
         ORDER BY is_current DESC, short_code ASC, created_at ASC",
    )?;
    let rows = stmt
        .query_map(params![workspace_id], |r| {
            Ok(DeviceInfoDto {
                id: r.get(0)?,
                workspace_id: r.get(1)?,
                short_code: r.get(2)?,
                name: r.get(3)?,
                platform: r.get(4)?,
                is_current: r.get::<_, i64>(5)? != 0,
                last_seen_at: r.get(6)?,
                created_at: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_current_device(conn: &Connection, ctx: &Ctx) -> Result<DeviceInfoDto, DeviceError> {
    let dto = conn.query_row(
        "SELECT id, workspace_id, short_code, name, platform, is_current, last_seen_at, created_at
         FROM devices
         WHERE workspace_id = ?1 AND id = ?2",
        params![ctx.workspace_id, ctx.device_id],
        |r| {
            Ok(DeviceInfoDto {
                id: r.get(0)?,
                workspace_id: r.get(1)?,
                short_code: r.get(2)?,
                name: r.get(3)?,
                platform: r.get(4)?,
                is_current: r.get::<_, i64>(5)? != 0,
                last_seen_at: r.get(6)?,
                created_at: r.get(7)?,
            })
        },
    )?;
    Ok(dto)
}

#[derive(Debug, Clone)]
pub struct RawSyncCredentials {
    pub sync_mode: String,
    pub sync_provider: String,
    pub cloud_endpoint: Option<String>,
    pub sync_token: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_region: String,
    pub s3_prefix: String,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
    pub auto_sync_interval_secs: i64,
    pub workspace_name: String,
}

#[derive(Debug, Clone)]
pub struct RebindCloudConfig {
    pub sync_provider: String,
    pub cloud_endpoint: String,
    pub sync_token: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_region: String,
    pub s3_prefix: String,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
    pub auto_sync_interval_secs: i64,
}

pub fn get_sync_config(conn: &Connection, ctx: &Ctx) -> Result<SyncConfigDto, DeviceError> {
    let raw = read_raw_sync_credentials(conn, &ctx.workspace_id)?;

    let current_device = get_current_device(conn, ctx)?;
    let devices = list_devices(conn, &ctx.workspace_id)?;

    Ok(SyncConfigDto {
        workspace_id: ctx.workspace_id.clone(),
        sync_mode: raw.sync_mode,
        sync_provider: raw.sync_provider,
        cloud_endpoint: raw.cloud_endpoint,
        has_token: raw
            .sync_token
            .as_deref()
            .map(|t| !t.trim().is_empty())
            .unwrap_or(false),
        s3_bucket: raw.s3_bucket,
        s3_region: raw.s3_region,
        s3_prefix: raw.s3_prefix,
        s3_access_key: raw.s3_access_key,
        has_s3_secret_key: raw
            .s3_secret_key
            .as_deref()
            .map(|t| !t.trim().is_empty())
            .unwrap_or(false),
        auto_sync_interval_secs: raw.auto_sync_interval_secs,
        current_device,
        devices,
    })
}

pub fn read_raw_sync_credentials(
    conn: &Connection,
    workspace_id: &str,
) -> Result<RawSyncCredentials, rusqlite::Error> {
    conn.query_row(
        "SELECT sync_mode, sync_provider, cloud_endpoint, sync_token,
                s3_bucket, s3_region, s3_prefix, s3_access_key, s3_secret_key,
                auto_sync_interval_secs, name
         FROM workspaces
         WHERE id = ?1 AND deleted_at IS NULL",
        params![workspace_id],
        |r| {
            Ok(RawSyncCredentials {
                sync_mode: r.get(0)?,
                sync_provider: r.get(1)?,
                cloud_endpoint: r.get(2)?,
                sync_token: r.get(3)?,
                s3_bucket: r.get(4)?,
                s3_region: r.get(5)?,
                s3_prefix: r.get(6)?,
                s3_access_key: r.get(7)?,
                s3_secret_key: r.get(8)?,
                auto_sync_interval_secs: r.get(9)?,
                workspace_name: r.get(10)?,
            })
        },
    )
}

pub fn update_sync_config(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: UpdateSyncConfigInput,
) -> Result<SyncConfigDto, DeviceError> {
    let sync_mode = match input.sync_mode.as_str() {
        "local_only" | "hybrid_cloud" => input.sync_mode,
        other => {
            return Err(DeviceError::InvalidInput(format!(
                "Modo de sincronización inválido: {other}"
            )))
        }
    };

    let current = read_raw_sync_credentials(tx, &ctx.workspace_id)?;

    let sync_provider = match input.sync_provider.as_deref() {
        Some("gateway") => "gateway".to_string(),
        Some("s3") => "s3".to_string(),
        Some(other) => {
            return Err(DeviceError::InvalidInput(format!(
                "Proveedor de sincronización inválido: {other}"
            )))
        }
        None => {
            if input
                .s3_bucket
                .as_deref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
            {
                "s3".to_string()
            } else {
                current.sync_provider.clone()
            }
        }
    };

    let endpoint = input
        .cloud_endpoint
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty());

    let interval = input.auto_sync_interval_secs.unwrap_or(30).clamp(10, 3600);
    let now = pingu_foundation::now_ms();

    let next_token: Option<String> = if input.keep_existing_token.unwrap_or(false)
        && input
            .sync_token
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
    {
        current.sync_token.clone()
    } else {
        input
            .sync_token
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    let s3_bucket = match input.s3_bucket {
        Some(b) => Some(b.trim().trim_matches('/').to_string()).filter(|s| !s.is_empty()),
        None => current.s3_bucket.clone(),
    };
    let s3_region = match input.s3_region {
        Some(r) => {
            let trimmed = r.trim().to_string();
            if trimmed.is_empty() {
                crate::s3::DEFAULT_S3_REGION.to_string()
            } else {
                trimmed
            }
        }
        None => current.s3_region.clone(),
    };
    let s3_prefix = match input.s3_prefix {
        Some(p) => crate::s3::normalize_s3_prefix(Some(&p))
            .map_err(|e| DeviceError::InvalidInput(e.to_string()))?,
        None => current.s3_prefix.clone(),
    };
    let s3_access_key = match input.s3_access_key {
        Some(ak) => Some(ak.trim().to_string()).filter(|s| !s.is_empty()),
        None => current.s3_access_key.clone(),
    };
    let next_s3_secret: Option<String> = if input.keep_existing_s3_secret.unwrap_or(false)
        && input
            .s3_secret_key
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
    {
        current.s3_secret_key.clone()
    } else if input.s3_secret_key.is_some() {
        input
            .s3_secret_key
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    } else {
        current.s3_secret_key.clone()
    };

    let location_changed = current.sync_provider != sync_provider
        || current.cloud_endpoint != endpoint
        || current.s3_bucket != s3_bucket
        || current.s3_prefix != s3_prefix;

    tx.execute(
        "UPDATE workspaces
         SET sync_mode = ?1,
             sync_provider = ?2,
             cloud_endpoint = ?3,
             sync_token = ?4,
             s3_bucket = ?5,
             s3_region = ?6,
             s3_prefix = ?7,
             s3_access_key = ?8,
             s3_secret_key = ?9,
             auto_sync_interval_secs = ?10,
             updated_at = ?11
         WHERE id = ?12 AND deleted_at IS NULL",
        params![
            sync_mode,
            sync_provider,
            endpoint,
            next_token,
            s3_bucket,
            s3_region,
            s3_prefix,
            s3_access_key,
            next_s3_secret,
            interval,
            now,
            ctx.workspace_id
        ],
    )?;

    if location_changed {
        let _ = tx.execute(
            "UPDATE sync_state SET last_pull_cursor = NULL WHERE workspace_id = ?1",
            params![ctx.workspace_id],
        );
    }

    get_sync_config(tx, ctx)
}

pub fn rename_current_device(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    new_name: &str,
) -> Result<DeviceInfoDto, DeviceError> {
    let clean = new_name.trim();
    if clean.is_empty() {
        return Err(DeviceError::InvalidInput(
            "El nombre del dispositivo no puede estar vacío".into(),
        ));
    }
    let now = pingu_foundation::now_ms();
    tx.execute(
        "UPDATE devices
         SET name = ?1, last_seen_at = ?2
         WHERE workspace_id = ?3 AND id = ?4",
        params![clean, now, ctx.workspace_id, ctx.device_id],
    )?;
    get_current_device(tx, ctx)
}

pub fn update_current_device_short_code(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    short_code: &str,
) -> Result<(), rusqlite::Error> {
    let current_code: String = tx.query_row(
        "SELECT short_code FROM devices WHERE workspace_id = ?1 AND id = ?2",
        params![ctx.workspace_id, ctx.device_id],
        |r| r.get(0),
    )?;
    if current_code == short_code {
        return Ok(());
    }
    let now = pingu_foundation::now_ms();
    tx.execute(
        "UPDATE devices SET short_code = ?1, last_seen_at = ?2 WHERE workspace_id = ?3 AND id = ?4",
        params![short_code, now, ctx.workspace_id, ctx.device_id],
    )?;

    let q_prefix = format!("COT-{short_code}-");
    let s_prefix = format!("NOTA-{short_code}-");
    tx.execute(
        "UPDATE document_sequences SET prefix = ?1, updated_at = ?2
         WHERE workspace_id = ?3 AND device_id = ?4 AND doc_type = 'quotation'",
        params![q_prefix, now, ctx.workspace_id, ctx.device_id],
    )?;
    tx.execute(
        "UPDATE document_sequences SET prefix = ?1, updated_at = ?2
         WHERE workspace_id = ?3 AND device_id = ?4 AND doc_type = 'sale_note'",
        params![s_prefix, now, ctx.workspace_id, ctx.device_id],
    )?;
    Ok(())
}

pub fn upsert_peer_devices(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    devices: &[DeviceInfoDto],
) -> Result<(), rusqlite::Error> {
    for d in devices {
        if d.workspace_id != ctx.workspace_id {
            continue;
        }
        let is_current = if d.id == ctx.device_id { 1 } else { 0 };
        tx.execute(
            "INSERT INTO devices (
                id, workspace_id, short_code, name, platform, is_current, last_seen_at, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                short_code = excluded.short_code,
                name = CASE WHEN devices.id = ?9 THEN devices.name ELSE excluded.name END,
                platform = excluded.platform,
                is_current = excluded.is_current,
                last_seen_at = excluded.last_seen_at",
            params![
                d.id,
                d.workspace_id,
                d.short_code,
                d.name,
                d.platform,
                is_current,
                d.last_seen_at,
                d.created_at,
                ctx.device_id,
            ],
        )?;
    }
    Ok(())
}

/// Rebinds a secondary device's fresh/local database to an existing remote cloud workspace.
/// Replaces the local demo workspace ID with `new_workspace_id`, deletes demo domain rows,
/// updates the current device's `short_code` & folio prefixes, and resets the sync cursor
/// so the subsequent pull fetches the full authoritative state from the cloud gateway.
pub fn rebind_workspace_for_join(
    tx: &Transaction<'_>,
    old_ctx: &Ctx,
    new_workspace_id: &str,
    assigned_short_code: &str,
    cloud: &RebindCloudConfig,
) -> Result<Ctx, DeviceError> {
    let now = pingu_foundation::now_ms();
    let clean_endpoint = cloud.cloud_endpoint.trim().trim_end_matches('/').to_string();
    let clean_token = cloud
        .sync_token
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let clean_bucket = cloud
        .s3_bucket
        .as_deref()
        .map(|s| s.trim().trim_matches('/').to_string())
        .filter(|s| !s.is_empty());
    let clean_region = {
        let r = cloud.s3_region.trim();
        if r.is_empty() {
            crate::s3::DEFAULT_S3_REGION.to_string()
        } else {
            r.to_string()
        }
    };
    let clean_prefix = crate::s3::normalize_s3_prefix(Some(&cloud.s3_prefix))
        .map_err(|e| DeviceError::InvalidInput(e.to_string()))?;
    let clean_access_key = cloud
        .s3_access_key
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let clean_secret_key = cloud
        .s3_secret_key
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // Fetch current device & primary user info before rebinding
    let (dev_name, dev_platform, dev_created_at): (String, String, i64) = tx.query_row(
        "SELECT name, platform, created_at FROM devices WHERE id = ?1",
        params![old_ctx.device_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let (username, full_name, pwd_hash): (String, String, String) = tx.query_row(
        "SELECT username, full_name, password_hash FROM users WHERE id = ?1",
        params![old_ctx.user_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;

    // Disable FK enforcement inside this rebuild transaction? SQLite forbids changing foreign_keys inside tx.
    // Instead, delete in strict reverse-dependency order so all FKs remain 100% satisfied!
    let old_ws = &old_ctx.workspace_id;
    tx.execute(
        "UPDATE categories SET parent_id = NULL WHERE workspace_id = ?1",
        params![old_ws],
    )?;
    let delete_order = [
        "sync_outbox",
        "sync_conflicts",
        "sync_state",
        "audit_logs",
        "production_tasks",
        "sale_payments",
        "sale_items",
        "sales",
        "document_files",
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
        "sync_blobs",
        "machines",
        "labor_and_process_rates",
        "contacts",
        "pricing_profiles",
        "categories",
        "user_permission_overrides",
        "user_role_assignments",
        "role_permissions",
        "roles",
        "users",
        "document_sequences",
        "devices",
    ];
    for table in delete_order {
        tx.execute(
            &format!("DELETE FROM {table} WHERE workspace_id = ?1"),
            params![old_ws],
        )?;
    }
    tx.execute("DELETE FROM workspaces WHERE id = ?1", params![old_ws])?;

    // Create target workspace placeholder (will be enriched on immediate pull)
    let hlc = pingu_foundation::Hlc::next(&old_ctx.device_id);
    tx.execute(
        "INSERT OR IGNORE INTO workspaces (
            id, name, business_display_name, base_currency,
            electricity_kwh_cost_scaled, default_waste_bps, default_tax_rate_bps,
            default_profit_margin_bps, default_rounding_mode, default_rounding_step_scaled,
            default_rounding_target, note_footer_text, sync_mode, onboarding_completed, sync_provider, cloud_endpoint, sync_token,
            s3_bucket, s3_region, s3_prefix, s3_access_key, s3_secret_key,
            auto_sync_interval_secs, created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (
            ?1, 'Espacio Compartido', 'Espacio Compartido', 'MXN',
            30000, 500, 1600,
            10000, 'none', 10000,
            'with_tax', 'Gracias por su preferencia.', 'hybrid_cloud', 0, ?2, ?3, ?4,
            ?5, ?6, ?7, ?8, ?9,
            ?10, ?11, ?11, ?12, 1, ?13, 'synced'
        )",
        params![
            new_workspace_id,
            cloud.sync_provider,
            clean_endpoint,
            clean_token,
            clean_bucket,
            clean_region,
            clean_prefix,
            clean_access_key,
            clean_secret_key,
            cloud.auto_sync_interval_secs.clamp(10, 3600),
            now,
            hlc,
            old_ctx.device_id
        ],
    )?;

    // Recreate device, user, role, sequences, and sync_state under new_workspace_id
    tx.execute(
        "INSERT INTO devices (
            id, workspace_id, short_code, name, platform, is_current, last_seen_at, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7)",
        params![
            old_ctx.device_id,
            new_workspace_id,
            assigned_short_code,
            dev_name,
            dev_platform,
            now,
            dev_created_at
        ],
    )?;

    tx.execute(
        "INSERT INTO users (
            id, workspace_id, username, full_name, password_hash, is_active,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6, ?7, 1, ?8, 'synced')",
        params![
            old_ctx.user_id,
            new_workspace_id,
            username,
            full_name,
            pwd_hash,
            now,
            hlc,
            old_ctx.device_id
        ],
    )?;

    let role_id = pingu_foundation::new_id();
    tx.execute(
        "INSERT INTO roles (
            id, workspace_id, code, name, description, is_system,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, 'owner', 'Propietario', 'Acceso completo local', 1, ?3, ?3, ?4, 1, ?5, 'synced')",
        params![role_id, new_workspace_id, now, hlc, old_ctx.device_id],
    )?;
    tx.execute(
        "INSERT INTO user_role_assignments (
            id, workspace_id, user_id, role_id,
            created_at, updated_at, hlc_timestamp, version, device_id, sync_status
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, 1, ?7, 'synced')",
        params![
            pingu_foundation::new_id(),
            new_workspace_id,
            old_ctx.user_id,
            role_id,
            now,
            hlc,
            old_ctx.device_id
        ],
    )?;

    let q_prefix = format!("COT-{assigned_short_code}-");
    let s_prefix = format!("NOTA-{assigned_short_code}-");
    tx.execute(
        "INSERT INTO document_sequences (id, workspace_id, device_id, doc_type, prefix, next_number, padding, updated_at)
         VALUES (?1, ?2, ?3, 'quotation', ?4, 1, 6, ?5)",
        params![
            pingu_foundation::new_id(),
            new_workspace_id,
            old_ctx.device_id,
            q_prefix,
            now
        ],
    )?;
    tx.execute(
        "INSERT INTO document_sequences (id, workspace_id, device_id, doc_type, prefix, next_number, padding, updated_at)
         VALUES (?1, ?2, ?3, 'sale_note', ?4, 1, 6, ?5)",
        params![
            pingu_foundation::new_id(),
            new_workspace_id,
            old_ctx.device_id,
            s_prefix,
            now
        ],
    )?;

    tx.execute(
        "INSERT OR REPLACE INTO sync_state (workspace_id, last_pull_cursor, is_syncing)
         VALUES (?1, NULL, 0)",
        params![new_workspace_id],
    )?;

    // Also update workspaces config in case the row existed prior
    let _ = tx.execute(
        "UPDATE workspaces
         SET sync_mode = 'hybrid_cloud',
             onboarding_completed = 0,
             sync_provider = ?1,
             cloud_endpoint = ?2,
             sync_token = ?3,
             s3_bucket = ?4,
             s3_region = ?5,
             s3_prefix = ?6,
             s3_access_key = ?7,
             s3_secret_key = ?8,
             auto_sync_interval_secs = ?9
         WHERE id = ?10",
        params![
            cloud.sync_provider,
            clean_endpoint,
            clean_token,
            clean_bucket,
            clean_region,
            clean_prefix,
            clean_access_key,
            clean_secret_key,
            cloud.auto_sync_interval_secs.clamp(10, 3600),
            new_workspace_id
        ],
    );

    Ok(Ctx {
        workspace_id: new_workspace_id.to_string(),
        device_id: old_ctx.device_id.clone(),
        user_id: old_ctx.user_id.clone(),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalUserMarker {
    pub workspace_id: String,
    pub device_id: String,
    pub user_id: String,
}

#[allow(dead_code)]
pub fn enqueue_device_marker(tx: &Transaction<'_>, ctx: &Ctx) -> Result<(), DeviceError> {
    let dev = get_current_device(tx, ctx)?;
    record_outbox(tx, ctx, "devices", &dev.id, "UPDATE", &dev, 1)?;
    Ok(())
}
