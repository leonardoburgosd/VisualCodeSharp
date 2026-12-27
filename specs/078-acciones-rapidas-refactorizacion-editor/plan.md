# Plan técnico 078 — Acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas y plegado

- **Especificación:** `specs/078-acciones-rapidas-refactorizacion-editor/spec.md`
- **Estado:** Implementada (pendiente de smoke de UI)

## 1. Resumen del enfoque

Se amplía el sidecar `RoslynBridge` con cuatro métodos nuevos
(`textDocument/codeAction`, `textDocument/cleanup`, `textDocument/prepareRename` /
`textDocument/rename`, `textDocument/incomingCalls` /
`textDocument/outgoingCalls`), todos sobre la `Solution` ya mantenida en
`BridgeService`. En Rust, `app.rs` añade los manejadores de UI (diálogo de
correcciones, rename, Peek, panel de jerarquía) y `editor.rs` el pintado del
canalón (bombilla, plegado y guías discontinuas), el hit-testing asociado y
la aplicación de ediciones en un paso de deshacer.

Las refactorizaciones «Extraer método» y «Variable temporal en línea» no son
métodos propios del protocolo: el sidecar las detecta en
`textDocument/codeAction` y las devuelve junto con las correcciones
(`CS1002`, `CS8019`) como ediciones por archivo, por lo que comparten el
camino de las acciones rápidas.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Un único `textDocument/codeAction` que devuelve acciones con `files: [{ path, edits }]` | Métodos separados por tipo de acción | Un solo flujo para la UI; la aplicación de ediciones es genérica y sirve también para rename |
| Correcciones `CS1002`/`CS8019` y refactorizaciones detectadas en el sidecar | Invocar `CodeAction.GetOperationsAsync` para todas las acciones de Roslyn | Evita ejecutar operaciones C# en Rust y mantiene acotado y predecible el conjunto de acciones ofrecidas |
| `textDocument/cleanup` = eliminar `using` sin usar (`CS8019`) + `Formatter.FormatAsync` | Code Cleanup completo de Roslyn con analizadores | No hay API de Code Cleanup sin UI; este camino cubre formato y limpieza de `using` en un solo texto |
| Rename vía `prepareRename` + `rename` con `Renamer.RenameSymbolAsync` y cambios multi-archivo | Rename solo en el documento activo | Requisito: renombrar en toda la solución |
| Archivos no abiertos modificados por rename/codeAction se escriben con `fs::write` y aviso en **Salida** | Dejarlos en memoria | El usuario no los tiene abiertos; avisar mantiene la transparencia |
| Conflictos con archivos abiertos sin guardar: no sobrescribir, omitir y avisar | Forzar la escritura | Evita pérdida de trabajo (constitución §4/§5) |
| Rename mediante diálogo con `prepareRename`/`rename` | Campo de edición en línea sobre el símbolo | Reutiliza el patrón de modales y muestra el motivo cuando el cursor no está sobre un símbolo |
| Peek Definition = panel modal con `LayoutJob` resaltado (tree-sitter) y scroll propio | Editor embebido bajo la línea | Un panel de solo lectura reutiliza el resaltador y no toca pestañas ni caret |
| Plegado con `compute_fold_ranges` (escáner de llaves que ignora cadenas y comentarios), recalculado por revisión del documento | Rangos de tree-sitter | Simple, puro y testeable; el parser tree-sitter se mantiene para el resaltado |
| Texto plegado: no pintar + línea `…` (buffer intacto) | Borrar/insertar en el buffer | No rompe offsets, deshacer ni sincronización con Roslyn (constitución §5) |
| Jerarquía de llamadas como pestaña **Jerarquía** del panel inferior con grupos plegables por archivo | Panel lateral anclado | Reutiliza la infraestructura de pestañas del panel inferior (spec 067) |
| Títulos de code action tal cual (Q-001) | Traducirlos | Mantenible; se muestran en el idioma que devuelve el sidecar |

## 3. Cambios por componente

### `src-dotnet/RoslynBridge/BridgeService.cs`

