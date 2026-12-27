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
      del rango con sus `TextEdit` por archivo: `CS1002`, `CS8019`, inline
      temporal y extraer método).
- [x] **T005** `textDocument/cleanup` (formato + eliminación de `using`
      sin usar `CS8019` en un solo texto).
- [x] **T006** `textDocument/prepareRename` y `textDocument/rename`
      (`Renamer.RenameSymbolAsync` con cambios multi-archivo).
- [x] **T007** `textDocument/incomingCalls` y `textDocument/outgoingCalls`
      con snapshot fuera del gate.

## Fase 3 — Implementación (UI)

- [x] **T008** Bombilla (`Icon::Lightbulb`) en el canalón + `Ctrl+.` con el
      diálogo de correcciones; aplicación de los `TextEdit` en un paso de
      deshacer por archivo abierto, `fs::write` + aviso para archivos
      cerrados y omisión de abiertos con cambios sin guardar.
- [x] **T009** **Editar → Limpieza de código** y botón en la barra de
      herramientas (vía `textDocument/cleanup` y deshacer único; aviso
      «Sin cambios que aplicar»).
- [x] **T010** **Cambiar nombre** con `F2`: diálogo con `prepareRename`/
      `rename` y gestión de archivos con cambios sin guardar.
- [x] **T011** **Extraer método** y **Variable temporal en línea** desde
      el diálogo de acciones rápidas (habilitados con selección/cursor).
- [x] **T012** **Peek Definition** (`Alt+F12`): panel modal de solo
      lectura con números de línea, resaltado de sintaxis, scroll, cierre
      con `Esc` y botón **Ir a la definición**.
- [x] **T013** **Jerarquía de llamadas** (`Ctrl+K, Ctrl+T` o clic derecho
      → **Mostrar jerarquía de llamadas**): pestaña **Jerarquía** con
      **Llamadas entrantes**/**Llamadas salientes**, grupos plegables por
      archivo, navegación, cierre con `Esc` y refresco a los 500 ms de editar.
- [x] **T014** **Plegado de código**: `compute_fold_ranges`, botones `−`/
      `▶` en el canalón, guías discontinuas entre llaves, marcador `…`
      clicable, exclusión del `row_map`, descarte de rangos obsoletos,
      **Plegar/Desplegar todo**.

## Fase 4 — Pruebas y verificación

- [x] **T015** Pruebas unitarias: `compute_fold_ranges`, exclusión de
      plegado en `row_map`, `gutter_hit`, aplicación de `TextEdit` y
      deshacer único.
- [x] **T016** Pruebas/smoke del sidecar: codeAction, cleanup, rename
      multi-archivo, incoming/outgoing sobre un proyecto de prueba (ver
      tabla; ejecutado el 2026-12-27).
- [x] **T017** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T018** Smoke de UI: bombilla con error provocado, limpieza,
      rename en dos archivos, extraer método, inline, Peek, jerarquía y
      plegado. *(Pendiente: prueba manual interactiva.)*
- [x] **T019** Actualizar `README.md` (secciones, atajos, limitaciones) y
      `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (0 errores; solo el aviso esperado de `rc.exe` ausente) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 84 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (`RoslynBridge.dll` 0 advertencias/0 errores + `visualcodesharp` v0.23.0); regenerado en Release para `0.24.0` |
| Smoke del sidecar (proyecto de prueba de dos archivos, 2026-12-27) | OK: `codeAction` → `Remove unnecessary using`, `Add missing ';'`, `Inline temporary variable`, `Extract method…`; `cleanup` elimina `using System.Text;`; `prepareRename`/`rename` → `Helper` renombrado en `Program.cs` y `Other.cs`; `incomingCalls` de `Helper` → `Main` y `Run`; `outgoingCalls` de `Main` → `WriteLine` y `Helper` |
| Smoke de UI | Pendiente (prueba manual interactiva) |
| Instaladores y paquetes de actualización | OK (versión `0.24.0`, 2026-12-27): `installers/windows/VisualCodeSharp-0.24.0-x64.msi`, `updates/windows-x86_64/visualcodesharp-0.24.0-windows-x86_64.zip` + manifiesto; `installers/linux/visualcodesharp-0.24.0-linux-x86_64.tar.gz`, `installers/linux/VisualCodeSharp-0.24.0-linux-x86_64.run`, `updates/linux-x86_64/visualcodesharp-0.24.0-linux-x86_64.tar.gz` + manifiesto. SHA-256 de ambos paquetes verificado contra su manifiesto. El campo `commit` de los manifiestos es el HEAD `ebd5259` (los cambios de la spec 078 aún no están en un commit) |
