# VisualCodeSharp — guía para agentes y colaboradores

IDE ligero para C# y .NET escrito en **Rust + egui** con un sidecar **Roslyn**
(.NET 10) por JSON-RPC 2.0 sobre stdio. La UI está en español y sigue la
apariencia de Visual Studio 2026.

## Flujo obligatorio: SDD (Spec-Driven Development)

Toda funcionalidad nueva o corrección relevante sigue este ciclo:

1. Leer `docs/sdd/constitution.md`.
2. Crear o actualizar `specs/NNN-slug/spec.md` (requisitos `FR-xxx`, criterios de
   aceptación `AC-xxx`) antes de escribir código.
3. Crear `plan.md` con el enfoque técnico y `tasks.md` con tareas verificables.
4. Implementar marcando las casillas de `tasks.md`.
5. Verificar (comandos abajo), anotar resultados en `tasks.md`, actualizar
   `README.md` y el índice `specs/README.md`.
6. Generar los artefactos de entrega (instaladores y paquetes precompilados de
   actualización) con la versión de `Cargo.toml`, y después marcar la spec como
   `Verificada`. Es obligatorio en cada spec implementada.

Las plantillas están en `docs/sdd/templates/`; el flujo completo en
`docs/sdd/README.md`. Un ejemplo terminado es
`specs/002-busqueda-reemplazo-navegacion/`.

## Arquitectura

- `crates/core`: `Document` (ropey), cursor/selección, undo/redo, posiciones
  UTF-16, operaciones de línea. Lógica pura y testeable.
- `crates/csharp`: cliente del sidecar, tipos de protocolo y localización de
  `dotnet`/`RoslynBridge.dll`.
- `crates/app`: UI egui (`app.rs`, `launch.rs`, `explorer.rs`, `editor.rs`,
  `highlight.rs`, `solution.rs`, `runner.rs`, `recents.rs`, `icons.rs`,
  `theme.rs`, `platform.rs`, `main.rs`).
- `src-dotnet/RoslynBridge`: sidecar Roslyn (`BridgeService.cs`, `Program.cs`).
- `samples/`: proyectos de ejemplo (no versionar artefactos de compilación).

## Convenciones

- Textos de UI y documentación en español.
- Las ediciones masivas en el editor deben ser un único paso de deshacer.
- Las fronteras con Roslyn usan línea/columna UTF-16 (0-based) y `vcs-core`
  convierte a índices de `char`.
- Los procesos externos se lanzan con `runner.rs`/`Sidecar` (sin consola visible,
  con streaming y cancelación). No bloquear el hilo de UI.
- Archivos fuente en UTF-8 sin BOM. En PowerShell 5.1 usar siempre
  `[System.IO.File]::ReadAllText/WriteAllText` con `UTF8Encoding($false)`; nunca
  `Get-Content -Raw` + `Set-Content -Encoding utf8` (rompe acentos).
- No añadir dependencias sin justificarlo en el plan.

## Artefactos de entrega (obligatorio al cerrar un spec)

Al terminar de implementar un spec se deben generar los instaladores y los
paquetes precompilados de actualización:

- Windows: `scripts/package-windows.ps1` (MSI) y `scripts/publish-update.ps1`
  (paquete de actualización y `manifest.json`).
- Linux: `scripts/package-linux.sh` (tar.gz) y `scripts/publish-update.sh`
  (paquete de actualización y `manifest.json`).

Los paquetes de actualización y sus manifiestos quedan en `updates/` y se
confirman y suben a `main` (la app los lee desde ahí). Los instaladores se
generan en `build/installers/`, dentro de `build/` (ignorada por `.gitignore`),
y **no se versionan**: se publican como assets de un GitHub Release con
`scripts/publish-release.ps1` (Windows) o `scripts/publish-release.sh`
(Linux), que crea o reutiliza el release `v<versión>` tras subir `updates/` a
`main`. No hay carpeta `installers/` en el repositorio. Las fuentes de
empaquetado (`packaging/windows/VisualCodeSharp.wxs`,
`packaging/windows/icon.ico`, `packaging/linux/install.sh`) sí siguen en Git. No se marca la spec como `Verificada` sin los artefactos
generados. Ver `updates/README.md` para el formato de los paquetes y
manifiestos.

## Comandos

```powershell
# En este equipo se usa el toolchain GNU y el gcc de MSYS2 para tree-sitter
$env:PATH = "C:\msys64\mingw64\bin;$env:PATH"

cargo check --workspace --all-targets
cargo test --workspace
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Configuration Debug
```

En Linux (x86_64):

```bash
./scripts/build.sh --release
./packaging/linux/install.sh
./scripts/package-linux.sh
cargo check --workspace --all-targets && cargo test --workspace
```

Notas de entorno:

- `scripts\build.ps1` compila primero RoslynBridge y luego la app Rust.
- PowerShell puede mostrar `NativeCommandError` por salida en stderr aunque el
  comando termine con código 0; comprobar `$LASTEXITCODE` y el texto.
- Las pruebas de UI se pueden hacer con proyectos temporales en
  `%TEMP%\opencode` y capturas de ventana con Win32 (`GetWindowRect` +
  `CopyFromScreen`).