- `HandleRequestAsync` añade:
  - `textDocument/codeAction { path, line, character, endLine, endCharacter }`
    → `{ actions: [{ title, kind, files: [{ path, edits }] }], reason }`:
    `Add missing ';'` (`CS1002`), `Remove unnecessary using` (`CS8019`),
    `Inline temporary variable` (variable local usada una sola vez) y
    `Extract method…` (sentencias seleccionadas de un mismo bloque).
  - `textDocument/cleanup { path }` → `{ ok, changed, text, reason }` con
    eliminación de `using` sin usar y formato.
  - `textDocument/prepareRename { path, line, character }` y
    `textDocument/rename { path, line, character, newName }` →
    `{ ok, files, reason }` con `Renamer.RenameSymbolAsync`.
  - `textDocument/incomingCalls` / `textDocument/outgoingCalls` →
    `{ symbol, kind, calls: [{ symbol, path, relativePath, line, col,
    endLine, endCol, lineText }], reason }` con `SymbolFinder.FindCallersAsync`
    y recorrido de invocaciones/creaciones de la declaración.
- `prepareRename`, `rename` e `incoming/outgoingCalls` toman un snapshot
  fuera del `_gate` (patrón de `codeLens`/`references`).

### `crates/csharp`

- Tipos `serde` para `CodeAction`, `FileEdits`, `TextEdit`,
  `CodeActionsResult`, `PrepareRenameResult`, `RenameResult`,
  `CallHierarchyItem` y `CallHierarchyResult`.

### `crates/app/src/editor.rs`

- Bombilla (`Icon::Lightbulb`) en el canalón sobre líneas con diagnósticos,
  hit-testing por zonas: botón de plegado a la derecha, bombilla en su zona
  y punto de interrupción en el resto del canalón.
- `compute_fold_ranges`, `hidden_lines_for_folds`, `FoldRange`,
  `apply_text_edits_single_undo` (un paso de deshacer), ampliación de
  `RowMap::build_with_folds` para excluir líneas plegadas.
- Pintado de `−`/`▶`, marcador `…`, guías discontinuas verticales entre
  llaves coincidentes y clic en `…` para desplegar.
- Menú contextual del editor con **Mostrar jerarquía de llamadas**.
- Parque de pruebas unitarias existente: plegado, `row_map`, `gutter_hit`,
  aplicación de ediciones y deshacer.

### `crates/app/src/app.rs`

- `UiAction::CleanupDocument`, `CodeActions`, `RenameSymbol`,
  `PeekDefinition`, `CallHierarchy`, `FoldAll`, `UnfoldAll`.
- Atajos: `Ctrl+.`, `F2`, `Alt+F12`, `Ctrl+K, Ctrl+T`; menú **Editar** y
  **Ver** con las entradas correspondientes; botón de limpieza en la barra
  de herramientas.
- Diálogo de correcciones que aplica `files` con
  `apply_file_edits_batch` (deshacer único por archivo abierto, escritura en
  disco con aviso para cerrados, omisión de abiertos sin guardar).
- Diálogo de renombrar con `prepareRename`/`rename`.
- Peek: `PeekState { title, path, line, first_line, lines, highlight }` y
  panel modal con resaltado tree-sitter y botón **Ir a la definición**.
- Pestaña **Jerarquía** del panel inferior con **Llamadas entrantes** y
  **Llamadas salientes**, grupos plegables por archivo y salto al código;
  cierre con `Esc`; refresco 500 ms después de editar el documento activo.
- Al recalcular el plegado se descartan los rangos plegados que ya no
  existen.

### `crates/app/src/references.rs`

- Sin cambios: la jerarquía usa `CollapsingHeader` de egui para los grupos.

### Documentación y versión

- `README.md`: funcionalidades, atajos y limitaciones.
- `specs/README.md`: fila 078.
- `Cargo.toml`/`Cargo.lock`: versión de la verificación (pendiente de
  regenerar instaladores tras el commit).

## 4. Contratos e interfaces

### JSON-RPC (sidecar)

