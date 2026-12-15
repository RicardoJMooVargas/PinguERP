use std::path::PathBuf;
use std::sync::Mutex;

use pingu_database::Ctx;
use rusqlite::Connection;

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub ctx: Ctx,
    pub db_path: String,
    pub attachments_dir: PathBuf,
}

impl AppState {
    pub fn lock_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }
}
