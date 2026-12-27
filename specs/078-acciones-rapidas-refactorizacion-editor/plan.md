# Plan técnico 078 — Acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas y plegado

- **Especificación:** `specs/078-acciones-rapidas-refactorizacion-editor/spec.md`
- **Estado:** Implementada

## 1. Resumen del enfoque

Se amplía el sidecar `RoslynBridge` con cuatro métodos nuevos
(`textDocument/codeAction`, `textDocument/cleanup`, `textDocument/rename` +
`textDocument/prepareRename`, `textDocument/incomingCalls` /
`textDocument/outgoingCalls`), todos sobre la `Solution` ya mantenida en
`BridgeService`. En Rust, `app.rs` añade los manejadores de UI (bombilla,
menú de correcciones, rename en línea, Peek, panel de jerarquía) y
`editor.rs` el pintado del canalón (bombilla), el resaltado del Peek y el
plegado basado en tree-sitter.

Las refactorizaciones «Extraer método» y «Variable temporal en línea» no
son métodos propios: llegan como `codeAction` de refactorización en el
mismo `textDocument/codeAction`, por lo que comparten el camino de las
acciones rápidas.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Un único `textDocument/codeAction` con `context.diagnostics` del rango | Métodos separados por tipo | Es el flujo LSP estándar; Roslyn (a través de un adaptador ligero en el sidecar) devuelve diagnostic-based y refactor actions juntos |
| `textDocument/cleanup` propio en el sidecar | Componer formato + code actions en Rust | El «code cleanup» de Roslyn (FixAll de severidad sugerencia + formato) es una operación interna de Roslyn; exponerla como un método evita N idas y vueltas |
| Rename vía `prepareRename` + `rename` en el sidecar | Rename solo en el documento activo | Requisito: renombrar en toda la solución |
| Archivos no abiertos modificados por rename/cleanup se escriben con `fs::write` y aviso | Dejarlos en memoria | El usuario no los tiene abiertos; avisar en **Salida** mantiene la transparencia |
| Conflictos con archivos abiertos sin guardar: no sobrescribir, abrir con aviso | Forzar la escritura | Evita pérdida de trabajo (constitución §4/§5) |
| Peek Definition = panel `egui` con `TextEdit` de solo lectura + resaltado propio | Reutilizar el editor completo | Un editor embebido con estado propio es mucho más simple y acotado; el resaltado tree-sitter ya es una función pura reutilizable |
| Plegado por rangos de tree-sitter (`block`/`declaration`), recalculado en cada parse | Mantener estado incremental entre ediciones | Los parses ya son por línea visible; recalcular es simple y correcto |
| Texto plegado: no pintar + línea `…` (buffer intacto) | Borrar/insertar en el buffer | Requisito de no romper offsets, deshacer ni sincronización con Roslyn (constitución §5) |
| Jerarquía de llamadas como panel lateral con pestañas (patrón de referencias) | Ventana nueva | Consistencia con el panel de referencias de la spec 061 |
| Títulos de code action tal cual (Q-001) | Traducirlos | Mantenible; Roslyn ya localiza parcialmente |

## 3. Cambios por componente

### `src-dotnet/RoslynBridge/BridgeService.cs`