```jsonc
{ "method": "textDocument/codeAction", "params": { "path": "…", "line": 1, "character": 0, "endLine": 1, "endCharacter": 15 } }
// → { "actions": [ { "title": "Remove unnecessary using", "kind": "quickfix", "files": [ { "path": "…", "edits": [ { "startLine": 1, "startCol": 0, "endLine": 1, "endCol": 15, "newText": "" } ] } ] } ], "reason": null }

{ "method": "textDocument/cleanup", "params": { "path": "…" } }
// → { "ok": true, "changed": true, "text": "…", "reason": null }

{ "method": "textDocument/prepareRename", "params": { "path": "…", "line": 14, "character": 30 } }
// → { "ok": true, "startLine": 14, "startCol": 27, "endLine": 14, "endCol": 33, "placeholder": "Helper", "reason": null }
{ "method": "textDocument/rename", "params": { "path": "…", "line": 14, "character": 30, "newName": "Helper2" } }
// → { "ok": true, "files": [ { "path": "…", "edits": [ { "range": "…", "newText": "…" } ] } ], "reason": null }

{ "method": "textDocument/incomingCalls", "params": { "path": "…", "line": 14, "character": 30 } }
// → { "symbol": "Helper", "kind": "method", "calls": [ { "symbol": "Main", "path": "…", "relativePath": "Program.cs", "line": 11, "col": 12, "endLine": 11, "endCol": 18, "lineText": "Helper();" } ], "reason": null }
{ "method": "textDocument/outgoingCalls", "params": { "path": "…", "line": 7, "character": 27 } }
// → forma análoga con los llamados
```

### Tipos Rust

```rust
pub struct CodeAction { pub title: String, pub kind: String, pub files: Vec<FileEdits> }
pub struct FileEdits { pub path: String, pub edits: Vec<TextEdit> }
pub struct TextEdit { pub start_line: usize, pub start_col: usize, pub end_line: usize, pub end_col: usize, pub new_text: String }

// editor.rs
pub fn compute_fold_ranges(text: &str) -> Vec<FoldRange>;
pub fn hidden_lines_for_folds(folded: &BTreeSet<(usize, usize)>) -> BTreeSet<usize>;
pub fn apply_text_edits_single_undo(doc: &mut Document, edits: &[TextEdit]) -> bool;
pub fn gutter_hit(y: f32, text_y: f32, row_h: f32, row_map: &RowMap) -> Option<usize>;
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| `cleanup`/`codeAction` no cubren todas las correcciones de Roslyn | Se documentan las acciones soportadas (`CS1002`, `CS8019`, inline temporal y extraer método); el resto queda fuera de alcance |
| Rename toca archivos abiertos con cambios sin guardar | Se excluyen del `fs::write` y del cambio en memoria; se avisa y se omiten |
| Coste de `rename` en soluciones grandes | Snapshot fuera del gate + petición en segundo plano con estado «Renombrando…» |
| Plegado rompe offsets/caret | El buffer no se toca; `row_map` deja de pintar/mapear las líneas plegadas y se descartan rangos obsoletos |
| Peek en símbolo de metadatos | Mensaje existente en la barra de estado, sin panel |
| Jerarquía sin símbolo bajo el cursor | El motivo devuelto por el sidecar se muestra en el panel |

## 6. Estrategia de pruebas y verificación

- Smoke del sidecar (ejecutado el 2026-12-27 con un proyecto de prueba de dos
  archivos): `codeAction` devuelve `Remove unnecessary using`,
  `Add missing ';'`, `Inline temporary variable` y `Extract method…`;
  `cleanup` elimina `using System.Text;`; `prepareRename`/`rename` renombran
  `Helper` en `Program.cs` y `Other.cs`; `incomingCalls` devuelve `Main` y
  `Run`; `outgoingCalls` de `Main` devuelve `WriteLine` y `Helper`.
- Pruebas unitarias Rust: `compute_fold_ranges`, exclusión de plegado en
  `row_map`, `gutter_hit`, aplicación de `TextEdit` y deshacer único.
- `cargo check --workspace --all-targets`, `cargo test --workspace` y
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI manual: pendiente (bombilla, limpieza, rename, extraer
  método, inline, Peek, jerarquía y plegado).

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/078-acciones-rapidas-refactorizacion-editor/tasks.md`
