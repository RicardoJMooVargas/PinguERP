-- Document Project Files (mod-files): local + cloud (S3/Gateway) attachment storage
CREATE TABLE IF NOT EXISTS document_files (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    module_code         TEXT NOT NULL,
    document_id         TEXT NOT NULL,
    relative_folder     TEXT NOT NULL DEFAULT '',
    file_name           TEXT NOT NULL,
    mime_type           TEXT NOT NULL DEFAULT 'application/octet-stream',
    size_bytes          INTEGER NOT NULL DEFAULT 0,
    sha256_hash         TEXT NOT NULL,
    local_rel_path      TEXT NOT NULL,
    cloud_key_hint      TEXT NOT NULL,
    transfer_status     TEXT NOT NULL DEFAULT 'local_only'
                        CHECK (transfer_status IN ('local_only', 'pending_upload', 'synced', 'pending_download')),
    notes               TEXT,
    created_by_user_id  TEXT NOT NULL REFERENCES users(id),
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    deleted_at          INTEGER,
    hlc_timestamp       TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE INDEX IF NOT EXISTS idx_document_files_ws_doc
    ON document_files (workspace_id, module_code, document_id, deleted_at);

CREATE INDEX IF NOT EXISTS idx_document_files_ws_mod
    ON document_files (workspace_id, module_code, deleted_at, updated_at DESC);
