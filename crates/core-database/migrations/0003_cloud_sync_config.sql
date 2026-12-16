-- Migration 0003: Cloud sync token & interval configuration on workspaces
ALTER TABLE workspaces ADD COLUMN sync_token TEXT;
ALTER TABLE workspaces ADD COLUMN auto_sync_interval_secs INTEGER NOT NULL DEFAULT 30;
INSERT OR IGNORE INTO sync_state (workspace_id, is_syncing)
SELECT id, 0 FROM workspaces WHERE deleted_at IS NULL;
