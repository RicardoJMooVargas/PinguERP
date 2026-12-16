# Arquitectura y Plan de Acción — `PinguCotization` (ERP Local-First Modular)

> **Stack:** **Tauri v2 (Rust) + Vue 3 + TypeScript + SQLite 3**  
> **Plataformas:** **Windows, Linux y Android**  
> **Filosofía:** *100% funcional sin internet desde el primer segundo, con sincronización opcional a la nube sin vendor lock-in.*

---

## 1. Alcance Funcional y Separación de Capas

El sistema separa estrictamente la **infraestructura interna** (base de datos local, permisos atómicos, sincronización opcional y diseño atómico) de los **módulos funcionales del negocio**, enfocados en un núcleo ágil y especializado:

### A. Infraestructura Interna (Core Técnico)
- **Persistencia 100% Local:** SQLite 3 en modo `WAL` + búsqueda instantánea `FTS5` + respaldos locales cifrados (`.pingubak`).
- **Sincronización Opcional a la Nube:** Motor Push/Pull en segundo plano (`Outbox + HLC`) desactivable por completo (*Modo Air-Gapped* vs *Modo Híbrido Cloud*).
- **Permisos Atómicos Offline:** Motor `RBAC + Overrides (ALLOW/DENY) + Scopes ABAC` + auditoría local y revalidación en la nube.
- **Design System Atómico y Entidad Base `Document`:** Componentes Vue 3 adaptativos entre escritorio (`compact`) y Android (`touch`), construidos sobre una entidad unificada de **Documento** (`DocumentPageTemplate` + `useDocumentActions` + `ContextMenu` + `SidebarNav`) compartida por Cotizaciones, Ventas, Catálogo y Contactos:
  - **Propiedades base:** `id` (nulo/vacío mientras no se guarda), `icon`, `title`, `subtitle`, metadatos/propiedades estándar (`PropertyRow`: estado, tipo, etiquetas, descripción) y referencia universal (`DocRef`).
  - **Métodos genéricos universales:**
    - **`ver` (`mode="view"`):** Visualización de lectura lista para imprimir (`@media print`), con selector **👤 Versión Cliente** (oculta costos internos y `% beneficio`) vs **🔒 Versión Completa** en Cotizaciones y Notas de Venta.
    - **`editar` (`mode="edit"`):** Activa edición completa de todos los campos del documento con guardado/cancelación explícitos.
    - **`crear` (`/<modulo>/nuevo?mode=edit`):** Abre un documento vacío en memoria (`id = null`) en modo edición; solo se persiste en SQLite al guardar.
    - **`duplicar` (`/<modulo>/nuevo?mode=edit&from=:id`):** Crea un nuevo documento sin `id` en memoria pre-rellenado con los datos del documento origen en modo edición.
    - **`eliminar`:** Envío a papelera (borrado lógico `deleted_at`) con restauración desde la Papelera.
  - **Métodos especiales por módulo:** Acciones propias del dominio (ej. *Registrar venta*, *Publicar como producto*, *Registrar pago*, *Agregar cotización*, *Nueva cotización para este contacto*) desacopladas de los métodos genéricos; se muestran en la barra de acciones del documento y en la sección inferior del menú contextual (mostrando *"Sin Opciones"* si el documento no define métodos especiales).

### B. Módulos de Listas y Configuración (Catálogos Base)
1. **`mod-catalog` (Listas de Productos, Materiales, Insumos, Máquinas y Servicios):**
   - **Productos terminados** (con impuesto obligatorio de **16% por defecto** editable por producto, precio desglosado **sin/con impuesto** y margen interno por defecto de **100%**).
   - **Materiales e Insumos** con unidad de compra y conversión automática (ej. *1 kg de filamento PLA = \$299 → \$0.299/g*; tinta, cajas, camisetas en blanco, tazas).
   - **Máquinas y Equipos** (potencia en Watts, costo de desgaste/depreciación por hora, mantenimiento).
   - **Tarifas de Mano de Obra y Post-procesado** (armado, lijado, diseño, pintura externa).
   - Control de existencias ligero opcional (Kardex *Append-Only* sin bloquear operación si no se lleva stock estricto).
