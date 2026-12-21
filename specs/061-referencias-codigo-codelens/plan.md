# Plan técnico 061 — Referencias del código con CodeLens y panel de referencias

- **Especificación:** `specs/061-referencias-codigo-codelens/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

- **Sidecar (`BridgeService.cs`)**: dos métodos nuevos:
  - `textDocument/codeLens`: recorre la sintaxis del documento con `SemanticModel`, obtiene el símbolo declarado (`GetDeclaredSymbol`) y cuenta las referencias con `SymbolFinder.FindReferencesAsync`.
  - `textDocument/references`: resuelve el símbolo en la posición (`GetSymbolInfo` / `GetDeclaredSymbol`) y devuelve las referencias agrupadas por archivo con `lineText`.
  - Ambos toman la `Solution` actual y calculan fuera del semáforo `_gate` (ver decisión técnica) para no bloquear `completion` ni `definition`.
- **Protocolo Rust (`crates/csharp`)**: structs `CodeLens`, `CodeLensResult`, `ReferenceItem`, `ReferenceGroup`, `ReferencesResult` y funciones `code_lens_result(&Value)` / `references_result(&Value)`, con pruebas unitarias.
- **Editor (`crates/app/src/editor.rs`)**: el editor pasa de «una fila por línea» a «filas visuales»: cada línea con lente ocupa dos filas (lente + código). Se centraliza el mapeo en una estructura `RowMap` para que clic, caret, selección, diagnósticos y desplazamiento usen la misma conversión. Las lentes se dibujan como texto clicable y se devuelven en `EditorOutput` (`lens_clicked`, `lens_hovered`).
- **Panel (`crates/app/src/references.rs` nuevo, si el código de `app.rs` crece demasiado)**: guarda el estado del panel (`ReferencesState`), lo dibuja con `egui::Area` anclada a la línea de la declaración y emite acciones (ir a referencia, abrir archivo, cerrar). Las acciones se resuelven en `app.rs` reutilizando `goto_location`.
- **App (`crates/app/src/app.rs`)**: estados `Pending::CodeLens { path, version }` y `Pending::References { path, line, character, declaration_line }`, campos `lenses: HashMap<PathBuf, Vec<CodeLens>>`, temporizador de 500 ms tras `didChange`, y `UiAction::FindReferences` (`Shift+F12`).

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Dos métodos: `codeLens` (recuento) y `references` (detalle) | Un solo método que devuelva todo | Las lentes se piden en cada edición y deben ser ligeras; el detalle solo se pide al hacer clic |
| Calcular fuera del semáforo `_gate` con una instantánea de `Solution` | Mantener el semáforo como en `definition` | `FindReferencesAsync` recorre la solución y puede tardar; no debe bloquear el autocompletado |
| Filas visuales con `RowMap` en el editor | Margen superior por línea o dibujar las lentes fuera del ScrollArea | Un solo mapeo mantiene coherentes el clic, el caret, la selección y el scroll. Las lentes deben desplazarse con el texto |
| Panel con `egui::Area` anclada dentro del editor | Panel inferior en el panel de herramientas o `egui::Window` | Reproduce la imagen 2 («Ver definición» de Visual Studio) y no cambia el diseño de paneles |
| `lineText` y resaltados vienen del sidecar | Leer el archivo en Rust | El sidecar ya tiene el texto sincronizado y las columnas UTF-16 exactas; evita lecturas de disco y desfases por ediciones sin guardar |
| Ruta relativa calculada en Rust a partir de `path` y la raíz del workspace | `relativePath` calculado en el sidecar | La app ya conoce la raíz (`workspace.root`) y así la respuesta no depende de la plataforma del sidecar |
| Lentes solo para declaraciones con nombre de la solución | Incluir también variables locales y parámetros | Cumple la petición (clases y miembros como en la imagen 1) y evita ruido |
| `references` por identificador y no por línea | Una entrada por línea | La imagen 2 muestra dos filas para dos apariciones en la misma línea |

## 3. Cambios por componente

### `src-dotnet/RoslynBridge/BridgeService.cs`

- Records nuevos:
  - `CodeLensDto(string Symbol, string Kind, int References, int Line, int Col, int EndLine, int EndCol, int DeclarationLine)`
  - `CodeLensResultDto(CodeLensDto[] Lenses, string? Reason)`
  - `ReferenceItemDto(int Line, int Col, int EndLine, int EndCol, string LineText)`
  - `ReferenceGroupDto(string Path, ReferenceItemDto[] References)`
  - `ReferencesResultDto(string? Symbol, string? Kind, int Total, LocationDto? Declaration, ReferenceGroupDto[] Groups, string? Reason)`
- Switch de `HandleRequestAsync`: casos `"textDocument/codeLens"` y `"textDocument/references"`.
- `CodeLensAsync(path, version)`:
  - toma `var solution = _solution` dentro del semáforo y calcula fuera;
  - obtiene el `Document` por ruta, comprueba `SupportedSyntaxTree` y `SemanticModel`;
  - recorre los `MemberDeclarationSyntax` y nodos de tipo; para cada uno obtiene `GetDeclaredSymbol` y su identificador;
  - descarta símbolos sin ubicación fuente, implícitos o con `IsImplicitlyDeclared`;
  - para cada símbolo llama a `SymbolFinder.FindReferencesAsync(symbol, solution)` y suma las ubicaciones de `ReferencedSymbol.Locations` que estén en documentos fuente y no sean la declaración;
  - aplica el límite de 200 lentes.
- `ReferencesAsync(path, line, character)`:
  - busca el símbolo en la posición: primero `GetDeclaredSymbol` sobre el token/nodo, si no `GetSymbolInfo`. Si es un constructor, usa el tipo;
  - si el símbolo está en metadatos o no tiene ubicación fuente, devuelve `reason = "metadata"`;
  - llama a `SymbolFinder.FindReferencesAsync` y agrupa por `Document.FilePath`, ordenando el documento activo primero y luego por ruta; dentro de cada grupo ordena por línea y columna;
  - obtiene `LineText` con `SourceText.Lines[line].ToString()`;
  - limita a 500 referencias y agrega `Truncated` (campo nuevo de la respuesta) si recorta;
  - omite grupos cuyo archivo ya no existe y lo registra con `Log`.
- Comprobación de símbolos: clase, estructura, registro, interfaz, enumeración, delegado, método, constructor, propiedad, campo, evento y miembro de enumeración.

### `crates/csharp/src/lib.rs`

- Structs y funciones:
  ```rust
  pub struct CodeLens { symbol, kind, references, line, col, end_line, end_col, declaration_line }
  pub struct CodeLensResult { lenses: Vec<CodeLens>, reason: Option<String> }
  pub struct ReferenceItem { line, col, end_line, end_col, line_text }
  pub struct ReferenceGroup { path, references: Vec<ReferenceItem> }
  pub struct ReferencesResult { symbol, kind, total, declaration: Option<DefinitionLocation>, groups, truncated, reason }
  pub fn code_lens_result(&Value) -> CodeLensResult
  pub fn references_result(&Value) -> ReferencesResult
  ```
  Todos con `#[serde(rename_all = "camelCase")]` y `#[serde(default)]`.
