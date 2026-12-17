# Guía de Compilación de Binarios (`PinguCotization`)

Documento de referencia exclusivo para compilar ejecutables, instaladores, paquetes Android (`.apk` / `.aab`) y binarios del servidor de sincronización (`pingu-sync-gateway`) en **Windows**, **Android** y **Linux**.

---

## 1. Mapa rápido de binarios y rutas de salida

| Plataforma / Objetivo | Comando principal | Artefacto / Ruta de salida |
| --- | --- | --- |
| **Windows (instaladores + `.exe`)** | `pnpm build` | `target/release/pingu-app.exe`<br>`target/release/bundle/nsis/PinguCotization_<ver>_x64-setup.exe`<br>`target/release/bundle/msi/PinguCotization_<ver>_x64_en-US.msi` |
| **Windows (solo `.exe` portable)** | `pnpm --filter pingu-app tauri build --no-bundle` | `target/release/pingu-app.exe` |
| **Android APK (Debug instalable directo)** | `pnpm --filter pingu-app tauri android build --apk --debug --target aarch64` | `apps/pingu-app/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` |
| **Android APK (Release para firmar)** | `pnpm --filter pingu-app tauri android build --apk --target aarch64` | `apps/pingu-app/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk` |
| **Android App Bundle (Play Store)** | `pnpm --filter pingu-app tauri android build --aab` | `apps/pingu-app/src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab` |
| **Linux (`.deb` / `.AppImage`)** | `pnpm build` | `target/release/pingu-app`<br>`target/release/bundle/deb/` y `target/release/bundle/appimage/` |
| **Servidor Sync Gateway** | `cargo build --release -p pingu-sync-gateway` | `target/release/pingu-sync-gateway` (`.exe` en Windows) |

> **Nota sobre optimización:** el perfil `[profile.release]` en `Cargo.toml` ya está configurado con `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"` y `strip = true`, por lo que todos los binarios de release se compilan optimizados y sin símbolos de depuración innecesarios.

---

## 2. Preparación y validación previa (todos los entornos)

Antes de generar cualquier binario de distribución, ejecuta desde la raíz del repositorio:

```powershell
pnpm install
```

Valida tipos de TypeScript/Vue y pruebas unitarias antes de empaquetar:

### Windows PowerShell 5.1
> En PowerShell 5.1 usa `;` en lugar de `&&`.

```powershell
pnpm typecheck; $r1 = $LASTEXITCODE
pnpm -r --if-present test; $r2 = $LASTEXITCODE
cargo test --workspace; $r3 = $LASTEXITCODE
Write-Host "typecheck=$r1 vitest=$r2 cargo_test=$r3"
```

### Linux / macOS (Bash / Zsh)

```bash
pnpm typecheck && pnpm -r --if-present test && cargo test --workspace
```

---

## 3. Compilar para Windows

### Requisitos previos
- **Node.js 20+** y **pnpm 9+**.
- **Rust y Cargo** (toolchain estable MSVC: `x86_64-pc-windows-msvc`).
- **Microsoft C++ Build Tools** (carga de trabajo *Desarrollo para el escritorio con C++* + Windows 10/11 SDK).
- **Microsoft Edge WebView2 Runtime** (incluido en Windows 11 y Windows 10 actualizado).

### Comandos de compilación

1. **Compilación completa (frontend + Rust + instaladores NSIS y MSI):**
   ```powershell
   pnpm build
   ```
   *(Equivalente a `pnpm --filter pingu-app tauri build`).*

2. **Generar únicamente un tipo de instalador:**
   ```powershell
   # Solo instalador NSIS (*-setup.exe)
   pnpm --filter pingu-app tauri build --bundles nsis

   # Solo instalador corporativo MSI (*.msi)
   pnpm --filter pingu-app tauri build --bundles msi
   ```

3. **Generar únicamente el ejecutable `.exe` portable (sin instaladores):**
   ```powershell
   pnpm --filter pingu-app tauri build --no-bundle
   ```
   El binario quedará en `target/release/pingu-app.exe`. *(Ten en cuenta que la máquina destino necesita WebView2 Runtime instalado).*

