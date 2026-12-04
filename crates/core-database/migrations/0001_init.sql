-- 0001_init.sql — PinguCotization Local-First Schema (SQLite 3)

CREATE TABLE workspaces (
    id                          TEXT PRIMARY KEY,
    name                        TEXT NOT NULL,
    business_display_name       TEXT,
    tax_id                      TEXT,
    phone                       TEXT,
    address                     TEXT,
    logo_blob_id                TEXT,
    base_currency               TEXT NOT NULL DEFAULT 'MXN',
    electricity_kwh_cost_scaled INTEGER NOT NULL DEFAULT 30000,
    default_waste_bps           INTEGER NOT NULL DEFAULT 500,
    default_tax_rate_bps        INTEGER NOT NULL DEFAULT 1600,
    default_profit_margin_bps   INTEGER NOT NULL DEFAULT 10000,
    default_rounding_mode       TEXT NOT NULL DEFAULT 'none'
                                CHECK (default_rounding_mode IN ('none', 'nearest', 'ceil', 'floor')),
    default_rounding_step_scaled INTEGER NOT NULL DEFAULT 10000,
    default_rounding_target     TEXT NOT NULL DEFAULT 'with_tax'
                                CHECK (default_rounding_target IN ('with_tax', 'without_tax', 'unit_with_tax', 'unit_without_tax')),
    note_footer_text            TEXT,
    sync_mode                   TEXT NOT NULL DEFAULT 'local_only'
                                CHECK (sync_mode IN ('local_only', 'hybrid_cloud')),
    cloud_endpoint              TEXT,
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'local_only'
);

CREATE TABLE devices (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    short_code      TEXT NOT NULL,
    name            TEXT NOT NULL,
    platform        TEXT NOT NULL CHECK (platform IN ('windows', 'linux', 'android')),
    is_current      INTEGER NOT NULL DEFAULT 0,
    last_seen_at    INTEGER NOT NULL,
    created_at      INTEGER NOT NULL
);

CREATE TABLE document_sequences (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    device_id       TEXT NOT NULL REFERENCES devices(id),
    doc_type        TEXT NOT NULL CHECK (doc_type IN ('quotation', 'sale_note')),
    prefix          TEXT NOT NULL,
    next_number     INTEGER NOT NULL DEFAULT 1,
    padding         INTEGER NOT NULL DEFAULT 6,
    updated_at      INTEGER NOT NULL,
    UNIQUE(workspace_id, device_id, doc_type)
);