2. **`mod-contacts` (Listas de Clientes y Proveedores):** Directorio unificado con búsqueda instantánea y datos fiscales opcionales listos para facturación futura.
3. **`mod-settings` (Configuración y Perfiles de Beneficio):**
   - Valores predeterminados de **% de beneficio interno** (**100% por defecto**, ajustable directamente en cada cotización y nunca visible al cliente) por tipo de cotización y/o categoría.
   - Reglas predeterminadas de **impuesto obligatorio (16% por defecto)** y **redondeo configurable** (modo, múltiplo/paso y objetivo con/sin impuesto).
   - Parámetros operativos globales: tarifa eléctrica por `kWh`, merma por defecto, moneda, datos/logo para las notas de venta y configuración de sincronización/respaldos.

### C. Los 2 Módulos Grandes Principales
1. **`mod-quotations` — Módulo de Cotizaciones (Core Principal):**
   Soporta **3 tipos de cotización** con **interfaz progresiva/adaptativa** (muestra solo las secciones necesarias según el tipo seleccionado), **cliente opcional**, **desglose obligatorio SIN y CON impuestos (16% por defecto)**, **% de beneficio interno por defecto de 100% (editable en la cotización y oculto al cliente)**, **opción de redondeo configurable** y **reutilización multi-venta** (una misma cotización puede venderse múltiples veces a distintos clientes):
   - **Tipo 1 — Cotización de Productos (`product_sale`):**
     - Venta directa de productos terminados (caso tienda/supermercado o productos propios ya costeados).
     - Cada producto a la venta tiene **16% de impuesto por defecto** (editable por producto), mostrando siempre el desglose **sin impuesto, IVA y total con impuesto**, además de descuentos y redondeo configurable.
   - **Tipo 2 — Cotización de Producción de un Producto (`production`):**
     - Costeo y cotización de fabricación de una pieza o un paquete de piezas (camiseta, taza, impresión 3D, platillo, etc.).
     - Cliente **opcional**: funciona como ficha/receta independiente reutilizable o vinculada a un cliente específico.
     - **Regla clave de costeo:** Los materiales, insumos, mano de obra, máquinas y post-procesado se calculan **al costo real puro (sin ganancia individual)**; el **% de beneficio interno** (**100% por defecto**, modificable directamente en la cotización y oculto al cliente) se aplica una sola vez **sobre el costo total de producción**, y sobre ese subtotal sin impuesto se desglosa obligatoriamente el **impuesto (16% por defecto)** + **redondeo opcional**:
       $$\text{CostoProducción} = \text{Materiales (con conversión y merma)} + \text{Insumos} + \text{ManoDeObra} + \text{Máquinas (Electricidad + Desgaste)} + \text{PostProcesado}$$
       $$\text{SubtotalSinImpuesto} = \text{CostoProducción} \times \left(1 + \frac{\%\text{BeneficioInterno}}{100}\right) \quad \Rightarrow \quad \text{TotalConImpuesto} = \text{SubtotalSinImpuesto} \times \left(1 + \frac{\%\text{Impuesto}}{100}\right)$$
     - Opción de **publicar la cotización como Producto en el catálogo** (conservando su costo base e impuesto de 16%) para reutilizarla en futuras cotizaciones de productos.
   - **Tipo 3 — Cotización de Servicio (`service`):**
     - Servicios como reparaciones técnicas, dibujo por comisión, diseño o mantenimiento.
     - Combina actividades/horas o tarifa fija, refacciones/materiales opcionales, gastos adicionales, **% de beneficio interno (100% por defecto, editable y oculto al cliente)**, desglose obligatorio **sin/con impuesto (16% por defecto)** y redondeo configurable.
2. **`mod-sales` — Módulo de Ventas, Notas y Ganancias:**
   - Convierte **1 o varias cotizaciones** (de cualquiera de los 3 tipos, **reutilizables N veces**) o productos directos en una **Venta**.
   - Congela *snapshots* de **costo real vs ingreso sin impuesto / impuesto / total con impuesto** y el ajuste de redondeo, calculando la **ganancia bruta real sobre montos sin impuesto** (el impuesto recaudado no infla la utilidad).
   - Control simple de anticipos/pagos (`pendiente`, `parcial`, `pagado`).
   - Emite la **Nota de Venta para el cliente** (PDF / ticket / vista imprimible offline) con el desglose **sin impuesto, impuesto y total con impuesto** (ocultando siempre costos internos y % de beneficio).
   - **Preparado para facturación futura:** Incluye estados y campos fiscales desacoplados (`invoicing_status`, `external_invoice_ref`) sin acoplar lógica fiscal todavía.

---

## 2. Stack Tecnológico (Tauri v2 + Vue 3 + TypeScript + Rust)

