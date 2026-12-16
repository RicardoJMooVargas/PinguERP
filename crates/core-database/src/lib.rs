pub mod helpers;
pub mod seed;

use std::path::Path;

use rusqlite::Connection;
use thiserror::Error;

pub use helpers::{meta_values, next_folio, record_outbox, soft_delete, Ctx, Meta};
pub use seed::{load_ctx, seed_if_empty};

const MIGRATION_0001: &str = include_str!("../migrations/0001_init.sql");
const MIGRATION_0002: &str = include_str!("../migrations/0002_document_images.sql");
const MIGRATION_0003: &str = include_str!("../migrations/0003_cloud_sync_config.sql");
const MIGRATION_0004: &str = include_str!("../migrations/0004_s3_sync_config.sql");
const MIGRATION_0005: &str = include_str!("../migrations/0005_onboarding_flag.sql");
const MIGRATION_0006: &str = include_str!("../migrations/0006_production_tasks.sql");
const MIGRATION_0007: &str = include_str!("../migrations/0007_document_files.sql");

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Database not seeded: {0}")]
    NotSeeded(String),
    #[error("Invalid table name: {0}")]
    InvalidTable(String),
}

pub fn apply_pragmas(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        PRAGMA busy_timeout = 5000;
        PRAGMA temp_store = MEMORY;
        ",
    )?;
    Ok(())
}

pub fn open(path: impl AsRef<Path>) -> Result<Connection, DbError> {
    let conn = Connection::open(path)?;
    apply_pragmas(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection, DbError> {
    let conn = Connection::open_in_memory()?;
    apply_pragmas(&conn)?;
    Ok(conn)
}

pub fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0001)?;
        tx.execute_batch("PRAGMA user_version = 1;")?;
        tx.commit()?;
    }
    if version < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0002)?;
        tx.execute_batch("PRAGMA user_version = 2;")?;
        tx.commit()?;
    }
    if version < 3 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0003)?;
        tx.execute_batch("PRAGMA user_version = 3;")?;
        tx.commit()?;
    }
    if version < 4 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0004)?;
        tx.execute_batch("PRAGMA user_version = 4;")?;
        tx.commit()?;
    }
    if version < 5 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0005)?;
        tx.execute_batch("PRAGMA user_version = 5;")?;
        tx.commit()?;
    }
    if version < 6 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0006)?;
        tx.execute_batch("PRAGMA user_version = 6;")?;
        tx.commit()?;
    }
    if version < 7 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0007)?;
        tx.execute_batch("PRAGMA user_version = 7;")?;
        tx.commit()?;
    }
    Ok(())
}

pub fn init_db(path: impl AsRef<Path>) -> Result<(Connection, Ctx), DbError> {
    let mut conn = open(path)?;
    migrate(&mut conn)?;
    seed_if_empty(&mut conn)?;
    let ctx = load_ctx(&conn)?;
    Ok((conn, ctx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrate_and_seed_in_memory() {
        let mut conn = open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        seed_if_empty(&mut conn).unwrap();
        // Idempotent second call
        seed_if_empty(&mut conn).unwrap();

        let ctx = load_ctx(&conn).unwrap();
        assert!(!ctx.workspace_id.is_empty());
        assert!(!ctx.device_id.is_empty());
        assert!(!ctx.user_id.is_empty());

        let ws_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM workspaces", [], |r| r.get(0))
            .unwrap();
        let unit_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM units_of_measure", [], |r| r.get(0))
            .unwrap();
        let item_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM catalog_items", [], |r| r.get(0))
            .unwrap();
        let machine_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM machines", [], |r| r.get(0))
            .unwrap();
        let rate_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM labor_and_process_rates", [], |r| {
                r.get(0)
            })
            .unwrap();
        let contact_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))
            .unwrap();
        let seq_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM document_sequences", [], |r| r.get(0))
            .unwrap();
        let onboarding_completed: i64 = conn
            .query_row(
                "SELECT onboarding_completed FROM workspaces WHERE id = ?1",
                [&ctx.workspace_id],
                |r| r.get(0),
            )
            .unwrap();

        assert_eq!(ws_count, 1);
        assert_eq!(onboarding_completed, 0);
        assert_eq!(unit_count, 12);
        assert_eq!(item_count, 3);
        assert_eq!(machine_count, 1);
        assert_eq!(rate_count, 2);
        assert_eq!(contact_count, 1);
        assert_eq!(seq_count, 2);
    }
}
