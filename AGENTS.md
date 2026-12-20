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
   `README.md` y el índice `specs/README.md`, y marcar la spec como `Verificada`.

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
./installers/linux/install.sh
./installers/linux/package-linux.sh
cargo check --workspace --all-targets && cargo test --workspace
```

Notas de entorno:

- `scripts\build.ps1` compila primero RoslynBridge y luego la app Rust.
- PowerShell puede mostrar `NativeCommandError` por salida en stderr aunque el
  comando termine con código 0; comprobar `$LASTEXITCODE` y el texto.
- Las pruebas de UI se pueden hacer con proyectos temporales en
  `%TEMP%\opencode` y capturas de ventana con Win32 (`GetWindowRect` +
  `CopyFromScreen`).
