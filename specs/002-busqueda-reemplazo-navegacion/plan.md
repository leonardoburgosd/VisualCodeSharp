# Plan técnico 002 — Búsqueda y reemplazo, Ir a definición, formato y Git sin repositorio

- **Especificación:** `specs/002-busqueda-reemplazo-navegacion/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

- La lógica de búsqueda y reemplazo se mueve a `vcs-core` (`Document::find`,
  `Document::replace_all`, `Document::selection_matches`) para que sea pura y
  testeable; la UI solo la invoca.
- Se añaden dos métodos nuevos al contrato JSON-RPC del sidecar:
  `textDocument/definition` (SymbolFinder + SemanticModel) y
  `textDocument/formatting` (Formatter de Roslyn). `vcs-csharp` incorpora los DTO
  y helpers de deserialización.
- La app añade `UiAction::{Replace, GoToDefinition, FormatDocument}`,
  `Pending::{Definition, Format}`, el diálogo de búsqueda/reemplazo ampliado, la
  navegación a ubicaciones y el formateo con un solo paso de deshacer.
- El trabajo `GitStatus` con código 128 por carpeta sin repositorio se silencia en
  `handle_job_finished`, manteniendo el resto de errores.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `Document::find` / `replace_all` en `vcs-core` sobre `Vec<char>` | Hacer búsqueda en `app.rs` con `String` | Índices de `char` coherentes con el resto del editor; testeable sin UI; permite reemplazo total en un snapshot |
| `replace_all` reconstruye el texto y llama una vez a `replace_range` | Llamar `replace_range` por coincidencia | Un único paso de deshacer (FR-004) y sin desplazamientos acumulados |
| `textDocument/definition` con `SymbolFinder.FindSourceDefinitionAsync` | Resolver solo `symbol.Locations` | Cubre símbolos de metadatos con implementación en la solución y alias |
| `FindSymbolAtPositionAsync(SemanticModel, pos, Workspace, ct)` | Sobrecarga con `Document` | La sobrecarga `Document` está obsoleta en Roslyn 5.12; con `SemanticModel` se evitan avisos |
| `Formatter.FormatAsync(document, options: null, ct)` | Opciones explícitas | Usa las opciones del workspace Roslyn y compila sin avisos |
| Navegación abre reutilizando pestaña existente por `path_key` | Recargar desde disco | Preserva cambios sin guardar del archivo destino (caso límite) |
| Silenciar `GitStatus` fallido si código 128 / «not a git repository» | Ocultar siempre los fallos de `GitStatus` | Mantiene errores reales (git ausente, permisos) y elimina el ruido esperado |
| `Ctrl+K, Ctrl+D` con estado `chord_prefix: Option<Instant>` en `App` | Modalidad o menú únicamente | Atajo estándar de Visual Studio sin bloquear el editor; caduca a los 3 s |

## 3. Cambios por componente

### `crates/core`
- Añadir helpers privados de coincidencia con plegado de mayúsculas y
  `Document::find(&self, query, from, case_sensitive) -> Option<(usize, usize)>`.
- Añadir `Document::selection_matches(&self, query, case_sensitive) -> bool`.
- Añadir `Document::replace_all(&mut self, query, replacement, case_sensitive) -> usize`
  con mapeo de cursor y un único snapshot/undo.
- Pruebas unitarias nuevas en `#[cfg(test)] mod tests`.

### `src-dotnet/RoslynBridge`
- `BridgeService.cs`:
  - `using Microsoft.CodeAnalysis.FindSymbols;` y
    `using Microsoft.CodeAnalysis.Formatting;`.
  - Records `LocationDto`, `DefinitionDto`, `FormatDto`.
  - Métodos `textDocument/definition` y `textDocument/formatting` en el switch de
    `HandleRequestAsync`.
  - `DefinitionAsync` y `FormatAsync` con resolución de alias, constructor
    implícito, deduplicación de ubicaciones y captura de excepciones.
- `Program.cs` no requiere cambios (ya serializa camelCase y captura errores).

### `crates/csharp`
- Structs `DefinitionLocation`, `DefinitionResult`, `FormatResult`
  (`#[serde(rename_all = "camelCase")]`, campos con `#[serde(default)]`).
- Funciones `definition_result(&Value)` y `format_result(&Value)`.
- Pruebas unitarias de deserialización con JSON de ejemplo.

### `crates/app`
- `app.rs`:
  - Estado nuevo: `find_replace`, `find_case_sensitive`, `find_replace_focus`,
    `find_message`, `chord_prefix`.
  - `UiAction::Replace`, `UiAction::GoToDefinition`, `UiAction::FormatDocument`.
  - `Pending::Definition { path, line, character }`, `Pending::Format { path }`.
  - `handle_sidecar_event(&mut self, event, ctx)` recibe `ctx` para abrir/enfocar
    pestañas al resolver definiciones y formato.
  - `open_find_dialog(focus_replace)`, `replace_next`, `replace_all`,
    `go_to_definition`, `goto_location`, `format_document`, helper
    `after_document_edit`.
  - `find_next` usa `Document::find(..., find_case_sensitive)` y se elimina
    `find_in_text` de `app.rs`.
  - Diálogo `show_find_dialog` ampliado con campos, casilla, mensaje y botones.
  - Menú Editar: Reemplazar..., Ir a definición, Dar formato al documento.
  - Atajos: `Ctrl+H`, `F12`, `Ctrl+K` + `Ctrl+D`; chip en `Ayuda > Atajos`.
  - `handle_job_finished`: no registrar error rojo para `GitStatus` cuando el
    fallo es «carpeta sin repositorio»; helper `is_git_not_repo_failure`.
  - `process_action`: apertura de diálogo con foco adecuado y nuevas acciones.