| Capa | Tecnología | Rol en el Proyecto |
| :--- | :--- | :--- |
| **App Shell Nativo** | **Tauri v2 (Rust)** | Compila binarios ligeros para **Windows, Linux y Android** con acceso nativo a SQLite, filesystem y red. |
| **Frontend UI** | **Vue 3 (`<script setup>`) + TypeScript + Vite** | Interfaz reactiva, tipado estricto y formularios dinámicos por tipo de cotización. |
| **Design System Atómico** | **Tailwind CSS v4 + Reka UI + TanStack Table (Vue) + Storybook** | Componentes atómicos accesibles, grillas densas para escritorio y tarjetas táctiles para Android. |
| **Estado & Rutas UI** | **Pinia + Vue Router** | Stores por módulo que reaccionan a eventos IPC emitidos desde Rust. |
| **Puente IPC Tipado** | **`tauri-specta`** | Genera automáticamente tipos TypeScript y bindings seguros desde los comandos y eventos de Rust. |
| **Monorepo** | **pnpm Workspaces + Turborepo** (Vue/TS) + **Cargo Workspace** (Rust) | Aislamiento estricto entre infraestructura (`core-*`), listas (`mod-catalog`, `mod-contacts`, `mod-settings`) y módulos grandes (`mod-quotations`, `mod-sales`). |
| **Motor de Costeo y DB** | **Rust + SQLite 3 (`rusqlite` / `sqlx` + `bundled-sqlcipher`)** | Toda la matemática monetaria y de unidades (`i64`/`i128` escala `10^4`, cero floats), transacciones atómicas, `WAL`, `FTS5` y Outbox. |
| **Generación de Notas PDF** | **Typst / PrintPDF en Rust** (o plantilla HTML → PDF) | Notas de venta y cotizaciones PDF 100% offline e idénticas en Windows, Linux y Android. |
| **Cloud Sync (Opcional)** | **Axum (Rust) + PostgreSQL** (Docker Compose self-hostable) | Relay incremental Push/Pull con revalidación de permisos e idempotencia. |

---

## 3. Arquitectura de Alto Nivel

```mermaid
flowchart TD
    subgraph Client["Dispositivo Local (Windows / Linux / Android - Tauri v2)"]
        subgraph UI["Capa Presentación (Vue 3 + TypeScript)"]
            DS["Design System Atómico (Tokens, Atoms, Molecules, Organisms, Templates)"]
            ModQ["mod-quotations (UI Adaptativa: Productos / Producción / Servicios)"]
            ModS["mod-sales (Ventas, Notas PDF, Tablero de Ganancias)"]
            ModLists["Listas del Sistema (Catálogo, Máquinas, Contactos, Config/% Beneficio)"]
            IPC["Bindings Tipados (tauri-specta)"]
        end

        subgraph Core["Núcleo Local Nativo (Rust - Cargo Workspace)"]
            Auth["core-auth-rbac (Permisos Atómicos + PIN Supervisor + AuditLog)"]
            Pricing["Motor de Costeo Exacto (Unidades g/kg/min/kWh + Escala 10^4)"]
            Domain["Crates de Dominio (quotations, sales, catalog, contacts, settings)"]
            Bus["Domain Event Bus Local"]
            DB[("SQLite 3 Local (WAL + FTS5 + SQLCipher)")]
            Sync["core-sync (Outbox + HLC + Worker Tokio Opcional)"]
        end
    end

    subgraph Cloud["Nube Opcional (Desactivable 100%)"]
        Gateway["Cloud Sync Gateway (JWT + Revalidación RBAC)"]
        PG[("PostgreSQL Central")]
        S3[("Object Storage (Logos, Fotos, PDFs)")]
    end

    DS --> ModQ & ModS & ModLists
    ModQ & ModS & ModLists --> IPC
    IPC <-->|"Tauri IPC"| Auth
    Auth --> Domain
    Domain <--> Pricing
    Domain <--> Bus
    Domain <--> DB
    DB --> Sync
    Sync -.->|"Eventos reactivos a Pinia"| IPC
    Sync <-->|"HTTPS / WS (Solo si Sync activo)"| Gateway
    Gateway <--> PG & S3
```

---

## 4. Estructura Modular de Proyectos (Monorepo)

