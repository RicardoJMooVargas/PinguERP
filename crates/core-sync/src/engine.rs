use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use pingu_database::{record_outbox, Ctx, DbError};
use pingu_foundation::{new_id, now_ms, Hlc};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use thiserror::Error;

use crate::devices::{
    get_current_device, read_raw_sync_credentials, rebind_workspace_for_join,
    update_current_device_short_code, upsert_peer_devices, DeviceError, RebindCloudConfig,
};
use crate::protocol::{
    DeviceInfoDto, JoinWorkspaceInput, PullResponse, PulledEventDto, PushRequest, PushResponse,
    RegisterDeviceRequest, RegisterDeviceResponse, RemoteWorkspaceSummaryDto, S3BatchFile,
    S3WorkspaceMeta, SyncChangeDto, SyncConflictDto, SyncRunReport, SyncStatusDto,
    TestSyncConnectionInput,
};
use crate::s3::{normalize_s3_prefix, S3Client, S3Config, DEFAULT_S3_REGION};
use crate::snapshot::{
    apply_remote_event, extract_document_file_ref, extract_image_filename,
    is_parent_owned_child_table, is_synced_entity_table, read_canonical_record,
    table_sync_order_rank, ApplyOutcome, SnapshotError,
};

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Database error: {0}")]
    Db(#[from] DbError),
    #[error("Device error: {0}")]
    Device(#[from] DeviceError),
    #[error("Snapshot error: {0}")]
    Snapshot(#[from] SnapshotError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Server error ({0}): {1}")]
    Server(u16, String),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub fn get_sync_status(conn: &Connection, ctx: &Ctx) -> Result<SyncStatusDto, SyncError> {
    let sync_mode: String = conn.query_row(
        "SELECT sync_mode FROM workspaces WHERE id = ?1 AND deleted_at IS NULL",
        params![ctx.workspace_id],
        |r| r.get(0),
    )?;
    let (current_device_name, current_device_short_code): (String, String) = conn.query_row(
        "SELECT name, short_code FROM devices WHERE workspace_id = ?1 AND id = ?2",
        params![ctx.workspace_id, ctx.device_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let pending_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sync_outbox
         WHERE workspace_id = ?1 AND status IN ('pending', 'in_flight')",
        params![ctx.workspace_id],
        |r| r.get(0),
    )?;
    let open_conflicts_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sync_conflicts
         WHERE workspace_id = ?1 AND resolution_status = 'open'",
        params![ctx.workspace_id],
        |r| r.get(0),
    )?;
    let state_row: Option<(Option<i64>, Option<String>, i64)> = conn
        .query_row(
            "SELECT last_successful_sync_at, last_error, is_syncing
             FROM sync_state WHERE workspace_id = ?1",
            params![ctx.workspace_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;

    let (last_successful_sync_at, last_error, is_syncing_num) =
        state_row.unwrap_or((None, None, 0));

    Ok(SyncStatusDto {
        sync_mode,
        is_syncing: is_syncing_num != 0,
        pending_count,
        open_conflicts_count,
        last_successful_sync_at,
        last_error,
        current_device_name,
        current_device_short_code,
    })
}

pub fn list_open_conflicts(
    conn: &Connection,
    ctx: &Ctx,
) -> Result<Vec<SyncConflictDto>, SyncError> {
    let mut stmt = conn.prepare(
        "SELECT id, table_name, record_id, local_payload_json, remote_payload_json,
                local_hlc, remote_hlc, conflict_reason, created_at
         FROM sync_conflicts
         WHERE workspace_id = ?1 AND resolution_status = 'open'
         ORDER BY created_at DESC",
    )?;
    let rows = stmt
        .query_map(params![ctx.workspace_id], |r| {
            Ok(SyncConflictDto {
                id: r.get(0)?,
                table_name: r.get(1)?,
                record_id: r.get(2)?,
                local_payload_json: r.get(3)?,
                remote_payload_json: r.get(4)?,
                local_hlc: r.get(5)?,
                remote_hlc: r.get(6)?,
                conflict_reason: r.get(7)?,
                created_at: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn resolve_conflict(
    tx: &Transaction<'_>,
    ctx: &Ctx,
    conflict_id: &str,
    resolution: &str,
) -> Result<(), SyncError> {
    let (table_name, record_id, remote_json, remote_hlc): (String, String, String, String) = tx
        .query_row(
            "SELECT table_name, record_id, remote_payload_json, remote_hlc
             FROM sync_conflicts
             WHERE workspace_id = ?1 AND id = ?2 AND resolution_status = 'open'",
            params![ctx.workspace_id, conflict_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(|_| SyncError::Config(format!("Conflicto no encontrado: {conflict_id}")))?;

    let now = now_ms();
    match resolution {
        "local" => {
            if let Some(snap) = read_canonical_record(tx, &ctx.workspace_id, &table_name, &record_id)? {
                let hlc = pingu_foundation::Hlc::next(&ctx.device_id);
                let sql = if table_name == "workspaces" {
                    "UPDATE workspaces SET version = version + 1, updated_at = ?1, hlc_timestamp = ?2, device_id = ?3, sync_status = 'pending' WHERE id = ?4".to_string()
                } else {
                    format!("UPDATE {table_name} SET version = version + 1, updated_at = ?1, hlc_timestamp = ?2, device_id = ?3, sync_status = 'pending' WHERE workspace_id = ?4 AND id = ?5")
                };
                if table_name == "workspaces" {
                    tx.execute(&sql, params![now, hlc, ctx.device_id, ctx.workspace_id])?;
                } else {
                    tx.execute(&sql, params![now, hlc, ctx.device_id, ctx.workspace_id, record_id])?;
                }
                let next_ver: i64 = tx.query_row(
                    &format!("SELECT version FROM {table_name} WHERE id = ?1"),
                    params![record_id],
                    |r| r.get(0),
                )?;
                let refreshed =
                    read_canonical_record(tx, &ctx.workspace_id, &table_name, &record_id)?.unwrap_or(snap);
                record_outbox(tx, ctx, &table_name, &record_id, "UPDATE", &refreshed, next_ver)?;
            }
            tx.execute(
                "UPDATE sync_conflicts
                 SET resolution_status = 'resolved_local',
                     resolved_by_user_id = ?1,
                     resolved_at = ?2
                 WHERE id = ?3",
                params![ctx.user_id, now, conflict_id],
            )?;
        }
        "remote" => {
            let remote_payload: serde_json::Value = serde_json::from_str(&remote_json)?;
            let ev = PulledEventDto {
                seq: 0,
                outbox_id: conflict_id.to_string(),
                table_name: table_name.clone(),
                record_id: record_id.clone(),
                operation: if remote_payload.get("deleted_at").and_then(|v| v.as_i64()).is_some() {
                    "DELETE".to_string()
                } else {
                    "UPDATE".to_string()
                },
                payload: remote_payload,
                base_version: 1,
                hlc_timestamp: remote_hlc,
                origin_device_id: "remote".to_string(),
                origin_device_name: "Remoto".to_string(),
            };
            let _ = tx.execute_batch("PRAGMA defer_foreign_keys = ON;");
            apply_remote_event(tx, ctx, &ev, true)?;

            // Acknowledge any pending local outbox items for this record so we don't re-push old local state
            tx.execute(
                "UPDATE sync_outbox SET status = 'acked'
                 WHERE workspace_id = ?1 AND table_name = ?2 AND record_id = ?3 AND status = 'pending'",
                params![ctx.workspace_id, table_name, record_id],
            )?;
            tx.execute(
                "UPDATE sync_conflicts
                 SET resolution_status = 'resolved_remote',
                     resolved_by_user_id = ?1,
                     resolved_at = ?2
                 WHERE id = ?3",
                params![ctx.user_id, now, conflict_id],
            )?;
        }
        other => {
            return Err(SyncError::Config(format!(
                "Resolución inválida: {other} (usa 'local' o 'remote')"
            )))
        }
    }

    Ok(())
}

fn with_bearer(
    req: reqwest::RequestBuilder,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    match token.map(|t| t.trim()).filter(|t| !t.is_empty()) {
        Some(t) => req.bearer_auth(t),
        None => req,
    }
}

async fn check_status(resp: reqwest::Response) -> Result<reqwest::Response, SyncError> {
    let status = resp.status();
    if status.is_success() {
        Ok(resp)
    } else {
        let code = status.as_u16();
        let body = resp.text().await.unwrap_or_default();
        Err(SyncError::Server(code, body))
    }
}

pub async fn test_connection(
    http: &reqwest::Client,
    endpoint: &str,
    token: Option<&str>,
) -> Result<(), SyncError> {
    test_connection_with_input(
        http,
        TestSyncConnectionInput {
            sync_provider: Some("gateway".to_string()),
            cloud_endpoint: Some(endpoint.to_string()),
            sync_token: token.map(str::to_string),
            ..Default::default()
        },
    )
    .await
}

pub async fn test_connection_with_input(
    http: &reqwest::Client,
    input: TestSyncConnectionInput,
) -> Result<(), SyncError> {
    let provider = resolve_provider(input.sync_provider.as_deref(), input.s3_bucket.as_deref());
    if provider == "s3" {
        let cfg = S3Config {
            endpoint: input.cloud_endpoint.unwrap_or_default(),
            bucket: input.s3_bucket.unwrap_or_default(),
            region: input
                .s3_region
                .unwrap_or_else(|| DEFAULT_S3_REGION.to_string()),
            prefix: normalize_s3_prefix(input.s3_prefix.as_deref())?,
            access_key: input.s3_access_key.unwrap_or_default(),
            secret_key: input.s3_secret_key.unwrap_or_default(),
        };
        let client = S3Client::new(http, cfg)?;
        client.test_connection().await
    } else {
        let endpoint = input.cloud_endpoint.unwrap_or_default();
        let base = endpoint.trim().trim_end_matches('/');
        if base.is_empty() {
            return Err(SyncError::Config(
                "La URL del servidor de sincronización está vacía.".into(),
            ));
        }
        let url = format!("{base}/api/v1/health");
        let resp = with_bearer(http.get(url), input.sync_token.as_deref())
            .send()
            .await?;
        let _ = check_status(resp).await?;
        Ok(())
    }
}

pub async fn list_s3_workspaces(
    http: &reqwest::Client,
    input: TestSyncConnectionInput,
) -> Result<Vec<RemoteWorkspaceSummaryDto>, SyncError> {
    let cfg = S3Config {
        endpoint: input.cloud_endpoint.unwrap_or_default(),
        bucket: input.s3_bucket.unwrap_or_default(),
        region: input
            .s3_region
            .unwrap_or_else(|| DEFAULT_S3_REGION.to_string()),
        prefix: normalize_s3_prefix(input.s3_prefix.as_deref())?,
        access_key: input.s3_access_key.unwrap_or_default(),
        secret_key: input.s3_secret_key.unwrap_or_default(),
    };
    let client = S3Client::new(http, cfg)?;
    let ws_root = format!("{}/workspaces/", client.config().prefix);
    let keys = client.list_keys(&ws_root).await?;

    let mut device_counts = BTreeMap::<String, usize>::new();
    for key in keys {
        let Some(rel) = key.strip_prefix(&ws_root) else {
            continue;
        };
        let mut parts = rel.splitn(2, '/');
        let Some(ws_id) = parts.next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let rest = parts.next().unwrap_or("");
        let entry = device_counts.entry(ws_id.to_string()).or_insert(0);
        if rest.starts_with("devices/") && rest.ends_with(".json") {
            *entry += 1;
        }
    }

    let mut out = Vec::with_capacity(device_counts.len());
    for (ws_id, device_count) in device_counts {
        let meta = client
            .get_json::<S3WorkspaceMeta>(&client.workspace_key(&ws_id, "meta.json"))
            .await
            .ok()
            .flatten();
        let (name, updated_at) = match meta {
            Some(m) => (m.name, m.updated_at),
            None => ("Espacio en la nube".to_string(), 0),
        };
        out.push(RemoteWorkspaceSummaryDto {
            workspace_id: ws_id,
            name,
            device_count,
            updated_at,
        });
    }

    out.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.workspace_id.cmp(&b.workspace_id))
    });
    Ok(out)
}

fn resolve_provider<'a>(explicit: Option<&'a str>, s3_bucket: Option<&str>) -> &'a str {
    match explicit {
        Some("s3") => "s3",
        Some("gateway") => "gateway",
        _ => {
            if s3_bucket
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
            {
                "s3"
            } else {
                "gateway"
            }
        }
    }
}

pub async fn register_device_remote(
    http: &reqwest::Client,
    endpoint: &str,
    token: Option<&str>,
    workspace_id: &str,
    req_body: &RegisterDeviceRequest,
) -> Result<RegisterDeviceResponse, SyncError> {
    let base = endpoint.trim().trim_end_matches('/');
    let url = format!("{base}/api/v1/workspaces/{workspace_id}/devices/register");
    let resp = with_bearer(http.post(url).json(req_body), token)
        .send()
        .await?;
    let resp = check_status(resp).await?;
    Ok(resp.json::<RegisterDeviceResponse>().await?)
}

pub async fn join_cloud_workspace(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx_mutex: &Mutex<Ctx>,
    attachments_dir: &Path,
    target_workspace_id: &str,
    cloud_endpoint: &str,
    sync_token: Option<&str>,
    auto_sync_interval_secs: i64,
) -> Result<SyncRunReport, SyncError> {
    join_cloud_workspace_with_input(
        http,
        conn_mutex,
        ctx_mutex,
        attachments_dir,
        JoinWorkspaceInput {
            target_workspace_id: target_workspace_id.to_string(),
            sync_provider: Some("gateway".to_string()),
            cloud_endpoint: cloud_endpoint.to_string(),
            sync_token: sync_token.map(str::to_string),
            s3_bucket: None,
            s3_region: None,
            s3_prefix: None,
            s3_access_key: None,
            s3_secret_key: None,
            auto_sync_interval_secs: Some(auto_sync_interval_secs),
        },
    )
    .await
}

pub async fn join_cloud_workspace_with_input(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx_mutex: &Mutex<Ctx>,
    attachments_dir: &Path,
    input: JoinWorkspaceInput,
) -> Result<SyncRunReport, SyncError> {
    let target_ws = input.target_workspace_id.trim().to_string();
    if target_ws.is_empty() {
        return Err(SyncError::Config("Workspace ID inválido.".into()));
    }
    let clean_endpoint = input
        .cloud_endpoint
        .trim()
        .trim_end_matches('/')
        .to_string();
    if clean_endpoint.is_empty() {
        return Err(SyncError::Config(
            "Especifica la URL / Endpoint de sincronización.".into(),
        ));
    }
    let provider = resolve_provider(input.sync_provider.as_deref(), input.s3_bucket.as_deref());
    let interval = input.auto_sync_interval_secs.unwrap_or(30).clamp(10, 3600);

    let (old_ctx, dev) = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let ctx = ctx_mutex.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let dev = get_current_device(&conn, &ctx)?;
        (ctx, dev)
    };

    let req_body = RegisterDeviceRequest {
        device_id: dev.id.clone(),
        name: dev.name.clone(),
        platform: dev.platform.clone(),
        preferred_short_code: None,
        workspace_name: None,
    };

    let (reg, rebind_cfg) = if provider == "s3" {
        let cfg = S3Config {
            endpoint: clean_endpoint.clone(),
            bucket: input.s3_bucket.clone().unwrap_or_default(),
            region: input
                .s3_region
                .clone()
                .unwrap_or_else(|| DEFAULT_S3_REGION.to_string()),
            prefix: normalize_s3_prefix(input.s3_prefix.as_deref())?,
            access_key: input.s3_access_key.clone().unwrap_or_default(),
            secret_key: input.s3_secret_key.clone().unwrap_or_default(),
        };
        let s3 = S3Client::new(http, cfg.clone())?;

        // Check workspace exists in the configured bucket/prefix
        let has_meta = s3
            .get_bytes(&s3.workspace_key(&target_ws, "meta.json"))
            .await?
            .is_some();
        let dev_keys = s3
            .list_keys(&s3.workspace_key(&target_ws, "devices/"))
            .await?;
        if !has_meta && dev_keys.is_empty() {
            return Err(SyncError::Config(format!(
                "No se encontró el espacio '{target_ws}' dentro de s3://{}/{} (verifica el Workspace ID y la carpeta de sincronización).",
                s3.config().bucket,
                s3.config().prefix
            )));
        }

        let reg = register_device_s3(&s3, &target_ws, None, &req_body).await?;
        let validated = s3.config().clone();
        let rcfg = RebindCloudConfig {
            sync_provider: "s3".to_string(),
            cloud_endpoint: validated.endpoint,
            sync_token: input.sync_token.clone(),
            s3_bucket: Some(validated.bucket),
            s3_region: validated.region,
            s3_prefix: validated.prefix,
            s3_access_key: Some(validated.access_key),
            s3_secret_key: Some(validated.secret_key),
            auto_sync_interval_secs: interval,
        };
        (reg, rcfg)
    } else {
        let reg = register_device_remote(
            http,
            &clean_endpoint,
            input.sync_token.as_deref(),
            &target_ws,
            &req_body,
        )
        .await?;
        let rcfg = RebindCloudConfig {
            sync_provider: "gateway".to_string(),
            cloud_endpoint: clean_endpoint,
            sync_token: input.sync_token.clone(),
            s3_bucket: None,
            s3_region: DEFAULT_S3_REGION.to_string(),
            s3_prefix: normalize_s3_prefix(None)?,
            s3_access_key: None,
            s3_secret_key: None,
            auto_sync_interval_secs: interval,
        };
        (reg, rcfg)
    };

    {
        let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        let new_ctx = rebind_workspace_for_join(
            &tx,
            &old_ctx,
            &reg.workspace_id,
            &reg.assigned_short_code,
            &rebind_cfg,
        )?;
        upsert_peer_devices(&tx, &new_ctx, &reg.devices)?;
        tx.commit()?;
        let mut ctx_guard = ctx_mutex.lock().unwrap_or_else(|e| e.into_inner());
        *ctx_guard = new_ctx;
    }

    let report = sync_now(http, conn_mutex, ctx_mutex, attachments_dir).await?;
    {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let ws_id = ctx_mutex
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .workspace_id
            .clone();
        conn.execute(
            "UPDATE workspaces SET onboarding_completed = 1 WHERE id = ?1",
            params![ws_id],
        )?;
    }
    Ok(report)
}

fn category_parent_rank(ev: &PulledEventDto) -> u8 {
    if ev.table_name != "categories" {
        return 0;
    }
    match ev.payload.get("parent_id").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => 1,
        _ => 0,
    }
}

fn sort_pulled_events(events: &mut [PulledEventDto]) {
    events.sort_by(|a, b| {
        table_sync_order_rank(&a.table_name)
            .cmp(&table_sync_order_rank(&b.table_name))
            .then_with(|| category_parent_rank(a).cmp(&category_parent_rank(b)))
            .then_with(|| a.hlc_timestamp.cmp(&b.hlc_timestamp))
    });
}

fn mark_syncing(conn: &Connection, workspace_id: &str, syncing: bool) {
    let _ = conn.execute(
        "INSERT INTO sync_state (workspace_id, is_syncing)
         VALUES (?1, ?2)
         ON CONFLICT(workspace_id) DO UPDATE SET is_syncing = excluded.is_syncing",
        params![workspace_id, if syncing { 1 } else { 0 }],
    );
}

fn record_sync_result(
    conn: &Connection,
    workspace_id: &str,
    err: Option<&str>,
) {
    let now = now_ms();
    match err {
        None => {
            let _ = conn.execute(
                "INSERT INTO sync_state (workspace_id, last_successful_sync_at, last_error, is_syncing)
                 VALUES (?1, ?2, NULL, 0)
                 ON CONFLICT(workspace_id) DO UPDATE SET
                    last_successful_sync_at = excluded.last_successful_sync_at,
                    last_error = NULL,
                    is_syncing = 0",
                params![workspace_id, now],
            );
        }
        Some(msg) => {
            let _ = conn.execute(
                "INSERT INTO sync_state (workspace_id, last_error, is_syncing)
                 VALUES (?1, ?2, 0)
                 ON CONFLICT(workspace_id) DO UPDATE SET
                    last_error = excluded.last_error,
                    is_syncing = 0",
                params![workspace_id, msg],
            );
        }
    }
}

pub async fn sync_now(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx_mutex: &Mutex<Ctx>,
    attachments_dir: &Path,
) -> Result<SyncRunReport, SyncError> {
    let ctx = ctx_mutex.lock().unwrap_or_else(|e| e.into_inner()).clone();

    let (raw, cur_dev) = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let raw = read_raw_sync_credentials(&conn, &ctx.workspace_id)?;
        let dev = get_current_device(&conn, &ctx)?;
        if raw.sync_mode != "hybrid_cloud" {
            let status = get_sync_status(&conn, &ctx)?;
            return Ok(SyncRunReport {
                pushed: 0,
                pulled: 0,
                conflicts: 0,
                blobs_uploaded: 0,
                blobs_downloaded: 0,
                status,
            });
        }
        mark_syncing(&conn, &ctx.workspace_id, true);
        (raw, dev)
    };

    let res = if raw.sync_provider == "s3" {
        let s3_cfg = S3Config {
            endpoint: raw.cloud_endpoint.clone().unwrap_or_default(),
            bucket: raw.s3_bucket.clone().unwrap_or_default(),
            region: raw.s3_region.clone(),
            prefix: raw.s3_prefix.clone(),
            access_key: raw.s3_access_key.clone().unwrap_or_default(),
            secret_key: raw.s3_secret_key.clone().unwrap_or_default(),
        };
        match S3Client::new(http, s3_cfg) {
            Ok(client) => {
                run_s3_sync_cycle(
                    &client,
                    conn_mutex,
                    &ctx,
                    attachments_dir,
                    &raw.workspace_name,
                    &cur_dev.name,
                    &cur_dev.platform,
                    &cur_dev.short_code,
                    cur_dev.created_at,
                )
                .await
            }
            Err(e) => Err(e),
        }
    } else {
        match raw.cloud_endpoint.filter(|s| !s.trim().is_empty()) {
            Some(endpoint) => {
                run_sync_cycle(
                    http,
                    conn_mutex,
                    &ctx,
                    attachments_dir,
                    &endpoint,
                    raw.sync_token.as_deref(),
                    &raw.workspace_name,
                    &cur_dev.name,
                    &cur_dev.platform,
                    &cur_dev.short_code,
                )
                .await
            }
            None => Err(SyncError::Config(
                "Modo nube activo pero falta configurar la URL del servidor.".into(),
            )),
        }
    };

    let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
    match res {
        Ok((pushed, pulled, conflicts, blobs_uploaded, blobs_downloaded)) => {
            record_sync_result(&conn, &ctx.workspace_id, None);
            let status = get_sync_status(&conn, &ctx)?;
            Ok(SyncRunReport {
                pushed,
                pulled,
                conflicts,
                blobs_uploaded,
                blobs_downloaded,
                status,
            })
        }
        Err(e) => {
            record_sync_result(&conn, &ctx.workspace_id, Some(&e.to_string()));
            Err(e)
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_sync_cycle(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx: &Ctx,
    attachments_dir: &Path,
    endpoint: &str,
    token: Option<&str>,
    ws_name: &str,
    device_name: &str,
    platform: &str,
    short_code: &str,
) -> Result<(usize, usize, usize, usize, usize), SyncError> {
    let base = endpoint.trim().trim_end_matches('/');

    // 1) Register / heartbeat current device & update short_code + peers
    let reg = register_device_remote(
        http,
        base,
        token,
        &ctx.workspace_id,
        &RegisterDeviceRequest {
            device_id: ctx.device_id.clone(),
            name: device_name.to_string(),
            platform: platform.to_string(),
            preferred_short_code: Some(short_code.to_string()),
            workspace_name: Some(ws_name.to_string()),
        },
    )
    .await?;

    {
        let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        update_current_device_short_code(&tx, ctx, &reg.assigned_short_code)?;
        upsert_peer_devices(&tx, ctx, &reg.devices)?;
        tx.commit()?;
    }

    // 2) Pull phase FIRST (detects concurrent offline edits before local pending changes get pushed)
    let mut total_pulled = 0usize;
    let mut total_conflicts = 0usize;
    let mut blobs_downloaded = 0usize;
    let mut downloaded_blobs = HashSet::<String>::new();

    let mut after_seq: i64 = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT COALESCE(CAST(last_pull_cursor AS INTEGER), 0)
             FROM sync_state WHERE workspace_id = ?1",
            params![ctx.workspace_id],
            |r| r.get(0),
        )
        .unwrap_or(0)
    };

    loop {
        let pull_url = format!(
            "{base}/api/v1/workspaces/{}/sync/pull?after_seq={after_seq}&limit=100",
            ctx.workspace_id
        );
        let resp = with_bearer(http.get(pull_url), token).send().await?;
        let pull: PullResponse = check_status(resp).await?.json().await?;

        // Check if any pulled event references an image blob we don't have locally yet
        for ev in &pull.events {
            if let Some(filename) = extract_image_filename(&ev.table_name, &ev.payload) {
                let local_file = attachments_dir.join(&filename);
                if !local_file.exists() && downloaded_blobs.insert(filename.clone()) {
                    let blob_url = format!(
                        "{base}/api/v1/workspaces/{}/blobs/{filename}",
                        ctx.workspace_id
                    );
                    let b_resp = with_bearer(http.get(blob_url), token).send().await?;
                    if b_resp.status().is_success() {
                        let bytes = b_resp.bytes().await?;
                        fs::create_dir_all(attachments_dir)?;
                        fs::write(local_file, &bytes)?;
                        blobs_downloaded += 1;
                    }
                }
            }
        }

        {
            let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
            let tx = conn.transaction()?;
            let _ = tx.execute_batch("PRAGMA defer_foreign_keys = ON;");

            let mut sorted_events = pull.events.clone();
            sort_pulled_events(&mut sorted_events);
            for ev in &sorted_events {
                match apply_remote_event(&tx, ctx, ev, false)? {
                    ApplyOutcome::Applied => total_pulled += 1,
                    ApplyOutcome::ConflictRecorded => total_conflicts += 1,
                    ApplyOutcome::SkippedEcho | ApplyOutcome::SkippedOlder => {}
                }
            }

            upsert_peer_devices(&tx, ctx, &pull.devices)?;

            tx.execute(
                "INSERT INTO sync_state (workspace_id, last_pull_cursor)
                 VALUES (?1, ?2)
                 ON CONFLICT(workspace_id) DO UPDATE SET last_pull_cursor = excluded.last_pull_cursor",
                params![ctx.workspace_id, pull.next_cursor.to_string()],
            )?;
            tx.commit()?;
        }

        after_seq = pull.next_cursor;
        if !pull.has_more {
            break;
        }
    }

    // 3) Push phase (skips any record with an open unresolved conflict)
    let files_dir = derive_files_dir(attachments_dir);
    let mut total_pushed = 0usize;
    let mut blobs_uploaded = 0usize;
    let mut uploaded_blobs = HashSet::<String>::new();

    loop {
        let Some((ack_only_ids, changes, needed_blobs, needed_files)) =
            collect_pending_push_batch(conn_mutex, ctx, &mut uploaded_blobs)?
        else {
            break;
        };

        if !ack_only_ids.is_empty() {
            ack_outbox_ids(conn_mutex, &ack_only_ids)?;
        }

        if changes.is_empty() {
            if ack_only_ids.is_empty() {
                break;
            }
            continue;
        }

        // Upload referenced attachment blobs before pushing records
        for filename in needed_blobs {
            let path = attachments_dir.join(&filename);
            if !path.exists() {
                continue;
            }
            let bytes = fs::read(&path)?;
            let url = format!("{base}/api/v1/workspaces/{}/blobs/{filename}", ctx.workspace_id);
            let resp = with_bearer(http.put(url).body(bytes), token).send().await?;
            let _ = check_status(resp).await?;
            blobs_uploaded += 1;
        }

        // Upload referenced document project files before pushing records
        let mut uploaded_file_ids = Vec::<String>::new();
        for (file_id, local_rel_path, _cloud_key_hint, _mime) in needed_files {
            let Ok(path) = safe_project_file_path(&files_dir, &local_rel_path) else {
                continue;
            };
            if !path.exists() {
                continue;
            }
            let bytes = fs::read(&path)?;
            let blob_name = gateway_docfile_blob_name(&file_id);
            let url = format!("{base}/api/v1/workspaces/{}/blobs/{blob_name}", ctx.workspace_id);
            let resp = with_bearer(http.put(url).body(bytes), token).send().await?;
            let _ = check_status(resp).await?;
            blobs_uploaded += 1;
            uploaded_file_ids.push(file_id);
        }

        // Send push batch
        let push_url = format!("{base}/api/v1/workspaces/{}/sync/push", ctx.workspace_id);
        let req = PushRequest {
            device_id: ctx.device_id.clone(),
            device_name: device_name.to_string(),
            platform: platform.to_string(),
            changes: changes.clone(),
        };
        let resp = with_bearer(http.post(push_url).json(&req), token)
            .send()
            .await?;
        let push_resp: PushResponse = check_status(resp).await?.json().await?;

        // Mark acked in local DB
        {
            let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
            let tx = conn.transaction()?;
            let change_map: HashMap<&str, &SyncChangeDto> =
                changes.iter().map(|c| (c.outbox_id.as_str(), c)).collect();

            for ack in &push_resp.acks {
                if ack.status == "rejected" {
                    tx.execute(
                        "UPDATE sync_outbox SET status = 'rejected', error_message = ?1 WHERE id = ?2",
                        params![ack.error, ack.outbox_id],
                    )?;
                } else {
                    tx.execute(
                        "UPDATE sync_outbox SET status = 'acked' WHERE id = ?1",
                        params![ack.outbox_id],
                    )?;
                    if let Some(ch) = change_map.get(ack.outbox_id.as_str()) {
                        mark_record_synced(&tx, ctx, ch);
                        total_pushed += 1;
                    }
                }
            }
            for fid in &uploaded_file_ids {
                let _ = tx.execute(
                    "UPDATE document_files SET transfer_status = 'synced' WHERE workspace_id = ?1 AND id = ?2",
                    params![ctx.workspace_id, fid],
                );
            }
            tx.commit()?;
        }
    }

    Ok((
        total_pushed,
        total_pulled,
        total_conflicts,
        blobs_uploaded,
        blobs_downloaded,
    ))
}

fn derive_files_dir(attachments_dir: &Path) -> PathBuf {
    attachments_dir
        .parent()
        .map(|p| p.join("project_files"))
        .unwrap_or_else(|| attachments_dir.join("project_files"))
}

fn gateway_docfile_blob_name(file_id: &str) -> String {
    let safe: String = file_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    format!("docfile_{safe}.bin")
}

fn safe_project_file_path(files_dir: &Path, local_rel_path: &str) -> Result<PathBuf, SyncError> {
    let mut joined = files_dir.to_path_buf();
    for comp in Path::new(local_rel_path).components() {
        match comp {
            Component::Normal(s) => joined.push(s),
            _ => {
                return Err(SyncError::Config(format!(
                    "Ruta local de archivo inválida: {local_rel_path}"
                )));
            }
        }
    }
    Ok(joined)
}

#[allow(clippy::type_complexity)]
fn collect_pending_push_batch(
    conn_mutex: &Mutex<Connection>,
    ctx: &Ctx,
    uploaded_blobs: &mut HashSet<String>,
) -> Result<
    Option<(
        Vec<String>,
        Vec<SyncChangeDto>,
        Vec<String>,
        Vec<(String, String, String, String)>,
    )>,
    SyncError,
> {
    let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = conn.prepare(
        "SELECT o.id, o.table_name, o.record_id, o.operation, o.payload_json, o.base_version, o.hlc_timestamp
         FROM sync_outbox o
         WHERE o.workspace_id = ?1 AND o.status = 'pending'
           AND NOT EXISTS (
               SELECT 1 FROM sync_conflicts c
               WHERE c.workspace_id = o.workspace_id
                 AND c.table_name = o.table_name
                 AND c.record_id = o.record_id
                 AND c.resolution_status = 'open'
           )
         ORDER BY o.created_at ASC, o.hlc_timestamp ASC
         LIMIT 200",
    )?;
    let raw_rows: Vec<(String, String, String, String, String, i64, String)> = stmt
        .query_map(params![ctx.workspace_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    if raw_rows.is_empty() {
        return Ok(None);
    }

    let mut ack_only = Vec::<String>::new();
    let mut changes = Vec::<SyncChangeDto>::new();
    let mut seen_keys = HashSet::<(String, String)>::new();
    let mut blobs = Vec::<String>::new();
    let mut files = Vec::<(String, String, String, String)>::new();

    let mut deduped = Vec::<(String, String, String, String, String, i64, String)>::new();
    for row in raw_rows.into_iter().rev() {
        if is_parent_owned_child_table(&row.1) || !is_synced_entity_table(&row.1) {
            ack_only.push(row.0);
            continue;
        }
        let key = (row.1.clone(), row.2.clone());
        if seen_keys.insert(key) {
            deduped.push(row);
        } else {
            ack_only.push(row.0);
        }
    }
    deduped.reverse();

    deduped.sort_by(|a, b| {
        table_sync_order_rank(&a.1)
            .cmp(&table_sync_order_rank(&b.1))
            .then_with(|| a.6.cmp(&b.6))
    });

    for (outbox_id, table_name, record_id, operation, payload_json, base_version, hlc_timestamp) in
        deduped
    {
        let payload = if operation == "DELETE" {
            serde_json::from_str(&payload_json)
                .unwrap_or_else(|_| serde_json::json!({ "id": record_id, "deletedAt": now_ms() }))
        } else {
            match read_canonical_record(&conn, &ctx.workspace_id, &table_name, &record_id)? {
                Some(snap) => snap,
                None => {
                    ack_only.push(outbox_id);
                    continue;
                }
            }
        };

        if let Some(filename) = extract_image_filename(&table_name, &payload) {
            if uploaded_blobs.insert(filename.clone()) {
                blobs.push(filename);
            }
        }
        if let Some(file_ref) = extract_document_file_ref(&table_name, &payload) {
            if uploaded_blobs.insert(format!("docfile:{}", file_ref.0)) {
                files.push(file_ref);
            }
        }

        changes.push(SyncChangeDto {
            outbox_id,
            table_name,
            record_id,
            operation,
            payload,
            base_version,
            hlc_timestamp,
            origin_device_id: ctx.device_id.clone(),
        });
    }

    Ok(Some((ack_only, changes, blobs, files)))
}

fn ack_outbox_ids(conn_mutex: &Mutex<Connection>, ids: &[String]) -> Result<(), SyncError> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
    let tx = conn.transaction()?;
    for oid in ids {
        tx.execute(
            "UPDATE sync_outbox SET status = 'acked' WHERE id = ?1",
            params![oid],
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn mark_record_synced(tx: &Transaction<'_>, ctx: &Ctx, ch: &SyncChangeDto) {
    if ch.table_name == "workspaces" {
        let _ = tx.execute(
            "UPDATE workspaces SET sync_status = 'synced' WHERE id = ?1 AND sync_status = 'pending'",
            params![ctx.workspace_id],
        );
    } else {
        let sql = format!(
            "UPDATE {} SET sync_status = 'synced' WHERE workspace_id = ?1 AND id = ?2 AND sync_status = 'pending'",
            ch.table_name
        );
        let _ = tx.execute(&sql, params![ctx.workspace_id, ch.record_id]);
    }
}

fn blob_content_type(filename: &str) -> &'static str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else {
        "application/octet-stream"
    }
}

async fn register_device_s3(
    client: &S3Client<'_>,
    workspace_id: &str,
    workspace_name: Option<&str>,
    req_body: &RegisterDeviceRequest,
) -> Result<RegisterDeviceResponse, SyncError> {
    let now = now_ms();
    let devices_prefix = client.workspace_key(workspace_id, "devices/");
    let keys = client.list_keys(&devices_prefix).await?;

    let mut peers = Vec::<DeviceInfoDto>::new();
    for key in keys {
        if !key.ends_with(".json") {
            continue;
        }
        if let Some(dev) = client.get_json::<DeviceInfoDto>(&key).await? {
            if dev.workspace_id == workspace_id {
                peers.push(dev);
            }
        }
    }

    let existing_self = peers.iter().find(|d| d.id == req_body.device_id).cloned();
    let used_by_others: HashSet<&str> = peers
        .iter()
        .filter(|d| d.id != req_body.device_id)
        .map(|d| d.short_code.as_str())
        .collect();

    let assigned_short_code = if let Some(ref cur) = existing_self {
        if !used_by_others.contains(cur.short_code.as_str()) {
            cur.short_code.clone()
        } else {
            pick_next_short_code(&used_by_others, req_body.preferred_short_code.as_deref())
        }
    } else {
        pick_next_short_code(&used_by_others, req_body.preferred_short_code.as_deref())
    };

    let created_at = existing_self.as_ref().map(|d| d.created_at).unwrap_or(now);
    let current_dto = DeviceInfoDto {
        id: req_body.device_id.clone(),
        workspace_id: workspace_id.to_string(),
        short_code: assigned_short_code.clone(),
        name: req_body.name.trim().to_string(),
        platform: req_body.platform.trim().to_string(),
        is_current: false,
        last_seen_at: now,
        created_at,
    };

    let dev_key = client.workspace_key(
        workspace_id,
        &format!("devices/{}.json", req_body.device_id),
    );
    client.put_json(&dev_key, &current_dto).await?;

    if let Some(ws_name) = workspace_name.filter(|s| !s.trim().is_empty()) {
        let meta_key = client.workspace_key(workspace_id, "meta.json");
        let existing_meta = client.get_json::<S3WorkspaceMeta>(&meta_key).await?;
        if existing_meta.is_none() {
            let meta = S3WorkspaceMeta {
                workspace_id: workspace_id.to_string(),
                name: ws_name.to_string(),
                updated_at: now,
            };
            client.put_json(&meta_key, &meta).await?;
        }
    }

    if let Some(slot) = peers.iter_mut().find(|d| d.id == current_dto.id) {
        *slot = current_dto;
    } else {
        peers.push(current_dto);
    }
    peers.sort_by(|a, b| {
        a.short_code
            .cmp(&b.short_code)
            .then_with(|| a.created_at.cmp(&b.created_at))
    });

    Ok(RegisterDeviceResponse {
        workspace_id: workspace_id.to_string(),
        assigned_short_code,
        devices: peers,
    })
}

fn pick_next_short_code(used: &HashSet<&str>, preferred: Option<&str>) -> String {
    if let Some(pref) = preferred.map(str::trim).filter(|s| !s.is_empty()) {
        if !used.contains(pref) {
            return pref.to_string();
        }
    }
    for n in 1.. {
        let candidate = format!("D{n:02}");
        if !used.contains(candidate.as_str()) {
            return candidate;
        }
    }
    "D99".to_string()
}

fn parse_s3_cursor_map(raw: Option<&str>) -> BTreeMap<String, String> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty() && *s != "0") else {
        return BTreeMap::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(s) else {
        return BTreeMap::new();
    };
    let Some(obj) = val.get("s3").and_then(|v| v.as_object()) else {
        return BTreeMap::new();
    };
    obj.iter()
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
        .collect()
}

#[allow(clippy::too_many_arguments)]
async fn run_s3_sync_cycle(
    client: &S3Client<'_>,
    conn_mutex: &Mutex<Connection>,
    ctx: &Ctx,
    attachments_dir: &Path,
    ws_name: &str,
    device_name: &str,
    platform: &str,
    short_code: &str,
    _dev_created_at: i64,
) -> Result<(usize, usize, usize, usize, usize), SyncError> {
    // 1) Register / refresh current device and list peer devices in bucket
    let reg = register_device_s3(
        client,
        &ctx.workspace_id,
        Some(ws_name),
        &RegisterDeviceRequest {
            device_id: ctx.device_id.clone(),
            name: device_name.to_string(),
            platform: platform.to_string(),
            preferred_short_code: Some(short_code.to_string()),
            workspace_name: Some(ws_name.to_string()),
        },
    )
    .await?;

    {
        let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        update_current_device_short_code(&tx, ctx, &reg.assigned_short_code)?;
        upsert_peer_devices(&tx, ctx, &reg.devices)?;
        tx.commit()?;
    }

    // 2) Pull phase FIRST (detects concurrent offline edits before local pending changes get pushed)
    let mut total_pulled = 0usize;
    let mut total_conflicts = 0usize;
    let mut blobs_downloaded = 0usize;
    let mut downloaded_blobs = HashSet::<String>::new();

    let mut cursor_map = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let raw_cursor: Option<String> = conn
            .query_row(
                "SELECT last_pull_cursor FROM sync_state WHERE workspace_id = ?1",
                params![ctx.workspace_id],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        parse_s3_cursor_map(raw_cursor.as_deref())
    };

    let events_prefix = client.workspace_key(&ctx.workspace_id, "events/");
    let all_event_keys = client.list_keys(&events_prefix).await?;

    let mut pending_batches: Vec<(String, String, String)> = Vec::new();
    for key in all_event_keys {
        if !key.ends_with(".json") {
            continue;
        }
        let Some(rel) = key.strip_prefix(&events_prefix) else {
            continue;
        };
        let mut parts = rel.splitn(2, '/');
        let Some(origin_dev) = parts.next().filter(|s| !s.is_empty()) else {
            continue;
        };
        let Some(filename) = parts.next().filter(|s| !s.is_empty()) else {
            continue;
        };
        if origin_dev == ctx.device_id {
            continue;
        }
        if let Some(last_key) = cursor_map.get(origin_dev) {
            if key.as_str() <= last_key.as_str() {
                continue;
            }
        }
        pending_batches.push((filename.to_string(), origin_dev.to_string(), key));
    }

    // Process oldest HLC batch files first across devices, then apply all pulled events
    // in a single dependency-ordered transaction so cross-batch parent/child FKs always resolve.
    pending_batches.sort();
    let mut all_pulled_events: Vec<PulledEventDto> = Vec::new();
    let mut cursor_dirty = false;

    for (_filename, origin_dev, key) in pending_batches {
        let Some(batch) = client.get_json::<S3BatchFile>(&key).await? else {
            continue;
        };

        for ch in &batch.changes {
            if let Some(fname) = extract_image_filename(&ch.table_name, &ch.payload) {
                let local_file = attachments_dir.join(&fname);
                if !local_file.exists() && downloaded_blobs.insert(fname.clone()) {
                    let blob_key = client.workspace_key(&ctx.workspace_id, &format!("blobs/{fname}"));
                    if let Some(bytes) = client.get_bytes(&blob_key).await? {
                        fs::create_dir_all(attachments_dir)?;
                        fs::write(local_file, &bytes)?;
                        blobs_downloaded += 1;
                    }
                }
            }
            all_pulled_events.push(PulledEventDto {
                seq: 0,
                outbox_id: ch.outbox_id.clone(),
                table_name: ch.table_name.clone(),
                record_id: ch.record_id.clone(),
                operation: ch.operation.clone(),
                payload: ch.payload.clone(),
                base_version: ch.base_version,
                hlc_timestamp: ch.hlc_timestamp.clone(),
                origin_device_id: ch.origin_device_id.clone(),
                origin_device_name: batch.origin_device_name.clone(),
            });
        }

        cursor_map.insert(origin_dev, key);
        cursor_dirty = true;
    }

    if cursor_dirty {
        sort_pulled_events(&mut all_pulled_events);

        let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        let _ = tx.execute_batch("PRAGMA defer_foreign_keys = ON;");

        for ev in &all_pulled_events {
            match apply_remote_event(&tx, ctx, ev, false)? {
                ApplyOutcome::Applied => total_pulled += 1,
                ApplyOutcome::ConflictRecorded => total_conflicts += 1,
                ApplyOutcome::SkippedEcho | ApplyOutcome::SkippedOlder => {}
            }
        }

        let cursor_json = serde_json::json!({ "s3": &cursor_map }).to_string();
        tx.execute(
            "INSERT INTO sync_state (workspace_id, last_pull_cursor)
             VALUES (?1, ?2)
             ON CONFLICT(workspace_id) DO UPDATE SET last_pull_cursor = excluded.last_pull_cursor",
            params![ctx.workspace_id, cursor_json],
        )?;
        tx.commit()?;
    }

    // 3) Push phase (skips records with open unresolved conflicts)
    let files_dir = derive_files_dir(attachments_dir);
    let mut total_pushed = 0usize;
    let mut blobs_uploaded = 0usize;
    let mut uploaded_blobs = HashSet::<String>::new();

    loop {
        let Some((ack_only_ids, changes, needed_blobs, needed_files)) =
            collect_pending_push_batch(conn_mutex, ctx, &mut uploaded_blobs)?
        else {
            break;
        };

        if !ack_only_ids.is_empty() {
            ack_outbox_ids(conn_mutex, &ack_only_ids)?;
        }

        if changes.is_empty() {
            if ack_only_ids.is_empty() {
                break;
            }
            continue;
        }

        for filename in needed_blobs {
            let path = attachments_dir.join(&filename);
            if !path.exists() {
                continue;
            }
            let bytes = fs::read(&path)?;
            let blob_key = client.workspace_key(&ctx.workspace_id, &format!("blobs/{filename}"));
            client
                .put_bytes(&blob_key, bytes, blob_content_type(&filename))
                .await?;
            blobs_uploaded += 1;
        }

        let mut uploaded_file_ids = Vec::<String>::new();
        for (file_id, local_rel_path, cloud_key_hint, mime_type) in needed_files {
            let Ok(path) = safe_project_file_path(&files_dir, &local_rel_path) else {
                continue;
            };
            if !path.exists() {
                continue;
            }
            let bytes = fs::read(&path)?;
            let file_key = client.workspace_key(&ctx.workspace_id, &format!("files/{cloud_key_hint}"));
            client.put_bytes(&file_key, bytes, &mime_type).await?;
            blobs_uploaded += 1;
            uploaded_file_ids.push(file_id);
        }

        let batch = S3BatchFile {
            batch_id: new_id(),
            workspace_id: ctx.workspace_id.clone(),
            origin_device_id: ctx.device_id.clone(),
            origin_device_name: device_name.to_string(),
            origin_platform: platform.to_string(),
            created_at: now_ms(),
            changes: changes.clone(),
        };
        let batch_key = client.workspace_key(
            &ctx.workspace_id,
            &format!("events/{}/{}.json", ctx.device_id, Hlc::next(&ctx.device_id)),
        );
        client.put_json(&batch_key, &batch).await?;

        if changes.iter().any(|c| c.table_name == "workspaces") {
            let meta = S3WorkspaceMeta {
                workspace_id: ctx.workspace_id.clone(),
                name: ws_name.to_string(),
                updated_at: now_ms(),
            };
            let _ = client
                .put_json(&client.workspace_key(&ctx.workspace_id, "meta.json"), &meta)
                .await;
        }

        {
            let mut conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
            let tx = conn.transaction()?;
            for ch in &changes {
                tx.execute(
                    "UPDATE sync_outbox SET status = 'acked' WHERE id = ?1",
                    params![ch.outbox_id],
                )?;
                mark_record_synced(&tx, ctx, ch);
                total_pushed += 1;
            }
            for fid in &uploaded_file_ids {
                let _ = tx.execute(
                    "UPDATE document_files SET transfer_status = 'synced' WHERE workspace_id = ?1 AND id = ?2",
                    params![ctx.workspace_id, fid],
                );
            }
            tx.commit()?;
        }
    }

    Ok((
        total_pushed,
        total_pulled,
        total_conflicts,
        blobs_uploaded,
        blobs_downloaded,
    ))
}

pub async fn upload_document_file_now(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx_mutex: &Mutex<Ctx>,
    files_dir: &Path,
    file_id: &str,
) -> Result<(), SyncError> {
    let ctx = ctx_mutex.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (raw, local_rel_path, cloud_key_hint, mime_type) = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let raw = read_raw_sync_credentials(&conn, &ctx.workspace_id)?;
        if raw.sync_mode != "hybrid_cloud" {
            return Err(SyncError::Config(
                "Activa la sincronización en la nube en Configuración para subir archivos.".into(),
            ));
        }
        let (rel, hint, mime): (String, String, String) = conn
            .query_row(
                "SELECT local_rel_path, cloud_key_hint, mime_type
                 FROM document_files
                 WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, file_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(|_| SyncError::Config(format!("Archivo no encontrado: {file_id}")))?;
        (raw, rel, hint, mime)
    };

    let disk_path = safe_project_file_path(files_dir, &local_rel_path)?;
    if !disk_path.exists() {
        return Err(SyncError::Config(
            "El archivo no existe localmente en este dispositivo.".into(),
        ));
    }
    let bytes = fs::read(&disk_path)?;

    if raw.sync_provider == "s3" {
        let cfg = S3Config {
            endpoint: raw.cloud_endpoint.clone().unwrap_or_default(),
            bucket: raw.s3_bucket.clone().unwrap_or_default(),
            region: raw.s3_region.clone(),
            prefix: raw.s3_prefix.clone(),
            access_key: raw.s3_access_key.clone().unwrap_or_default(),
            secret_key: raw.s3_secret_key.clone().unwrap_or_default(),
        };
        let client = S3Client::new(http, cfg)?;
        let key = client.workspace_key(&ctx.workspace_id, &format!("files/{cloud_key_hint}"));
        client.put_bytes(&key, bytes, &mime_type).await?;
    } else {
        let Some(ep) = raw.cloud_endpoint.as_deref().filter(|s| !s.trim().is_empty()) else {
            return Err(SyncError::Config(
                "Falta configurar la URL del servidor de sincronización.".into(),
            ));
        };
        let base = ep.trim().trim_end_matches('/');
        let url = format!(
            "{base}/api/v1/workspaces/{}/blobs/{}",
            ctx.workspace_id,
            gateway_docfile_blob_name(file_id)
        );
        let resp = with_bearer(http.put(url).body(bytes), raw.sync_token.as_deref())
            .send()
            .await?;
        let _ = check_status(resp).await?;
    }

    {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE document_files SET transfer_status = 'synced' WHERE workspace_id = ?1 AND id = ?2",
            params![ctx.workspace_id, file_id],
        )?;
    }
    Ok(())
}

pub async fn download_document_file_now(
    http: &reqwest::Client,
    conn_mutex: &Mutex<Connection>,
    ctx_mutex: &Mutex<Ctx>,
    files_dir: &Path,
    file_id: &str,
) -> Result<PathBuf, SyncError> {
    let ctx = ctx_mutex.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (raw, local_rel_path, cloud_key_hint) = {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        let raw = read_raw_sync_credentials(&conn, &ctx.workspace_id)?;
        let (rel, hint): (String, String) = conn
            .query_row(
                "SELECT local_rel_path, cloud_key_hint
                 FROM document_files
                 WHERE workspace_id = ?1 AND id = ?2 AND deleted_at IS NULL",
                params![ctx.workspace_id, file_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| SyncError::Config(format!("Archivo no encontrado: {file_id}")))?;
        (raw, rel, hint)
    };

    let disk_path = safe_project_file_path(files_dir, &local_rel_path)?;
    if raw.sync_mode != "hybrid_cloud" {
        if disk_path.exists() {
            return Ok(disk_path);
        }
        return Err(SyncError::Config(
            "El archivo no está descargado localmente y el modo nube está desactivado.".into(),
        ));
    }

    let bytes = if raw.sync_provider == "s3" {
        let cfg = S3Config {
            endpoint: raw.cloud_endpoint.clone().unwrap_or_default(),
            bucket: raw.s3_bucket.clone().unwrap_or_default(),
            region: raw.s3_region.clone(),
            prefix: raw.s3_prefix.clone(),
            access_key: raw.s3_access_key.clone().unwrap_or_default(),
            secret_key: raw.s3_secret_key.clone().unwrap_or_default(),
        };
        let client = S3Client::new(http, cfg)?;
        let key = client.workspace_key(&ctx.workspace_id, &format!("files/{cloud_key_hint}"));
        client.get_bytes(&key).await?.ok_or_else(|| {
            SyncError::Config(format!(
                "El archivo aún no ha sido subido a la nube ({cloud_key_hint})."
            ))
        })?
    } else {
        let Some(ep) = raw.cloud_endpoint.as_deref().filter(|s| !s.trim().is_empty()) else {
            return Err(SyncError::Config(
                "Falta configurar la URL del servidor de sincronización.".into(),
            ));
        };
        let base = ep.trim().trim_end_matches('/');
        let url = format!(
            "{base}/api/v1/workspaces/{}/blobs/{}",
            ctx.workspace_id,
            gateway_docfile_blob_name(file_id)
        );
        let resp = with_bearer(http.get(url), raw.sync_token.as_deref())
            .send()
            .await?;
        let resp = check_status(resp).await?;
        resp.bytes().await?.to_vec()
    };

    if let Some(parent) = disk_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&disk_path, &bytes)?;

    {
        let conn = conn_mutex.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "UPDATE document_files SET transfer_status = 'synced' WHERE workspace_id = ?1 AND id = ?2",
            params![ctx.workspace_id, file_id],
        )?;
    }

    Ok(disk_path)
}
