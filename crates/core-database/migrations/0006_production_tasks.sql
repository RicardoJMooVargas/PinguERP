-- Production Tasks / Task Queue (mod-tasks)
CREATE TABLE IF NOT EXISTS production_tasks (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    icon                TEXT,
    title               TEXT NOT NULL,
    notes               TEXT,
    contact_id          TEXT REFERENCES contacts(id),
    quotation_id        TEXT REFERENCES quotations(id),
    sale_id             TEXT REFERENCES sales(id),
    source_type         TEXT NOT NULL CHECK (source_type IN ('quotation', 'sale', 'manual')),
    production_status   TEXT NOT NULL DEFAULT 'pending'
                        CHECK (production_status IN ('pending', 'in_progress', 'paused', 'done', 'delivered', 'cancelled')),
    due_date            INTEGER,
    is_pinned           INTEGER NOT NULL DEFAULT 0,
    manual_boost        INTEGER NOT NULL DEFAULT 0,
    created_by_user_id  TEXT NOT NULL REFERENCES users(id),
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    deleted_at          INTEGER,
    hlc_timestamp       TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE INDEX IF NOT EXISTS idx_production_tasks_ws
    ON production_tasks (workspace_id, deleted_at, production_status);

CREATE INDEX IF NOT EXISTS idx_production_tasks_sale
    ON production_tasks (sale_id);

CREATE INDEX IF NOT EXISTS idx_production_tasks_quotation
    ON production_tasks (quotation_id);