```text
pingu_cotization/
├── apps/
│   └── pingu-app/                         # Shell Tauri v2 + Vue 3 (Win / Linux / Android)
│       ├── src/
│       │   ├── main.ts                    # Bootstrap Vue + Pinia + i18n
│       │   ├── module-registry.ts         # Registro de módulos habilitados
│       │   └── router/                    # Rutas dinámicas protegidas por permiso
│       └── src-tauri/                     # Entry point Rust / Tauri v2
│           ├── src/
│           │   ├── lib.rs                 # Bootstrap DB, DI, Sync Worker
│           │   └── commands/              # Comandos IPC expuestos con tauri-specta
│           ├── capabilities/              # Permisos nativos Tauri por plataforma
│           └── gen/android/               # Proyecto Android Tauri v2
│
├── packages/                              # Frontend Vue 3 + TypeScript (pnpm workspaces)
│   ├── core-contracts/                    # Tipos TS autogenerados por tauri-specta + ErpUiModule
│   ├── core-foundation/                   # Formateo moneda/unidades, i18n, validadores Zod
│   ├── design-system/                     # Sistema de Diseño Atómico (Vue 3 + Tailwind + Storybook)
│   │   └── src/
│   │       ├── tokens/                    # Variables CSS (Light/Dark, compact vs touch)
│   │       ├── atoms/                     # ErpButton, MoneyText, UnitBadge, PercentBadge, PermissionGuard
│   │       ├── molecules/                 # MoneyInput, UnitQtyInput, MarginSliderInput, ShortcutSearchBar
│   │       ├── organisms/                 # ErpDataGrid, MaterialsCostTable, MachineEnergyCard, ProfitSummaryPanel
│   │       └── templates/                 # QuotationEditorTemplate, ListCrudTemplate, SaleNoteTemplate
│   └── modules/
│       ├── mod-quotations/                # MÓDULO GRANDE 1: 3 tipos + UI progresiva + plantillas
│       ├── mod-sales/                     # MÓDULO GRANDE 2: Ventas, notas PDF, anticipos y ganancias
│       ├── mod-catalog/                   # Listas: Productos, Materiales, Insumos, Máquinas, Servicios
│       ├── mod-contacts/                  # Listas: Clientes y Proveedores
│       └── mod-settings/                  # Listas: Config, kWh, % Beneficio default, Usuarios/Sync/Backups
│
├── crates/                                # Núcleo Nativo Rust (Cargo Workspace)
│   ├── core-foundation/                   # UUIDv7, HLC, MoneyScaled(i64), UnitConverter (g<->kg, min<->hr)
│   ├── core-contracts/                    # Traits inter-módulo, DomainEvent, ErpBackendModule
│   ├── core-database/                     # SQLite WAL, FTS5, migraciones, Outbox, Backup (.pingubak)
│   ├── core-auth-rbac/                    # Argon2id, PIN supervisor, RBAC+ABAC, AuditLog
│   ├── core-sync/                         # Worker Tokio Push/Pull, conflictos, blobs
│   └── modules/
│       ├── mod-quotations/                # Motor de cálculo de los 3 tipos de cotización + PDF
│       ├── mod-sales/                     # Conversión multi-venta, snapshots de costo/utilidad, notas
│       ├── mod-catalog/                   # Catálogo, máquinas, tarifas y Kardex ligero opcional
│       ├── mod-contacts/                  # Clientes y proveedores
│       └── mod-settings/                  # Perfiles de % beneficio, kWh, secuencias de folios
│
├── server/
│   └── sync-gateway/                      # Backend opcional (Axum/Rust + PostgreSQL)
├── docs/
├── Cargo.toml
├── pnpm-workspace.yaml
└── turbo.json
```

---

## 5. Diseño Atómico e Interfaz Adaptativa por Tipo de Cotización

### Jerarquía Atómica Específica del Dominio

