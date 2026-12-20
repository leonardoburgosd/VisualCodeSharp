# Plan 051 — Instalador MSI para Windows y aviso de .NET ausente

## Enfoque técnico

### Empaquetado e instalador

- `scripts/package-windows.ps1` (PowerShell 5.1 compatible, UTF-8 sin BOM):
  1. Lee la versión de `[workspace.package]` en `Cargo.toml`.
  2. Compila la app en Release (`cargo build --release -p visualcodesharp`,
     con `C:\msys64\mingw64\bin` en `PATH` para tree-sitter) y publica el
     sidecar con `dotnet publish src-dotnet/RoslynBridge -c Release -r win-x64
     --self-contained false -o build/msi/payload/sidecar`.
  3. Prepara `build/msi/payload` con `visualcodesharp.exe`, `sidecar\` y
     `README.md`/`LICENSE` si existen.
  4. Usa `installers/windows/VisualCodeSharp.wxs` (WiX v4/v5, `wix build`):
     `Package` `perUser`, `x64`, `UpgradeCode` fijo, icono `icon.ico`,
     nombre visible «Visual Code Sharp» en producto, carpeta de instalación y
     accesos directos automáticos de menú Inicio y escritorio, `MajorUpgrade`
     con `AllowSameVersionUpgrades`. Los identificadores técnicos
     (`visualcodesharp.exe`, app id y carpetas de datos) no cambian.
  5. Ejecuta `wix build` y guarda directamente el resultado en
     `installers/windows/VisualCodeSharp-<versión>-x64.msi`; el `.wixpdb` va a
     `build/msi/`.
- `installers/windows/` contiene el `.wxs`, `icon.ico` y el `.msi` generado;
  no contiene scripts `.ps1`. Los scripts de empaquetado viven en `scripts/`.
- `scripts/package-linux.sh` usa un staging en `build/linux/` y guarda
  `installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz`;
  `installers/linux/install.sh` es el instalador que se incluye en el paquete.
- El script añade al `PATH` el `bin\x64` del Windows SDK más reciente para que
  `rc.exe` incruste el icono en `visualcodesharp.exe` (host MSVC).
- Sin nuevas dependencias Rust.

### Detección de .NET y alerta

- `crates/csharp/src/lib.rs`: nueva función `detect_dotnet() -> DotnetStatus`
  que busca `dotnet` (`VCS_DOTNET`, `~/.dotnet`, PATH del sistema y
  `C:\Program Files\dotnet\dotnet.exe`) y ejecuta `dotnet --list-runtimes` con
  timeout corto; considera válido si aparece `Microsoft.NETCore.App 10.` o
  `Microsoft.WindowsDesktop.App 10.`. Devuelve `Available { path, version }` o
  `Missing { reason }`.
- `crates/app/src/app.rs`: campo `dotnet_status: DotnetStatus` y
  `dotnet_check_job`; la comprobación se lanza en `App::new` en segundo plano
  (proceso sin consola) y se reintenta con «Volver a comprobar».
- Si el proyecto se abre mientras el estado es `Checking`, `ensure_sidecar`
  marca `sidecar_start_pending`. Al terminar la comprobación,
  `retry_sidecar_after_dotnet` inicia el sidecar y reenvía `workspace/open` para
  el espacio de trabajo ya abierto.
- `crates/app/src/launch.rs`: `launch::show` recibe el estado y dibuja una
  tarjeta de alerta (icono de advertencia, borde/fondo de aviso, texto en
  español y botones «Descargar .NET» y «Volver a comprobar»). El clic en
  «Descargar .NET» devuelve una acción `LaunchAction::DownloadDotnet` que en
  `app.rs` llama a `platform::open_url_command(DOTNET_DOWNLOAD_URL)`.
- URL oficial: `https://dotnet.microsoft.com/es-es/download/dotnet/10.0`.
- La app no depende del sidecar para abrir archivos; si falta .NET se mantiene
  la edición y se indica en la barra de estado.

## Pruebas previstas

- Pruebas unitarias en `vcs-csharp` para interpretar la salida de
  `dotnet --list-runtimes` (con .NET 10 presente/ausente).
- `scripts/package-windows.ps1` con comprobación de herramientas.
- Sintaxis de `scripts/package-linux.sh` e `installers/linux/install.sh`.
- Verificación manual del MSI y de la alerta en una máquina sin .NET.