4. **Verificar versión e iconos incluidos:**
   - El icono `apps/pingu-app/src-tauri/icons/icon.ico` y los logos Appx se embeben automáticamente desde `apps/pingu-app/src-tauri/tauri.conf.json`.

---

## 4. Compilar para Android (`.apk` y `.aab`)

El proyecto Android de Tauri v2 ya se encuentra generado en `apps/pingu-app/src-tauri/gen/android` (`applicationId = "com.pingu.cotization"`, `minSdk = 24`, `targetSdk = 37`).

### Requisitos previos
1. **Android Studio** con:
   - **Android SDK** (Platform y Build Tools recientes).
   - **NDK (Side by side)**.
   - **JDK 17+** (puedes usar el JBR incluido en Android Studio).
2. **Targets de Rust para Android:**
   ```powershell
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   ```
   *(Si solo compilas para teléfonos físicos modernos, basta con `aarch64-linux-android`).*

### Configurar variables de entorno (PowerShell)

Si `JAVA_HOME`, `ANDROID_HOME` o `NDK_HOME` no están definidas de forma permanente en Windows, cárgalas en tu sesión antes de compilar:

```powershell
$env:JAVA_HOME    = "C:\Program Files\Android\Android Studio\jbr"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:NDK_HOME     = (Get-ChildItem "$env:ANDROID_HOME\ndk" | Sort-Object Name -Descending | Select-Object -First 1).FullName
$env:Path         = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:Path"
```

<details>
<summary>Equivalente en Linux / macOS (Bash/Zsh)</summary>

```bash
export JAVA_HOME="/usr/lib/jvm/java-17-openjdk-amd64"
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$(ls -d "$ANDROID_HOME/ndk"/* | sort -V | tail -n 1)"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"
```

</details>

### 4.1 Compilar APK Debug (instalación directa para pruebas)

Compila más rápido, viene autofirmado con el certificado de debug y solo incluye arquitectura ARM64 (`aarch64`):

```powershell
pnpm --filter pingu-app tauri android build --apk --debug --target aarch64
```

- **Salida:** `apps/pingu-app/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`
- Puedes pasarlo directo al celular e instalarlo sin firma adicional.

### 4.2 Compilar APK Release (optimizado para distribución)

```powershell
# Solo ARM64 (recomendado para teléfonos actuales, menor peso)
pnpm --filter pingu-app tauri android build --apk --target aarch64

# Todas las arquitecturas (ARM64 + ARMv7 + x86 + x86_64)
pnpm --filter pingu-app tauri android build --apk
```

- **Salida:** `apps/pingu-app/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk`

### 4.3 Alinear y firmar el APK Release (obligatorio para instalar)

Android rechaza archivos `*-unsigned.apk`. Usa un keystore propio para firmarlo:

1. **Crear el keystore (solo una vez; guarda este archivo y su contraseña en lugar seguro):**
   ```powershell
   keytool -genkey -v -keystore pingu-release.keystore -alias pingu -keyalg RSA -keysize 2048 -validity 10000
   ```

2. **Alinear (`zipalign`) y firmar (`apksigner`):**
   ```powershell
   $bt  = (Get-ChildItem "$env:ANDROID_HOME\build-tools" | Sort-Object Name -Descending | Select-Object -First 1).FullName
   $raw = "apps\pingu-app\src-tauri\gen\android\app\build\outputs\apk\universal\release\app-universal-release-unsigned.apk"

   & "$bt\zipalign.exe" -p -f 4 $raw "pingu-aligned.apk"
   & "$bt\apksigner.bat" sign --ks pingu-release.keystore --ks-key-alias pingu --out "PinguCotization-release.apk" "pingu-aligned.apk"
   & "$bt\apksigner.bat" verify --verbose "PinguCotization-release.apk"
   ```

### 4.4 Compilar Android App Bundle (`.aab` para Google Play)