| Nivel | Componentes Clave en `packages/design-system` | Comportamiento Desktop vs Android |
| :--- | :--- | :--- |
| **Átomos** | `ErpButton`, `ErpInput`, `MoneyText`, `UnitBadge` (`g`, `kg`, `min`, `kWh`), `ProfitBadge`, `SyncStatusDot`, `PermissionGuard` | Foco y atajos de teclado en Win/Linux; controles `>= 48px` en Android. |
| **Moléculas** | `UnitQuantityInput` (cantidad + selector unidad compatible), `MarginControlInput` (% beneficio interno —100% default— ↔ precio en tiempo real), `RoundingControlInput` (modo: exacto/cercano/arriba/abajo + paso \$0.50/\$1/\$5/\$10 + objetivo con/sin IVA), `MachineTimeInput` (min/hr + consumo eléctrico), `OptionalContactPicker`, `ShortcutSearchBar` | `Ctrl+K` en escritorio; *BottomSheet* táctil en Android. |
| **Organismos** | `ProductLinesGrid`, `MaterialsCostSection` (costo/g + merma), `SuppliesCostSection`, `LaborCostSection`, `MachinesEnergySection`, `PostProcessSection`, `ServiceTasksSection`, `TaxAndProfitBreakdownCard` (desglose dual SIN/CON impuesto + ajuste por redondeo + panel interno de costo/beneficio oculto al cliente), `SaleNotePreview` | Tablas compactas en escritorio; tarjetas colapsables en Android. |
| **Plantillas** | `QuotationEditorTemplate`, `SaleCheckoutTemplate`, `ListCrudTemplate`, `ProfitReportTemplate` | Panel lateral fijo de resumen financiero en escritorio; barra inferior expandible con el total/ganancia en Android. |

### Expansión Progresiva de la UI según Tipo de Cotización

| Sección de `QuotationEditorTemplate` | 1. Productos (`product_sale`) | 2. Producción (`production`) | 3. Servicio (`service`) |
| :--- | :---: | :---: | :---: |
| **Cliente vinculado** | Opcional (común) | **Opcional** (permite ficha/plantilla reutilizable) | Opcional (común) |
| **Lote / Cantidad a producir (`batch_qty`)** | — | **Activo** (1 pieza o paquete de N piezas) | — |
| **Líneas de Productos vendibles** | **Principal** | — | — |
| **Materiales (conversión g/kg/ml + merma, costo puro)** | — | **Activo** | Opcional |
| **Insumos auxiliares / Refacciones (costo puro)** | — | **Activo** | **Principal** (Refacciones) |
| **Mano de Obra / Actividades (horas o fijo)** | — | **Activo** | **Principal** |
| **Máquinas + Consumo Eléctrico (Watts × tiempo × kWh)** | — | **Activo** | Opcional |
| **Servicios Externos / Post-procesado (ej. pintura)** | — | **Activo** | Opcional |
| **Aplicación de % de Beneficio interno (100% default, editable, oculto al cliente)** | Por producto (y ajuste interno global opcional) | **Global sobre el costo total de producción** | Global sobre costo o tarifa de servicio |
| **Desglose obligatorio SIN y CON Impuesto (16% default)** | **Activo** (16% default por producto) | **Activo** (16% default) | **Activo** (16% default) |
| **Opción de Redondeo configurable (modo + paso + objetivo)** | **Activo** | **Activo** | **Activo** |
| **Acción rápida "Guardar como Producto"** | — | **Activo** | — |
| **Acción "Registrar Venta" (reutilizable N veces)** | **Activo** | **Activo** | **Activo** |

### 5.1 Interfaz estilo Notion y Flujo Centrado en Documentos (v0.1 Windows)

Para ofrecer una experiencia limpia, enfocada y sin fricción visual:

1. **Módulos como Workspaces en barra lateral:** La barra lateral izquierda (`SidebarNav`) lista cada módulo del ERP (`📄 Cotizaciones`, `🧾 Ventas`, `📦 Catálogo`, `👥 Contactos`) expandible con sus documentos recientes, además de `🔍 Búsqueda rápida (Ctrl+K)`, `🏠 Inicio`, `⚙️ Configuración` y `🗑️ Papelera`.
2. **Documento Principal y Referencias Cruzadas (`DocRefChip`):** Cada módulo gira en torno a un documento principal (Cotización, Nota de venta, Ítem/Máquina/Tarifa, Contacto) que se enlaza mediante chips navegables:
   - Una **Cotización** genera múltiples **Notas de venta** y puede publicarse como **Producto** en el catálogo.
   - Una **Nota de venta** referencia sus **Cotizaciones** de origen y registra **Pagos**.
   - Un **Contacto** muestra todas las **Cotizaciones** y **Notas de venta** vinculadas.
3. **Paleta Pastel Blanco / Azul / Negro (Tema Claro v0.1):**

| Token | Hex | Uso principal |
| :--- | :--- | :--- |
| `--pc-bg` | `#FFFFFF` | Lienzo principal de documentos y tarjetas |
| `--pc-sidebar` | `#F4F7FC` | Barra lateral azul pastel suave y cabeceras de tabla |
| `--pc-hover` / `--pc-active` | `#E9EFF9` / `#DCE7F7` | Estados hover y selección activa |
| `--pc-border` | `#E3E8F0` | Divisores sutiles sin bordes pesados |
| `--pc-text` / `--pc-ink` | `#1F2430` / `#2B2F3A` | Texto negro suave y botones primarios |
| `--pc-accent` / `--pc-accent-strong` | `#7FA7E0` / `#4C7CC4` | Acento azul pastel, focos y totales destacados |

