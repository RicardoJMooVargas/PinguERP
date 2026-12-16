use pingu_sync::{
    devices::read_raw_sync_credentials, enqueue_full_workspace, DeviceInfoDto, JoinWorkspaceInput,
    RemoteWorkspaceSummaryDto, SyncConfigDto, SyncConflictDto, SyncRunReport, SyncStatusDto,
    TestSyncConnectionInput, UpdateSyncConfigInput,
};
use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::state::AppState;

#[tauri::command]
pub fn get_sync_config(state: State<'_, AppState>) -> AppResult<SyncConfigDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sync::get_sync_config(&conn, &ctx)?)
}

#[tauri::command]
pub fn update_sync_config(
    state: State<'_, AppState>,
    input: UpdateSyncConfigInput,
) -> AppResult<SyncConfigDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_sync::update_sync_config(&tx, &ctx, input)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn rename_current_device(
    state: State<'_, AppState>,
    name: String,
) -> AppResult<DeviceInfoDto> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    let dto = pingu_sync::rename_current_device(&tx, &ctx, &name)?;
    tx.commit()?;
    Ok(dto)
}

#[tauri::command]
pub fn get_sync_status(state: State<'_, AppState>) -> AppResult<SyncStatusDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sync::get_sync_status(&conn, &ctx)?)
}

