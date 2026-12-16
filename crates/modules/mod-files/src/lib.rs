use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use pingu_database::{meta_values, record_outbox, soft_delete, Ctx, DbError};
use pingu_foundation::new_id;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const MAX_FILE_BYTES: usize = 100 * 1024 * 1024; // 100 MB per project file

#[derive(Debug, Error)]
pub enum FileError {
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("File not found: {0}")]
    NotFound(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentFileDto {
    pub id: String,
    pub module_code: String,
    pub document_id: String,
    pub document_title: String,
    pub document_folio: Option<String>,
    pub quotation_type: Option<String>,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub relative_folder: String,
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256_hash: String,
    pub local_rel_path: String,
    pub local_exists: bool,
    pub cloud_key_hint: String,
    pub transfer_status: String,
    pub notes: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDocumentFileInput {
    pub module_code: String,
    pub document_id: String,
    pub relative_folder: Option<String>,
    pub file_name: String,
    pub mime_type: Option<String>,
    pub bytes_base64: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct FileFilterInput {
    pub module_code: Option<String>,
    pub document_id: Option<String>,
    pub quotation_type: Option<String>,
    pub category_id: Option<String>,
    pub contact_id: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesSummaryDto {
    pub total_files: i64,
    pub total_bytes: i64,
    pub synced_count: i64,
    pub pending_upload_count: i64,
    pub cloud_only_count: i64,
    pub linked_documents_count: i64,
}

fn sanitize_path_segment(raw: &str, fallback: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.trim().chars() {
        let safe = match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        };
        out.push(safe);
    }
    let trimmed = out.trim().trim_matches('.').trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return fallback.to_string();
    }
    let truncated: String = trimmed.chars().take(max_len).collect();
    let final_clean = truncated.trim().trim_matches('.').trim();
    if final_clean.is_empty() {
        fallback.to_string()
    } else {
        final_clean.to_string()
    }
}

pub fn sanitize_file_name(raw: &str) -> Result<String, FileError> {
    let clean = raw.trim();
    if clean.is_empty() || clean == "." || clean == ".." {
        return Err(FileError::InvalidInput("Nombre de archivo vacío.".into()));
    }
    if clean.contains('/') || clean.contains('\\') || clean.contains("..") {
        return Err(FileError::InvalidInput(
            "El nombre de archivo no puede contener rutas relativas.".into(),
        ));
    }
    let safe = sanitize_path_segment(clean, "", 180);
    if safe.is_empty() {
        return Err(FileError::InvalidInput("Nombre de archivo inválido.".into()));
    }
    Ok(safe)
}

pub fn normalize_relative_folder(raw: Option<&str>) -> Result<String, FileError> {
    let text = raw.unwrap_or("").trim().replace('\\', "/");
    if text.is_empty() {
        return Ok(String::new());
    }
    let mut segments = Vec::new();
    for part in text.split('/') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if p == "." || p == ".." {
            return Err(FileError::InvalidInput(
                "La subcarpeta no puede contener '.' ni '..'.".into(),
            ));
        }
        segments.push(sanitize_path_segment(p, "carpeta", 80));
    }
    Ok(segments.join("/"))
}

fn normalize_module_code(raw: &str) -> Result<&'static str, FileError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "quotations" => Ok("quotations"),
        "sales" => Ok("sales"),
        "catalog" => Ok("catalog"),
        "contacts" => Ok("contacts"),
        "tasks" => Ok("tasks"),
        other => Err(FileError::InvalidInput(format!(
            "Módulo no soportado para archivos: {other}"
        ))),
    }
}

fn infer_mime_type(file_name: &str, provided: Option<&str>) -> String {
    if let Some(m) = provided.map(str::trim).filter(|s| !s.is_empty()) {
        return m.to_string();
    }
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "stl" => "model/stl",
        "obj" => "model/obj",
        "3mf" => "model/3mf",
        "step" | "stp" => "application/step",
        "gcode" | "nc" => "text/x-gcode",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "pdf" => "application/pdf",
        "txt" | "md" | "csv" => "text/plain",
        "json" => "application/json",
        "zip" => "application/zip",
        "dxf" => "image/vnd.dxf",
        "ai" | "eps" => "application/postscript",
        "psd" => "image/vnd.adobe.photoshop",
        _ => "application/octet-stream",
    }
    .to_string()
}

