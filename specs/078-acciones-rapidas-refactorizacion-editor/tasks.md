# Tareas 078 — Acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas y plegado

- **Especificación:** `specs/078-acciones-rapidas-refactorizacion-editor/spec.md`
- **Plan:** `specs/078-acciones-rapidas-refactorizacion-editor/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `BridgeService.cs` (patrón de snapshot/`_gate`,
      `FormatDocumentAsync`, `DefinitionAsync`) y el pintado del canalón y
      `row_map` de `editor.rs`.
- [x] **T002** Decidir Q-001 (títulos de code action tal cual) y
      anotarlo en `spec.md`.
- [x] **T003** Comprobar en `Microsoft.CodeAnalysis` la ruta de
      `CodeActionContext`, `Renamer` y `FindCallers` disponibles en la
      versión referenciada (`Microsoft.CodeAnalysis.CSharp.Features` 5.12.0).

## Fase 2 — Implementación (sidecar)

- [x] **T004** `textDocument/codeAction` en `BridgeService.cs` (acciones
      del rango con sus `TextEdit` por archivo).
- [x] **T005** `textDocument/cleanup` (formato + eliminación de `using`
      sin usar `CS8019` en un solo texto).
- [x] **T006** `textDocument/prepareRename` y `textDocument/rename`
      (`Renamer.RenameSymbolAsync` con cambios multi-archivo).
- [x] **T007** `textDocument/incomingCalls` y `textDocument/outgoingCalls`
      con snapshot fuera del gate.

## Fase 3 — Implementación (UI)

- [x] **T008** Bombilla en el canalón + `Ctrl+.` con el menú de
      correcciones; aplicación de los `TextEdit` en un paso de deshacer por
      archivo abierto, `fs::write` + aviso para archivos cerrados.
- [x] **T009** **Editar → Limpieza de código** (vía `textDocument/cleanup`
      y deshacer único; aviso «Sin cambios que aplicar»).
- [x] **T010** **Cambiar nombre** con `F2`: diálogo con `prepareRename`/
      `rename` y gestión de archivos con cambios sin guardar.
- [x] **T011** **Extraer método** y **Variable temporal en línea** desde
      el menú de acciones rápidas (habilitados con selección/cursor).
- [x] **T012** **Peek Definition** (`Alt+F12`): panel incrustado de solo
      lectura con scroll y cierre con `Esc`.
- [x] **T013** **Jerarquía de llamadas** (`Ctrl+K, Ctrl+T`): pestaña
      **Jerarquía** con **Llamadas entrantes**/**Llamadas salientes** y
      navegación.
- [x] **T014** **Plegado de código**: `compute_fold_ranges`, botones `−`/
      `▶` en el canalón, marcador `…`, exclusión del `row_map`,
      **Plegar/Desplegar todo**.

## Fase 4 — Pruebas y verificación

- [x] **T015** Pruebas unitarias: `compute_fold_ranges`, exclusión de
      plegado en `row_map`, `gutter_hit`, aplicación de `TextEdit` y
      deshacer único.
- [ ] **T016** Pruebas/smoke del sidecar: codeAction, cleanup, rename
      multi-archivo, incoming/outgoing sobre un proyecto de prueba.
- [x] **T017** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T018** Smoke de UI: bombilla con error provocado, limpieza,
      rename en dos archivos, extraer método, inline, Peek, jerarquía y
      plegado.
- [x] **T019** Actualizar `README.md` (secciones, atajos, limitaciones) y
      `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (0 errores, 0 avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 84 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (`RoslynBridge.dll` 0 advertencias/0 errores + `visualcodesharp` v0.23.0) |
| Smoke de UI / sidecar | Pendiente (prueba manual interactiva) |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` (`0.23.0`) | Windows generado (`installers/windows/VisualCodeSharp-0.23.0-x64.msi`, `updates/windows-x86_64/visualcodesharp-0.23.0-windows-x86_64.zip` y `manifest.json`). Pendiente Linux (`scripts/package-linux.sh` y `scripts/publish-update.sh` en entorno Linux). |
