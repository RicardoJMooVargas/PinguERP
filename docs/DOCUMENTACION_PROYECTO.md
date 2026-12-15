# Documentación del Proyecto — `PinguCotization`

> **Versión documentada:** `v0.1` (Windows Desktop — Local-First)  
> **Stack:** Tauri v2 (Rust) + Vue 3 + TypeScript + Tailwind CSS v4 + SQLite 3

---

## 1. Ejecución, Construcción y Configuración

### 1.1 Prerrequisitos (Windows)

- **Node.js** `>= 20` (probado con `v24.15`) y **pnpm** (`v12+`).
- **Rust / Cargo** con toolchain `stable-x86_64-pc-windows-msvc`.
- **Visual Studio C++ Build Tools** (componente *Desktop development with C++*).
- **Microsoft Edge WebView2** (preinstalado en Windows 10/11).

### 1.2 Instalación de Dependencias

Desde la raíz del repositorio:

```powershell
pnpm install
```

> **Nota de `pnpm`:** El archivo [pnpm-workspace.yaml](file:///c:/Users/MiniPCTab/Repos/PinguCotization/pnpm-workspace.yaml) ya incluye `allowBuilds` para `esbuild` y `@tailwindcss/oxide`, por lo que la instalación completa los scripts nativos sin advertencias.

### 1.3 Ejecución en Modo de Desarrollo

#### Opción A — Aplicación completa en Windows (recomendado)

Ejecuta Vite con recarga en caliente (HMR en `http://localhost:1420`) y abre la ventana nativa de **Tauri v2** conectada a la base de datos **SQLite local real**:

```powershell
# Desde la raíz del repositorio
pnpm dev
```

*(Equivalente explícito: `pnpm --filter pingu-app tauri dev`.)*

- La primera ejecución compila los crates de Rust (puede tardar 1–2 minutos); las siguientes arrancan en segundos.
- Al guardar cambios en Vue/CSS la interfaz se recarga al instante; al modificar archivos `.rs` en `crates/` o `src-tauri/`, Tauri recompila y reinicia la ventana automáticamente.

#### Opción B — Solo Frontend en Navegador (sin compilar Rust)

Útil para revisar estilos o pantallas rápidamente en el navegador usando datos de prueba en memoria (`src/dev/mock-ipc.ts`):

```powershell
# Desde la raíz del repositorio
pnpm --filter pingu-app dev
```

Luego abre `http://localhost:1420/` en tu navegador.

### 1.4 Construcción (Build) y Verificación

```powershell
# Compilar aplicación y generar instalador de producción para Windows (NSIS / MSI)
pnpm build

# Compilar ejecutable Windows en modo debug sin empaquetador (genera target\debug\pingu-app.exe)
pnpm --filter pingu-app tauri build --debug --no-bundle

# Compilar únicamente el frontend web (genera apps/pingu-app/dist/)
pnpm --filter pingu-app build

# Verificar tipos TypeScript/Vue en todos los paquetes del monorepo
pnpm typecheck

# Ejecutar todas las pruebas (Vitest en core-contracts + cargo test en todos los crates Rust)
pnpm test
```

> El archivo `apps/pingu-app/src/dev/mock-ipc.ts` solo se importa dinámicamente cuando `import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)`, por lo que queda excluido del bundle de producción.

### 1.5 Configuración del Proyecto y Almacenamiento Local

- **Archivos de configuración clave:**
  - [package.json](file:///c:/Users/MiniPCTab/Repos/PinguCotization/package.json): scripts globales del monorepo.
  - [pnpm-workspace.yaml](file:///c:/Users/MiniPCTab/Repos/PinguCotization/pnpm-workspace.yaml): workspaces frontend (`apps/*`, `packages/*`, `packages/modules/*`).
  - [Cargo.toml](file:///c:/Users/MiniPCTab/Repos/PinguCotization/Cargo.toml): Cargo Workspace con dependencias compartidas (`rusqlite` `bundled`, `serde`, `uuid` `v7`, `thiserror`) y perfil `release`.
  - [tauri.conf.json](file:///c:/Users/MiniPCTab/Repos/PinguCotization/apps/pingu-app/src-tauri/tauri.conf.json): identificador `com.pingu.cotization`, título `PinguCotization`, ventana `1280×800` (mínimo `960×600`) y puerto dev `1420`.
- **Base de datos local en Windows:**
  - Se crea y migra automáticamente al primer arranque en:
    `%APPDATA%\com.pingu.cotization\pingu.db` (en modo `WAL`, generando `pingu.db-wal` y `pingu.db-shm`).
  - **Datos semilla iniciales:** espacio de trabajo `"Mi Negocio"` (`MXN`), dispositivo `D01`, usuario `admin` (rol `owner`), 12 unidades de medida (`g`, `kg`, `oz`, `lb`, `ml`, `l`, `mm`, `cm`, `m`, `min`, `hr`, `unit`), secuencias `COT-D01-` y `NOTA-D01-`, y registros de demostración (incluyendo la cotización `COT-D01-000001`).
- **Configuración operativa (en la app → `⚙️ Configuración`):**
  - IVA por defecto: **`16%`** (`1600 bps`, obligatorio con desglose sin/con impuesto).
  - Beneficio interno por defecto: **`100%`** (`10000 bps`, editable por cotización y oculto al cliente).
  - Tarifa eléctrica por defecto: **`$3.00 / kWh`**, merma por defecto **`5%`**, y política de redondeo por defecto (`none`, paso `$1.00`, sobre total con IVA).
  - Modo de operación actual: **`100% Local`** (todas las escrituras registran eventos en `sync_outbox` para la futura sincronización opcional a la nube).

---

## 2. Estructura de Carpetas, Arquitectura y Base de Datos

### 2.1 Estructura de Carpetas del Monorepo

```text
PinguCotization/
├── Cargo.toml                            # Cargo Workspace raíz + dependencias Rust compartidas
├── package.json                          # Scripts globales (dev, build, typecheck, test)
├── pnpm-workspace.yaml                   # Workspaces TS/Vue + allowBuilds
├── docs/                                 # Documentación técnica y de diseño
│   ├── ARQUITECTURA_Y_PLAN_ACCION.md
│   ├── ESTRUCTURA_DB_LOCAL.md
│   └── DOCUMENTACION_PROYECTO.md
│
├── apps/
│   └── pingu-app/                        # Aplicación ejecutable Tauri v2 + Vue 3
│       ├── src/
│       │   ├── main.ts                   # Bootstrap Vue + Pinia + registro de módulos
│       │   ├── App.vue                   # Raíz que monta NotionShell
│       │   ├── router/index.ts           # Rutas ensambladas desde cada módulo
│       │   ├── layouts/NotionShell.vue   # Sidebar + TopBar + Ctrl+K + Papelera + RouterView
│       │   ├── pages/HomePage.vue        # Pantalla de Inicio con accesos rápidos y recientes
│       │   ├── styles/main.css           # Entrada Tailwind v4 + tokens del Design System
│       │   └── dev/mock-ipc.ts           # Mock solo para desarrollo en navegador
│       └── src-tauri/                    # Shell nativo Windows (crate pingu-app)
│           ├── tauri.conf.json
│           ├── capabilities/default.json
│           └── src/
│               ├── lib.rs                # Inicialización SQLite + registro de comandos IPC
│               ├── state.rs              # AppState (Mutex<Connection>, Ctx, db_path)
│               ├── error.rs              # AppError serializable a string
│               └── commands/             # Comandos Tauri (app, settings, contacts, catalog, quotations, sales)
│
├── packages/                             # Paquetes Frontend (TypeScript + Vue 3)
│   ├── core-contracts/                   # DTOs TS, ipc.ts, module.ts, format.ts + pruebas Vitest
│   ├── design-system/                    # Atomic Design estilo Notion + tokens.css (pastel blanco/azul/negro)
│   │   └── src/
│   │       ├── atoms/                    # PcButton, PcBadge, MoneyText, PcInlineInput, PcCheckbox...
│   │       ├── molecules/                # PropertyRow, DocRefChip, EmojiPicker, MoneyInput, RoundingControl...
│   │       ├── organisms/                # SidebarNav, TopBar, InlineTable, TotalsBreakdownCard, InternalPanel...
│   │       ├── templates/                # ModuleHomeTemplate, DocumentPageTemplate
│   │       └── composables/              # usePageShell (breadcrumbs, autoguardado, menú •••)
│   └── modules/                          # Módulos UI Vue independientes (exportan ErpUiModule)
│       ├── mod-quotations/               # Home + editor adaptativo de los 3 tipos de cotización
│       ├── mod-sales/                    # KPIs mensuales + notas de venta + pagos
│       ├── mod-catalog/                  # Home + fichas de ítem, máquina y tarifa
│       ├── mod-contacts/                 # Home + ficha de contacto con historial enlazado
│       └── mod-settings/                 # Página de configuración local
│
└── crates/                               # Núcleo Nativo en Rust (Cargo Workspace)
    ├── core-foundation/                  # UUIDv7, HLC, aritmética i64/i128 escala 10^4, redondeo, unidades, DocRef
    ├── core-database/                    # Conexión SQLite WAL, migración 0001_init.sql, seed, outbox, folios, soft_delete
    └── modules/                          # Crates de dominio desacoplados (sin dependencias entre sí)
        ├── mod-quotations/               # calc.rs (motor puro de costeo) + repositorio de cotizaciones
        ├── mod-sales/                    # Conversión multi-venta, pagos Append-Only y KPIs
        ├── mod-catalog/                  # CRUD de ítems, máquinas, tarifas y conversión de costos por unidad
        ├── mod-contacts/                 # CRUD de contactos + consultas de referencias cruzadas
        └── mod-settings/                 # Lectura/actualización de workspace y catálogo de unidades
```

### 2.2 Arquitectura del Sistema

El sistema opera bajo un patrón **Local-First por capas** con frontera estricta entre interfaz (Vue 3) y núcleo de negocio/persistencia (Rust):

```mermaid
flowchart TD
    subgraph UI["Capa de Presentación (Vue 3 + TypeScript + Tailwind v4)"]
        Shell["NotionShell (SidebarNav + TopBar + Ctrl+K + Papelera)"]
        ModsUI["Módulos UI (Cotizaciones, Ventas, Catálogo, Contactos, Configuración)"]
        DS["Design System Atómico (@pingu/design-system)"]
        Contracts["Contratos e IPC (@pingu/core-contracts)"]
    end

    subgraph Tauri["Frontera Nativa (Tauri v2 — apps/pingu-app/src-tauri)"]
        Commands["Comandos IPC (commands/*.rs)"]
        State["AppState (Mutex Connection + Ctx)"]
    end

    subgraph RustCore["Núcleo Local Nativo (Cargo Workspace — crates/)"]
        Domain["Crates de Dominio (mod-quotations, mod-sales, mod-catalog, mod-contacts, mod-settings)"]
        Calc["Motor de Costeo y Redondeo (pingu-foundation + calc.rs)"]
        DBLayer["Persistencia y Outbox (pingu-database)"]
        SQLite[("SQLite 3 Local (WAL + pingu.db)")]
    end

    DS --> Shell & ModsUI
    Shell & ModsUI --> Contracts
    Contracts <-->|"Tauri invoke()"| Commands
    Commands --> State
    State --> Domain
    Domain <--> Calc
    Domain --> DBLayer
    DBLayer <--> SQLite
```

**Reglas arquitectónicas clave:**
- **Entidad Base `Document`:** Todos los documentos de negocio (**Cotizaciones, Notas de Venta, Ítems/Máquinas/Tarifas de Catálogo y Contactos**) comparten la misma plantilla base (`DocumentPageTemplate`), contrato de rutas (`@pingu/core-contracts/src/document.ts`) y acciones (`useDocumentActions`), conectados directamente con la **Pantalla de Documento**, el **Menú Contextual** (estilo Windows 11 con borde LED animado) y el **Sidebar**:
  - **Propiedades por defecto:** `id`, `icon`, `title`, bloque de propiedades (`tipo`, `estado`, `descripción`, relaciones) y `DocRef`.
  - **Métodos genéricos:** `ver` (modo lectura e impresión en **Versión Cliente** o **Versión Completa**), `editar` (edición completa con guardar/cancelar), `crear` (documento vacío sin `id` en memoria hasta guardar), `duplicar` (copia en memoria sin `id` con los datos del documento origen) y `eliminar` (papelera lógica).
  - **Métodos especiales:** Acciones de dominio (como *Registrar venta*, *Publicar como producto*, *Registrar pago*, *Nueva cotización*) separadas de las genéricas; aparecen en la barra superior del documento y en la parte inferior del menú contextual (o *"Sin Opciones"* cuando no aplican).
- **Cero cálculo financiero en JavaScript:** Todos los montos, cantidades y porcentajes viajan como enteros (`i64` escala `10^4` y puntos base `bps`). TypeScript solo formatea para pantalla y parsea entradas por manipulación de cadenas; Rust calcula totales, impuestos, redondeos y márgenes.
- **Desacoplamiento entre módulos:** Ningún módulo importa código interno de otro módulo; las referencias entre documentos se resuelven mediante `DocRef` (`DocRefChip`) y consultas contra el esquema compartido.
- **Trazabilidad para nube futura:** Toda mutación se guarda en una transacción SQLite junto con su evento en `sync_outbox` y eliminación lógica (`deleted_at`).

### 2.3 Base de Datos Simplificada (Diagrama Entidad-Relación)

```mermaid
erDiagram
    WORKSPACES ||--o{ DEVICES : registra
    WORKSPACES ||--o{ DOCUMENT_SEQUENCES : genera_folios
    WORKSPACES ||--o{ USERS : contiene
    WORKSPACES ||--o{ ROLES : define
    WORKSPACES ||--o{ PRICING_PROFILES : configura
    WORKSPACES ||--o{ CATEGORIES : organiza
    WORKSPACES ||--o{ CONTACTS : agrupa
    WORKSPACES ||--o{ CATALOG_ITEMS : cataloga
    WORKSPACES ||--o{ MACHINES : opera
    WORKSPACES ||--o{ LABOR_AND_PROCESS_RATES : define_tarifas
    WORKSPACES ||--o{ QUOTATIONS : emite
    WORKSPACES ||--o{ SALES : registra
    WORKSPACES ||--o{ SYNC_OUTBOX : encola_cambios
    WORKSPACES ||--o{ AUDIT_LOGS : audita

    ROLES ||--o{ ROLE_PERMISSIONS : asigna
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : pertenece
    USERS ||--o{ USER_ROLE_ASSIGNMENTS : posee
    ROLES ||--o{ USER_ROLE_ASSIGNMENTS : vinculado
    USERS ||--o{ USER_PERMISSION_OVERRIDES : personaliza
    PERMISSIONS ||--o{ USER_PERMISSION_OVERRIDES : sobrescribe

    UNITS_OF_MEASURE ||--o{ CATALOG_ITEMS : unidad_compra_y_uso
    CATALOG_ITEMS ||--o{ INVENTORY_MOVEMENTS : registra_kardex
    CATALOG_ITEMS ||--o| INVENTORY_BALANCES : proyecta_saldo
    QUOTATIONS ||--o| CATALOG_ITEMS : publica_como_producto

    CONTACTS ||--o{ QUOTATIONS : cliente_opcional
    QUOTATIONS ||--o{ QUOTATION_PRODUCT_LINES : lineas_producto
    QUOTATIONS ||--o{ QUOTATION_MATERIALS : materiales
    QUOTATIONS ||--o{ QUOTATION_SUPPLIES : insumos_y_refacciones
    QUOTATIONS ||--o{ QUOTATION_LABOR_LINES : mano_obra_y_actividades
    QUOTATIONS ||--o{ QUOTATION_MACHINE_LINES : uso_de_maquinas
    QUOTATIONS ||--o{ QUOTATION_EXTERNAL_SERVICES : post_procesado

    CATALOG_ITEMS ||--o{ QUOTATION_PRODUCT_LINES : referencia
    CATALOG_ITEMS ||--o{ QUOTATION_MATERIALS : consume
    CATALOG_ITEMS ||--o{ QUOTATION_SUPPLIES : consume
    MACHINES ||--o{ QUOTATION_MACHINE_LINES : ejecuta
    LABOR_AND_PROCESS_RATES ||--o{ QUOTATION_LABOR_LINES : tarifa_interna
    LABOR_AND_PROCESS_RATES ||--o{ QUOTATION_EXTERNAL_SERVICES : tarifa_externa

    CONTACTS ||--o{ SALES : comprador_opcional
    SALES ||--o{ SALE_ITEMS : contiene
    QUOTATIONS ||--o{ SALE_ITEMS : multi_venta
    CATALOG_ITEMS ||--o{ SALE_ITEMS : venta_directa
    SALES ||--o{ SALE_PAYMENTS : registra_pagos
```

---

## 3. Módulos y su Uso Actual

La interfaz sigue una experiencia **estilo Notion** con paleta pastel (fondo blanco `#FFFFFF`, barra lateral azul pastel `#F4F7FC`, texto negro suave `#1F2430`): cada módulo funciona como un espacio en la barra lateral con hasta **5 documentos recientes** ordenados del último editado/creado al más antiguo. Al abrir cualquier documento entra en **modo Ver / Impresión** (con botón para cambiar a **Modo Edición** y guardado explícito), y al **Crear** o **Duplicar** el borrador vive en memoria sin `id` hasta que el usuario confirma guardar.

### 3.1 Navegación Global e Inicio (`/`)

- **Inicio (`HomePage.vue`):** Saludo contextual, accesos rápidos para crear cualquiera de los 3 tipos de cotización, ir a Ventas, registrar un Contacto o abrir el Catálogo, más la lista de documentos recientes.
- **Barra Lateral (`SidebarNav`):** Acceso a `🔍 Búsqueda rápida (Ctrl+K)`, `🏠 Inicio`, `⚙️ Configuración`, los módulos expandibles (con botón `+` al pasar el cursor para crear un documento al instante) y `🗑️ Papelera` para restaurar documentos eliminados lógicamente.
- **Barra Superior (`TopBar`):** Breadcrumbs de navegación, indicador de autoguardado (`Guardando…` / `Guardado ✓`), indicador `● Local` y menú contextual `•••` del documento abierto.

### 3.2 Módulo de Cotizaciones (`mod-quotations` — `/cotizaciones` y `/cotizaciones/:id`)

Es el documento central del flujo comercial. En `/cotizaciones` ofrece vista **Agrupada** en 3 columnas (`🛒 Productos`, `🏭 Producción`, `🛠️ Servicios`) y vista **Tabla**. Al abrir o crear una cotización, la interfaz se adapta progresivamente según el tipo seleccionado:

1. **Cotización de Productos (`product_sale`):**
   - Tabla de productos terminados elegidos desde el catálogo o ingresados manualmente, con cantidad, precio sin IVA, IVA (`16%` por defecto por línea), descuento y subtotales sin/con IVA.
2. **Cotización de Producción (`production`):**
   - Pensada para piezas o lotes fabricados (impresión 3D, sublimación, cocina, manufactura). Soporta **cliente opcional** (ficha/plantilla reutilizable) y **cantidad de lote (`batch_qty`)**.
   - Calcula al **costo puro** sin margen intermedio:
     - **Materiales:** selección desde catálogo con conversión automática de unidades (ej. compra por `kg` y uso en `g`) más porcentaje de merma.
     - **Insumos auxiliares:** consumibles adicionales (cajas, empaques, adhesivos).
     - **Mano de obra:** por hora (minutos) o tarifa fija.
     - **Máquinas y electricidad:** tiempo de uso en minutos, potencia en Watts, tarifa `$/kWh`, energía eléctrica y desgaste/mantenimiento por hora.
     - **Post-procesado / Servicios externos:** trabajos externos (ej. pintado a mano).
   - Permite **publicar la cotización como Producto** en el catálogo desde el menú `•••`.
3. **Cotización de Servicio (`service`):**
   - Combina **Actividades del servicio** (por hora o fijas) y **Refacciones/Materiales**, con posibilidad de añadir bloques opcionales de Máquinas o Servicios externos mediante `+ Agregar bloque`.

**Común a los 3 tipos:**
- **Desglose para el cliente (`TotalsBreakdownCard`):** Muestra siempre **Subtotal sin IVA**, **IVA** y **Total con IVA** (más precio unitario cuando el lote es mayor a 1), con selector de **Redondeo** (`Sin redondeo`, `Más cercano`, `Hacia arriba`, `Hacia abajo`, paso configurable y objetivo sobre total/unitario con o sin IVA) manteniendo el cuadre fiscal exacto.
- **Panel Interno (`InternalPanel`):** Oculto al cliente; muestra el desglose de costo directo, el **`% Beneficio interno`** (`100%` por defecto, editable directamente en producción/servicio), el IVA aplicado, la ganancia neta proyectada y el margen efectivo.
- **Transacciones:** Lista las notas de venta ya generadas desde esa cotización y ofrece el botón **`+ Registrar venta`** (reutilizable múltiples veces para distintos clientes o cantidades).

### 3.3 Módulo de Ventas y Notas (`mod-sales` — `/ventas` y `/ventas/:id`)

- **Vista Principal (`/ventas`):** Muestra 4 indicadores KPI del mes actual (**Ventas con IVA**, **Ingreso neto sin IVA**, **Ganancia bruta real** y **Por cobrar**), agrupación por estado (`Abiertas`, `Pago parcial`, `Pagadas`, `Entregadas`), vista **Tabla** y el botón **`+ Nueva venta desde cotización`**.
- **Nota de Venta (`/ventas/:id`):**
  - Muestra folio (`NOTA-D01-...`), fecha, cliente (editable o `Público en general`), estado, estado de facturación futura (`Sin facturar` / `Pendiente factura` / `Facturada`), total pagado y saldo pendiente.
  - **Conceptos de la Nota:** Cada línea conserva el costo y precio congelados al vender e incluye un chip navegable (`DocRefChip`) hacia su cotización de origen. Permite sumar más cotizaciones a la misma nota con **`+ Agregar cotización`**.
  - **Pagos y Anticipos:** Registro *Append-Only* de abonos (Efectivo, Transferencia, Tarjeta, Otro) con referencia; actualiza automáticamente el estado de la nota (`Abierta` → `Pago parcial` → `Pagada`).
  - **Panel Interno:** Expone el costo real congelado y la ganancia bruta real calculada sobre el ingreso neto sin IVA.

### 3.4 Módulo de Catálogo (`mod-catalog` — `/catalogo`)

Administra los recursos reutilizables agrupados en 6 categorías: **Productos**, **Materiales**, **Insumos**, **Servicios**, **Máquinas** y **Mano de obra y procesos**.

- **Ítems (`/catalogo/item/:id`):** Define presentación y costo de compra, unidad de uso por defecto (habilitando conversión automática `kg → g`, `L → ml`, etc.) y proveedor habitual. En **Productos** calcula automáticamente el precio unitario **sin IVA** y **con IVA (16% default)** en modo `Costo + % Beneficio` o `Precio fijo`, y lista en **Usado en cotizaciones** qué cotizaciones lo referencian.
- **Máquinas (`/catalogo/maquina/:id`):** Configura potencia en Watts, depreciación por hora y mantenimiento por hora.
- **Tarifas (`/catalogo/tarifa/:id`):** Configura tarifas por hora o fijas de mano de obra, post-procesado y actividades de servicio.

### 3.5 Módulo de Contactos (`mod-contacts` — `/contactos` y `/contactos/:id`)

- Directorio dividido en **Clientes** y **Proveedores** (o ambos), con datos de contacto y campos fiscales opcionales preparados para facturación futura.
- Cada ficha de contacto muestra sus **Cotizaciones vinculadas** y **Notas de venta** como chips navegables, además del acceso directo **`+ Nueva cotización para este contacto`**.

### 3.6 Módulo de Configuración (`mod-settings` — `/configuracion`)

- Página única con autoguardado para definir perfil del negocio, moneda base, IVA por defecto (`16%`), `% beneficio interno` (`100%`), tarifa `$/kWh`, merma por defecto, redondeo predeterminado, pie de nota de venta y consulta de la ruta física de la base de datos SQLite local.