pub fn project_folder_path(files_dir: &Path, module_code: &str, document_id: &str) -> PathBuf {
    let mod_seg = sanitize_path_segment(module_code, "misc", 40);
    let doc_seg = sanitize_path_segment(document_id, "doc", 64);
    files_dir.join(mod_seg).join(doc_seg)
}

pub fn local_file_path(files_dir: &Path, local_rel_path: &str) -> Result<PathBuf, FileError> {
    let rel = Path::new(local_rel_path);
    let mut joined = files_dir.to_path_buf();
    for comp in rel.components() {
        match comp {
            Component::Normal(s) => joined.push(s),
            _ => {
                return Err(FileError::InvalidInput(format!(
                    "Ruta local inválida: {local_rel_path}"
                )));
            }
        }
    }
    Ok(joined)
}

pub fn build_cloud_key_hint(
    conn: &Connection,
    ctx: &Ctx,
    module_code: &str,
    document_id: &str,
    relative_folder: &str,
    file_name: &str,
) -> Result<String, FileError> {
    let mut parts: Vec<String> = Vec::new();
    if module_code == "quotations" {
        let row: Option<(String, Option<String>, Option<String>, String, String)> = conn
            .query_row(
                "SELECT q.quotation_type, cat.name, c.display_name, q.folio, q.title
                 FROM quotations q
                 LEFT JOIN categories cat ON cat.id = q.category_id AND cat.deleted_at IS NULL
                 LEFT JOIN contacts c ON c.id = q.contact_id AND c.deleted_at IS NULL
                 WHERE q.workspace_id = ?1 AND q.id = ?2 AND q.deleted_at IS NULL",
                params![ctx.workspace_id, document_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?;
        if let Some((qtype, cat_name, contact_name, folio, title)) = row {
            let type_dir = match qtype.as_str() {
                "production" => "Produccion",
                "product_sale" => "Productos",
                "service" => "Servicios",
                other => other,
            };
            let cat_dir = sanitize_path_segment(
                cat_name.as_deref().unwrap_or("Sin_categoria"),
                "Sin_categoria",
                50,
            );
            let client_dir = sanitize_path_segment(
                contact_name.as_deref().unwrap_or("Sin_cliente"),
                "Sin_cliente",
                50,
            );
            let quote_dir = sanitize_path_segment(&format!("{folio}_{title}"), document_id, 72);
            parts.push("Cotizaciones".to_string());
            parts.push(type_dir.to_string());
            parts.push(cat_dir);
            parts.push(client_dir);
            parts.push(quote_dir);
        } else {
            parts.push("Cotizaciones".to_string());
            parts.push(sanitize_path_segment(document_id, "doc", 64));
        }
    } else {
        parts.push(sanitize_path_segment(module_code, "Otros", 40));
        parts.push(sanitize_path_segment(document_id, "doc", 64));
    }

    if !relative_folder.is_empty() {
        for seg in relative_folder.split('/').filter(|s| !s.is_empty()) {
            parts.push(seg.to_string());
        }
    }
    parts.push(file_name.to_string());
    Ok(parts.join("/"))
}

pub fn save_file(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    files_dir: &Path,
    input: SaveDocumentFileInput,
) -> Result<DocumentFileDto, FileError> {
    let module_code = normalize_module_code(&input.module_code)?;
    let document_id = input.document_id.trim();
    if document_id.is_empty() {
        return Err(FileError::InvalidInput("document_id es requerido.".into()));
    }
    if module_code == "quotations" {
        let exists: i64 = tx.query_row(
            "SELECT COUNT(*) FROM quotations WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, document_id],
            |r| r.get(0),
        )?;
        if exists == 0 {
            return Err(FileError::NotFound(format!(
                "No existe la cotización {document_id}"
            )));
        }
    }

    let relative_folder = normalize_relative_folder(input.relative_folder.as_deref())?;
    let file_name = sanitize_file_name(&input.file_name)?;
    let bytes = decode_base64(&input.bytes_base64)?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(FileError::InvalidInput(
            "El archivo supera el límite máximo permitido de 100 MB.".into(),
        ));
    }

    let mime_type = infer_mime_type(&file_name, input.mime_type.as_deref());
    let sha256_hash = sha256_hex(&bytes);
    let size_bytes = bytes.len() as i64;

    let mod_seg = sanitize_path_segment(module_code, "misc", 40);
    let doc_seg = sanitize_path_segment(document_id, "doc", 64);
    let local_rel_path = if relative_folder.is_empty() {
        format!("{mod_seg}/{doc_seg}/{file_name}")
    } else {
        format!("{mod_seg}/{doc_seg}/{relative_folder}/{file_name}")
    };

    let full_disk_path = local_file_path(files_dir, &local_rel_path)?;
    if let Some(parent) = full_disk_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&full_disk_path, &bytes)?;

    let cloud_key_hint =
        build_cloud_key_hint(tx, ctx, module_code, document_id, &relative_folder, &file_name)?;
    let sync_mode: String = tx
        .query_row(
            "SELECT sync_mode FROM workspaces WHERE id = ?1",
            params![ctx.workspace_id],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "local_only".to_string());
    let transfer_status = if sync_mode == "hybrid_cloud" {
        "pending_upload"
    } else {
        "local_only"
    };

    let meta = meta_values(ctx);
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let existing_id: Option<String> = tx
        .query_row(
            "SELECT id FROM document_files
             WHERE workspace_id = ?1 AND module_code = ?2 AND document_id = ?3
               AND relative_folder = ?4 AND file_name = ?5 AND deleted_at IS NULL
             LIMIT 1",
            params![
                ctx.workspace_id,
                module_code,
                document_id,
                relative_folder,
                file_name
            ],
            |r| r.get(0),
        )
        .optional()?;

    let (file_id, outbox_op) = if let Some(eid) = existing_id {
        tx.execute(
            "UPDATE document_files
             SET mime_type = ?1,
                 size_bytes = ?2,
                 sha256_hash = ?3,
                 local_rel_path = ?4,
                 cloud_key_hint = ?5,
                 transfer_status = ?6,
                 notes = COALESCE(?7, notes),
                 updated_at = ?8,
                 hlc_timestamp = ?9,
                 device_id = ?10,
                 version = version + 1,
                 sync_status = 'pending'
             WHERE workspace_id = ?11 AND id = ?12",
            params![
                mime_type,
                size_bytes,
                sha256_hash,
                local_rel_path,
                cloud_key_hint,
                transfer_status,
                notes,
                meta.now,
                meta.hlc,
                meta.device_id,
                ctx.workspace_id,
                eid,
            ],
        )?;
        (eid, "UPDATE")
    } else {
        let new_file_id = new_id();
        tx.execute(
            "INSERT INTO document_files (
                id, workspace_id, module_code, document_id, relative_folder, file_name,
                mime_type, size_bytes, sha256_hash, local_rel_path, cloud_key_hint,
                transfer_status, notes, created_by_user_id, created_at, updated_at,
                hlc_timestamp, version, device_id, sync_status
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6,
                ?7, ?8, ?9, ?10, ?11,
                ?12, ?13, ?14, ?15, ?15,
                ?16, 1, ?17, 'pending'
            )",
            params![
                new_file_id,
                ctx.workspace_id,
                module_code,
                document_id,
                relative_folder,
                file_name,
                mime_type,
                size_bytes,
                sha256_hash,
                local_rel_path,
                cloud_key_hint,
                transfer_status,
                notes,
                ctx.user_id,
                meta.now,
                meta.hlc,
                meta.device_id,
            ],
        )?;
        (new_file_id, "INSERT")
    };

    let dto = get_file(tx, ctx, files_dir, &file_id)?;
    let ver: i64 = tx.query_row(
        "SELECT version FROM document_files WHERE id = ?1",
        params![file_id],
        |r| r.get(0),
    )?;
    record_outbox(tx, ctx, "document_files", &file_id, outbox_op, &dto, ver)?;
    Ok(dto)
}

