use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pingu_foundation::now_ms;
use pingu_sync::{
    DeviceInfoDto, PullResponse, PulledEventDto, PushAckItem, PushRequest, PushResponse,
    RegisterDeviceRequest, RegisterDeviceResponse,
};
use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GatewayError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid path or parameter: {0}")]
    InvalidInput(String),
}

pub struct GatewayState {
    pub conn: Mutex<Connection>,
    pub blobs_dir: PathBuf,
    pub auth_token: Option<String>,
}

impl GatewayState {
    pub fn open(data_dir: impl AsRef<Path>, auth_token: Option<String>) -> Result<Self, GatewayError> {
        let dir = data_dir.as_ref();
        fs::create_dir_all(dir)?;
        let blobs_dir = dir.join("blobs");
        fs::create_dir_all(&blobs_dir)?;

        let db_path = dir.join("gateway.db");
        let conn = Connection::open(db_path)?;
        init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            blobs_dir,
            auth_token: auth_token
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty()),
        })
    }

    pub fn open_in_memory(
        blobs_dir: impl AsRef<Path>,
        auth_token: Option<String>,
    ) -> Result<Self, GatewayError> {
        fs::create_dir_all(blobs_dir.as_ref())?;
        let conn = Connection::open_in_memory()?;
        init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            blobs_dir: blobs_dir.as_ref().to_path_buf(),
            auth_token: auth_token
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty()),
        })
    }

    fn lock_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn init_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 5000;

        CREATE TABLE IF NOT EXISTS gateway_workspaces (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            created_at  INTEGER NOT NULL,
            updated_at  INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS gateway_devices (
            id           TEXT PRIMARY KEY,
            workspace_id TEXT NOT NULL,
            short_code   TEXT NOT NULL,
            name         TEXT NOT NULL,
            platform     TEXT NOT NULL,
            last_seen_at INTEGER NOT NULL,
            created_at   INTEGER NOT NULL,
            UNIQUE(workspace_id, short_code)
        );

        CREATE TABLE IF NOT EXISTS gateway_events (
            seq              INTEGER PRIMARY KEY AUTOINCREMENT,
            workspace_id     TEXT NOT NULL,
            outbox_id        TEXT NOT NULL UNIQUE,
            table_name       TEXT NOT NULL,
            record_id        TEXT NOT NULL,
            operation        TEXT NOT NULL,
            payload_json     TEXT NOT NULL,
            base_version     INTEGER NOT NULL,
            hlc_timestamp    TEXT NOT NULL,
            origin_device_id TEXT NOT NULL,
            created_at       INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_gw_events_pull
            ON gateway_events(workspace_id, seq);
        ",
    )
}

pub fn validate_segment(seg: &str) -> Result<&str, GatewayError> {
    if seg.is_empty()
        || seg.contains('/')
        || seg.contains('\\')
        || seg.contains("..")
        || !seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err(GatewayError::InvalidInput("Segmento inválido".into()));
    }
    Ok(seg)
}

