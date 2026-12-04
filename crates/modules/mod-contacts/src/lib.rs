use pingu_database::{meta_values, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::{new_id, DocRef};
use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ContactError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Contact not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactDto {
    pub id: String,
    pub contact_type: String,
    pub icon: String,
    pub display_name: String,
    pub legal_name: Option<String>,
    pub tax_id: Option<String>,
    pub tax_regime: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactDetailDto {
    #[serde(flatten)]
    pub contact: ContactDto,
    pub quotations: Vec<DocRef>,
    pub sales: Vec<DocRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactInput {
    pub contact_type: String,
    pub icon: Option<String>,
    pub display_name: String,
    pub legal_name: Option<String>,
    pub tax_id: Option<String>,
    pub tax_regime: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub is_active: Option<bool>,
}

fn map_contact(r: &rusqlite::Row<'_>) -> rusqlite::Result<ContactDto> {
    let icon: Option<String> = r.get(2)?;
    let contact_type: String = r.get(1)?;
    let default_icon = if contact_type == "supplier" { "🏭" } else { "👤" };
    Ok(ContactDto {
        id: r.get(0)?,
        contact_type,
        icon: icon.unwrap_or_else(|| default_icon.to_string()),
        display_name: r.get(3)?,
        legal_name: r.get(4)?,
        tax_id: r.get(5)?,
        tax_regime: r.get(6)?,
        email: r.get(7)?,
        phone: r.get(8)?,
        address: r.get(9)?,
        notes: r.get(10)?,
        is_active: r.get::<_, i64>(11)? != 0,
        version: r.get(12)?,
        created_at: r.get(13)?,
        updated_at: r.get(14)?,
    })
}

pub fn list(
    conn: &Connection,
    ctx: &Ctx,
    filter: Option<&str>,
) -> Result<Vec<ContactDto>, ContactError> {
    let sql = match filter {
        Some("customer") => {
            "SELECT id, contact_type, icon, display_name, legal_name, tax_id, tax_regime,
                    email, phone, address, notes, is_active, version, created_at, updated_at
             FROM contacts
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND contact_type IN ('customer', 'both')
             ORDER BY updated_at DESC"
        }
        Some("supplier") => {
            "SELECT id, contact_type, icon, display_name, legal_name, tax_id, tax_regime,
                    email, phone, address, notes, is_active, version, created_at, updated_at
             FROM contacts
             WHERE workspace_id = ?1 AND deleted_at IS NULL
               AND contact_type IN ('supplier', 'both')
             ORDER BY updated_at DESC"
        }
        _ => {
            "SELECT id, contact_type, icon, display_name, legal_name, tax_id, tax_regime,
                    email, phone, address, notes, is_active, version, created_at, updated_at
             FROM contacts
             WHERE workspace_id = ?1 AND deleted_at IS NULL
             ORDER BY updated_at DESC"
        }
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt
        .query_map(params![ctx.workspace_id], map_contact)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn get_base(conn: &Connection, ctx: &Ctx, id: &str) -> Result<ContactDto, ContactError> {
    conn.query_row(
        "SELECT id, contact_type, icon, display_name, legal_name, tax_id, tax_regime,
                email, phone, address, notes, is_active, version, created_at, updated_at
         FROM contacts
         WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
        params![ctx.workspace_id, id],
        map_contact,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => ContactError::NotFound(id.to_string()),
        other => ContactError::Sqlite(other),
    })
}

pub fn get(conn: &Connection, ctx: &Ctx, id: &str) -> Result<ContactDetailDto, ContactError> {
    let contact = get_base(conn, ctx, id)?;

    let mut q_stmt = conn.prepare(
        "SELECT id, quotation_type, icon, title, folio, updated_at
         FROM quotations
         WHERE workspace_id = ?1 AND contact_id = ?2 AND deleted_at IS NULL
         ORDER BY updated_at DESC",
    )?;
    let quotations = q_stmt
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

    let mut s_stmt = conn.prepare(
        "SELECT id, status, icon, sale_note_folio, total_with_tax_scaled, updated_at
         FROM sales
         WHERE workspace_id = ?1 AND contact_id = ?2 AND deleted_at IS NULL
         ORDER BY updated_at DESC",
    )?;
    let sales = s_stmt
        .query_map(params![ctx.workspace_id, id], |r| {
            let icon: Option<String> = r.get(2)?;
            let folio: String = r.get(3)?;
            let status: String = r.get(1)?;
            Ok(DocRef {
                module: "sales".to_string(),
                kind: Some(status),
                id: r.get(0)?,
                icon: icon.unwrap_or_else(|| "🧾".to_string()),
                title: folio,
                subtitle: None,
                updated_at: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ContactDetailDto {
        contact,
        quotations,
        sales,
    })
}

pub fn create(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    input: ContactInput,
) -> Result<ContactDetailDto, ContactError> {
    let id = new_id();
    let meta = meta_values(ctx);
    let icon = input.icon.unwrap_or_else(|| {
        if input.contact_type == "supplier" {
            "🏭".to_string()
        } else {
            "👤".to_string()
        }
    });
    let is_active = if input.is_active.unwrap_or(true) { 1 } else { 0 };

    tx.execute(
        "INSERT INTO contacts (
            id, workspace_id, contact_type, icon, display_name, legal_name,
            tax_id, tax_regime, email, phone, address, notes, is_active,
            created_by_user_id, created_at, updated_at, hlc_timestamp,
            version, device_id, sync_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6,
            ?7, ?8, ?9, ?10, ?11, ?12, ?13,
            ?14, ?15, ?15, ?16, 1, ?17, 'pending'
        )",
        params![
            id,
            ctx.workspace_id,
            input.contact_type,
            icon,
            input.display_name,
            input.legal_name,
            input.tax_id,
            input.tax_regime,
            input.email,
            input.phone,
            input.address,
            input.notes,
            is_active,
            ctx.user_id,
            meta.now,
            meta.hlc,
            meta.device_id,
        ],
    )?;

    let created = get(tx, ctx, &id)?;
    record_outbox(tx, ctx, "contacts", &id, "INSERT", &created.contact, 1)?;
    Ok(created)
}

pub fn update(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    id: &str,
    input: ContactInput,
) -> Result<ContactDetailDto, ContactError> {
    let meta = meta_values(ctx);
    let is_active = if input.is_active.unwrap_or(true) { 1 } else { 0 };

    let affected = tx.execute(
        "UPDATE contacts
         SET contact_type = ?1,
             icon = COALESCE(?2, icon),
             display_name = ?3,
             legal_name = ?4,
             tax_id = ?5,
             tax_regime = ?6,
             email = ?7,
             phone = ?8,
             address = ?9,
             notes = ?10,
             is_active = ?11,
             updated_at = ?12,
             hlc_timestamp = ?13,
             device_id = ?14,
             version = version + 1,
             sync_status = 'pending'
         WHERE workspace_id = ?15 AND id = ?16 AND deleted_at IS NULL",
        params![
            input.contact_type,
            input.icon,
            input.display_name,
            input.legal_name,
            input.tax_id,
            input.tax_regime,
            input.email,
            input.phone,
            input.address,
            input.notes,
            is_active,
            meta.now,
            meta.hlc,
            meta.device_id,
            ctx.workspace_id,
            id,
        ],
    )?;
    if affected == 0 {
        return Err(ContactError::NotFound(id.to_string()));
    }

    let updated = get(tx, ctx, id)?;
    record_outbox(
        tx,
        ctx,
        "contacts",
        id,
        "UPDATE",
        &updated.contact,
        updated.contact.version,
    )?;
    Ok(updated)
}

pub fn delete(tx: &Transaction<'_>, ctx: &Ctx, id: &str) -> Result<(), ContactError> {
    soft_delete(tx, ctx, "contacts", id)?;
    Ok(())
}