- Pruebas unitarias de lectura de JSON, incluidas respuestas vacías con `reason`.

### `crates/app/src/editor.rs`

- `RowMap`:
  - `fn build(total_lines, lens_lines: &BTreeMap<usize, usize>) -> RowMap` (línea de documento → fila visual y fila visual → línea, marca de fila de lente);
  - `row_height(line)`, `total_height()`, `line_at_row()`, `row_of_line()`, `line_y()`.
- `show(...)` recibe `lenses: &[CodeLens]` (o un tipo ligero `EditorLens { declaration_line, references }`) y devuelve en `EditorOutput`:
  - `lens_clicked: Option<usize>` (línea de declaración);
  - `lens_hovered: bool`.
- El dibujo actual de texto, selección, caret y diagnósticos cambia de `line * row_h` a `row_map.y_of_line(line)`. Las lentes se dibujan al principio de cada fila de lente con `Painter::text` y se registran como `interact` propio para detectar clic y hover; el área de texto no captura el clic de la lente.
- `hit_test` convierte la posición Y a fila visual y luego a línea; los clics en filas de lente no mueven el cursor.
- Se actualizan las pruebas existentes de geometría y se añaden pruebas de `RowMap` y del texto de la lente.

### `crates/app/src/references.rs` (nuevo, si se confirma) y `app.rs`

- `ReferencesState { declaration_path, declaration_line, declaration_text, symbol, total, groups, collapsed: HashSet<String>, truncated, anchor_row, anchor_x }`.
- `show_references_panel(...)` dibuja:
  - cabecera «N referencias» + línea de declaración con resaltado;
  - grupos con flecha, ruta relativa y recuento;
  - filas `línea: texto` con la aparición resaltada (se convierten las columnas UTF-16 a `char` con `vcs_core` o el helper de `Document`);
  - «Contraer todo» / «Expandir todo» y botón de abrir archivo por grupo.
