# Tareas 078 — Acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas y plegado

- **Especificación:** `specs/078-acciones-rapidas-refactorizacion-editor/spec.md`
- **Plan:** `specs/078-acciones-rapidas-refactorizacion-editor/plan.md`

## Fase 1 — Preparación

- [ ] **T001** Revisar `BridgeService.cs` (patrón de snapshot/`_gate`,
      `FormatDocumentAsync`, `DefinitionAsync`) y el pintado del canalón y
      `row_map` de `editor.rs`.
- [ ] **T002** Decidir Q-001 (títulos de code action tal cual) y
      anotarlo en `spec.md`.
- [ ] **T003** Comprobar en `Microsoft.CodeAnalysis` la ruta de
      `CodeActionContext`, `Renamer` y `FindCallers` disponibles en la
      versión referenciada.

## Fase 2 — Implementación (sidecar)

- [ ] **T004** `textDocument/codeAction` en `BridgeService.cs` (acciones
      del rango con sus `TextEdit` por archivo).
- [ ] **T005** `textDocument/cleanup` (formato + correcciones de
      sugerencia en un solo texto).
- [ ] **T006** `textDocument/prepareRename` y `textDocument/rename`
      (`Renamer.RenameSymbolAsync` con cambios multi-archivo).
- [ ] **T007** `textDocument/incomingCalls` y `textDocument/outgoingCalls`
      con snapshot fuera del gate.

## Fase 3 — Implementación (UI)

- [ ] **T008** Bombilla en el canalón + `Ctrl+.` con el menú de
      correcciones; aplicación de los `TextEdit` en un paso de deshacer por
      archivo abierto, `fs::write` + aviso para archivos cerrados.
- [ ] **T009** **Editar → Limpieza de código** (vía `textDocument/cleanup`
      y deshacer único; aviso «Sin cambios que aplicar»).
- [ ] **T010** **Cambiar nombre** con `F2`: campo en línea,
      `prepareRename`/`rename`, gestión de archivos sin guardar.
- [ ] **T011** **Extraer método** y **Variable temporal en línea** desde
      el menú de acciones rápidas (habilitados con selección/cursor).
- [ ] **T012** **Peek Definition** (`Alt+F12`): panel incrustado debajo
      de la línea con resaltado, scroll y cierre con `Esc`.
- [ ] **T013** **Jerarquía de llamadas** (`Ctrl+K, Ctrl+T`): panel con
      pestañas entrantes/salientes, grupos plegables y navegación.
- [ ] **T014** **Plegado de código**: `fold_ranges` con tree-sitter,
      botones +/− y líneas discontinuas en el canalón, línea `…`,
      exclusión del `row_map`, **Plegar/Desplegar todo**.

## Fase 4 — Pruebas y verificación

- [ ] **T015** Pruebas unitarias: `fold_ranges`, exclusión de plegado en
      `row_map`, `gutter_hit`, aplicación de `TextEdit` y deshacer único.
- [ ] **T016** Pruebas/smoke del sidecar: codeAction, cleanup, rename
      multi-archivo, incoming/outgoing sobre un proyecto de prueba.
- [ ] **T017** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T018** Smoke de UI: bombilla con error provocado, limpieza,
      rename en dos archivos, extraer método, inline, Peek, jerarquía y
      plegado.
- [ ] **T019** Actualizar `README.md` (secciones, atajos, limitaciones) y
      `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI / sidecar | Pendiente |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | Pendiente |
