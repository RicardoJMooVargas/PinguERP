use pingu_database::{meta_values, record_outbox, Ctx, DbError};
use pingu_foundation::{RoundingMode, RoundingTarget};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSettingsDto {
    pub id: String,
    pub name: String,
    pub business_display_name: Option<String>,
    pub tax_id: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub base_currency: String,
    pub electricity_kwh_cost_scaled: i64,
    pub default_waste_bps: i64,
    pub default_tax_rate_bps: i64,
    pub default_profit_margin_bps: i64,
    pub default_rounding_mode: RoundingMode,
    pub default_rounding_step_scaled: i64,
    pub default_rounding_target: RoundingTarget,
    pub note_footer_text: Option<String>,
    pub sync_mode: String,
    pub version: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsInput {
    pub business_display_name: Option<String>,
    pub tax_id: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub base_currency: String,
    pub electricity_kwh_cost_scaled: i64,
    pub default_waste_bps: i64,
    pub default_tax_rate_bps: i64,
    pub default_profit_margin_bps: i64,
    pub default_rounding_mode: RoundingMode,
    pub default_rounding_step_scaled: i64,
    pub default_rounding_target: RoundingTarget,
    pub note_footer_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDto {
    pub id: String,
    pub code: String,
    pub name: String,
    pub dimension: String,
    pub to_base_factor_scaled: i64,
}

pub fn get_settings(conn: &Connection, ctx: &Ctx) -> Result<WorkspaceSettingsDto, SettingsError> {
    let dto = conn.query_row(
        "SELECT id, name, business_display_name, tax_id, phone, address, base_currency,
                electricity_kwh_cost_scaled, default_waste_bps, default_tax_rate_bps,
                default_profit_margin_bps, default_rounding_mode, default_rounding_step_scaled,
                default_rounding_target, note_footer_text, sync_mode, version, updated_at
         FROM workspaces
         WHERE id = ?1 AND deleted_at IS NULL",
        params![ctx.workspace_id],
        |r| {
            let mode_str: String = r.get(11)?;
            let target_str: String = r.get(13)?;
            Ok(WorkspaceSettingsDto {
                id: r.get(0)?,
                name: r.get(1)?,
                business_display_name: r.get(2)?,
                tax_id: r.get(3)?,
                phone: r.get(4)?,
                address: r.get(5)?,
                base_currency: r.get(6)?,
                electricity_kwh_cost_scaled: r.get(7)?,
                default_waste_bps: r.get(8)?,
                default_tax_rate_bps: r.get(9)?,
                default_profit_margin_bps: r.get(10)?,
                default_rounding_mode: RoundingMode::from_db(&mode_str),
                default_rounding_step_scaled: r.get(12)?,
                default_rounding_target: RoundingTarget::from_db(&target_str),
                note_footer_text: r.get(14)?,
                sync_mode: r.get(15)?,
                version: r.get(16)?,
                updated_at: r.get(17)?,
            })
        },
    )?;
    Ok(dto)
}

pub fn update_settings(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: UpdateSettingsInput,
) -> Result<WorkspaceSettingsDto, SettingsError> {
    let meta = meta_values(ctx);
    let mode_str = input.default_rounding_mode.as_str();
    let target_str = input.default_rounding_target.as_str();

    tx.execute(
        "UPDATE workspaces
         SET business_display_name = ?1,
             tax_id = ?2,
             phone = ?3,
             address = ?4,
             base_currency = ?5,
             electricity_kwh_cost_scaled = ?6,
             default_waste_bps = ?7,
             default_tax_rate_bps = ?8,
             default_profit_margin_bps = ?9,
             default_rounding_mode = ?10,
             default_rounding_step_scaled = ?11,
             default_rounding_target = ?12,
             note_footer_text = ?13,
             updated_at = ?14,
             hlc_timestamp = ?15,
             device_id = ?16,
             version = version + 1,
             sync_status = 'pending'
         WHERE id = ?17 AND deleted_at IS NULL",
        params![
            input.business_display_name,
            input.tax_id,
            input.phone,
            input.address,
            input.base_currency,
            input.electricity_kwh_cost_scaled,
            input.default_waste_bps,
            input.default_tax_rate_bps,
            input.default_profit_margin_bps,
            mode_str,
            input.default_rounding_step_scaled,
            target_str,
            input.note_footer_text,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
        ],
    )?;

    let dto = get_settings(tx, ctx)?;
    record_outbox(
        tx,
        ctx,
        "workspaces",
        &ctx.workspace_id,
        "UPDATE",
        &dto,
        dto.version,
    )?;
    Ok(dto)
}

pub fn list_units(conn: &Connection) -> Result<Vec<UnitDto>, SettingsError> {
    let mut stmt = conn.prepare(
        "SELECT id, code, name, dimension, to_base_factor_scaled
         FROM units_of_measure
         ORDER BY dimension, to_base_factor_scaled",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(UnitDto {
                id: r.get(0)?,
                code: r.get(1)?,
                name: r.get(2)?,
                dimension: r.get(3)?,
                to_base_factor_scaled: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
