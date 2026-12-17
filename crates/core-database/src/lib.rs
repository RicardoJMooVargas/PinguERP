pub mod helpers;
pub mod seed;

use std::collections::HashSet;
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

const REQUIRED_PRODUCTION_TASK_COLS: &[&str] = &[
    "id",
    "workspace_id",
    "icon",
    "title",
    "notes",
    "contact_id",
    "quotation_id",
    "sale_id",
    "source_type",
    "production_status",
    "due_date",
    "is_pinned",
    "manual_boost",
    "created_by_user_id",
    "created_at",
    "updated_at",
    "deleted_at",
    "hlc_timestamp",
    "version",
    "device_id",
    "sync_status",
];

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

fn production_tasks_columns(conn: &Connection) -> Result<HashSet<String>, DbError> {
    let mut stmt = conn.prepare("PRAGMA table_info(production_tasks)")?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(cols)
}

fn has_all_production_task_cols(cols: &HashSet<String>) -> bool {
    REQUIRED_PRODUCTION_TASK_COLS
        .iter()
        .all(|c| cols.contains(*c))
}

fn reconcile_production_tasks_in_tx(tx: &rusqlite::Transaction<'_>) -> Result<(), DbError> {
    let existing = production_tasks_columns(tx)?;
    if existing.is_empty() || has_all_production_task_cols(&existing) {
        tx.execute_batch(MIGRATION_0006)?;
        return Ok(());
    }

    let row_count: i64 =
        tx.query_row("SELECT COUNT(*) FROM production_tasks", [], |r| r.get(0))?;
    if row_count == 0 {
        tx.execute_batch("DROP TABLE production_tasks;")?;
        tx.execute_batch(MIGRATION_0006)?;
        return Ok(());
    }

    tx.execute_batch(
        "DROP TABLE IF EXISTS production_tasks_legacy;
         ALTER TABLE production_tasks RENAME TO production_tasks_legacy;",
    )?;
    tx.execute_batch(MIGRATION_0006)?;

    let mandatory = [
        "id",
        "workspace_id",
        "created_by_user_id",
        "created_at",
        "updated_at",
        "hlc_timestamp",
        "device_id",
    ];
    if mandatory.iter().all(|c| existing.contains(*c)) {
        let opt_col = |name: &str| -> String {
            if existing.contains(name) {
                name.to_string()
            } else {
                "NULL".to_string()
            }
        };
        let title_expr = if existing.contains("title") {
            "COALESCE(NULLIF(TRIM(title), ''), 'Pedido')"
        } else {
            "'Pedido'"
        };
        let source_expr = if existing.contains("source_type") {
            "CASE WHEN source_type IN ('quotation','sale','manual') THEN source_type ELSE 'manual' END"
        } else if existing.contains("sale_id") && existing.contains("quotation_id") {
            "CASE WHEN sale_id IS NOT NULL THEN 'sale' WHEN quotation_id IS NOT NULL THEN 'quotation' ELSE 'manual' END"
        } else if existing.contains("sale_id") {
            "CASE WHEN sale_id IS NOT NULL THEN 'sale' ELSE 'manual' END"
        } else if existing.contains("quotation_id") {
            "CASE WHEN quotation_id IS NOT NULL THEN 'quotation' ELSE 'manual' END"
        } else {
            "'manual'"
        };
        let status_expr = if existing.contains("production_status") {
            "CASE WHEN production_status IN ('pending','in_progress','paused','done','delivered','cancelled') THEN production_status ELSE 'pending' END"
        } else if existing.contains("status") {
            "CASE WHEN status IN ('pending','in_progress','paused','done','delivered','cancelled') THEN status ELSE 'pending' END"
        } else {
            "'pending'"
        };
        let pinned_expr = if existing.contains("is_pinned") {
            "COALESCE(is_pinned, 0)"
        } else {
            "0"
        };
        let boost_expr = if existing.contains("manual_boost") {
            "COALESCE(manual_boost, 0)"
        } else {
            "0"
        };
        let version_expr = if existing.contains("version") {
            "COALESCE(version, 1)"
        } else {
            "1"
        };
        let sync_expr = if existing.contains("sync_status") {
            "COALESCE(sync_status, 'pending')"
        } else {
            "'pending'"
        };

        let copy_sql = format!(
            "INSERT INTO production_tasks (
                id, workspace_id, icon, title, notes, contact_id, quotation_id, sale_id,
                source_type, production_status, due_date, is_pinned, manual_boost,
                created_by_user_id, created_at, updated_at, deleted_at, hlc_timestamp,
                version, device_id, sync_status
            )
            SELECT
                id, workspace_id, {icon}, {title}, {notes}, {contact_id}, {quotation_id}, {sale_id},
                {source_expr}, {status_expr}, {due_date}, {pinned_expr}, {boost_expr},
                created_by_user_id, created_at, updated_at, {deleted_at}, hlc_timestamp,
                {version_expr}, device_id, {sync_expr}
            FROM production_tasks_legacy;",
            icon = opt_col("icon"),
            title = title_expr,
            notes = opt_col("notes"),
            contact_id = opt_col("contact_id"),
            quotation_id = opt_col("quotation_id"),
            sale_id = opt_col("sale_id"),
            due_date = opt_col("due_date"),
            deleted_at = opt_col("deleted_at"),
        );
        tx.execute_batch(&copy_sql)?;
        tx.execute_batch("DROP TABLE production_tasks_legacy;")?;
    }

    Ok(())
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
        reconcile_production_tasks_in_tx(&tx)?;
        tx.execute_batch("PRAGMA user_version = 6;")?;
        tx.commit()?;
    }
    if version < 7 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_0007)?;
        tx.execute_batch("PRAGMA user_version = 7;")?;
        tx.commit()?;
    }
    let cols = production_tasks_columns(conn)?;
    if !has_all_production_task_cols(&cols) {
        let tx = conn.transaction()?;
        reconcile_production_tasks_in_tx(&tx)?;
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

    #[test]
    fn migrate_repairs_legacy_production_tasks_table() {
        let mut conn = open_in_memory().unwrap();
        {
            let tx = conn.transaction().unwrap();
            tx.execute_batch(MIGRATION_0001).unwrap();
            tx.execute_batch(MIGRATION_0002).unwrap();
            tx.execute_batch(MIGRATION_0003).unwrap();
            tx.execute_batch(MIGRATION_0004).unwrap();
            tx.execute_batch(MIGRATION_0005).unwrap();
            tx.execute_batch("PRAGMA user_version = 5;").unwrap();
            tx.commit().unwrap();
        }
        seed_if_empty(&mut conn).unwrap();
        let ctx = load_ctx(&conn).unwrap();

        // Simulate a legacy production_tasks table using `status` instead of `production_status`
        conn.execute_batch(
            "CREATE TABLE production_tasks (
                id TEXT PRIMARY KEY,
                workspace_id TEXT NOT NULL REFERENCES workspaces(id),
                title TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending',
                created_by_user_id TEXT NOT NULL REFERENCES users(id),
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                hlc_timestamp TEXT NOT NULL,
                device_id TEXT NOT NULL
            );",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO production_tasks (
                id, workspace_id, title, status, created_by_user_id,
                created_at, updated_at, hlc_timestamp, device_id
            ) VALUES (?1, ?2, 'Pedido Legacy', 'in_progress', ?3, 1000, 1000, 'hlc-1', ?4)",
            rusqlite::params!["task-legacy-1", ctx.workspace_id, ctx.user_id, ctx.device_id],
        )
        .unwrap();

        migrate(&mut conn).unwrap();

        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, 7);

        let cols = production_tasks_columns(&conn).unwrap();
        assert!(has_all_production_task_cols(&cols));

        let idx_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='idx_production_tasks_ws'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(idx_exists, 1);

        let (title, status): (String, String) = conn
            .query_row(
                "SELECT title, production_status FROM production_tasks WHERE id = 'task-legacy-1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(title, "Pedido Legacy");
        assert_eq!(status, "in_progress");

        // Empty legacy table case (even if user_version >= 6)
        let mut empty_conn = open_in_memory().unwrap();
        {
            let tx = empty_conn.transaction().unwrap();
            tx.execute_batch(MIGRATION_0001).unwrap();
            tx.execute_batch(MIGRATION_0002).unwrap();
            tx.execute_batch(MIGRATION_0003).unwrap();
            tx.execute_batch(MIGRATION_0004).unwrap();
            tx.execute_batch(MIGRATION_0005).unwrap();
            tx.execute_batch(MIGRATION_0007).unwrap();
            tx.execute_batch(
                "CREATE TABLE production_tasks (
                    id TEXT PRIMARY KEY,
                    workspace_id TEXT NOT NULL,
                    title TEXT NOT NULL
                );
                PRAGMA user_version = 7;",
            )
            .unwrap();
            tx.commit().unwrap();
        }
        migrate(&mut empty_conn).unwrap();
        let empty_cols = production_tasks_columns(&empty_conn).unwrap();
        assert!(has_all_production_task_cols(&empty_cols));
    }
}
