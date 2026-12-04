# Estructura de Base de Datos Local — `PinguCotization`

> **Motor:** SQLite 3 gestionado desde **Rust (`rusqlite` / `sqlx`) en Tauri v2** (Windows, Linux y Android; cifrable con **SQLCipher**).  
> **Documento paralelo:** [ARQUITECTURA_Y_PLAN_ACCION.md](file:///c:/Users/MiniPCTab/Repos/PinguCotization/docs/ARQUITECTURA_Y_PLAN_ACCION.md)

---

## 1. Configuración Base y Convenciones

### PRAGMAs de Inicialización (por conexión)

```sql
PRAGMA journal_mode = WAL;      -- Lecturas concurrentes + resiliencia ante cortes eléctricos
PRAGMA synchronous = NORMAL;    -- Durabilidad óptima en WAL
PRAGMA foreign_keys = ON;       -- Integridad referencial estricta
PRAGMA busy_timeout = 5000;     -- Espera ante contención breve UI / Sync Worker
PRAGMA temp_store = MEMORY;
PRAGMA cache_size = -16000;     -- ~16 MB caché en RAM
```

### Convenciones Transversales

1. **Identificadores (`UUIDv7` como `TEXT`):** Generados 100% offline y ordenables cronológicamente.
2. **Aritmética sin Punto Flotante (`INTEGER` escala fija):**
   - Dinero, cantidades y factores (`*_scaled`): **`INTEGER` escala `10^4`** (`$299.00` = `2990000`, `1.0000 kg` = `10000`, `85.5 g` = `855000`).
   - Porcentajes (`*_bps`): **Puntos base (`10^2` por 1%)** → `15%` = `1500`, `5.5%` = `550`, `100%` = `10000`.
3. **Metadatos Local-First en tablas sincronizables:** `workspace_id`, `created_at`, `updated_at`, `deleted_at` (*soft delete / tombstone*), `hlc_timestamp`, `version`, `device_id`, `sync_status` (`local_only | pending | synced | conflict`).
4. **Reglas de Negocio Reflejadas en el Esquema:**
   - **3 tipos de cotización** (`product_sale`, `production`, `service`) sobre una cabecera unificada + tablas de detalle especializadas.
   - **Cliente opcional (`contact_id NULL`)** en cotizaciones y ventas.
   - **Relación Multi-Venta (`1:N`):** Una misma cotización puede generar **múltiples ventas** (`sale_items.quotation_id`), congelando *snapshots* de costo y precio para calcular ganancias históricas reales.
   - **Conversión exacta de unidades:** Tabla `units_of_measure` que permite comprar en `kg` y cotizar en `g` (o `L → ml`, `hr → min`, etc.).

---

## 2. Diagrama Entidad-Relación

```mermaid
erDiagram
    WORKSPACES ||--o{ USERS : has
    WORKSPACES ||--o{ ROLES : defines
    WORKSPACES ||--o{ PRICING_PROFILES : configures
    WORKSPACES ||--o{ CONTACTS : lists
    WORKSPACES ||--o{ CATALOG_ITEMS : lists
    WORKSPACES ||--o{ MACHINES : owns
    WORKSPACES ||--o{ QUOTATIONS : creates
    WORKSPACES ||--o{ SALES : records

    ROLES ||--o{ ROLE_PERMISSIONS : grants
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : maps
    USERS ||--o{ USER_ROLE_ASSIGNMENTS : holds
    USERS ||--o{ USER_PERMISSION_OVERRIDES : overrides

    UNITS_OF_MEASURE ||--o{ CATALOG_ITEMS : purchased_in
    QUOTATIONS ||--o| CATALOG_ITEMS : published_as_product

    CONTACTS ||--o{ QUOTATIONS : optional_client
    QUOTATIONS ||--o{ QUOTATION_PRODUCT_LINES : has_products
    QUOTATIONS ||--o{ QUOTATION_MATERIALS : uses_materials
    QUOTATIONS ||--o{ QUOTATION_SUPPLIES : uses_supplies
    QUOTATIONS ||--o{ QUOTATION_LABOR_LINES : uses_labor
    QUOTATIONS ||--o{ QUOTATION_MACHINE_LINES : uses_machines
    QUOTATIONS ||--o{ QUOTATION_EXTERNAL_SERVICES : uses_post_process

    MACHINES ||--o{ QUOTATION_MACHINE_LINES : runs_on
    CATALOG_ITEMS ||--o{ QUOTATION_PRODUCT_LINES : referenced
    CATALOG_ITEMS ||--o{ QUOTATION_MATERIALS : consumed
    CATALOG_ITEMS ||--o{ QUOTATION_SUPPLIES : consumed

    CONTACTS ||--o{ SALES : optional_buyer
    SALES ||--o{ SALE_ITEMS : contains
    QUOTATIONS ||--o{ SALE_ITEMS : sold_multiple_times
    CATALOG_ITEMS ||--o{ SALE_ITEMS : direct_item
    SALES ||--o{ SALE_PAYMENTS : paid_by
```

---

## 3. Esquema SQL Completo (DDL SQLite 3)

### 3.1 Núcleo de Sistema, Configuración y Perfiles de % Beneficio (`mod-settings`)

```sql
CREATE TABLE workspaces (
    id                          TEXT PRIMARY KEY,
    name                        TEXT NOT NULL,
    business_display_name       TEXT,
    tax_id                      TEXT,
    phone                       TEXT,
    address                     TEXT,
    logo_blob_id                TEXT,
    base_currency               TEXT NOT NULL DEFAULT 'MXN',
    -- Parámetros globales de costeo, impuestos obligatorios y redondeo (escala 10^4 y bps)
    electricity_kwh_cost_scaled INTEGER NOT NULL DEFAULT 30000,   -- ej. $3.0000 / kWh
    default_waste_bps           INTEGER NOT NULL DEFAULT 500,     -- 5% merma por defecto
    default_tax_rate_bps        INTEGER NOT NULL DEFAULT 1600,    -- 16% impuesto obligatorio por defecto
    default_profit_margin_bps   INTEGER NOT NULL DEFAULT 10000,   -- 100% beneficio interno por defecto (oculto al cliente)
    default_rounding_mode       TEXT NOT NULL DEFAULT 'none'
                                CHECK (default_rounding_mode IN ('none', 'nearest', 'ceil', 'floor')),
    default_rounding_step_scaled INTEGER NOT NULL DEFAULT 10000,  -- ej. $1.00 = 10000, $5.00 = 50000, $10.00 = 100000
    default_rounding_target     TEXT NOT NULL DEFAULT 'with_tax'
                                CHECK (default_rounding_target IN ('with_tax', 'without_tax', 'unit_with_tax', 'unit_without_tax')),
    note_footer_text            TEXT,                             -- Pie de nota de venta
    -- Modo de operación Local-First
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

-- Dispositivos locales y conocidos (evita colisiones de folios offline)
CREATE TABLE devices (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    short_code      TEXT NOT NULL,              -- ej. 'D01'
    name            TEXT NOT NULL,              -- ej. 'PC Oficina Windows'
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
    prefix          TEXT NOT NULL,              -- ej. 'COT-D01-' o 'NOTA-D01-'
    next_number     INTEGER NOT NULL DEFAULT 1,
    padding         INTEGER NOT NULL DEFAULT 6,
    updated_at      INTEGER NOT NULL,
    UNIQUE(workspace_id, device_id, doc_type)
);

-- Catálogo de unidades y factores de conversión exactos (permite comprar en kg y cotizar en g)
CREATE TABLE units_of_measure (
    id                      TEXT PRIMARY KEY,   -- ej. 'g', 'kg', 'ml', 'l', 'mm', 'cm', 'm', 'min', 'hr', 'unit'
    code                    TEXT NOT NULL UNIQUE,
    name                    TEXT NOT NULL,
    dimension               TEXT NOT NULL CHECK (dimension IN ('mass', 'volume', 'length', 'time', 'area', 'count')),
    to_base_factor_scaled   INTEGER NOT NULL,   -- Respecto a unidad base: g=10000, kg=10000000 (1000 * 10^4), min=10000, hr=600000
    is_system               INTEGER NOT NULL DEFAULT 1
);

-- Categorías reutilizables para catálogo y reglas de % de beneficio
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

-- Valores predeterminados de % de beneficio interno y redondeo por tipo de cotización y/o categoría
CREATE TABLE pricing_profiles (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    name                        TEXT NOT NULL,              -- ej. 'Impresión 3D Estándar', 'Sublimación', 'Servicios'
    quotation_type              TEXT NOT NULL CHECK (quotation_type IN ('product_sale', 'production', 'service')),
    category_id                 TEXT REFERENCES categories(id), -- NULL = default general del tipo
    default_profit_margin_bps   INTEGER NOT NULL DEFAULT 10000, -- 100% (10000 bps) por defecto; ajuste interno oculto al cliente
    min_profit_margin_bps       INTEGER NOT NULL DEFAULT 0, -- Piso controlado por permiso ABAC
    default_waste_bps           INTEGER,                    -- Override opcional de merma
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
```

---

### 3.2 Seguridad, Usuarios, Permisos Atómicos y Auditoría (`core-auth-rbac`)

```sql
CREATE TABLE users (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    username        TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    email           TEXT,
    password_hash   TEXT NOT NULL,              -- Argon2id
    pin_hash        TEXT,                       -- PIN para elevación de supervisor offline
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
    code            TEXT PRIMARY KEY,           -- ej. 'quotations:margin:override', 'sales:profit:view'
    module_id       TEXT NOT NULL,
    resource        TEXT NOT NULL,
    action          TEXT NOT NULL,
    description     TEXT NOT NULL,
    supports_scope  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE roles (
    id              TEXT PRIMARY KEY,
    workspace_id    TEXT NOT NULL REFERENCES workspaces(id),
    code            TEXT NOT NULL,              -- 'owner', 'admin', 'quoter', 'seller', custom...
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
    scope_json      TEXT NOT NULL DEFAULT '{}', -- ej. '{"min_profit_margin_bps": 2000}'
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

-- Overrides atómicos por usuario (DENY siempre prevalece sobre ALLOW)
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
```

---

### 3.3 Motor de Sincronización Local-First (`core-sync` — Infraestructura Local)

```sql
CREATE TABLE sync_state (
    workspace_id            TEXT PRIMARY KEY REFERENCES workspaces(id),
    last_pull_cursor        TEXT,
    last_push_hlc           TEXT,
    last_successful_sync_at INTEGER,
    last_error              TEXT,
    is_syncing              INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE sync_outbox (
    id              TEXT PRIMARY KEY,           -- mutation_id (idempotencia en servidor)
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
```

---

### 3.4 Lista de Clientes y Proveedores (`mod-contacts`)

```sql
CREATE TABLE contacts (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    contact_type        TEXT NOT NULL CHECK (contact_type IN ('customer', 'supplier', 'both')),
    icon                TEXT,
    display_name        TEXT NOT NULL,
    legal_name          TEXT,                   -- Preparado para facturación futura
    tax_id              TEXT,                   -- RFC / NIT / NIF opcional
    tax_regime          TEXT,                   -- Opcional para facturación futura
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
```

---

### 3.5 Listas de Productos, Materiales, Insumos, Máquinas y Tarifas (`mod-catalog`)

```sql
-- Lista unificada de Productos vendibles, Materiales (ej. filamento), Insumos y Servicios catálogo
CREATE TABLE catalog_items (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    category_id                 TEXT REFERENCES categories(id),
    supplier_contact_id         TEXT REFERENCES contacts(id),     -- Proveedor habitual (opcional)
    item_kind                   TEXT NOT NULL
                                CHECK (item_kind IN ('product', 'material', 'supply', 'service')),
    icon                        TEXT,
    sku                         TEXT,
    barcode                     TEXT,
    name                        TEXT NOT NULL,                    -- ej. 'Filamento PLA Negro 1kg', 'Taza Blanca 11oz'
    description                 TEXT,
    -- Unidad y presentación de compra (clave para calcular costo por gramo/pieza/ml)
    purchase_unit_id            TEXT NOT NULL REFERENCES units_of_measure(id), -- ej. 'kg'
    purchase_pack_qty_scaled    INTEGER NOT NULL DEFAULT 10000,   -- ej. 1.0000 kg = 10000
    purchase_cost_scaled        INTEGER NOT NULL DEFAULT 0,       -- ej. $299.0000 = 2990000
    -- Unidad habitual de uso en cotizaciones (ej. 'g' aunque se compre en 'kg')
    default_usage_unit_id       TEXT NOT NULL REFERENCES units_of_measure(id),
    -- Precio cuando se vende directamente (Tipo 1: Cotización de Productos o venta directa)
    pricing_mode                TEXT NOT NULL DEFAULT 'cost_plus_margin'
                                CHECK (pricing_mode IN ('fixed_price', 'cost_plus_margin')),
    default_profit_margin_bps   INTEGER NOT NULL DEFAULT 10000,   -- 100% por defecto (uso interno)
    tax_rate_bps                INTEGER NOT NULL DEFAULT 1600,    -- 16% impuesto obligatorio por defecto en cada producto a la venta
    sale_price_without_tax_scaled INTEGER NOT NULL DEFAULT 0,     -- Precio de venta unitario SIN impuesto (NO usado en producción)
    sale_price_with_tax_scaled  INTEGER NOT NULL DEFAULT 0,       -- Precio de venta unitario CON impuesto (desglose listo)
    -- Si este producto nació desde una Cotización de Producción publicada al catálogo
    source_quotation_id         TEXT,
    track_inventory             INTEGER NOT NULL DEFAULT 0,       -- 0 = sin control estricto de stock
    min_stock_scaled            INTEGER NOT NULL DEFAULT 0,
    image_blob_id               TEXT REFERENCES sync_blobs(id),
    is_active                   INTEGER NOT NULL DEFAULT 1,
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending'
);

-- Lista de Máquinas y Equipos (impresoras 3D, planchas, cortadoras, hornos, etc.)
CREATE TABLE machines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    icon                            TEXT,
    name                            TEXT NOT NULL,                -- ej. 'Impresora 3D Bambu A1'
    model                           TEXT,
    power_watts                     INTEGER NOT NULL DEFAULT 0,   -- Consumo eléctrico en Watts (ej. 150)
    kwh_cost_override_scaled        INTEGER,                      -- NULL = usa workspaces.electricity_kwh_cost_scaled
    depreciation_per_hour_scaled    INTEGER NOT NULL DEFAULT 0,   -- Amortización por hora de uso
    maintenance_per_hour_scaled     INTEGER NOT NULL DEFAULT 0,   -- Desgaste/boquillas/mantenimiento por hora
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

-- Lista de Tarifas de Mano de Obra y Procesos / Post-procesado reutilizables
CREATE TABLE labor_and_process_rates (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    rate_kind           TEXT NOT NULL CHECK (rate_kind IN ('labor', 'post_process', 'service_task')),
    icon                TEXT,
    name                TEXT NOT NULL,                            -- ej. 'Armado y lijado', 'Pintado acrílico'
    billing_mode        TEXT NOT NULL CHECK (billing_mode IN ('hourly', 'fixed')),
    rate_cost_scaled    INTEGER NOT NULL DEFAULT 0,               -- Costo interno (por hora o fijo)
    default_price_scaled INTEGER NOT NULL DEFAULT 0,              -- Precio sugerido si se usa en Cotización de Servicio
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

-- Inventario ligero opcional (Append-Only Ledger para materiales/insumos/productos con track_inventory = 1)
CREATE TABLE inventory_movements (
    id                  TEXT PRIMARY KEY,
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    catalog_item_id     TEXT NOT NULL REFERENCES catalog_items(id),
    movement_type       TEXT NOT NULL CHECK (movement_type IN ('purchase_in', 'sale_out', 'production_out', 'adjustment')),
    qty_delta_base_scaled INTEGER NOT NULL,                       -- En la unidad base de la dimensión (ej. gramos o piezas)
    unit_cost_scaled    INTEGER NOT NULL DEFAULT 0,
    reference_type      TEXT,                                     -- 'sale', 'manual'
    reference_id        TEXT,
    notes               TEXT,
    created_by_user_id  TEXT NOT NULL REFERENCES users(id),
    created_at          INTEGER NOT NULL,
    hlc_timestamp       TEXT NOT NULL,
    device_id           TEXT NOT NULL,
    sync_status         TEXT NOT NULL DEFAULT 'pending'
);

CREATE TABLE inventory_balances (
    workspace_id        TEXT NOT NULL REFERENCES workspaces(id),
    catalog_item_id     TEXT NOT NULL REFERENCES catalog_items(id),
    qty_on_hand_base_scaled INTEGER NOT NULL DEFAULT 0,
    updated_at          INTEGER NOT NULL,
    PRIMARY KEY (workspace_id, catalog_item_id)
);
```

---

### 3.6 Módulo Grande #1: Cotizaciones — 3 Tipos (`mod-quotations`)

```sql
CREATE TABLE quotations (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    folio                       TEXT NOT NULL,                    -- ej. 'COT-D01-000042'
    quotation_type              TEXT NOT NULL
                                CHECK (quotation_type IN ('product_sale', 'production', 'service')),
    icon                        TEXT,
    title                       TEXT NOT NULL,                    -- ej. 'Figura Dragón 18cm', 'Reparación Laptop'
    description                 TEXT,
    contact_id                  TEXT REFERENCES contacts(id),     -- OPCIONAL (NULL = independiente/reutilizable)
    category_id                 TEXT REFERENCES categories(id),
    is_template                 INTEGER NOT NULL DEFAULT 0,       -- 1 = destacada como receta/plantilla reutilizable
    status                      TEXT NOT NULL DEFAULT 'draft'
                                CHECK (status IN ('draft', 'ready', 'sent', 'archived')),
    -- Rendimiento de producción (ej. 1.0000 pieza o lote de 12.0000 piezas)
    batch_qty_scaled            INTEGER NOT NULL DEFAULT 10000,
    batch_unit_label            TEXT NOT NULL DEFAULT 'pieza',
    -- Desglose de costos directos (escala 10^4, costo puro sin ganancia intermedia)
    products_subtotal_scaled    INTEGER NOT NULL DEFAULT 0,       -- Líneas de Tipo 1 o refacciones
    materials_cost_scaled       INTEGER NOT NULL DEFAULT 0,
    supplies_cost_scaled        INTEGER NOT NULL DEFAULT 0,
    labor_cost_scaled           INTEGER NOT NULL DEFAULT 0,
    machine_energy_cost_scaled  INTEGER NOT NULL DEFAULT 0,
    machine_wear_cost_scaled    INTEGER NOT NULL DEFAULT 0,
    external_services_cost_scaled INTEGER NOT NULL DEFAULT 0,
    direct_cost_total_scaled    INTEGER NOT NULL DEFAULT 0,       -- Costo real total de producir/surtir
    -- Aplicación del % de beneficio interno (oculto al cliente), impuestos obligatorios y redondeo
    profit_margin_bps               INTEGER NOT NULL DEFAULT 10000,   -- 100% por defecto; editable directo en cotización (ajuste interno)
    profit_amount_scaled            INTEGER NOT NULL DEFAULT 0,       -- Ganancia interna proyectada (base sin impuesto - costo directo)
    subtotal_before_disc_scaled     INTEGER NOT NULL DEFAULT 0,       -- Monto SIN impuesto antes de descuento y redondeo
    discount_total_scaled           INTEGER NOT NULL DEFAULT 0,       -- Descuento aplicado sobre base sin impuesto
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,    -- 16% obligatorio por defecto (en Tipo 1 se acumula por línea)
    -- Configuración de redondeo elegida en esta cotización
    rounding_mode                   TEXT NOT NULL DEFAULT 'none'
                                    CHECK (rounding_mode IN ('none', 'nearest', 'ceil', 'floor')),
    rounding_step_scaled            INTEGER NOT NULL DEFAULT 10000,   -- Múltiplo deseado (ej. $1.00 = 10000, $5.00 = 50000)
    rounding_target                 TEXT NOT NULL DEFAULT 'with_tax'
                                    CHECK (rounding_target IN ('with_tax', 'without_tax', 'unit_with_tax', 'unit_without_tax')),
    calculated_total_with_tax_scaled INTEGER NOT NULL DEFAULT 0,      -- Total CON impuesto exacto antes de aplicar redondeo
    rounding_adjustment_scaled      INTEGER NOT NULL DEFAULT 0,       -- Diferencia exacta introducida por el redondeo (+/-)
    -- Desglose final siempre cuadrado: subtotal_without_tax + tax_total == total_with_tax
    subtotal_without_tax_scaled     INTEGER NOT NULL DEFAULT 0,       -- Total final SIN impuesto
    tax_total_scaled                INTEGER NOT NULL DEFAULT 0,       -- Impuesto desglosado
    total_with_tax_scaled           INTEGER NOT NULL DEFAULT 0,       -- Total final CON impuesto (redondeado si aplica)
    unit_cost_scaled                INTEGER NOT NULL DEFAULT 0,       -- direct_cost_total / batch_qty (uso interno)
    unit_price_without_tax_scaled   INTEGER NOT NULL DEFAULT 0,       -- subtotal_without_tax / batch_qty
    unit_price_with_tax_scaled      INTEGER NOT NULL DEFAULT 0,       -- total_with_tax / batch_qty
    -- Publicación opcional al catálogo (cuando una producción se vuelve producto vendible)
    published_catalog_item_id   TEXT REFERENCES catalog_items(id),
    valid_until                 INTEGER,
    terms_and_notes             TEXT,
    internal_notes              TEXT,
    created_by_user_id          TEXT NOT NULL REFERENCES users(id),
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, folio)
);

-- 1) Líneas de Productos (Principal en Tipo 1 'product_sale'; NO usadas en Tipo 3 'service')
CREATE TABLE quotation_product_lines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                    TEXT NOT NULL REFERENCES quotations(id),
    line_order                      INTEGER NOT NULL,
    catalog_item_id                 TEXT REFERENCES catalog_items(id),    -- NULL permitido para concepto manual
    description                     TEXT NOT NULL,
    qty_scaled                      INTEGER NOT NULL,
    unit_cost_snapshot              INTEGER NOT NULL DEFAULT 0,           -- Costo real interno para proyectar utilidad
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,        -- 16% por defecto (heredado del producto)
    unit_price_without_tax_scaled   INTEGER NOT NULL,                     -- Precio unitario SIN impuesto
    unit_price_with_tax_scaled      INTEGER NOT NULL,                     -- Precio unitario CON impuesto
    discount_bps                    INTEGER NOT NULL DEFAULT 0,
    line_subtotal_without_tax_scaled INTEGER NOT NULL,                    -- Base gravable de la línea SIN impuesto
    line_tax_scaled                 INTEGER NOT NULL,                     -- Impuesto desglosado de la línea
    line_total_with_tax_scaled      INTEGER NOT NULL,                     -- Total de la línea CON impuesto
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

-- 2) Materiales de Producción (Principal en Tipo 2 'production'; opcional en Tipo 3) — AL COSTO PURO
CREATE TABLE quotation_materials (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                TEXT NOT NULL REFERENCES quotations(id),
    line_order                  INTEGER NOT NULL,
    catalog_item_id             TEXT REFERENCES catalog_items(id), -- ej. Filamento PLA Negro (comprado en kg)
    name_snapshot               TEXT NOT NULL,
    usage_unit_id               TEXT NOT NULL REFERENCES units_of_measure(id), -- ej. 'g'
    qty_used_scaled             INTEGER NOT NULL,                 -- ej. 85.0000 g = 850000
    waste_bps                   INTEGER NOT NULL DEFAULT 0,       -- ej. 500 = 5% merma/soportes
    unit_cost_in_usage_unit_scaled INTEGER NOT NULL,              -- Costo puro por 1 unidad de uso (ej. $0.2990/g = 2990)
    line_cost_total_scaled      INTEGER NOT NULL,                 -- qty_used * (1 + waste) * unit_cost
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending'
);

-- 3) Insumos Auxiliares y Refacciones (Tipo 2 'production' y refacciones/materiales en Tipo 3 'service') — AL COSTO PURO
CREATE TABLE quotation_supplies (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    catalog_item_id         TEXT REFERENCES catalog_items(id),    -- ej. Caja, pegamento, tinta, bolsa
    name_snapshot           TEXT NOT NULL,
    usage_unit_id           TEXT NOT NULL REFERENCES units_of_measure(id),
    qty_used_scaled         INTEGER NOT NULL,
    unit_cost_scaled        INTEGER NOT NULL,                     -- Costo puro sin margen
    line_cost_total_scaled  INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

-- 4) Mano de Obra y Actividades de Servicio (Tipo 2 'production' y Principal en Tipo 3 'service')
CREATE TABLE quotation_labor_lines (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    rate_id                 TEXT REFERENCES labor_and_process_rates(id),
    description             TEXT NOT NULL,                        -- ej. 'Limpieza y armado' o 'Reparación de placa'
    billing_mode            TEXT NOT NULL CHECK (billing_mode IN ('hourly', 'fixed')),
    duration_minutes        INTEGER NOT NULL DEFAULT 0,           -- Usado si billing_mode = 'hourly'
    qty_scaled              INTEGER NOT NULL DEFAULT 10000,       -- Usado si billing_mode = 'fixed'
    unit_rate_scaled        INTEGER NOT NULL,                     -- Costo/tarifa por hora o fija
    line_total_scaled       INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);

-- 5) Uso de Máquinas y Consumo Eléctrico (Tipo 2 'production'; opcional en Tipo 3)
CREATE TABLE quotation_machine_lines (
    id                              TEXT PRIMARY KEY,
    workspace_id                    TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id                    TEXT NOT NULL REFERENCES quotations(id),
    line_order                      INTEGER NOT NULL,
    machine_id                      TEXT REFERENCES machines(id),
    machine_name_snapshot           TEXT NOT NULL,
    usage_minutes                   INTEGER NOT NULL,             -- Tiempo de impresión / operación en minutos
    power_watts_snapshot            INTEGER NOT NULL DEFAULT 0,
    kwh_cost_snapshot_scaled        INTEGER NOT NULL DEFAULT 0,   -- Tarifa kWh usada en el cálculo
    energy_cost_scaled              INTEGER NOT NULL DEFAULT 0,   -- (watts/1000) * (min/60) * kwh_cost
    wear_cost_scaled                INTEGER NOT NULL DEFAULT 0,   -- (min/60) * (depreciation + maintenance)
    line_cost_total_scaled          INTEGER NOT NULL,             -- energy_cost + wear_cost
    created_at                      INTEGER NOT NULL,
    updated_at                      INTEGER NOT NULL,
    deleted_at                      INTEGER,
    hlc_timestamp                   TEXT NOT NULL,
    version                         INTEGER NOT NULL DEFAULT 1,
    device_id                       TEXT NOT NULL,
    sync_status                     TEXT NOT NULL DEFAULT 'pending'
);

-- 6) Servicios Externos y Post-procesado (ej. pintura de figura, envío especial, maquila)
CREATE TABLE quotation_external_services (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    quotation_id            TEXT NOT NULL REFERENCES quotations(id),
    line_order              INTEGER NOT NULL,
    rate_id                 TEXT REFERENCES labor_and_process_rates(id),
    supplier_contact_id     TEXT REFERENCES contacts(id),         -- Opcional: pintor/taller externo
    description             TEXT NOT NULL,                        -- ej. 'Pintado a mano de figura'
    qty_scaled              INTEGER NOT NULL DEFAULT 10000,
    unit_cost_scaled        INTEGER NOT NULL,                     -- Al costo puro en producción
    line_cost_total_scaled  INTEGER NOT NULL,
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending'
);
```

---

### 3.7 Módulo Grande #2: Ventas, Notas y Ganancias (`mod-sales`)

```sql
CREATE TABLE sales (
    id                      TEXT PRIMARY KEY,
    workspace_id            TEXT NOT NULL REFERENCES workspaces(id),
    sale_note_folio         TEXT NOT NULL,                        -- ej. 'NOTA-D01-000018'
    icon                    TEXT,
    contact_id              TEXT REFERENCES contacts(id),         -- NULL = Público en general
    customer_name_snapshot  TEXT,                                 -- Nombre impreso en la nota
    sale_date               INTEGER NOT NULL,
    status                  TEXT NOT NULL DEFAULT 'open'
                            CHECK (status IN ('open', 'partial_paid', 'paid', 'delivered', 'cancelled')),
    -- Totales reales congelados con desglose SIN/CON impuesto y ganancias exactas
    total_cost_scaled           INTEGER NOT NULL DEFAULT 0,       -- Costo real acumulado de los ítems vendidos (uso interno)
    subtotal_without_tax_scaled INTEGER NOT NULL DEFAULT 0,       -- Ingreso neto SIN impuesto (ya con descuentos/redondeo)
    discount_total_scaled       INTEGER NOT NULL DEFAULT 0,
    tax_total_scaled            INTEGER NOT NULL DEFAULT 0,       -- Impuesto desglosado
    rounding_adjustment_scaled  INTEGER NOT NULL DEFAULT 0,       -- Ajuste por redondeo aplicado en la venta
    total_with_tax_scaled       INTEGER NOT NULL DEFAULT 0,       -- Total final CON impuesto cobrado al cliente
    gross_profit_scaled         INTEGER NOT NULL DEFAULT 0,       -- subtotal_without_tax - total_cost (el IVA no es ganancia)
    paid_total_scaled           INTEGER NOT NULL DEFAULT 0,       -- Suma de pagos/anticipos recibidos
    -- Preparado para facturación futura (sin acoplar lógica fiscal hoy)
    invoicing_status        TEXT NOT NULL DEFAULT 'not_invoiced'
                            CHECK (invoicing_status IN ('not_invoiced', 'pending_invoice', 'invoiced')),
    external_invoice_ref    TEXT,
    notes_for_customer      TEXT,                                 -- Visible en la nota de venta
    internal_notes          TEXT,
    created_by_user_id      TEXT NOT NULL REFERENCES users(id),
    created_at              INTEGER NOT NULL,
    updated_at              INTEGER NOT NULL,
    deleted_at              INTEGER,
    hlc_timestamp           TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1,
    device_id               TEXT NOT NULL,
    sync_status             TEXT NOT NULL DEFAULT 'pending',
    UNIQUE(workspace_id, sale_note_folio)
);

-- Ítems de venta: soporta vender la MISMA cotización múltiples veces (1:N) o productos directos
CREATE TABLE sale_items (
    id                          TEXT PRIMARY KEY,
    workspace_id                TEXT NOT NULL REFERENCES workspaces(id),
    sale_id                     TEXT NOT NULL REFERENCES sales(id),
    line_order                  INTEGER NOT NULL,
    source_type                 TEXT NOT NULL CHECK (source_type IN ('quotation', 'catalog_item', 'manual')),
    quotation_id                TEXT REFERENCES quotations(id),   -- Relación N:1 (una cotización -> muchas ventas)
    quotation_type_snapshot     TEXT,                             -- 'product_sale' | 'production' | 'service'
    catalog_item_id             TEXT REFERENCES catalog_items(id),
    description                 TEXT NOT NULL,
    qty_scaled                  INTEGER NOT NULL,                 -- Cantidad de lotes/piezas vendidas
    unit_cost_snapshot_scaled       INTEGER NOT NULL DEFAULT 0,       -- Costo unitario real congelado al vender (uso interno)
    tax_rate_bps                    INTEGER NOT NULL DEFAULT 1600,    -- 16% por defecto
    unit_price_without_tax_scaled   INTEGER NOT NULL,                 -- Precio unitario SIN impuesto
    unit_price_with_tax_scaled      INTEGER NOT NULL,                 -- Precio unitario CON impuesto
    discount_bps                    INTEGER NOT NULL DEFAULT 0,
    line_cost_total_scaled          INTEGER NOT NULL DEFAULT 0,
    line_subtotal_without_tax_scaled INTEGER NOT NULL,                -- Total línea SIN impuesto
    line_tax_scaled                 INTEGER NOT NULL,                 -- Impuesto de la línea
    line_total_with_tax_scaled      INTEGER NOT NULL,                 -- Total línea CON impuesto
    line_profit_scaled              INTEGER NOT NULL DEFAULT 0,       -- line_subtotal_without_tax - line_cost_total
    created_at                  INTEGER NOT NULL,
    updated_at                  INTEGER NOT NULL,
    deleted_at                  INTEGER,
    hlc_timestamp               TEXT NOT NULL,
    version                     INTEGER NOT NULL DEFAULT 1,
    device_id                   TEXT NOT NULL,
    sync_status                 TEXT NOT NULL DEFAULT 'pending'
);

-- Ledger INMUTABLE (Append-Only) de anticipos, abonos y liquidaciones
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
```

---

## 4. Triggers de Integridad, Vistas de Ganancias y Búsqueda FTS5

### 4.1 Trigger de Proyección de Inventario Ligero

```sql
CREATE TRIGGER trg_inventory_movements_after_insert
AFTER INSERT ON inventory_movements
BEGIN
    INSERT INTO inventory_balances (workspace_id, catalog_item_id, qty_on_hand_base_scaled, updated_at)
    VALUES (NEW.workspace_id, NEW.catalog_item_id, NEW.qty_delta_base_scaled, NEW.created_at)
    ON CONFLICT(workspace_id, catalog_item_id) DO UPDATE SET
        qty_on_hand_base_scaled = inventory_balances.qty_on_hand_base_scaled + excluded.qty_on_hand_base_scaled,
        updated_at = MAX(inventory_balances.updated_at, excluded.updated_at);
END;
```

### 4.2 Vista Rápida de Ventas y Ganancias por Cotización (Multi-Venta)

```sql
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
```

### 4.3 Búsqueda Instantánea Offline (SQLite FTS5 — Migración Futura)

> **Nota v0.1:** En la migración `0001_init.sql` actual no se incluyen todavía las tablas virtuales `FTS5`; la búsqueda rápida (`quick_find`) opera con consultas `LIKE` y estas tablas se añadirán en una migración futura (`0002_fts5.sql`).

```sql
CREATE VIRTUAL TABLE catalog_items_fts USING fts5(
    catalog_item_id UNINDEXED,
    workspace_id UNINDEXED,
    item_kind UNINDEXED,
    sku,
    barcode,
    name,
    description,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE VIRTUAL TABLE contacts_fts USING fts5(
    contact_id UNINDEXED,
    workspace_id UNINDEXED,
    display_name,
    legal_name,
    tax_id,
    phone,
    email,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE VIRTUAL TABLE quotations_fts USING fts5(
    quotation_id UNINDEXED,
    workspace_id UNINDEXED,
    folio,
    title,
    description,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

---

## 5. Índices Estratégicos

```sql
-- Sincronización
CREATE INDEX idx_sync_outbox_pending ON sync_outbox(workspace_id, status, hlc_timestamp)
    WHERE status IN ('pending', 'in_flight');
CREATE INDEX idx_sync_conflicts_open ON sync_conflicts(workspace_id, resolution_status)
    WHERE resolution_status = 'open';

-- Permisos y auditoría
CREATE INDEX idx_user_roles_lookup ON user_role_assignments(user_id, workspace_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_user_overrides_lookup ON user_permission_overrides(user_id, permission_code) WHERE deleted_at IS NULL;
CREATE INDEX idx_audit_logs_entity ON audit_logs(workspace_id, entity_type, entity_id, created_at DESC);

-- Catálogo y configuración
CREATE INDEX idx_catalog_items_kind ON catalog_items(workspace_id, item_kind, is_active) WHERE deleted_at IS NULL;
CREATE INDEX idx_catalog_items_barcode ON catalog_items(workspace_id, barcode) WHERE deleted_at IS NULL;
CREATE INDEX idx_pricing_profiles_lookup ON pricing_profiles(workspace_id, quotation_type, category_id) WHERE deleted_at IS NULL;

-- Cotizaciones (3 tipos + detalles)
CREATE INDEX idx_quotations_list ON quotations(workspace_id, quotation_type, is_template, updated_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_quotations_contact ON quotations(workspace_id, contact_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_products_parent ON quotation_product_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_materials_parent ON quotation_materials(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_supplies_parent ON quotation_supplies(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_labor_parent ON quotation_labor_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_machines_parent ON quotation_machine_lines(quotation_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_q_ext_srv_parent ON quotation_external_services(quotation_id, line_order) WHERE deleted_at IS NULL;

-- Ventas, ganancias y pagos
CREATE INDEX idx_sales_date_status ON sales(workspace_id, status, sale_date DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_items_sale ON sale_items(sale_id, line_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_items_quotation ON sale_items(quotation_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_sale_payments_sale ON sale_payments(sale_id, paid_at DESC);
```

---

## 6. Migraciones, Datos Semilla, Cifrado y Respaldos Locales

| Aspecto | Implementación en Rust + Tauri v2 |
| :--- | :--- |
| **Migraciones Versionadas** | Migraciones SQL embebidas en Rust (`sqlx::migrate!` o `refinery`) respaldadas por `PRAGMA user_version` + snapshot automático previo en `backups/pre_migration/`. |
| **Datos Semilla Iniciales** | Al crear un Workspace local se precargan automáticamente: `units_of_measure` (`g`, `kg`, `oz`, `lb`, `ml`, `l`, `mm`, `cm`, `m`, `min`, `hr`, `unit`), impuesto global por defecto **`16%` (`1600 bps`)**, beneficio interno por defecto **`100%` (`10000 bps`)**, roles base (`owner`, `admin`, `quoter`, `seller`), catálogo de permisos atómicos y 3 perfiles iniciales en `pricing_profiles` (`product_sale`, `production`, `service`). |
| **Cifrado en Reposo (Opcional)** | `rusqlite` compilado con `bundled-sqlcipher` (AES-256), llave protegida en *Windows Credential Manager*, *Linux libsecret* y *Android Keystore*. |
| **Respaldo 100% Local (`.pingubak`)** | `VACUUM INTO '<ruta>'` en caliente (compatible con `WAL`) + manifiesto JSON con versión de esquema y SHA-256 + cifrado opcional por contraseña. |
| **Mantenimiento Automático** | `PRAGMA wal_checkpoint(TRUNCATE);`, `PRAGMA quick_check;` y purga periódica de registros `acked` en `sync_outbox` mayores a 30 días. |
