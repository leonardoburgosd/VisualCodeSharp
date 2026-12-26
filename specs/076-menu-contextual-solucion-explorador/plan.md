# Plan técnico 076 — Menú contextual de la solución y de los proyectos en el Explorador

- **Especificación:** `specs/076-menu-contextual-solucion-explorador/spec.md`
- **Estado:** Implementada

## 1. Resumen del enfoque

Se amplía el `context_menu` de `explorer.rs` con ramas nuevas para
`NodeKind::Solution` y `NodeKind::Project`, devolviendo las acciones nuevas
mediante campos adicionales de `ExplorerOutput` (o un `Vec` de acciones
enum). `app.rs` consume esas acciones reutilizando los manejadores
existentes (`start_build`, `spawn_restore`, `open_dialog(Dialog::NuGet)`,
`GitInit`, `reveal_in_file_explorer`) y añade los nuevos: diálogo de
renombrar, apertura de terminal, copia de ruta, diálogo de propiedades y
copia de archivo/carpeta con `std::fs`.

La terminal reutiliza la lógica de consola visible de `spawn_run_job`
(`cmd.exe /k` en Windows, lista de emuladores en Linux), extraída a una
función común `open_terminal_at(path)`.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Enum `ExplorerContextAction` ampliado + salida `Vec` en `ExplorerOutput` | Campos sueltos `Option` como los actuales | Son muchas acciones nuevas; un vector evita crecer el struct con 8 campos |
| Reutilizar `start_build`/`spawn_restore`/`Dialog::NuGet`/`GitInit` | Implementar equivalentes nuevos | Misma funcionalidad ya verificada, cero duplicación |
| Renombrar solución = renombrar `.sln` y reabrir | Dejar el nombre antiguo | La solución se identifica por su archivo; refrescar y reabrir da coherencia inmediata |
| Renombrar proyecto = renombrar `.csproj` + sustituir la ruta en el `.sln` | Solo renombrar el archivo | Dejaría la solución con una referencia rota |
| Validación de nombre con `Path::file_name` y caracteres prohibidos en Windows | Solo comprobar vacío | Evita fallos tardíos del sistema de archivos |
| Terminal vía función común `open_terminal_at` | Duplicar la lista de emuladores | Ya existe en `spawn_run_job`; se centraliza |
| Agregar = copiar con `std::fs` (SDK auto-include) | Editar el `.csproj` | Los proyectos SDK incluyen por glob; editar XML es frágil |
| Propiedades = diálogo modal nuevo `Dialog::Properties(NodeKind, …)` con datos ya cargados | Petición a Roslyn | No necesita análisis: los datos están en `SolutionInfo`/`ProjectInfo` |
| Confirmación de sobrescritura con el diálogo de confirmación existente | Sobrescribir directamente | Constitución §4: nada destructivo sin confirmación |

## 3. Cambios por componente

### `crates/core`
- Sin cambios.

### `crates/csharp` / `src-dotnet/RoslynBridge`
- Sin cambios.

### `crates/app/src/explorer.rs`

- Nuevo `enum ExplorerContextAction { BuildTarget(PathBuf), RebuildTarget(PathBuf), CleanTarget(PathBuf), NuGet, Restore, GitInit, Rename { path: PathBuf, kind: NodeKind }, CopyFullPath(PathBuf), OpenTerminal(PathBuf), Properties { kind: NodeKind, path: Option<PathBuf> }, AddExistingFile(PathBuf), AddExistingFolder(PathBuf), … }`.
- `ExplorerOutput` gana `pub context_actions: Vec<ExplorerContextAction>`.
- Rama `NodeKind::Solution`: menú de FR-001 (reutiliza `output.refresh`,
  `output.build_project`, etc., para las ya existentes).
- Rama `NodeKind::Project`: menú de FR-002 con `ui.menu_button("Agregar ▸",
  …)` para el submenú.
- Menú de archivos/carpetas existente intacto.

### `crates/app/src/app.rs`

