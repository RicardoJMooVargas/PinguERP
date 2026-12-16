use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pingu_database::Ctx;
use rusqlite::Connection;

pub struct AppState {
    pub conn: Arc<Mutex<Connection>>,
    pub ctx: Arc<Mutex<Ctx>>,
    pub db_path: String,
    pub attachments_dir: PathBuf,
    pub files_dir: PathBuf,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn lock_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn ctx_snapshot(&self) -> Ctx {
        self.ctx.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