- `HandleRequestAsync` añade:
  - `textDocument/codeAction { path, range, diagnostics }` → lista de
    `{ title, edit?, kind, command? }` resolviendo
    `CodeActionContext` con `GetCodeActionsAsync` + `GetOperationsAsync`
    para las acciones elegibles; devuelve los `TextEdit`s agrupados por
    archivo (evita aplicar operaciones C# en Rust).
  - `textDocument/cleanup { path }` → `{ text }` con formato + FixAll de
    sugerencias (o el camino equivalente de `CodeCleanUp` sin UI).
  - `textDocument/prepareRename { path, line, character }` y
    `textDocument/rename { path, line, character, newName }` →
    `{ changes: { archivo: [TextEdit…] } }` con `Renamer.RenameSymbolAsync`.
  - `textDocument/incomingCalls` / `textDocument/outgoingCalls` →
    `FindCallers`/`FindImplementations` con `{ target, references: [{ file,
    line, col, span }] }`.
- Reutiliza el patrón de snapshot fuera del `_gate` de `codeLens`/
  `references` para las búsquedas largas (rename, call hierarchy).

### `crates/csharp`

- Métodos del cliente `request("textDocument/codeAction", …)`, etc. (son
  genéricos ya: se añaden helpers tipados y sus tipos `serde`).

### `crates/app/src/editor.rs`

- `CodeAction`/`Diagnostic` ya pintados: añadir detección de líneas con
  diagnóstico → pintar bombilla en el canalón (icono `Lightbulb` que ya
  existe en `icons.rs`).
- Hit-testing del canalón ampliado: bombilla (clic → abre menú en
  `app.rs`), puntos de interrupción (spec 077, coexisten) y botones
  +/− de plegado.
- Estado de plegado por documento: `folded: HashSet<(inicio, fin)>`,
  rangos del parse actual, pintado de líneas `…` y líneas discontinuas;
  exclusión de líneas plegadas del mapeo caret↔línea (`row_map`).
- Resaltado del panel Peek (el pintado del Peek vive en `app.rs`, pero
  reutiliza `highlight::` para colorear).

### `crates/app/src/app.rs`

- `UiAction::CodeActions` (`Ctrl+.`), `UiAction::Cleanup`,
  `UiAction::RenameSymbol` (`F2`), `UiAction::PeekDefinition`
  (`Alt+F12`), `UiAction::CallHierarchy` (`Ctrl+K, Ctrl+T`), `FoldAll`,
  `UnfoldAll`.
- Menú **Editar**: **Limpieza de código**, **Cambiar nombre**,
  **Extraer método** (habilitado con selección), **Ver definición**,
  **Jerarquía de llamadas**.
- Popup de correcciones: anclado a la bombilla, lista de títulos, aplica
  los `TextEdit` devueltos (escritura multi-archivo + un paso de deshacer
  por archivo abierto; archivos cerrados con `fs::write` + aviso).
- Rename en línea: campo de texto flotante sobre el símbolo (patrón del
  buscador), `prepareRename` al abrir, `rename` al confirmar.
- Peek: struct `PeekState { anchor_line, path, range, scroll }` + panel
  dibujado debajo de la línea; `Esc` cierra.
- Panel **Jerarquía de llamadas** en el panel lateral (pestañas junto a
  Explorador/Chat), con el patrón de grupos del panel de referencias.
- Refresco diferido 500 ms del CodeLens/jerarquía tras editar (ya
  existente para CodeLens).

### `crates/app/src/references.rs`
- Se extrae a función común el pintado de grupos plegables para
  reutilizarlo en la jerarquía de llamadas (o se duplica mínimamente).

### Documentación y versión
- `README.md`: secciones nuevas + tabla de atajos + limitaciones.
- `specs/README.md`: fila 078.
- `Cargo.toml`/`Cargo.lock`: subir versión al verificar.

## 4. Contratos e interfaces

### JSON-RPC (sidecar)

```jsonc
// request
{ "method": "textDocument/codeAction", "params": { "path": "…", "range": { "start": {"line":0,"character":0}, "end": {…} }, "diagnostics": [ … ] } }
// response
[ { "title": "Rename 'name' to 'username'", "changes": { "C:\\…\\A.cs": [ { "range": {…}, "newText": "username" } ] } } ]

{ "method": "textDocument/cleanup", "params": { "path": "…" } } → { "text": "…" }

{ "method": "textDocument/prepareRename", "params": { "path", "line", "character" } }
  → { "range": {…}, "placeholder": "name" } | { "error": "…" }
{ "method": "textDocument/rename", "params": { "path", "line", "character", "newName": "…" } }
  → { "changes": { "<archivo>": [ { "range", "newText" } ] } }

{ "method": "textDocument/incomingCalls", "params": { "path", "line", "character" } }
  → { "target": { "file", "line", "character" }, "calls": [ { "file", "line", "character", "text" } ] }
{ "method": "textDocument/outgoingCalls", "params": { … } } → forma análoga
```

### Tipos Rust

```rust
pub struct CodeAction { pub title: String, pub changes: HashMap<String, Vec<TextEdit>> }
pub struct TextEdit { pub range: LspRange, pub new_text: String }

// editor.rs
pub fn fold_ranges(tree: &Tree, source: &str) -> Vec<FoldRange>;   // puro, testeable
pub fn gutter_hit(...) -> GutterHit;  // None | Breakpoint | Lightbulb | FoldToggle(range)
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Roslyn no expone `CodeCleanUp` sin UI | Implementar en el sidecar: formato + `FixAllProvider` de las diagnostic-based de severidad sugerencia; si algo no está disponible, degradar a formato + acciones individuales |
| Rename toca archivos abiertos con cambios sin guardar | Excluir esos archivos del `fs::write`, abrirlos con aviso y no aplicar sobre ellos |
| Coste de `rename` en soluciones grandes | Snapshot fuera del gate (patrón `codeLens`) + petición en segundo plano con estado «Renombrando…» |
| Plegado rompe offsets/caret | El buffer no se toca; el `row_map` deja de pintar/mapear las líneas plegadas |
| Code actions en archivos con errores de compilación | Roslyn sigue devolviendo actions parciales; se muestran las disponibles |
| `Ctrl+.` colisiona con autocompletado | `Ctrl+Space` sigue siendo IntelliSense; `Ctrl+.` es solo el menú de correcciones |

## 6. Estrategia de pruebas y verificación

- Sidecar (pruebas C# si existe proyecto de tests; si no, smoke con el
  sidecar enlazado): codeAction de un error conocido, cleanup con cambio
  medible, rename entre dos archivos, incoming/outgoing de un método con
  llamadas conocidas.
- Rust unitarias: `fold_ranges` sobre snippets C# (método, if anidado,
  clase), exclusión de líneas plegadas del `row_map`, `gutter_hit`,
  aplicar `Vec<TextEdit>` sobre un `Document` y deshacer en un paso.
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: provocar un error (falta `;`) → bombilla → corregir;
  limpieza de código; rename de un símbolo con dos usos en dos archivos;
  extraer método; `Alt+F12`; `Ctrl+K, Ctrl+T`; plegar/desplegar.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/078-acciones-rapidas-refactorizacion-editor/tasks.md`