> **Notas de alcance v0.1 (Windows):** En esta primera entrega funcional se difieren para iteraciones posteriores: `tauri-specta` (contratos TS escritos a mano en `packages/core-contracts`), `Turborepo` (reemplazado por scripts `pnpm -r`), tablas `FTS5` (búsqueda rápida actual vía `LIKE`) y cifrado `SQLCipher` (SQLite 3 estándar con `rusqlite` `bundled`).

---

## 6. Sistema de Permisos Atómicos (Offline-First)

Convención: `<modulo>:<recurso>:<accion>`, evaluada en **3 capas** (UI Vue `<PermissionGuard>`, Rust Commands `core-auth-rbac` y Cloud Sync Gateway):

| Módulo | Permisos Atómicos Principales |
| :--- | :--- |
| **Cotizaciones** | `quotations:doc:read`, `quotations:doc:create`, `quotations:doc:edit`, `quotations:doc:delete`, `quotations:cost:view` *(ver desglose interno de costos)*, `quotations:margin:override` *(cambiar % beneficio bajo el mínimo)*, `quotations:template:publish_product` |
| **Ventas y Ganancias** | `sales:order:read`, `sales:order:create`, `sales:order:cancel`, `sales:payment:record`, `sales:note:print`, `sales:profit:view` *(ver utilidad real y reportes de ganancia)* |
| **Catálogo y Listas** | `catalog:item:read`, `catalog:item:write`, `catalog:cost:view`, `catalog:machine:write`, `contacts:record:read`, `contacts:record:write` |
| **Configuración / Sync** | `settings:pricing:manage` *(editar defaults de % beneficio y tarifa kWh)*, `settings:user:manage`, `settings:role:manage`, `settings:backup:export`, `settings:sync:manage` |

- **Regla de precedencia:** `DENY` explícito en `user_permission_overrides` siempre gana sobre `ALLOW` o rol asignado.
- **Scopes ABAC (JSON):** Ej. `{"min_profit_margin_bps": 2000}` (no permitir bajar el beneficio del 20% sin elevación por PIN de supervisor) o `{"max_discount_bps": 1000}`.

---

## 7. Motor de Costeo y Sincronización Local-First

### Reglas del Motor de Costeo en Rust (`crates/core-foundation` + `crates/modules/mod-quotations`)
1. **Cero punto flotante:** Todos los montos, cantidades y factores usan enteros `i64` con escala fija **`10^4`** (`$299.00` = `2_990_000`, `1.0000 kg` = `10_000`) y `i128` para productos intermedios antes de redondear (half-up).
2. **Conversión automática de unidades:** Si un material se compra por `kg` (`1 kg = $299`) y se usa en `g` (`85 g` con `5%` merma):
   $$\text{CostoUnitarioBase} = \frac{\$299}{1000\text{ g}} = \$0.299/\text{g} \quad \Rightarrow \quad \text{CostoMaterial} = 85 \times 1.05 \times \$0.299 = \$26.6858$$
3. **Cálculo de Energía y Desgaste de Máquina:**
   $$\text{CostoElectricidad} = \frac{\text{Watts}}{1000} \times \frac{\text{Minutos}}{60} \times \text{Tarifa\_kWh}$$
   $$\text{CostoMáquina} = \text{CostoElectricidad} + \left(\frac{\text{Minutos}}{60} \times (\text{Depreciación/hr} + \text{Mantenimiento/hr})\right)$$
4. **Impuestos obligatorios (16% por defecto) con desglose dual SIN y CON impuesto:**
   - Ninguna cotización ni venta omite el cálculo fiscal: cada producto del catálogo nace con **`tax_rate_bps = 1600` (16%)** por defecto (editable si un producto específico maneja otra tasa).
   - Toda cotización y nota de venta calcula y almacena simultáneamente el **Subtotal SIN impuesto**, el **Impuesto desglosado** y el **Total CON impuesto** (tanto total del lote como por unidad).
