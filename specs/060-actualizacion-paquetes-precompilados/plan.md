# Plan técnico 060 — Actualización con paquetes precompilados por sistema operativo, integridad y versión

- **Especificación:** `specs/060-actualizacion-paquetes-precompilados/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

- Se crea `updates/<plataforma>/` en la raíz con los paquetes ya compilados y un
  `manifest.json` por plataforma. Las plataformas son `windows-x86_64` y
  `linux-x86_64`.
- `crates/app/src/updater.rs`:
  - implementa SHA-256 en Rust puro (sin dependencias nuevas) y
    `sha256_file`;
  - define `UpdateManifest { version, commit, package, sha256, size }` con
    `parse_manifest` y validación estricta;
  - añade `parse_version`, `version_is_newer`, `platform_key`,
    `manifest_url`, `package_url`, `valid_sha256`;
  - sustituye `install_build` por `install_package(package_dir)` que copia
    `visualcodesharp(.exe)` y `sidecar/` del paquete extraído, con la misma
    copia de seguridad y restauración;
  - conserva `UpdateState` (compatibilidad de lectura) y añade
    `installed_version` al guardar tras instalar.
- `crates/app/src/app.rs`:
  - la comprobación descarga el manifiesto con `curl` y, si falla, hace un
    clon disperso de Git de `updates/<plataforma>`;
  - `apply_update_check` compara `CARGO_PKG_VERSION` con la versión del
    manifiesto;
  - la instalación descarga el paquete con `curl` a
    `updates/<versión>/`, lo verifica con SHA-256 y tamaño, lo extrae con
    `tar -xf` e instala con `install_package`; si la descarga falla, usa el
    clon disperso de Git;
  - se elimina todo el flujo de compilación (`start_update_build`,
    `finish_update_build`, `update_source_dir`, scripts de compilación);
  - la interfaz de confirmación y de progreso muestra `versión X.Y.Z`.
- `crates/app/src/platform.rs`: se quitan `update_build_script` y
  `update_build_command`.
- `crates/app/src/runner.rs`: `UpdateBuild` pasa a etiquetarse como
  «Instalación de la actualización».
- `Cargo.toml`: versión del workspace `0.2.0`.
- `scripts/publish-update.ps1` y `scripts/publish-update.sh`: compilan,
  empaquetan, calculan SHA-256 y escriben el manifiesto de su plataforma.
- `updates/README.md` documenta la carpeta y el proceso de publicación.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| SHA-256 propio en `updater.rs` | Añadir `sha2` | Cumple la constitución sin dependencias nuevas; se prueba con vectores conocidos |
| Manifiesto por plataforma en `updates/<plataforma>/manifest.json` | Un manifiesto único con todas las plataformas | Cada script de publicación escribe solo su archivo y no necesita fusionar JSON |
| Detección por versión (`CARGO_PKG_VERSION`) | Seguir comparando commits | El usuario pidió versión en lugar de commit; el ejecutable conoce su versión sin archivos de estado |
| Descarga con `curl` y alternativa con clon disperso de Git | Solo `curl` o solo Git | `curl` no exige Git en el destino; el clon disperso funciona con repositorios privados y credenciales |
| ZIP en Windows y tar.gz en Linux extraídos con `tar -xf` | ZIP con crate externo | `tar` (bsdtar) ya se usa para los ZIP de GitHub y no añade dependencias |
| Paquete plano con `sidecar/` | Misma estructura que el instalador | `install_package` localiza el ejecutable y el sidecar en rutas fijas |
| Versión `0.2.0` en `Cargo.toml` | Mantener `0.1.0` | La iteración cambia el formato de actualización y la versión visible |

## 3. Cambios por componente

### `crates/app/src/updater.rs`
- `sha256_hex`, `sha256_file`, `valid_sha256`.
- `UpdateManifest`, `parse_manifest`, `package_filename_valid`.
- `parse_version`, `version_is_newer`, `installed_version`.
- `platform_key`, `manifest_url`, `package_url`, `UPDATES_BASE_URL`.
- `update_version_dir`, `package_file_name`, `install_package`, `sidecar_name`.
- Pruebas unitarias nuevas y ajuste de las existentes.

### `crates/app/src/app.rs`
- Campos de actualización sin `update_source_dir`; `update_available:
  Option<UpdateManifest>`.
- `start_update_check` / `spawn_update_check_git` / `finish_update_check`
  descargan y leen el manifiesto.
- `apply_update_check(manifest, manual)` por versión.
- `start_update_install`, `finish_update_fetch` (descarga, verificación,
  extracción, instalación) y alternativa Git.
- `show_update_screen` y `show_update_modals` usan `versión X.Y.Z`.
- `update_progress`: descarga en fases 1–3, instalación en fase 4.

### `crates/app/src/platform.rs` y `crates/app/src/runner.rs`
- Eliminar funciones de compilación de la actualización.
- Etiqueta de `JobKind::UpdateBuild` → «Instalación de la actualización».

### `updates/`, `scripts/`
- `updates/README.md`, `scripts/publish-update.ps1`,
  `scripts/publish-update.sh`.
- Generar el paquete de Windows y su manifiesto con el script.

### `Cargo.toml` / `Cargo.lock`
- Versión `0.2.0`.

### Documentación
- `README.md`, `specs/README.md`, spec y tareas.

## 4. Contratos e interfaces

### Manifiesto (`updates/<plataforma>/manifest.json`)

```json
{
  "version": "0.2.0",
  "commit": "bc05b23334a5d7c231b7edaf1b9c1b75c0b66ede",
  "package": "visualcodesharp-0.2.0-windows-x86_64.zip",
  "sha256": "…64 hex…",
  "size": 12345678
}
```

### Paquete

- Windows (`visualcodesharp-<versión>-windows-x86_64.zip`):
  `visualcodesharp.exe`, `sidecar/RoslynBridge.dll`, dependencias de
  `dotnet publish -r win-x64`.
- Linux (`visualcodesharp-<versión>-linux-x86_64.tar.gz`):
  `visualcodesharp`, `sidecar/RoslynBridge.dll`, dependencias de
  `dotnet publish -r linux-x64`.

### Funciones públicas de `updater`

- `sha256_hex(&[u8]) -> String`, `sha256_file(&Path) -> Result<String, String>`.
- `parse_manifest(&str) -> Option<UpdateManifest>`.
- `version_is_newer(installed: &str, remote: &str) -> bool`.
- `platform_key() -> &'static str`.
- `install_package(package_dir: &Path) -> Result<(), String>`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Repositorio privado: `raw.githubusercontent.com` devuelve 404 | Alternativa con clon disperso de Git que usa las credenciales locales |
| Paquete grande o descarga lenta | `curl --max-time 600`, barras de progreso y botón Cancelar |
| Paquete dañado | Verificación SHA-256 y tamaño antes de extraer e instalar |
| El paquete no contiene `sidecar/` | `install_package` comprueba el ejecutable y la carpeta antes de copiar |
| `tar` no reconoce el ZIP en Windows antiguo | Windows 10/11 incluye bsdtar; si falla, se muestra el error y se conserva la versión actual |
| Repositorio con binarios grandes | Solo se actualiza cuando sube la versión; se documenta publicar paquetes solo cuando cambie la versión |
| Scripts con CRLF en Linux | `publish-update.sh` se guarda con LF y se comprueba |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias: SHA-256, integridad (hash/tamaño), manifiesto, versiones,
  plataforma y URLs.
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- `scripts/publish-update.ps1` para generar el paquete de Windows y su
  manifiesto; comprobar hash y contenido del ZIP.
- Smoke visual de la ventana de inicio y de la pantalla de actualización con la
  versión (si el entorno de red lo permite) o mediante pruebas unitarias.

## 7. Documentación a actualizar

- `README.md`
- `updates/README.md`
- `specs/README.md`
- `specs/060-actualizacion-paquetes-precompilados/spec.md`
- `specs/060-actualizacion-paquetes-precompilados/tasks.md`