## 4. Contratos e interfaces

### `textDocument/definition`

Petición:
```json
{ "path": "C:/src/App/Program.cs", "line": 8, "character": 12 }
```

Respuesta con código fuente:
```json
{
  "locations": [
    { "path": "C:/src/App/Helper.cs", "line": 2, "col": 18, "endLine": 2, "endCol": 24 }
  ],
  "symbol": "App.Helper.Greet(string)",
  "metadata": false,
  "reason": null
}
```

Respuesta con metadatos / sin símbolo:
```json
{ "locations": [], "symbol": "System.Console.WriteLine(string?)", "metadata": true, "reason": "metadata" }
{ "locations": [], "symbol": null, "metadata": false, "reason": "noSymbol" }
```

### `textDocument/formatting`

Petición:
```json
{ "path": "C:/src/App/Program.cs" }
```

Respuesta:
```json
{ "ok": true, "changed": true, "text": "using System;\n\nnamespace App;\n...", "reason": null }
```

### Estructuras Rust (`vcs-csharp`)

```rust
pub struct DefinitionLocation { pub path: String, pub line: usize, pub col: usize, pub end_line: usize, pub end_col: usize }
pub struct DefinitionResult { pub locations: Vec<DefinitionLocation>, pub symbol: Option<String>, pub metadata: bool, pub reason: Option<String> }
pub struct FormatResult { pub ok: bool, pub changed: bool, pub text: Option<String>, pub reason: Option<String> }
```

### Métodos `vcs-core`

```rust
pub fn find(&self, query: &str, from: usize, case_sensitive: bool) -> Option<(usize, usize)>
pub fn selection_matches(&self, query: &str, case_sensitive: bool) -> bool
pub fn replace_all(&mut self, query: &str, replacement: &str, case_sensitive: bool) -> usize
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| La API de Roslyn 5.12 marca como obsoleta `FindSymbolAtPositionAsync(Document, ...)` | Usar la sobrecarga con `SemanticModel` + `Workspace`; verificar que `dotnet build` no emita CS0618 |
| El constructor implícito (`new Foo()`) no tiene ubicación en origen | Fallback a `ContainingType` con `FindSourceDefinitionAsync` y filtro `IsInSource` |
| Desajuste de columnas UTF-16 en archivos con acentos/emoji | El sidecar devuelve UTF-16 y la app convierte con `roslyn_pos_to_char` |
| Reemplazo total en documento grande | Construcción lineal con `Vec<char>` y una única operación sobre el rope |
| `Ctrl+K` interfiere con atajos del editor | El editor no usa `Ctrl+K` solo (sí `Ctrl+Shift+K`); el prefijo caduca a los 3 s y solo se activa sin modificadores extra |
| F12 a archivo con cambios sin guardar | Reutilizar la pestaña abierta por `path_key` en lugar de leer disco |
| El diálogo modal no debe perder el foco del editor al cerrar | Todas las rutas de cierre llaman a `request_focus("vcs_code_editor")` |
| Clasificación del error de Git demasiado amplia | Solo se silencia `GitStatus` con código 128 y texto «not a git repository»/vacío; otros fallos siguen registrándose |

## 6. Estrategia de pruebas y verificación

- **Unitarias (`vcs-core`)**: `find` (mayúsculas, salto circular, Unicode, vacío),
  `replace_all` (sensible/insensible, no solapado, un solo undo/redo, cursor,
  conservación de CRLF, 0 coincidencias), `selection_matches`.
- **Unitarias (`vcs-csharp`)**: deserialización de `DefinitionResult` (ubicación,
  metadatos, sin símbolo) y `FormatResult` (ok, error).
- **Sidecar**: compilar RoslynBridge y ejecutar un script JSON-RPC contra un
  proyecto temporal con `Program.cs` y `Helper.cs` que compruebe los cuatro casos
  de `textDocument/definition` y `textDocument/formatting`.
- **UI smoke** (ventana real + capturas):
  1. Abrir proyecto temporal con `Program.cs` y `Helper.cs`; F12 sobre llamada y
     captura del archivo destino.
  2. `Ctrl+H` para ver el diálogo; reemplazar todo y comprobar texto/undo.
  3. `Ctrl+K, Ctrl+D` sobre archivo desformateado y comprobar texto formateado.
  4. Abrir carpeta sin Git y comprobar en Salida que no hay línea roja de Git.
- **Calidad**: `cargo check --workspace --all-targets` (0 avisos),
  `cargo test --workspace`, `scripts\build.ps1 -Configuration Debug`.

## 7. Documentación a actualizar

- `README.md`: nuevas funciones, atajos y limitaciones.
- `specs/README.md`: estado de la iteración 002.
- `specs/002-busqueda-reemplazo-navegacion/tasks.md`: casillas y verificación.
