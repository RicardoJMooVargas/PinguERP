# PinguCotization 🐧

ERP modular **100% Local-First** con sincronización opcional a la nube, diseñado para **Windows, Linux y Android**.  
Construido con **Tauri v2 (Rust) + Vue 3 + TypeScript + Tailwind CSS v4 + SQLite 3**.

---

## 1. Requerimientos previos y configuración del entorno

### Generales (todos los sistemas)

- **Node.js** `20+` (LTS recomendado)
- **pnpm** `9+` (instalable vía `corepack enable` o `npm install -g pnpm`)
- **Rust y Cargo** (estable, instalado mediante [rustup](https://rustup.rs/))
  - SQLite 3 viene **incluido** (`rusqlite` con `bundled`), por lo que **no** necesitas instalar SQLite por separado.

### Windows

- **Microsoft C++ Build Tools** (Visual Studio Build Tools con la carga de trabajo *Desarrollo para el escritorio con C++* y Windows 10/11 SDK).
- **Microsoft Edge WebView2 Runtime** (viene preinstalado en Windows 11 y Windows 10 actualizado).

### Linux (Debian / Ubuntu)

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file libssl-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev \
  libwebkit2gtk-4.1-dev pkg-config
```

### Android (opcional, para compilación móvil con Tauri v2)

- **Android Studio** con **Android SDK**, **NDK** y **Java 17+** (`JAVA_HOME`, `ANDROID_HOME` y `NDK_HOME` configurados).
- Targets de Rust para Android:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
  ```

### Configuración de la aplicación (Modo Local)

- No requiere archivo `.env`, servidor externo ni credenciales para funcionar.
- Al iniciar por primera vez, la app crea automáticamente en el directorio de datos del sistema (`app_data_dir` de `com.pingu.cotization`):
  - `pingu.db` — Base de datos SQLite 3 (modo `WAL`) con migraciones y datos semilla iniciales.
  - `attachments/` — Imágenes adjuntas de cotizaciones y ventas comprimidas en WebP/JPEG y deduplicadas por SHA-256.
  - En Windows suele ubicarse en: `%APPDATA%\com.pingu.cotization\`
- Los parámetros del negocio (IVA por defecto `16%`, `% beneficio interno` `100%`, tarifa eléctrica `$/kWh`, merma y redondeo) se ajustan directamente desde la app en **⚙️ Configuración**.

---

## 2. Instalación de dependencias

Desde la raíz del repositorio:

```bash
pnpm install
```

> Las dependencias de Rust (`Cargo.toml`) se descargan y compilan automáticamente en la primera ejecución de `pnpm dev`, `pnpm build` o `cargo test`.

---

## 3. Ejecución en modo desarrollo

### Aplicación de escritorio completa (Tauri + Rust + SQLite real)

Levanta Vite en `http://localhost:1420` y abre la ventana nativa de Tauri con hot-reload del frontend y recompilación automática de Rust:

```bash
pnpm dev
```

### Solo interfaz web en navegador (sin compilar Rust)

Útil para iterar rápido en estilos y vistas Vue. Cuando se abre fuera de Tauri, activa automáticamente el transporte simulado en memoria (`apps/pingu-app/src/dev/mock-ipc.ts`):

```bash
pnpm --filter pingu-app dev
```

Luego abre `http://localhost:1420` en tu navegador.

---

## 4. Compilación para producción

> Para instrucciones detalladas por plataforma (**Windows**, **Android `.apk`/`.aab`**, **Linux** y **`pingu-sync-gateway`**, incluyendo firma de APK), consulta la guía exclusiva en [Compilación de Binarios](docs/COMPILACION_BINARIOS.md).

### Compilar ejecutable e instalador nativo (Tauri v2)

Ejecuta la verificación de tipos (`vue-tsc`), empaqueta el frontend con Vite y compila el binario optimizado en Rust junto con los instaladores del sistema operativo actual:

```bash
pnpm build
```

**Artefactos generados (en Windows):**
- Ejecutable portable: `target/release/pingu-app.exe`
- Instaladores (`NSIS` / `MSI`): `target/release/bundle/nsis/` y `target/release/bundle/msi/`

### Compilar únicamente el frontend (Vue + Vite)

```bash
pnpm --filter pingu-app build
```

Salida en `apps/pingu-app/dist/`.

### Compilar únicamente los crates de Rust

```bash
cargo build --release --workspace
```

---

## 5. Verificación de tipos y pruebas

```bash
# Verificación estricta de TypeScript y Vue en todos los paquetes
pnpm typecheck

# Pruebas unitarias de TypeScript (Vitest)
pnpm -r --if-present test

# Pruebas unitarias de Rust (motor de costeo, redondeo, SQLite, ventas y adjuntos)
cargo test --workspace

# Suite completa (TS + Rust; en bash/zsh)
pnpm test
```

> En Windows PowerShell 5.1, ejecuta las pruebas combinadas con `;`:
> ```powershell
> pnpm -r --if-present test; cargo test --workspace
> ```

---

## 6. Sincronización en la Nube y Multi-Dispositivo (Opcional)

Puedes sincronizar múltiples equipos nombrados (Windows, Linux, Android) manteniendo funcionamiento 100% offline-first eligiendo entre **Bucket S3 directo** o el servidor propio **`server/sync-gateway`**.

### Opción A — Bucket S3 Compatible Directo (sin servidor propio)

Compatible con Cloudflare R2, AWS S3, Backblaze B2, MinIO, Wasabi o Supabase Storage S3 (usando firma AWS Signature V4).

1. Ve a **⚙️ Configuración → ☁️ Sincronización en la Nube y Dispositivos**.
2. Selecciona **🪣 Bucket S3 (Directo)** y completa:
   - **Endpoint del Bucket:** URL base S3 de tu proveedor (ej. `https://<account>.r2.cloudflarestorage.com` o `https://s3.us-east-1.amazonaws.com`).
   - **Nombre del Bucket:** el nombre exacto de tu bucket (sí es requerido para aislar las rutas en el proveedor).
   - **Carpeta de sincronización:** prefijo dedicado dentro del bucket (por defecto `pingu-sync`). Todo se guardará en `s3://<bucket>/<carpeta>/workspaces/<workspaceId>/`.
   - **Región:** `auto` (R2/MinIO) o la región de tu bucket (ej. `us-east-1`).
   - **Clave de acceso** (`Access Key ID`) y **Clave secreta** (`Secret Access Key`).
3. En tu **equipo principal**, asigna un **Nombre del equipo** (ej. `PC Taller`), presiona **🔌 Probar conexión** y luego **📤 Subir espacio inicial**. Copia el **Workspace ID**.
4. En tu **segundo dispositivo** (ej. `Laptop Oficina`), ponle su nombre, ingresa las mismas credenciales + **Nombre del Bucket** + **Carpeta de sincronización**, haz clic en **🔗 Unirse a otro espacio**, pega el **Workspace ID** y pulsa **Vincular y descargar**.

### Opción B — Servidor Gateway propio (`server/sync-gateway`)

El servidor ligero **`server/sync-gateway`** (Axum + SQLite WAL) coordina cambios e imágenes si prefieres un servidor dedicado:

```powershell
$env:PINGU_SYNC_TOKEN = "mi-token-secreto"
cargo run -p pingu-sync-gateway
```

O con **Docker Compose**:

```powershell
cd server/sync-gateway
docker compose up -d --build
```

Luego en **⚙️ Configuración → ☁️ Sincronización en la Nube y Dispositivos**, elige **🖥️ Servidor Gateway**, ingresa `http://<IP-o-dominio>:8787` + Token y vincula tus equipos con el **Workspace ID**.

---

## 7. Documentación adicional

- [Compilación de Binarios](docs/COMPILACION_BINARIOS.md) — Guía exclusiva paso a paso para generar ejecutables, instaladores Windows/Linux, APK/AAB firmados para Android y servidor gateway.
- [Documentación del Proyecto](docs/DOCUMENTACION_PROYECTO.md) — Arquitectura, estructura de carpetas, diagrama ER y guía de módulos.
- [Arquitectura y Plan de Acción](docs/ARQUITECTURA_Y_PLAN_ACCION.md) — Diseño Local-First, entidad base `Document` y roadmap de sincronización.
- [Estructura de Base de Datos Local](docs/ESTRUCTURA_DB_LOCAL.md) — Esquema detallado de tablas SQLite y reglas de cálculo.