- `app.rs`:
  - `App`: `lenses: HashMap<PathBuf, Vec<CodeLens>>`, `lens_pending: HashMap<PathBuf, u64>`, `lens_refresh: Option<Instant>`, `references: Option<ReferencesState>`.
  - `request_code_lens(&mut self)`: solo si hay documento C# activo, sincronizado y sidecar listo; envía `textDocument/code_lens` con la versión del documento y guarda `Pending::CodeLens`.
  - Temporizador: en `after_document_edit`, `request_completion` y tras `didOpen` programar `lens_refresh = Some(Instant::now() + 500 ms)`. En `update`, si vence y no hay cambios pendientes, llamar a `request_code_lens`.
  - `request_references(&mut self, path, line, character, declaration_line)`: envía `textDocument/references` y guarda `Pending::References`.
  - `finish_pending`:
    - `Pending::CodeLens`: descarta si la versión/ruta no coincide; guarda o borra las lentes del documento.
    - `Pending::References`: si el documento y la línea siguen siendo los activos y el panel no se cerró, abre `ReferencesState`; si no, descarta.
  - Clic en lente: `EditorOutput.lens_clicked` → `request_references` con la ubicación de la lente.
  - `UiAction::FindReferences` + `Shift+F12`: envía `request_references` con la posición del cursor.
  - Cierre del panel en clic, cambio de pestaña, edición, cambio de cursor y `Esc`.
  - `open_reference(path, location)`: reutiliza `goto_location`.
  - Menú **Editar → Buscar todas las referencias** (`Shift+F12`).
- `theme.rs`: añadir `TEXT_LINK` (azul de enlace) y el color de resaltado de referencias (`REFERENCE_MATCH_BG`, azul selección) si no existen.

### Documentación

- `README.md`: funciones nuevas en la sección de edición, `Shift+F12` en la tabla de atajos, métodos nuevos en la lista del protocolo.
- `specs/README.md`: fila de la especificación 061.
- `specs/061-referencias-codigo-codelens/{spec.md,tasks.md}`: estado y verificación.

## 4. Contratos e interfaces

### `textDocument/codeLens`

Petición: `{ "path": "<absoluta>", "version": 7 }`  
Respuesta: `{ "lenses": [CodeLens...], "reason": null }`

### `textDocument/references`

Petición: `{ "path": "<absoluta>", "line": 12, "character": 18 }`  
Respuesta: `{ "symbol", "kind", "total", "declaration", "groups": [{ "path", "references": [{ "line", "col", "endLine", "endCol", "lineText" }] }], "truncated", "reason" }`

### `EditorOutput`

- `lens_clicked: Option<usize>` (línea de declaración de la lente pulsada).
- `lens_hovered: bool` (para cambiar el cursor a mano).

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| `FindReferencesAsync` tarda en soluciones grandes y bloquea el sidecar | Tomar la instantánea de `Solution` y calcular fuera de `_gate`; límites de 200 lentes y 500 referencias |
| Las filas de lente descolocan clic, caret o diagnósticos | Centralizar todo el mapeo en `RowMap` y cubrirlo con pruebas unitarias |
| Las lentes se recalculan en cada pulsación | Pausa de 500 ms tras la última edición y descarte por versión del documento |
| Referencias en la misma línea se muestran mal | El sidecar devuelve una entrada por aparición con columna propia; el panel resalta solo esa columna |
| El panel tapa código útil | Anclado bajo la declaración, ancho y alto máximos con desplazamiento, se cierra con `Esc` o clic fuera |
| Constructor frente a tipo (`new EmailRequest()` marca tipo y constructor) | En `ReferencesAsync`, si el símbolo es constructor se resuelve el tipo para agrupar todas las apariciones |
| Caracteres UTF-16 en `lineText` | El panel usa los índices UTF-16 del sidecar solo después de convertir la línea a `char` con `Document`/`vcs-core` |
| Archivos generados o muy grandes en los resultados | Se incluyen solo documentos fuente de la solución; los grupos de archivos inexistentes se omiten |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias de `code_lens_result` y `references_result` en `crates/csharp`.
- Pruebas unitarias de `RowMap`, texto de la lente y clic en `crates/app/src/editor.rs`.
- Prueba de integración manual o script con el sidecar sobre `samples/HelloWorld` (añadir en la prueba una clase usada dos veces como `EmailRequest` en un archivo temporal): se comprueban el recuento de la lente y las ubicaciones del grupo.
- `cargo check --workspace --all-targets`, `cargo test --workspace`, `scripts\build.ps1 -Configuration Debug`.
- Smoke visual: abrir un archivo C# con una clase usada varias veces, ver la lente, hacer clic, plegar, ir a una referencia y cerrar con `Esc`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/061-referencias-codigo-codelens/spec.md`
- `specs/061-referencias-codigo-codelens/tasks.md`