fn opt_non_empty(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

#[tauri::command]
pub async fn sync_test_connection(
    state: State<'_, AppState>,
    input: Option<TestSyncConnectionInput>,
) -> AppResult<()> {
    let ctx = state.ctx_snapshot();
    let saved = {
        let conn = state.lock_conn();
        read_raw_sync_credentials(&conn, &ctx.workspace_id).map_err(pingu_sync::SyncError::from)?
    };
    let raw = input.unwrap_or_default();
    let eff_bucket = opt_non_empty(raw.s3_bucket).or(saved.s3_bucket);
    let eff_provider = opt_non_empty(raw.sync_provider).or_else(|| {
        if eff_bucket.is_some() {
            Some("s3".to_string())
        } else {
            Some(saved.sync_provider)
        }
    });
    let effective = TestSyncConnectionInput {
        sync_provider: eff_provider,
        cloud_endpoint: opt_non_empty(raw.cloud_endpoint).or(saved.cloud_endpoint),
        sync_token: opt_non_empty(raw.sync_token).or(saved.sync_token),
        s3_bucket: eff_bucket,
        s3_region: opt_non_empty(raw.s3_region).or(Some(saved.s3_region)),
        s3_prefix: opt_non_empty(raw.s3_prefix).or(Some(saved.s3_prefix)),
        s3_access_key: opt_non_empty(raw.s3_access_key).or(saved.s3_access_key),
        s3_secret_key: opt_non_empty(raw.s3_secret_key).or(saved.s3_secret_key),
    };

    pingu_sync::test_connection_with_input(&state.http, effective).await?;
    Ok(())
}

#[tauri::command]
pub async fn sync_list_s3_workspaces(
    state: State<'_, AppState>,
    input: Option<TestSyncConnectionInput>,
) -> AppResult<Vec<RemoteWorkspaceSummaryDto>> {
    let ctx = state.ctx_snapshot();
    let saved = {
        let conn = state.lock_conn();
        read_raw_sync_credentials(&conn, &ctx.workspace_id).map_err(pingu_sync::SyncError::from)?
    };
    let raw = input.unwrap_or_default();
    let effective = TestSyncConnectionInput {
        sync_provider: Some("s3".to_string()),
        cloud_endpoint: opt_non_empty(raw.cloud_endpoint).or(saved.cloud_endpoint),
        sync_token: None,
        s3_bucket: opt_non_empty(raw.s3_bucket).or(saved.s3_bucket),
        s3_region: opt_non_empty(raw.s3_region).or(Some(saved.s3_region)),
        s3_prefix: opt_non_empty(raw.s3_prefix).or(Some(saved.s3_prefix)),
        s3_access_key: opt_non_empty(raw.s3_access_key).or(saved.s3_access_key),
        s3_secret_key: opt_non_empty(raw.s3_secret_key).or(saved.s3_secret_key),
    };
    Ok(pingu_sync::list_s3_workspaces(&state.http, effective).await?)
}

#[tauri::command]
pub async fn sync_now(app: AppHandle, state: State<'_, AppState>) -> AppResult<SyncRunReport> {
    let report =
        pingu_sync::sync_now(&state.http, &state.conn, &state.ctx, &state.attachments_dir).await?;
    let _ = app.emit("pingu:sync-updated", ());
    Ok(report)
}

#[tauri::command]
pub async fn sync_enqueue_full_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<SyncRunReport> {
    {
        let mut conn = state.lock_conn();
        let ctx = state.ctx_snapshot();
        let tx = conn.transaction()?;
        enqueue_full_workspace(&tx, &ctx).map_err(pingu_sync::SyncError::from)?;
        tx.commit()?;
    }
    let report =
        pingu_sync::sync_now(&state.http, &state.conn, &state.ctx, &state.attachments_dir).await?;
    let _ = app.emit("pingu:sync-updated", ());
    Ok(report)
}

#[tauri::command]
pub async fn sync_join_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    input: JoinWorkspaceInput,
) -> AppResult<SyncRunReport> {
    let ctx = state.ctx_snapshot();
    let saved = {
        let conn = state.lock_conn();
        read_raw_sync_credentials(&conn, &ctx.workspace_id).map_err(pingu_sync::SyncError::from)?
    };
    let eff_bucket = opt_non_empty(input.s3_bucket).or(saved.s3_bucket);
    let eff_provider = opt_non_empty(input.sync_provider).or_else(|| {
        if eff_bucket.is_some() {
            Some("s3".to_string())
        } else {
            Some(saved.sync_provider)
        }
    });
    let eff_endpoint = opt_non_empty(Some(input.cloud_endpoint))
        .or(saved.cloud_endpoint)
        .unwrap_or_default();

    let effective = JoinWorkspaceInput {
        target_workspace_id: input.target_workspace_id,
        sync_provider: eff_provider,
        cloud_endpoint: eff_endpoint,
        sync_token: opt_non_empty(input.sync_token).or(saved.sync_token),
        s3_bucket: eff_bucket,
        s3_region: opt_non_empty(input.s3_region).or(Some(saved.s3_region)),
        s3_prefix: opt_non_empty(input.s3_prefix).or(Some(saved.s3_prefix)),
        s3_access_key: opt_non_empty(input.s3_access_key).or(saved.s3_access_key),
        s3_secret_key: opt_non_empty(input.s3_secret_key).or(saved.s3_secret_key),
        auto_sync_interval_secs: input
            .auto_sync_interval_secs
            .or(Some(saved.auto_sync_interval_secs)),
    };

    let report = pingu_sync::join_cloud_workspace_with_input(
        &state.http,
        &state.conn,
        &state.ctx,
        &state.attachments_dir,
        effective,
    )
    .await?;
    let _ = app.emit("pingu:sync-updated", ());
    Ok(report)
}

#[tauri::command]
pub fn list_sync_conflicts(state: State<'_, AppState>) -> AppResult<Vec<SyncConflictDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_sync::list_open_conflicts(&conn, &ctx)?)
}

#[tauri::command]
pub fn resolve_sync_conflict(
    app: AppHandle,
    state: State<'_, AppState>,
    conflict_id: String,
    resolution: String,
) -> AppResult<SyncStatusDto> {
    let status = {
        let mut conn = state.lock_conn();
        let ctx = state.ctx_snapshot();
        let tx = conn.transaction()?;
        pingu_sync::resolve_conflict(&tx, &ctx, &conflict_id, &resolution)?;
        tx.commit()?;
        pingu_sync::get_sync_status(&conn, &ctx)?
    };
    let _ = app.emit("pingu:sync-updated", ());
    Ok(status)
}