```powershell
pnpm --filter pingu-app tauri android build --aab
```

- **Salida:** `apps/pingu-app/src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab`

### 4.5 Instalar APK por USB usando ADB

Con depuración USB activa en el teléfono:

```powershell
adb devices
adb install -r "PinguCotization-release.apk"
```
*(Si usas la versión debug, reemplaza la ruta por `apps\pingu-app\src-tauri\gen\android\app\build\outputs\apk\universal\debug\app-universal-debug.apk`).*

---

## 5. Compilar para Linux

### Requisitos previos (Debian / Ubuntu)

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file libssl-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev \
  libwebkit2gtk-4.1-dev pkg-config patchelf
```

### Comandos de compilación

```bash
# Generar binario + todos los paquetes disponibles (AppImage, deb, rpm)
pnpm build

# O elegir formatos específicos
pnpm --filter pingu-app tauri build --bundles deb,appimage
```

**Salidas:**
- Binario: `target/release/pingu-app`
- Paquete `.deb`: `target/release/bundle/deb/`
- Paquete `.AppImage`: `target/release/bundle/appimage/`

---

## 6. Compilar el servidor de sincronización (`pingu-sync-gateway`)

Si utilizas la **Opción B (Gateway propio)** en lugar de un bucket S3 directo:

### Binario nativo

```powershell
cargo build --release -p pingu-sync-gateway
```

**Salida:** `target/release/pingu-sync-gateway.exe` (Windows) o `target/release/pingu-sync-gateway` (Linux).

Ejecución del binario compilado:

```powershell
$env:PINGU_SYNC_TOKEN = "mi-token-secreto"
.\target\release\pingu-sync-gateway.exe
```

### Contenedor Docker

```powershell
cd server/sync-gateway
docker compose up -d --build
```

---

## 7. Versionado e iconos antes de lanzar una versión

1. **Actualizar número de versión** de forma consistente en estos archivos:
   - `apps/pingu-app/src-tauri/tauri.conf.json` (`"version"`)
   - `apps/pingu-app/package.json` (`"version"`)
   - `apps/pingu-app/src-tauri/Cargo.toml` (`version`)
   - Opcional en Android (`apps/pingu-app/src-tauri/gen/android/app/tauri.properties` o `build.gradle.kts` para `versionCode` / `versionName`).
2. **Regenerar iconos** (si modificaste `apps/pingu-app/src-tauri/app-icon.png`):
   ```powershell
   pnpm --filter pingu-app tauri icon src-tauri/app-icon.png
   ```
   Si compilas Android después de regenerar iconos, sincroniza los recursos copiados en `apps/pingu-app/src-tauri/icons/android/*` hacia `apps/pingu-app/src-tauri/gen/android/app/src/main/res/`.

---

## 8. Solución de problemas frecuentes

- **Error `The token '&&' is not a valid statement separator` en Windows:** estás en PowerShell 5.1; reemplaza `&&` por `;`.
- **`NDK_HOME` o `ANDROID_HOME` no encontrado al compilar APK:** verifica en Android Studio → *SDK Manager → SDK Tools* que estén instalados **NDK (Side by side)** y **Android SDK Command-line Tools**, y vuelve a ejecutar el bloque de variables de entorno de la sección 4.
- **Error `App not installed` / `APK signature` al instalar en Android:** estás intentando instalar el archivo `*-unsigned.apk`. Firma primero con `zipalign` + `apksigner` o usa el build `--debug`. Si ya existía una versión instalada firmada con otra llave (ej. pasaste de `debug` a `release`), desinstala primero la app anterior del teléfono (`adb uninstall com.pingu.cotization`).
- **Compilación lenta o cambios de recursos sin reflejar en Android:** limpia la carpeta de build de Gradle y vuelve a compilar:
  ```powershell
  Remove-Item "apps\pingu-app\src-tauri\gen\android\app\build" -Recurse -Force -ErrorAction SilentlyContinue
  pnpm --filter pingu-app tauri android build --apk --debug --target aarch64
  ```
