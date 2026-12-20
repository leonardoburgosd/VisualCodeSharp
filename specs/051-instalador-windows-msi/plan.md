# Plan 051 — Instalador MSI para Windows y aviso de .NET ausente

## Enfoque técnico

### Empaquetado e instalador

- `installers/windows/installer.ps1` (PowerShell 5.1 compatible, UTF-8 sin BOM):
  1. Lee la versión de `[workspace.package]` en `Cargo.toml`.
  2. Compila la app en Release (`cargo build --release -p visualcodesharp`,
     con `C:\msys64\mingw64\bin` en `PATH` para tree-sitter) y publica el
     sidecar con `dotnet publish src-dotnet/RoslynBridge -c Release -r win-x64
     --self-contained false -o build/sidecar`.
  3. Prepara `build/msi/payload` con `visualcodesharp.exe`, `sidecar\`,
     `icon.png`, `LICENSE` y `README.md`.
  4. Genera/usa `installers/windows/VisualCodeSharp.wxs` (WiX v4/v5, autor
     `WixToolset.Sdk` o `wix build`): `Package` `perUser`, `x64`,
     `UpgradeCode` fijo, icono `icon.ico`, shortcuts Start Menu/Escritorio,
     `MajorUpgrade` con `AllowSameVersionUpgrades`.
  5. Ejecuta `wix build` y copia el resultado a
     `dist/VisualCodeSharp-<versión>-x64.msi`.
- `installers/windows/` contiene el `.wxs` y un `icon.ico` (derivado de
  `crates/app/assets/icon.png`, conversión en el script o archivo versionado).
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
- `installers/windows/installer.ps1` con comprobación de herramientas.
- Verificación manual del MSI y de la alerta en una máquina sin .NET.