5. **% de Beneficio interno (100% por defecto) oculto al cliente:**
   - El motor inicializa el beneficio en **`10000 bps` (100%)** (o el valor del perfil en `pricing_profiles`), pudiendo modificarse directamente en la cotización para ajuste interno.
   - Los exportadores de PDF/Nota de Venta **jamás** imprimen el costo directo ni el `% de beneficio`; esos campos solo se muestran en pantalla a usuarios con `quotations:cost:view` / `sales:profit:view`.
6. **Redondeo configurable y cuadre exacto del desglose fiscal:**
   - El usuario puede elegir por cotización:
     - **Modo (`rounding_mode`):** `none` (exacto), `nearest` (más cercano), `ceil` (hacia arriba, protege el margen) o `floor` (hacia abajo).
     - **Paso (`rounding_step_scaled`):** ej. `$0.50`, `$1.00`, `$5.00`, `$10.00` o personalizado.
     - **Objetivo (`rounding_target`):** aplicar el redondeo al total/unitario **con impuesto** (`with_tax` / `unit_with_tax`) o **sin impuesto** (`without_tax` / `unit_without_tax`).
   - Cuando se redondea el monto **CON impuesto** (ej. de `$143.27` → `$145.00` con `ceil` paso `$5`), Rust realiza el **desglose inverso exacto** (`SinImpuesto = 145.00 / 1.16 = 125.00`, `IVA = 20.00`) y guarda la diferencia en `rounding_adjustment_scaled`, garantizando que `SubtotalSinImpuesto + Impuesto == TotalConImpuesto` al centavo y actualizando la ganancia real automáticamente.
7. **Snapshot vs Recálculo:** Al guardar una cotización, se guarda un *snapshot* de costos. Si luego cambia el precio del filamento o el kWh, la cotización muestra un indicador (*"Costos desactualizados"*) con botón opcional para **recalcular con precios actuales**, sin alterar nunca ventas históricas ya cerradas.

### Sincronización Opcional a la Nube
- **Outbox + HLC (`sync_outbox`):** Cada mutación se registra localmente en < 5ms. Si el usuario trabaja en modo `local_only`, la nube ni siquiera se configura.
- **Anti-conflicto:** `sale_payments` e `inventory_movements` son *Append-Only*; los folios usan prefijo por dispositivo (`COT-D01-000042`, `NOTA-D01-000018`); las cotizaciones editables usan control optimista (`version`) y cola `sync_conflicts`.

---

## 8. Plan de Acción de Implementación (Roadmap Enfocado en 5 Fases)

Al acotar el alcance a los **2 módulos grandes + listas base**, el tiempo de llegada a un MVP productivo se reduce y enfoca al máximo:

### Fase 0 — Scaffolding Monorepo Tauri v2 + Vue 3 (Semana 1)
- [x] Inicializar **pnpm Workspaces** y **Cargo Workspace** (`Turborepo` diferido).
- [x] Crear `apps/pingu-app` con **Tauri v2 + Vue 3 + TypeScript + Vite** y verificar compilación en **Windows** (Linux y Android pendientes para fase multiplataforma).
- [ ] Configurar **`tauri-specta`** para generación automática de tipos en `packages/core-contracts` *(diferido; contratos TS espejados manualmente en v0.1)*.
- [x] Implementar `crates/core-foundation`: `UUIDv7`, `HLC`, `MoneyScaled(i64)`, **`UnitConverter`** (`g/kg/oz/lb`, `ml/L`, `mm/cm/m`, `min/hr`, `unidad`) y **`RoundingEngine`** (`none/nearest/ceil/floor` + desglose inverso de IVA).
- **Entregable:** App compilando y tests unitarios de conversión de unidades, desglose sin/con IVA 16%, beneficio 100% y redondeo sin floats pasando.