fn list_devices_tx(
    conn: &Connection,
    workspace_id: &str,
    current_device_id: &str,
) -> Result<Vec<DeviceInfoDto>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, workspace_id, short_code, name, platform, last_seen_at, created_at
         FROM gateway_devices
         WHERE workspace_id = ?1
         ORDER BY short_code ASC, created_at ASC",
    )?;
    let rows = stmt
        .query_map(params![workspace_id], |r| {
            let id: String = r.get(0)?;
            Ok(DeviceInfoDto {
                is_current: id == current_device_id,
                id,
                workspace_id: r.get(1)?,
                short_code: r.get(2)?,
                name: r.get(3)?,
                platform: r.get(4)?,
                last_seen_at: r.get(5)?,
                created_at: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn next_short_code(conn: &Connection, workspace_id: &str) -> Result<String, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT short_code FROM gateway_devices WHERE workspace_id = ?1",
    )?;
    let existing: Vec<String> = stmt
        .query_map(params![workspace_id], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let used: std::collections::HashSet<String> = existing.into_iter().collect();

    for idx in 1..=999 {
        let candidate = format!("D{idx:02}");
        if !used.contains(&candidate) {
            return Ok(candidate);
        }
    }
    Ok(format!("D{}", now_ms() % 10000))
}

pub fn register_device(
    state: &GatewayState,
    workspace_id: &str,
    req: RegisterDeviceRequest,
) -> Result<RegisterDeviceResponse, GatewayError> {
    let mut conn = state.lock_conn();
    let tx = conn.transaction()?;
    let now = now_ms();
    let ws_name = req
        .workspace_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Espacio Compartido")
        .to_string();

    tx.execute(
        "INSERT INTO gateway_workspaces (id, name, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT(id) DO UPDATE SET
            name = CASE WHEN ?4 IS NOT NULL THEN excluded.name ELSE gateway_workspaces.name END,
            updated_at = excluded.updated_at",
        params![workspace_id, ws_name, now, req.workspace_name],
    )?;

    let existing_code: Option<String> = tx
        .query_row(
            "SELECT short_code FROM gateway_devices WHERE workspace_id = ?1 AND id = ?2",
            params![workspace_id, req.device_id],
            |r| r.get(0),
        )
        .optional()?;

    let assigned_short_code = if let Some(code) = existing_code {
        tx.execute(
            "UPDATE gateway_devices
             SET name = ?1, platform = ?2, last_seen_at = ?3
             WHERE id = ?4 AND workspace_id = ?5",
            params![req.name, req.platform, now, req.device_id, workspace_id],
        )?;
        code
    } else {
        let code = match req.preferred_short_code.as_deref() {
            Some(pref) => {
                let taken: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM gateway_devices WHERE workspace_id = ?1 AND short_code = ?2",
                    params![workspace_id, pref],
                    |r| r.get(0),
                )?;
                if taken == 0 {
                    pref.to_string()
                } else {
                    next_short_code(&tx, workspace_id)?
                }
            }
            None => next_short_code(&tx, workspace_id)?,
        };

        tx.execute(
            "INSERT INTO gateway_devices (
                id, workspace_id, short_code, name, platform, last_seen_at, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(id) DO UPDATE SET
                workspace_id = excluded.workspace_id,
                short_code = excluded.short_code,
                name = excluded.name,
                platform = excluded.platform,
                last_seen_at = excluded.last_seen_at",
            params![
                req.device_id,
                workspace_id,
                code,
                req.name,
                req.platform,
                now
            ],
        )?;
        code
    };

    let devices = list_devices_tx(&tx, workspace_id, &req.device_id)?;
    tx.commit()?;

    Ok(RegisterDeviceResponse {
        workspace_id: workspace_id.to_string(),
        assigned_short_code,
        devices,
    })
}

pub fn push_changes(
    state: &GatewayState,
    workspace_id: &str,
    req: PushRequest,
) -> Result<PushResponse, GatewayError> {
    let mut conn = state.lock_conn();
    let tx = conn.transaction()?;
    let now = now_ms();

    // Ensure device metadata stays fresh even during direct push
    let exists: Option<String> = tx
        .query_row(
            "SELECT short_code FROM gateway_devices WHERE workspace_id = ?1 AND id = ?2",
            params![workspace_id, req.device_id],
            |r| r.get(0),
        )
        .optional()?;
    if exists.is_some() {
        tx.execute(
            "UPDATE gateway_devices SET name = ?1, platform = ?2, last_seen_at = ?3
             WHERE workspace_id = ?4 AND id = ?5",
            params![req.device_name, req.platform, now, workspace_id, req.device_id],
        )?;
    }

    let mut acks = Vec::with_capacity(req.changes.len());
    for ch in req.changes {
        let payload_json = serde_json::to_string(&ch.payload)?;
        let existing_seq: Option<i64> = tx
            .query_row(
                "SELECT seq FROM gateway_events WHERE outbox_id = ?1",
                params![ch.outbox_id],
                |r| r.get(0),
            )
            .optional()?;

        let seq = if let Some(s) = existing_seq {
            s
        } else {
            tx.execute(
                "INSERT INTO gateway_events (
                    workspace_id, outbox_id, table_name, record_id, operation,
                    payload_json, base_version, hlc_timestamp, origin_device_id, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    workspace_id,
                    ch.outbox_id,
                    ch.table_name,
                    ch.record_id,
                    ch.operation,
                    payload_json,
                    ch.base_version,
                    ch.hlc_timestamp,
                    ch.origin_device_id,
                    now,
                ],
            )?;
            tx.last_insert_rowid()
        };

        acks.push(PushAckItem {
            outbox_id: ch.outbox_id,
            seq,
            status: "acked".to_string(),
            error: None,
        });
    }

    let server_seq: i64 = tx.query_row(
        "SELECT COALESCE(MAX(seq), 0) FROM gateway_events WHERE workspace_id = ?1",
        params![workspace_id],
        |r| r.get(0),
    )?;

    tx.commit()?;
    Ok(PushResponse { acks, server_seq })
}

pub fn pull_changes(
    state: &GatewayState,
    workspace_id: &str,
    after_seq: i64,
    limit: i64,
) -> Result<PullResponse, GatewayError> {
    let conn = state.lock_conn();
    let clamped_limit = limit.clamp(1, 500);
    let fetch_limit = clamped_limit + 1;

    let mut stmt = conn.prepare(
        "SELECT e.seq, e.outbox_id, e.table_name, e.record_id, e.operation,
                e.payload_json, e.base_version, e.hlc_timestamp, e.origin_device_id,
                COALESCE(d.name, e.origin_device_id)
         FROM gateway_events e
         LEFT JOIN gateway_devices d ON d.id = e.origin_device_id AND d.workspace_id = e.workspace_id
         WHERE e.workspace_id = ?1 AND e.seq > ?2
         ORDER BY e.seq ASC
         LIMIT ?3",
    )?;

    let mut events = stmt
        .query_map(params![workspace_id, after_seq, fetch_limit], |r| {
            let payload_str: String = r.get(5)?;
            let payload: serde_json::Value = serde_json::from_str(&payload_str)
                .unwrap_or(serde_json::Value::Null);
            Ok(PulledEventDto {
                seq: r.get(0)?,
                outbox_id: r.get(1)?,
                table_name: r.get(2)?,
                record_id: r.get(3)?,
                operation: r.get(4)?,
                payload,
                base_version: r.get(6)?,
                hlc_timestamp: r.get(7)?,
                origin_device_id: r.get(8)?,
                origin_device_name: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let has_more = events.len() > clamped_limit as usize;
    if has_more {
        events.truncate(clamped_limit as usize);
    }

    let next_cursor = events.last().map(|e| e.seq).unwrap_or(after_seq);
    let devices = list_devices_tx(&conn, workspace_id, "")?;

    Ok(PullResponse {
        events,
        next_cursor,
        has_more,
        devices,
    })
}

pub fn put_blob(
    state: &GatewayState,
    workspace_id: &str,
    filename: &str,
    bytes: &[u8],
) -> Result<(), GatewayError> {
    let ws = validate_segment(workspace_id)?;
    let name = validate_segment(filename)?;
    let ws_dir = state.blobs_dir.join(ws);
    fs::create_dir_all(&ws_dir)?;
    let target = ws_dir.join(name);
    if !target.exists() {
        fs::write(target, bytes)?;
    }
    Ok(())
}

pub fn get_blob(
    state: &GatewayState,
    workspace_id: &str,
    filename: &str,
) -> Result<Option<Vec<u8>>, GatewayError> {
    let ws = validate_segment(workspace_id)?;
    let name = validate_segment(filename)?;
    let target = state.blobs_dir.join(ws).join(name);
    if !target.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read(target)?))
}
