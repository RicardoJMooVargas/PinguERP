use std::fs;
use std::path::Path;

use pingu_files::{
    base64_encode, local_file_path, project_folder_path, DocumentFileDto, FileFilterInput,
    FilesSummaryDto, SaveDocumentFileInput,
};
use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[tauri::command]
pub fn list_document_files(
    state: State<'_, AppState>,
    filter: Option<FileFilterInput>,
) -> AppResult<Vec<DocumentFileDto>> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_files::list_files(
        &conn,
        &ctx,
        &state.files_dir,
        filter.unwrap_or_default(),
    )?)
}

#[tauri::command]
pub fn files_summary(state: State<'_, AppState>) -> AppResult<FilesSummaryDto> {
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_files::summary(&conn, &ctx, &state.files_dir)?)
}

#[tauri::command]
pub async fn save_document_file(
    app: AppHandle,
    state: State<'_, AppState>,
    input: SaveDocumentFileInput,
) -> AppResult<DocumentFileDto> {
    let (saved_dto, should_upload) = {
        let mut conn = state.lock_conn();
        let ctx = state.ctx_snapshot();
        let tx = conn.transaction()?;
        let dto = pingu_files::save_file(&tx, &ctx, &state.files_dir, input)?;
        tx.commit()?;
        let is_cloud = pingu_sync::devices::read_raw_sync_credentials(&conn, &ctx.workspace_id)
            .map(|c| c.sync_mode == "hybrid_cloud")
            .unwrap_or(false);
        (dto, is_cloud)
    };

    if should_upload {
        let _ = pingu_sync::sync_now(&state.http, &state.conn, &state.ctx, &state.attachments_dir)
            .await;
        let _ = app.emit("pingu:sync-updated", ());
    }

    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_files::get_file(&conn, &ctx, &state.files_dir, &saved_dto.id).unwrap_or(saved_dto))
}

#[tauri::command]
pub fn delete_document_file(state: State<'_, AppState>, file_id: String) -> AppResult<()> {
    let mut conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    let tx = conn.transaction()?;
    pingu_files::delete_file(&tx, &ctx, &state.files_dir, &file_id)?;
    tx.commit()?;
    Ok(())
}

#[tauri::command]
pub async fn upload_document_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<DocumentFileDto> {
    pingu_sync::upload_document_file_now(
        &state.http,
        &state.conn,
        &state.ctx,
        &state.files_dir,
        &file_id,
    )
    .await?;
    let _ = app.emit("pingu:sync-updated", ());
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_files::get_file(&conn, &ctx, &state.files_dir, &file_id)?)
}

#[tauri::command]
pub async fn download_document_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<DocumentFileDto> {
    pingu_sync::download_document_file_now(
        &state.http,
        &state.conn,
        &state.ctx,
        &state.files_dir,
        &file_id,
    )
    .await?;
    let _ = app.emit("pingu:sync-updated", ());
    let conn = state.lock_conn();
    let ctx = state.ctx_snapshot();
    Ok(pingu_files::get_file(&conn, &ctx, &state.files_dir, &file_id)?)
}

#[tauri::command]
pub async fn open_document_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<()> {
    let dto = {
        let conn = state.lock_conn();
        let ctx = state.ctx_snapshot();
        pingu_files::get_file(&conn, &ctx, &state.files_dir, &file_id)?
    };
    let disk_path = if dto.local_exists {
        local_file_path(&state.files_dir, &dto.local_rel_path)?
    } else {
        let p = pingu_sync::download_document_file_now(
            &state.http,
            &state.conn,
            &state.ctx,
            &state.files_dir,
            &file_id,
        )
        .await?;
        let _ = app.emit("pingu:sync-updated", ());
        p
    };

    open_in_os(&disk_path, false)?;
    Ok(())
}

#[tauri::command]
pub fn open_document_folder(
    state: State<'_, AppState>,
    module_code: String,
    document_id: String,
) -> AppResult<String> {
    let folder = project_folder_path(&state.files_dir, &module_code, &document_id);
    fs::create_dir_all(&folder)
        .map_err(|e| AppError::Message(format!("No se pudo abrir la carpeta local: {e}")))?;
    open_in_os(&folder, true)?;
    Ok(folder.to_string_lossy().to_string())
}

#[tauri::command]
pub fn read_document_file_data_url(
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<Option<String>> {
    let dto = {
        let conn = state.lock_conn();
        let ctx = state.ctx_snapshot();
        pingu_files::get_file(&conn, &ctx, &state.files_dir, &file_id)?
    };
    let disk_path = local_file_path(&state.files_dir, &dto.local_rel_path)?;
    if !disk_path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(&disk_path)
        .map_err(|e| AppError::Message(format!("No se pudo leer el archivo local: {e}")))?;
    if bytes.len() > 15 * 1024 * 1024 {
        return Err(AppError::Message(
            "El archivo supera 15 MB; ábrelo con la aplicación del sistema.".into(),
        ));
    }
    let b64 = base64_encode(&bytes);
    Ok(Some(format!("data:{};base64,{b64}", dto.mime_type)))
}

fn open_in_os(path: &Path, is_dir: bool) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = if is_dir {
            let mut c = std::process::Command::new("explorer");
            c.arg(path);
            c
        } else {
            let mut c = std::process::Command::new("cmd");
            c.args(["/C", "start", "", &path.to_string_lossy()]);
            c
        };
        cmd.spawn()
            .map_err(|e| AppError::Message(format!("No se pudo abrir en Windows: {e}")))?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        let _ = is_dir;
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| AppError::Message(format!("No se pudo abrir en Linux: {e}")))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let _ = is_dir;
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| AppError::Message(format!("No se pudo abrir en macOS: {e}")))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = (path, is_dir);
        Err(AppError::Message(
            "En este dispositivo usa la vista previa integrada después de descargar el archivo."
                .into(),
        ))
    }
}