### Fase 1 — Base de Datos Local, Permisos y Listas Base (Semana 2–4)
- [x] Implementar `crates/core-database` con el esquema de [ESTRUCTURA_DB_LOCAL.md](file:///c:/Users/MiniPCTab/Repos/PinguCotization/docs/ESTRUCTURA_DB_LOCAL.md) (`WAL`, migraciones SQL, `sync_outbox`; `FTS5` y `.pingubak` pendientes).
- [ ] Implementar `crates/core-auth-rbac` (roles base, permisos atómicos, PIN de supervisor, auditoría) *(tablas creadas en SQLite; motor y UI pendientes)*.
- [x] Construir componentes base de `packages/design-system` estilo Notion (`SidebarNav`, `TopBar`, `InlineTable`, `TotalsBreakdownCard`, `InternalPanel`, `ModuleHomeTemplate`, `DocumentPageTemplate`).
- [x] Implementar los módulos de **Listas y Configuración**:
  - `mod-settings`: tarifa kWh, impuesto por defecto (**16%**), **% de beneficio interno (100% por defecto)**, preferencias de redondeo y datos del negocio.
  - `mod-contacts`: CRUD de Clientes y Proveedores con referencias cruzadas (`FTS5` diferido).
  - `mod-catalog`: CRUD de Productos (16% impuesto por defecto y precio con/sin impuesto), Materiales (unidad de compra y costo derivado automático), Insumos, Máquinas (Watts + desgaste/hr) y Tarifas de mano de obra/servicios.
- **Entregable:** Base sólida 100% offline con catálogos, máquinas, clientes y configuración de márgenes/impuestos listos para cotizar.

### Fase 2 — Módulo Grande #1: Cotizaciones (`mod-quotations`) (Semana 5–8)
- [x] Implementar motor de cálculo en Rust para los **3 tipos de cotización**:
  - `product_sale` (productos con 16% de impuesto por defecto y desglose sin/con impuesto).
  - `production` (materiales con conversión `g/kg` + merma, insumos, mano de obra, máquinas + electricidad `kWh` + desgaste, post-procesado, **% beneficio interno 100% por defecto editable**, desglose sin/con impuesto y soporte de lote `batch_qty`).
  - `service` (actividades/horas, refacciones en `quotation_supplies`, beneficio interno 100% default editable y desglose sin/con impuesto).
- [x] Integrar controles de **redondeo configurable** por cotización (`none/nearest/ceil/floor`, paso y objetivo con/sin impuesto) con cuadre fiscal automático.
- [x] Implementar UI progresiva/adaptativa estilo Notion en Vue (`QuotationDocPage.vue`) que expande u oculta secciones según el tipo elegido.
- [x] Soportar **cliente opcional**, marcado como **plantilla reutilizable**, duplicado y acción **"Publicar como Producto en Catálogo"**.
- [ ] Generación offline de **PDF de Cotización** mostrando únicamente el desglose para cliente (`v0.2`).
- **Entregable:** Cotizador completo para productos, producción y servicios funcionando 100% local en Windows.

### Fase 3 — Módulo Grande #2: Ventas, Notas y Ganancias (`mod-sales`) (Semana 9–11)
- [x] Implementar creación de **Ventas** desde una o varias cotizaciones (permitiendo **vender la misma cotización múltiples veces**).
- [x] Congelar snapshots de costo real, **subtotal sin impuesto, impuesto y total con impuesto** por línea para calcular **ganancia bruta real** exacta (siempre sobre base sin impuesto).
- [x] Implementar registro de **pagos/anticipos** (`sale_payments`) y saldo pendiente por nota.
- [ ] Generar **Nota de Venta / Remisión** imprimible y exportable a PDF/imagen offline (`v0.2`).
- [x] Construir tablero de **Ventas y Ganancias** (totales del mes, utilidad bruta real, saldos por cobrar).
- **Entregable:** **PinguCotization v1.0 100% Local-First** completamente operativo en Windows, Linux y Android.

### Fase 4 — Sincronización Opcional a la Nube y Empaquetado (Semana 12–15)
- [x] Implementar `crates/core-sync` (Tokio background worker: Push por lotes, Pull incremental por cursor, emisión de eventos a Vue, sincronización de imágenes adjuntas y dispositivos nombrados con código de folio único `D01`, `D02`, …).
- [x] Implementar `server/sync-gateway` (**Axum + SQLite WAL**, auto-hospedable con `Dockerfile` y `docker-compose.yml` y autenticación Bearer).
- [x] Pantalla en `mod-settings` para nombrar el dispositivo, alternar entre `Modo 100% Local` y `Modo Nube`, vincular otros dispositivos por `Workspace ID`, ver dispositivos conectados y resolver conflictos visualmente.
- [x] Pruebas automatizadas multi-dispositivo (`server/sync-gateway/tests/multi_device_sync.rs`); empaquetado Linux `.deb`/AppImage y Android APK/AAB pendientes.
- **Entregable:** **PinguCotization v1.1 Local-First + Cloud Sync** listo para producción.

---

> **Documento paralelo:** Consulta el esquema SQLite 3 completo actualizado a este dominio en [ESTRUCTURA_DB_LOCAL.md](file:///c:/Users/MiniPCTab/Repos/PinguCotization/docs/ESTRUCTURA_DB_LOCAL.md).