- Consumo de `out.context_actions` en el bloque `if let Some(out) =
  explorer_out`:
  - `BuildTarget`/`RebuildTarget`/`CleanTarget` →
    `start_build(JobKind::…, Some(path), false)`.
  - `NuGet` → `open_dialog(Dialog::NuGet)`; `Restore` → `spawn_restore()`;
    `GitInit` → flujo existente.
  - `Rename` → nuevo diálogo modal `Dialog::Rename` con campo de texto
    (patrón de `Dialog::GoToLine`) y confirmación en `perform_rename`.
  - `CopyFullPath` → `ctx.copy_text` + `set_status`.
  - `OpenTerminal` → `open_terminal_at`.
  - `Properties` → nuevo `Dialog::Properties` con struct
    `PropertiesInfo` cargado de `Workspace.solution`.
  - `AddExistingFile`/`AddExistingFolder` → `rfd::FileDialog` de solo
    lectura, confirmación de sobrescritura, `std::fs::copy`/
    `fs_extra`-manual (recursivo propio) y `refresh_workspace`.
- `fn open_terminal_at(dir: &Path)`: extrae la lógica de consola de
  `spawn_run_job` (Windows: `cmd.exe /k cd /d …` con
  `spawn_visible(JobKind::Run, …)`; Linux: lista de emuladores con
  `--working-directory`/`-e` según corresponda).
- `fn perform_rename(old, new_name, kind)`: validación, renombrado,
  actualización de `doc.path` si la pestaña está abierta, relectura del
  `.sln` para proyectos, `refresh_workspace`.

### `crates/app/src/platform.rs`
- `reveal_command` ya existe; nada que cambiar (se reutiliza).

### Documentación y versión
- `README.md`: sección del menú contextual en «Explorador de soluciones».
- `specs/README.md`: fila 076.
- `Cargo.toml`/`Cargo.lock`: subir versión al verificar.

## 4. Contratos e interfaces

```rust
// explorer.rs
pub enum ExplorerContextAction {
    BuildTarget(PathBuf), RebuildTarget(PathBuf), CleanTarget(PathBuf),
    NuGet, Restore, GitInit,
    Rename { path: PathBuf, kind: NodeKind },
    CopyFullPath(PathBuf),
    OpenTerminal(PathBuf),
    Properties { kind: NodeKind, path: Option<PathBuf> },
    AddExistingFile(PathBuf), AddExistingFolder(PathBuf),
}

// app.rs
fn open_terminal_at(dir: &Path);
fn perform_rename(&mut self, path: &Path, new_name: &str, kind: NodeKind);
fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()>;
```

No hay cambios en el protocolo JSON-RPC con el sidecar.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Renombrar `.csproj` rompe la solución si no se actualiza el `.sln` | Sustitución literal de la ruta referenciada + relectura + aviso si no se encuentra |
| Renombrar con archivo en uso o sin permisos | `fs::rename` con manejo de error → mensaje en **Salida**, sin cambios parciales |
| Terminal inexistente en Linux | Cascada de emuladores y mensaje informativo |
| Copiar carpeta grande bloquea la UI | Copia en el hilo de trabajo del runner (job `JobKind::Build`-genérico) o, si se opta por síncrono, límite a carpetas pequeñas; se decide en implementación con el criterio de no bloquear la UI |
| Doble clic y clic derecho generan acciones cruzadas | Las acciones nuevas solo salen del menú contextual, nunca de `activate_node` |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `explorer.rs`: construcción del menú (función pura
  `context_actions_for(node) -> Vec<…>` testeable sin UI), validación de
  nombres de renombrado, cálculo de ruta de destino al agregar.
- Pruebas en `app.rs`/`platform.rs`: `open_terminal_at` con comando
  esperado (mock del `Command` o extracción de `fn terminal_command(dir) ->
  (String, Vec<String>)` testeable).
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: recorrer los menús de solución y proyecto ejecutando cada
  acción (compilar, NuGet, Git, renombrar en un proyecto temporal de
  `%TEMP%\opencode`, terminal, propiedades, agregar archivo).

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/076-menu-contextual-solucion-explorador/tasks.md`