fn map_file_row(files_dir: &Path, r: &rusqlite::Row<'_>) -> rusqlite::Result<DocumentFileDto> {
    let local_rel_path: String = r.get(15)?;
    let local_exists = local_file_path(files_dir, &local_rel_path)
        .map(|p| p.exists())
        .unwrap_or(false);
    Ok(DocumentFileDto {
        id: r.get(0)?,
        module_code: r.get(1)?,
        document_id: r.get(2)?,
        document_title: r.get(3)?,
        document_folio: r.get(4)?,
        quotation_type: r.get(5)?,
        category_id: r.get(6)?,
        category_name: r.get(7)?,
        contact_id: r.get(8)?,
        contact_name: r.get(9)?,
        relative_folder: r.get(10)?,
        file_name: r.get(11)?,
        mime_type: r.get(12)?,
        size_bytes: r.get(13)?,
        sha256_hash: r.get(14)?,
        local_rel_path,
        local_exists,
        cloud_key_hint: r.get(16)?,
        transfer_status: r.get(17)?,
        notes: r.get(18)?,
        created_at: r.get(19)?,
        updated_at: r.get(20)?,
    })
}

const FILE_SELECT_SQL: &str = "
    SELECT f.id, f.module_code, f.document_id,
           COALESCE(q.title, f.document_id) AS document_title,
           q.folio AS document_folio,
           q.quotation_type,
           q.category_id,
           cat.name AS category_name,
           q.contact_id,
           c.display_name AS contact_name,
           f.relative_folder, f.file_name, f.mime_type, f.size_bytes,
           f.sha256_hash, f.local_rel_path, f.cloud_key_hint, f.transfer_status,
           f.notes, f.created_at, f.updated_at
    FROM document_files f
    LEFT JOIN quotations q ON f.module_code = 'quotations' AND q.id = f.document_id AND q.deleted_at IS NULL
    LEFT JOIN categories cat ON cat.id = q.category_id AND cat.deleted_at IS NULL
    LEFT JOIN contacts c ON c.id = q.contact_id AND c.deleted_at IS NULL