CREATE TABLE units_of_measure (
    id                      TEXT PRIMARY KEY,
    code                    TEXT NOT NULL UNIQUE,
    name                    TEXT NOT NULL,
    dimension               TEXT NOT NULL CHECK (dimension IN ('mass', 'volume', 'length', 'time', 'area', 'count')),
    to_base_factor_scaled   INTEGER NOT NULL,
    is_system               INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE categories (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    parent_id       TEXT REFERENCES categories(id),
    name            TEXT NOT NULL,
    applies_to      TEXT NOT NULL DEFAULT 'all'
                    CHECK (applies_to IN ('all', 'product', 'material', 'supply', 'service', 'production')),
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE pricing_profiles (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    name                        TEXT NOT NULL,
    quotation_type              TEXT NOT NULL CHECK (quotation_type IN ('product_sale', 'production', 'service')),
    category_id                 TEXT REFERENCES categories(id),
    default_profit_margin_bps   INTEGER NOT NULL DEFAULT 10000,
    min_profit_margin_bps       INTEGER NOT NULL DEFAULT 0,
    default_waste_bps           INTEGER,
    default_rounding_mode       TEXT CHECK (default_rounding_mode IN ('none', 'nearest', 'ceil', 'floor')),
    default_rounding_step_scaled INTEGER,
    default_rounding_target     TEXT CHECK (default_rounding_target IN ('with_tax', 'without_tax', 'unit_with_tax', 'unit_without_tax')),
    is_default                  INTEGER NOT NULL DEFAULT 0,
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE users (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    username        TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    email           TEXT,
    password_hash   TEXT NOT NULL,
    pin_hash        TEXT,
    is_active       INTEGER NOT NULL DEFAULT 1,
    last_login_at   INTEGER,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, username)
);

CREATE TABLE permissions (
    code            TEXT PRIMARY KEY,
    module_id       TEXT NOT NULL,
    resource        TEXT NOT NULL,
    action          TEXT NOT NULL,
    description     TEXT NOT NULL,
    supports_scope  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE roles (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    code            TEXT NOT NULL,
    name            TEXT NOT NULL,
    description     TEXT,
    is_system       INTEGER NOT NULL DEFAULT 0,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, code)
);

CREATE TABLE role_permissions (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    role_id         TEXT NOT NULL REFERENCES roles(id),
    permission_code TEXT NOT NULL REFERENCES permissions(code),
    scope_json      TEXT NOT NULL DEFAULT '{}',
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(role_id, permission_code)
);

CREATE TABLE user_role_assignments (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    user_id         TEXT NOT NULL REFERENCES users(id),
    role_id         TEXT NOT NULL REFERENCES roles(id),
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(user_id, role_id)
);

CREATE TABLE user_permission_overrides (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    user_id         TEXT NOT NULL REFERENCES users(id),
    permission_code TEXT NOT NULL REFERENCES permissions(code),
    effect          TEXT NOT NULL CHECK (effect IN ('ALLOW', 'DENY')),
    scope_json      TEXT NOT NULL DEFAULT '{}',
    reason          TEXT,
    expires_at      INTEGER,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    deleted_at      INTEGER,
    hlc_timestamp   TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    device_id       TEXT NOT NULL,
    sync_status     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE audit_logs (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    user_id             TEXT NOT NULL REFERENCES users(id),
    supervisor_user_id  TEXT REFERENCES users(id),
    device_id           TEXT NOT NULL,
    permission_code     TEXT,
    entity_type         TEXT NOT NULL,
    entity_id           TEXT NOT NULL,
    action              TEXT NOT NULL,
    before_json         TEXT,
    after_json          TEXT,
    created_at          INTEGER NOT NULL,
    hlc_timestamp       TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE sync_state (
    workspace_id            TEXT PRIMARY KEY REFERENCES workspaces(id),
    last_pull_cursor        TEXT,
    last_push_hlc           TEXT,
    last_successful_sync_at INTEGER,
    last_error              TEXT,
    is_syncing              INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE sync_outbox (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    table_name      TEXT NOT NULL,
    record_id       TEXT NOT NULL,
    operation       TEXT NOT NULL CHECK (operation IN ('INSERT', 'UPDATE', 'DELETE')),
    payload_json    TEXT NOT NULL,
    changed_fields  TEXT NOT NULL DEFAULT '[]',
    base_version    INTEGER NOT NULL,
    hlc_timestamp   TEXT NOT NULL,
    user_id         TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'in_flight', 'acked', 'rejected')),
    retry_count     INTEGER NOT NULL DEFAULT 0,
    next_retry_at   INTEGER,
    error_message   TEXT,
    created_at      INTEGER NOT NULL
);

CREATE TABLE sync_conflicts (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    table_name          TEXT NOT NULL,
    record_id           TEXT NOT NULL,
    local_payload_json  TEXT NOT NULL,
    remote_payload_json TEXT NOT NULL,
    local_hlc           TEXT NOT NULL,
    remote_hlc          TEXT NOT NULL,
    conflict_reason     TEXT NOT NULL,
    resolution_status   TEXT NOT NULL DEFAULT 'open'
                        CHECK (resolution_status IN ('open', 'resolved_local', 'resolved_remote', 'resolved_merged')),
    resolved_by_user_id TEXT REFERENCES users(id),
    resolved_at         INTEGER,
    created_at          INTEGER NOT NULL
);

CREATE TABLE sync_blobs (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    sha256_hash     TEXT NOT NULL,
    mime_type       TEXT NOT NULL,
    size_bytes      INTEGER NOT NULL,
    local_path      TEXT,
    remote_key      TEXT,
    transfer_status TEXT NOT NULL DEFAULT 'local_only'
                    CHECK (transfer_status IN ('local_only', 'pending_upload', 'synced', 'pending_download')),
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL
);

CREATE TABLE contacts (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    contact_type        TEXT NOT NULL CHECK (contact_type IN ('customer', 'supplier', 'both')),
    icon                TEXT,
    display_name        TEXT NOT NULL,
    legal_name          TEXT,
    tax_id              TEXT,
    tax_regime          TEXT,
    email               TEXT,
    phone               TEXT,
    address             TEXT,
    notes               TEXT,
    is_active           INTEGER NOT NULL DEFAULT 1,
    created_by_user_id  TEXT NOT NULL REFERENCES users(id),
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    deleted_at          INTEGER,
    hlc_timestamp       TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE catalog_items (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    category_id                     TEXT REFERENCES categories(id),
    supplier_contact_id             TEXT REFERENCES contacts(id),
    item_kind                       TEXT NOT NULL
                                    CHECK (item_kind IN ('product', 'material', 'supply', 'service')),
    icon                            TEXT,
    sku                             TEXT,
    barcode                         TEXT,
    name                            TEXT NOT NULL,
    description                     TEXT,
    purchase_unit_id                TEXT NOT NULL REFERENCES units_of_measure(id),
    purchase_pack_qty_scaled        INTEGER NOT NULL DEFAULT 10000,
    purchase_cost_scaled            INTEGER NOT NULL DEFAULT 0,
    default_usage_unit_id           TEXT NOT NULL REFERENCES units_of_measure(id),
    pricing_mode                    TEXT NOT NULL DEFAULT 'cost_plus_margin'
                                    CHECK (pricing_mode IN ('fixed_price', 'cost_plus_margin')),
    default_profit_margin_bps       INTEGER NOT NULL DEFAULT 10000,
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,
    sale_price_without_tax_scaled   INTEGER NOT NULL DEFAULT 0,
    sale_price_with_tax_scaled      INTEGER NOT NULL DEFAULT 0,
    source_quotation_id             TEXT,
    track_inventory                 INTEGER NOT NULL DEFAULT 0,
    min_stock_scaled                INTEGER NOT NULL DEFAULT 0,
    image_blob_id                   TEXT REFERENCES sync_blobs(id),
    is_active                       INTEGER NOT NULL DEFAULT 1,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE machines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    icon                            TEXT,
    name                            TEXT NOT NULL,
    model                           TEXT,
    power_watts                     INTEGER NOT NULL DEFAULT 0,
    kwh_cost_override_scaled        INTEGER,
    depreciation_per_hour_scaled    INTEGER NOT NULL DEFAULT 0,
    maintenance_per_hour_scaled     INTEGER NOT NULL DEFAULT 0,
    notes                           TEXT,
    is_active                       INTEGER NOT NULL DEFAULT 1,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE labor_and_process_rates (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    rate_kind           TEXT NOT NULL CHECK (rate_kind IN ('labor', 'post_process', 'service_task')),
    icon                TEXT,
    name                TEXT NOT NULL,
    billing_mode        TEXT NOT NULL CHECK (billing_mode IN ('hourly', 'fixed')),
    rate_cost_scaled    INTEGER NOT NULL DEFAULT 0,
    default_price_scaled INTEGER NOT NULL DEFAULT 0,
    notes               TEXT,
    is_active           INTEGER NOT NULL DEFAULT 1,
    created_at          INTEGER NOT NULL,
    updated_at          INTEGER NOT NULL,
    deleted_at          INTEGER,
    hlc_timestamp       TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE inventory_movements (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    catalog_item_id         TEXT NOT NULL REFERENCES catalog_items(id),
    movement_type           TEXT NOT NULL CHECK (movement_type IN ('purchase_in', 'sale_out', 'production_out', 'adjustment')),
    qty_delta_base_scaled   INTEGER NOT NULL,
    unit_cost_scaled        INTEGER NOT NULL DEFAULT 0,
    reference_type          TEXT,
    reference_id            TEXT,
    notes                   TEXT,
    created_by_user_id      TEXT NOT NULL REFERENCES users(id),
    created_at              INTEGER NOT NULL,
    hlc_timestamp           TEXT NOT NULL,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE inventory_balances (
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    catalog_item_id         TEXT NOT NULL REFERENCES catalog_items(id),
    qty_on_hand_base_scaled INTEGER NOT NULL DEFAULT 0,
    updated_at              INTEGER NOT NULL,
    PRIMARY KEY (workspace_id, catalog_item_id)
);

CREATE TABLE quotations (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    folio                           TEXT NOT NULL,
    quotation_type                  TEXT NOT NULL
                                    CHECK (quotation_type IN ('product_sale', 'production', 'service')),
    icon                            TEXT,
    title                           TEXT NOT NULL,
    description                     TEXT,
    contact_id                      TEXT REFERENCES contacts(id),
    category_id                     TEXT REFERENCES categories(id),
    is_template                     INTEGER NOT NULL DEFAULT 0,
    status                          TEXT NOT NULL DEFAULT 'draft'
                                    CHECK (status IN ('draft', 'ready', 'sent', 'archived')),
    batch_qty_scaled                INTEGER NOT NULL DEFAULT 10000,
    batch_unit_label                TEXT NOT NULL DEFAULT 'pieza',
    products_subtotal_scaled        INTEGER NOT NULL DEFAULT 0,
    materials_cost_scaled           INTEGER NOT NULL DEFAULT 0,
    supplies_cost_scaled            INTEGER NOT NULL DEFAULT 0,
    labor_cost_scaled               INTEGER NOT NULL DEFAULT 0,
    machine_energy_cost_scaled      INTEGER NOT NULL DEFAULT 0,
    machine_wear_cost_scaled        INTEGER NOT NULL DEFAULT 0,
    external_services_cost_scaled   INTEGER NOT NULL DEFAULT 0,
    direct_cost_total_scaled        INTEGER NOT NULL DEFAULT 0,
    profit_margin_bps               INTEGER NOT NULL DEFAULT 10000,
    profit_amount_scaled            INTEGER NOT NULL DEFAULT 0,
    subtotal_before_disc_scaled     INTEGER NOT NULL DEFAULT 0,
    discount_total_scaled           INTEGER NOT NULL DEFAULT 0,
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,
    rounding_mode                   TEXT NOT NULL DEFAULT 'none'
                                    CHECK (rounding_mode IN ('none', 'nearest', 'ceil', 'floor')),
    rounding_step_scaled            INTEGER NOT NULL DEFAULT 10000,
    rounding_target                 TEXT NOT NULL DEFAULT 'with_tax'
                                    CHECK (rounding_target IN ('with_tax', 'without_tax', 'unit_with_tax', 'unit_without_tax')),
    calculated_total_with_tax_scaled INTEGER NOT NULL DEFAULT 0,
    rounding_adjustment_scaled      INTEGER NOT NULL DEFAULT 0,
    subtotal_without_tax_scaled     INTEGER NOT NULL DEFAULT 0,
    tax_total_scaled                INTEGER NOT NULL DEFAULT 0,
    total_with_tax_scaled           INTEGER NOT NULL DEFAULT 0,
    unit_cost_scaled                INTEGER NOT NULL DEFAULT 0,
    unit_price_without_tax_scaled   INTEGER NOT NULL DEFAULT 0,
    unit_price_with_tax_scaled      INTEGER NOT NULL DEFAULT 0,
    published_catalog_item_id       TEXT REFERENCES catalog_items(id),
    valid_until                     INTEGER,
    terms_and_notes                 TEXT,
    internal_notes                  TEXT,
    created_by_user_id              TEXT NOT NULL REFERENCES users(id),
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, folio)
);

CREATE TABLE quotation_product_lines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                    TEXT NOT NULL REFERENCES quotations(id),
    line_order                      INTEGER NOT NULL,
    catalog_item_id                 TEXT REFERENCES catalog_items(id),
    description                     TEXT NOT NULL,
    qty_scaled                      INTEGER NOT NULL,
    unit_cost_snapshot              INTEGER NOT NULL DEFAULT 0,
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,
    unit_price_without_tax_scaled   INTEGER NOT NULL,
    unit_price_with_tax_scaled      INTEGER NOT NULL,
    discount_bps                    INTEGER NOT NULL DEFAULT 0,
    line_subtotal_without_tax_scaled INTEGER NOT NULL,
    line_tax_scaled                 INTEGER NOT NULL,
    line_total_with_tax_scaled      INTEGER NOT NULL,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE quotation_materials (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                    TEXT NOT NULL REFERENCES quotations(id),
    line_order                      INTEGER NOT NULL,
    catalog_item_id                 TEXT REFERENCES catalog_items(id),
    name_snapshot                   TEXT NOT NULL,
    usage_unit_id                   TEXT NOT NULL REFERENCES units_of_measure(id),
    qty_used_scaled                 INTEGER NOT NULL,
    waste_bps                       INTEGER NOT NULL DEFAULT 0,
    unit_cost_in_usage_unit_scaled  INTEGER NOT NULL,
    line_cost_total_scaled          INTEGER NOT NULL,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE quotation_supplies (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    catalog_item_id         TEXT REFERENCES catalog_items(id),
    name_snapshot           TEXT NOT NULL,
    usage_unit_id           TEXT NOT NULL REFERENCES units_of_measure(id),
    qty_used_scaled         INTEGER NOT NULL,
    unit_cost_scaled        INTEGER NOT NULL,
    line_cost_total_scaled  INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE quotation_labor_lines (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    rate_id                 TEXT REFERENCES labor_and_process_rates(id),
    description             TEXT NOT NULL,
    billing_mode            TEXT NOT NULL CHECK (billing_mode IN ('hourly', 'fixed')),
    duration_minutes        INTEGER NOT NULL DEFAULT 0,
    qty_scaled              INTEGER NOT NULL DEFAULT 10000,
    unit_rate_scaled        INTEGER NOT NULL,
    line_total_scaled       INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE quotation_machine_lines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                    TEXT NOT NULL REFERENCES quotations(id),
    line_order                      INTEGER NOT NULL,
    machine_id                      TEXT REFERENCES machines(id),
    machine_name_snapshot           TEXT NOT NULL,
    usage_minutes                   INTEGER NOT NULL,
    power_watts_snapshot            INTEGER NOT NULL DEFAULT 0,
    kwh_cost_snapshot_scaled        INTEGER NOT NULL DEFAULT 0,
    energy_cost_scaled              INTEGER NOT NULL DEFAULT 0,
    wear_cost_scaled                INTEGER NOT NULL DEFAULT 0,
    line_cost_total_scaled          INTEGER NOT NULL,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE quotation_external_services (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    rate_id                 TEXT REFERENCES labor_and_process_rates(id),
    supplier_contact_id     TEXT REFERENCES contacts(id),
    description             TEXT NOT NULL,
    qty_scaled              INTEGER NOT NULL DEFAULT 10000,
    unit_cost_scaled        INTEGER NOT NULL,
    line_cost_total_scaled  INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE sales (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    sale_note_folio             TEXT NOT NULL,
    icon                        TEXT,
    contact_id                  TEXT REFERENCES contacts(id),
    customer_name_snapshot      TEXT,
    sale_date                   INTEGER NOT NULL,
    status                      TEXT NOT NULL DEFAULT 'open'
                                CHECK (status IN ('open', 'partial_paid', 'paid', 'delivered', 'cancelled')),
    total_cost_scaled           INTEGER NOT NULL DEFAULT 0,
    subtotal_without_tax_scaled INTEGER NOT NULL DEFAULT 0,
    discount_total_scaled       INTEGER NOT NULL DEFAULT 0,
    tax_total_scaled            INTEGER NOT NULL DEFAULT 0,
    rounding_adjustment_scaled  INTEGER NOT NULL DEFAULT 0,
    total_with_tax_scaled       INTEGER NOT NULL DEFAULT 0,
    gross_profit_scaled         INTEGER NOT NULL DEFAULT 0,
    paid_total_scaled           INTEGER NOT NULL DEFAULT 0,
    invoicing_status            TEXT NOT NULL DEFAULT 'not_invoiced'
                                CHECK (invoicing_status IN ('not_invoiced', 'pending_invoice', 'invoiced')),
    external_invoice_ref        TEXT,
    notes_for_customer          TEXT,
    internal_notes              TEXT,
    created_by_user_id          TEXT NOT NULL REFERENCES users(id),
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, sale_note_folio)
);

CREATE TABLE sale_items (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    sale_id                         TEXT NOT NULL REFERENCES sales(id),
    line_order                      INTEGER NOT NULL,
    source_type                     TEXT NOT NULL CHECK (source_type IN ('quotation', 'catalog_item', 'manual')),
    quotation_id                    TEXT REFERENCES quotations(id),
    quotation_type_snapshot         TEXT,
    catalog_item_id                 TEXT REFERENCES catalog_items(id),
    description                     TEXT NOT NULL,
    qty_scaled                      INTEGER NOT NULL,
    unit_cost_snapshot_scaled       INTEGER NOT NULL DEFAULT 0,
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,
    unit_price_without_tax_scaled   INTEGER NOT NULL,
    unit_price_with_tax_scaled      INTEGER NOT NULL,
    discount_bps                    INTEGER NOT NULL DEFAULT 0,
    line_cost_total_scaled          INTEGER NOT NULL DEFAULT 0,
    line_subtotal_without_tax_scaled INTEGER NOT NULL,
    line_tax_scaled                 INTEGER NOT NULL,
    line_total_with_tax_scaled      INTEGER NOT NULL,
    line_profit_scaled              INTEGER NOT NULL DEFAULT 0,
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE sale_payments (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    sale_id             TEXT NOT NULL REFERENCES sales(id),
    payment_direction   TEXT NOT NULL DEFAULT 'in' CHECK (payment_direction IN ('in', 'out')),
    payment_method      TEXT NOT NULL CHECK (payment_method IN ('cash', 'transfer', 'card', 'other')),
    amount_scaled       INTEGER NOT NULL,
    reference_number    TEXT,
    paid_at             INTEGER NOT NULL,
    notes               TEXT,
    created_by_user_id  TEXT NOT NULL REFERENCES users(id),
    created_at          INTEGER NOT NULL,
    hlc_timestamp       TEXT NOT NULL,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE TRIGGER trg_inventory_movements_after_insert
AFTER INSERT ON inventory_movements
BEGIN
    INSERT INTO inventory_balances (workspace_id, catalog_item_id, qty_on_hand_base_scaled, updated_at)
    VALUES (NEW.workspace_id, NEW.catalog_item_id, NEW.qty_delta_base_scaled, NEW.created_at)
    ON CONFLICT(workspace_id, catalog_item_id) DO UPDATE SET
        qty_on_hand_base_scaled = inventory_balances.qty_on_hand_base_scaled + excluded.qty_on_hand_base_scaled,
        updated_at = MAX(inventory_balances.updated_at, excluded.updated_at);
END;

CREATE VIEW v_quotation_sales_summary AS
SELECT
    q.id AS quotation_id,
    q.workspace_id,
    q.folio,
    q.quotation_type,
    q.title,
    COUNT(DISTINCT si.sale_id) AS times_sold,
    COALESCE(SUM(si.qty_scaled), 0) AS total_qty_sold_scaled,
    COALESCE(SUM(si.line_subtotal_without_tax_scaled), 0) AS total_revenue_without_tax_scaled,
    COALESCE(SUM(si.line_tax_scaled), 0) AS total_tax_collected_scaled,
    COALESCE(SUM(si.line_total_with_tax_scaled), 0) AS total_revenue_with_tax_scaled,
    COALESCE(SUM(si.line_cost_total_scaled), 0) AS total_cost_scaled,
    COALESCE(SUM(si.line_profit_scaled), 0) AS total_profit_scaled
FROM quotations q
LEFT JOIN sale_items si ON si.quotation_id = q.id AND si.deleted_at IS NULL
LEFT JOIN sales s ON s.id = si.sale_id AND s.deleted_at IS NULL AND s.status != 'cancelled'
WHERE q.deleted_at IS NULL
GROUP BY q.id;

CREATE INDEX idx_sync_outbox_pending ON sync_outbox(workspace_id, status, hlc_timestamp)
    WHERE status IN ('pending', 'in_flight');
CREATE INDEX idx_sync_conflicts_open ON sync_conflicts(workspace_id, resolution_status)
    WHERE resolution_status = 'open';

CREATE INDEX idx_user_roles_lookup ON user_role_assignments(user_id, workspace_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_user_overrides_lookup ON user_permission_overrides(user_id, permission_code) WHERE deleted_at IS NULL;
CREATE INDEX idx_audit_logs_entity ON audit_logs(workspace_id, entity_type, entity_id, created_at DESC);

CREATE INDEX idx_catalog_items_kind ON catalog_items(workspace_id, item_kind, is_active) WHERE deleted_at IS NULL;
CREATE INDEX idx_catalog_items_barcode ON catalog_items(workspace_id, barcode) WHERE deleted_at IS NULL;
CREATE INDEX idx_pricing_profiles_lookup ON pricing_profiles(workspace_id, quotation_type, category_id) WHERE deleted_at IS NULL;

CREATE INDEX idx_quotations_list ON quotations(workspace_id, quotation_type, is_template, updated_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_quotations_contact ON quotations(workspace_id, contact_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_products_parent ON quotation_product_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_materials_parent ON quotation_materials(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_supplies_parent ON quotation_supplies(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_labor_parent ON quotation_labor_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_machines_parent ON quotation_machine_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_ext_srv_parent ON quotation_external_services(quotation_id, line_order) WHERE deleted_at IS NULL;

CREATE INDEX idx_sales_date_status ON sales(workspace_id, status, sale_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_items_sale ON sale_items(sale_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_items_quotation ON sale_items(quotation_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_payments_sale ON sale_payments(sale_id, paid_at DESC);