";

pub fn get_file(
    conn: &Connection,
    ctx: &Ctx,
    files_dir: &Path,
    file_id: &str,
) -> Result<DocumentFileDto, FileError> {
    let sql = format!(
        "{FILE_SELECT_SQL}
         WHERE f.workspace_id = ?1 AND f.id = ?2 AND f.deleted_at IS NULL"
    );
    conn.query_row(&sql, params![ctx.workspace_id, file_id], |r| {
        map_file_row(files_dir, r)
    })
    .optional()?
    .ok_or_else(|| FileError::NotFound(file_id.to_string()))
}

pub fn list_files(
    conn: &Connection,
    ctx: &Ctx,
    files_dir: &Path,
    filter: FileFilterInput,
) -> Result<Vec<DocumentFileDto>, FileError> {
    let sql = format!(
        "{FILE_SELECT_SQL}
         WHERE f.workspace_id = ?1 AND f.deleted_at IS NULL
         ORDER BY COALESCE(q.quotation_type, ''), COALESCE(cat.name, 'zzz'), COALESCE(c.display_name, 'zzz'),
                  COALESCE(q.title, f.document_id), f.relative_folder ASC, f.file_name ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let all = stmt
        .query_map(params![ctx.workspace_id], |r| map_file_row(files_dir, r))?
        .collect::<Result<Vec<_>, _>>()?;

    let mod_f = filter
        .module_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let doc_f = filter
        .document_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let qtype_f = filter
        .quotation_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let cat_f = filter
        .category_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let contact_f = filter
        .contact_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let search_f = filter
        .search
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let filtered = all
        .into_iter()
        .filter(|f| {
            if let Some(m) = mod_f {
                if f.module_code != m {
                    return false;
                }
            }
            if let Some(d) = doc_f {
                if f.document_id != d {
                    return false;
                }
            }
            if let Some(qt) = qtype_f {
                if f.quotation_type.as_deref() != Some(qt) {
                    return false;
                }
            }
            if let Some(cat) = cat_f {
                if cat == "__none__" {
                    if f.category_id.is_some() {
                        return false;
                    }
                } else if f.category_id.as_deref() != Some(cat) {
                    return false;
                }
            }
            if let Some(cid) = contact_f {
                if cid == "__none__" {
                    if f.contact_id.is_some() {
                        return false;
                    }
                } else if f.contact_id.as_deref() != Some(cid) {
                    return false;
                }
            }
            if let Some(ref q) = search_f {
                let hay = format!(
                    "{} {} {} {} {} {} {}",
                    f.file_name,
                    f.relative_folder,
                    f.document_title,
                    f.document_folio.as_deref().unwrap_or(""),
                    f.category_name.as_deref().unwrap_or(""),
                    f.contact_name.as_deref().unwrap_or(""),
                    f.cloud_key_hint
                )
                .to_ascii_lowercase();
                if !hay.contains(q) {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(filtered)
}

pub fn summary(
    conn: &Connection,
    ctx: &Ctx,
    files_dir: &Path,
) -> Result<FilesSummaryDto, FileError> {
    let files = list_files(conn, ctx, files_dir, FileFilterInput::default())?;
    let mut total_bytes = 0i64;
    let mut synced_count = 0i64;
    let mut pending_upload_count = 0i64;
    let mut cloud_only_count = 0i64;
    let mut docs = HashSet::new();

    for f in &files {
        total_bytes += f.size_bytes;
        docs.insert((f.module_code.as_str(), f.document_id.as_str()));
        if f.transfer_status == "synced" {
            synced_count += 1;
        }
        if f.transfer_status == "pending_upload" {
            pending_upload_count += 1;
        }
        if !f.local_exists || f.transfer_status == "pending_download" {
            cloud_only_count += 1;
        }
    }

    Ok(FilesSummaryDto {
        total_files: files.len() as i64,
        total_bytes,
        synced_count,
        pending_upload_count,
        cloud_only_count,
        linked_documents_count: docs.len() as i64,
    })
}

pub fn delete_file(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    files_dir: &Path,
    file_id: &str,
) -> Result<(), FileError> {
    let rel_path: Option<String> = tx
        .query_row(
            "SELECT local_rel_path FROM document_files
             WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
            params![ctx.workspace_id, file_id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(rel) = rel_path else {
        return Err(FileError::NotFound(file_id.to_string()));
    };

    soft_delete(tx, ctx, "document_files", file_id)?;
    if let Ok(full) = local_file_path(files_dir, &rel) {
        if full.exists() {
            let _ = fs::remove_file(full);
        }
    }
    Ok(())
}

// ---------- Base64 & SHA-256 helpers ----------

pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        out.push(TABLE[b0 >> 2] as char);
        out.push(TABLE[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[b2 & 0x3f] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, FileError> {
    let raw = match input.split_once(";base64,") {
        Some((_, b64)) => b64,
        None => input,
    };
    let clean: Vec<u8> = raw
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return Err(FileError::InvalidInput("Datos base64 incompletos.".into()));
    }

    let val = |b: u8| -> Result<Option<u8>, FileError> {
        match b {
            b'A'..=b'Z' => Ok(Some(b - b'A')),
            b'a'..=b'z' => Ok(Some(b - b'a' + 26)),
            b'0'..=b'9' => Ok(Some(b - b'0' + 52)),
            b'+' => Ok(Some(62)),
            b'/' => Ok(Some(63)),
            b'=' => Ok(None),
            _ => Err(FileError::InvalidInput("Carácter base64 inválido.".into())),
        }
    };

    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0])?.ok_or_else(|| FileError::InvalidInput("Padding base64 inválido.".into()))?;
        let b = val(chunk[1])?.ok_or_else(|| FileError::InvalidInput("Padding base64 inválido.".into()))?;
        let c = val(chunk[2])?;
        let d = val(chunk[3])?;
        out.push((a << 2) | (b >> 4));
        if let Some(cv) = c {
            out.push(((b & 0x0f) << 4) | (cv >> 2));
            if let Some(dv) = d {
                out.push(((cv & 0x03) << 6) | dv);
            }
        }
    }
    Ok(out)
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pingu_contacts::{create as create_contact, ContactInput};
    use pingu_database::{load_ctx, migrate, open_in_memory, seed_if_empty};
    use pingu_foundation::{RoundingMode, RoundingTarget};
    use pingu_quotations::{
        create as create_quotation, create_category, save as save_quotation, QuotationDraft,
    };

    #[test]
    fn save_filter_and_delete_quotation_project_files() {
        let temp_dir = std::env::temp_dir().join(format!("pingu-files-test-{}", new_id()));
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        seed_if_empty(&mut conn).unwrap();
        let ctx = load_ctx(&conn).unwrap();

        let (q_id, cat_id, contact_id) = {
            let tx = conn.transaction().unwrap();
            let cat = create_category(&tx, &ctx, "Impresión 3D", Some("production")).unwrap();
            let contact = create_contact(
                &tx,
                &ctx,
                ContactInput {
                    contact_type: "customer".into(),
                    icon: None,
                    display_name: "Hotel Katuxlan".into(),
                    legal_name: None,
                    tax_id: None,
                    tax_regime: None,
                    email: None,
                    phone: None,
                    address: None,
                    notes: None,
                    is_active: Some(true),
                },
            )
            .unwrap();
            let q = create_quotation(&tx, &ctx, "production", Some(&contact.contact.id)).unwrap();
            let saved_q = save_quotation(
                &tx,
                &ctx,
                QuotationDraft {
                    id: q.id.clone(),
                    quotation_type: "production".into(),
                    icon: Some("🔑".into()),
                    title: "Llaveros".into(),
                    description: None,
                    contact_id: Some(contact.contact.id.clone()),
                    category_id: Some(cat.id.clone()),
                    is_template: false,
                    status: "ready".into(),
                    batch_qty_scaled: 10_000,
                    batch_unit_label: "pieza".into(),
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
                    labor_lines: vec![],
                    machine_lines: vec![],
                    external_services: vec![],
                },
            )
            .unwrap();
            tx.commit().unwrap();
            (saved_q.id, cat.id, contact.contact.id)
        };

        let saved_file = {
            let tx = conn.transaction().unwrap();
            let dto = save_file(
                &tx,
                &ctx,
                &temp_dir,
                SaveDocumentFileInput {
                    module_code: "quotations".into(),
                    document_id: q_id.clone(),
                    relative_folder: Some("STLs/V2".into()),
                    file_name: "llavero_base.stl".into(),
                    mime_type: None,
                    bytes_base64: base64_encode(b"solid llavero"),
                    notes: Some("Archivo principal".into()),
                },
            )
            .unwrap();
            tx.commit().unwrap();
            dto
        };

        assert!(saved_file.local_exists);
        assert_eq!(saved_file.relative_folder, "STLs/V2");
        assert!(saved_file
            .cloud_key_hint
            .starts_with("Cotizaciones/Produccion/Impresión 3D/Hotel Katuxlan/"));
        assert!(saved_file
            .cloud_key_hint
            .ends_with("/STLs/V2/llavero_base.stl"));
        assert_eq!(saved_file.category_id.as_deref(), Some(cat_id.as_str()));
        assert_eq!(saved_file.contact_id.as_deref(), Some(contact_id.as_str()));

        // Reject path traversal
        {
            let tx = conn.transaction().unwrap();
            assert!(save_file(
                &tx,
                &ctx,
                &temp_dir,
                SaveDocumentFileInput {
                    module_code: "quotations".into(),
                    document_id: q_id.clone(),
                    relative_folder: Some("../escape".into()),
                    file_name: "bad.txt".into(),
                    mime_type: None,
                    bytes_base64: base64_encode(b"bad"),
                    notes: None,
                },
            )
            .is_err());
        }

        // Filters
        let by_cat = list_files(
            &conn,
            &ctx,
            &temp_dir,
            FileFilterInput {
                category_id: Some(cat_id),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(by_cat.len(), 1);

        let sum = summary(&conn, &ctx, &temp_dir).unwrap();
        assert_eq!(sum.total_files, 1);
        assert_eq!(sum.linked_documents_count, 1);

        // Delete removes DB row and local file
        {
            let tx = conn.transaction().unwrap();
            delete_file(&tx, &ctx, &temp_dir, &saved_file.id).unwrap();
            tx.commit().unwrap();
        }
        assert!(list_files(&conn, &ctx, &temp_dir, FileFilterInput::default())
            .unwrap()
            .is_empty());
        assert!(!local_file_path(&temp_dir, &saved_file.local_rel_path)
            .unwrap()
            .exists());

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
