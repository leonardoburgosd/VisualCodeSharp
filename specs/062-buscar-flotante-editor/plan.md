# Plan técnico 062 — Buscador flotante del editor estilo VS Code

- **Especificación:** `specs/062-buscar-flotante-editor/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

- **Lógica pura (`crates/core` y `crates/app/src/find.rs`)**:
  - `Document::find_all(query, options)` devuelve los rangos de todas las coincidencias válidas para la consulta, opciones y texto del documento (o de una línea).
  - `find::FindOptions { case_sensitive, whole_word, regex, preserve_case }` y `find::compile_query(...)` para validar la expresión regular y generar los rangos.
  - `find::replace_all_preserving_case(...)` para `AB` y `$1` del reemplazo.
  - Funciones puras para el siguiente/anterior con salto circular y el recuento «N de M».
- **Widget (`crates/app/src/find.rs` nuevo o sección de `app.rs`)**:
  - `FindWidget` guarda el estado: `open`, `replace_visible`, `query`, `replacement`, opciones, `scope`, `matches: Vec<Range<usize>>`, `current: usize`, `message`, `solution_results: Option<Vec<FileMatches>>`, `search_generation: u64`.
  - `show_find_widget(ctx, editor_rect, state, ...)` dibuja con `egui::Area` anclada a la esquina superior derecha del `editor_rect` (8 px de margen), con `Order::Foreground` y sin modal.
  - El editor recibe la lista de coincidencias y el índice actual para pintar resaltados (`FIND_MATCH_BG`, `FIND_CURRENT_BG`).
  - Devuelve acciones (`FindAction::{Close, Next, Previous, Replace, ReplaceAll, OpenResult}`) que `app.rs` resuelve.
- **Captura de teclado**: mientras el widget está abierto y el foco está en el editor, un filtro de eventos convierte caracteres imprimibles, `Backspace`, `Supr`, `Enter`, `Shift+Enter` y `Esc` en cambios del campo de búsqueda antes del editor. Se implementa con `ctx.input_mut(|i| ...)` en `update` antes de dibujar el editor, o con el foco de egui en el campo y `request_focus` según el estado.
- **Búsqueda en la solución**: función en un hilo de trabajo (`std::thread`) que recorre los archivos permitidos de `workspace.root` o de los proyectos de la solución, aplica `find_all` línea a línea y envía el resultado por un canal `mpsc` que se lee en `update`. Cada petición lleva una generación para descartar respuestas viejas.
- **Eliminación del modal**: se quita `Dialog::Find` y `show_find_dialog`; `UiAction::Find` y `UiAction::Replace` abren o enfocan el widget.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Widget con `egui::Area` anclada al `editor_rect` | `egui::Window` arrastrable o `egui::Modal` | Reproduce las imágenes 2 y 3 y no bloquea el editor |
| Estado del widget en un struct `FindWidget` en `crates/app/src/find.rs` | Campos sueltos en `App` como hoy | Agrupa estado, lógica de recuento y dibujo; más fácil de probar |
| Coincidencias calculadas en Rust sobre `Document` | Pedirlas a Roslyn | La búsqueda es de texto; Roslyn es para símbolos (061). Evita latencia y funciona sin sidecar |
| Expresión regular con la caja `regex` si ya está en `Cargo.lock` | Motor propio o sin `.*` | La imagen 3 muestra `.*`; si `regex` ya está en el árbol no es dependencia nueva. Si no lo está, se justifica en este plan antes de añadirla |
| Búsqueda en la solución en hilo de trabajo con canal y generación | En el hilo de UI por lotes | No bloquea la interfaz en soluciones grandes; el descarte por generación evita resultados viejos |
| Resultados de solución en un panel propio (`FindResultsState`) | Reutilizar el panel `Salida` | Necesita clic por resultado y acción «abrir en coincidencia»; `Salida` es texto plano |
| Reemplazo solo en el documento actual | Reemplazo multiarchivo | Mantiene el «un solo paso de deshacer» y evita riesgos de escritura masiva no pedidos |
| Resaltados con colores nuevos del tema (`FIND_MATCH_BG`, `FIND_CURRENT_BG`) | Reutilizar el resaltado de selección | Deben distinguirse la coincidencia actual y las demás, y no tapar la sintaxis |
| `F3` / `Shift+F3` reutilizan la última consulta y opciones | Reabrir el widget | Mantiene el atajo de la especificación 002 y añade anterior |

## 3. Cambios por componente

### `crates/core`

- `Document::find_all(&self, query: &str, case_sensitive: bool) -> Vec<(usize, usize)>` con índices de `char`, sin solapamientos.
- Pruebas unitarias de `find_all` (vacío, sin coincidencias, varias en la misma línea).

### `crates/app/src/find.rs` (nuevo)

- `FindOptions`, `FindWidget`, `FindScope { Document, Solution }`, `FileMatches`, `FindAction`, `FindResultsState`.
- `compile` y `find_matches(text, query, options)` para el texto completo o una línea (la variante por línea se usa en la solución).
- `next_index(current, total, forward)` con salto circular.
- `apply_preserve_case(matched: &str, replacement: &str)`.
- `expand_replacement(replacement, captures)` para `$1`, `$$`.
- `show_find_widget(ui/ctx, editor_rect, &mut FindWidget, ...) -> FindAction`.
- `show_find_results(...)` para la lista agrupada por archivo.
- Pruebas unitarias de todas las funciones puras.

### `crates/app/src/editor.rs`

- `EditorInput` (o argumento nuevo) recibe `match_ranges: &[(usize, usize)]` en índices de `char` y `current_match: Option<usize>`; el dibujo pinta el fondo de cada rango visible con `FIND_MATCH_BG` o `FIND_CURRENT_BG` antes del texto.
- El resaltado usa el mapeo de filas visuales `RowMap` de la especificación 061 para que las lentes de código no se descoloquen.

### `crates/app/src/app.rs`

- Quitar `Dialog::Find`, `show_find_dialog`, `find_message` como estado del modal y los campos equivalentes; pasarlos a `FindWidget`.
- `UiAction::Find` / `UiAction::Replace` llaman a `find_widget.open(focus_replace)`.
- `update`:
  1. Si hay un diálogo modal abierto, ocultar el widget.
  2. Capturar el teclado para el widget cuando el foco está en el editor.
  3. Recalcular coincidencias si cambió la consulta, las opciones, el ámbito o el documento activo.
  4. Dibujar el editor con los resaltados y el widget encima con `show_find_widget`.
  5. Resolver las acciones (`Next`, `Previous`, `Replace`, `ReplaceAll`, `OpenResult`, `Close`).
  6. Leer el canal de resultados de la solución y actualizar `FindResultsState`.
- `find_next` / `find_previous` usan `FindWidget` y muestran «N de M» en el widget y la línea/columna en la barra de estado.
- `replace_next` / `replace_all` reutilizan `Document::replace_range` y `Document::replace_all`, ampliados con `AB` y `$1`.
- Búsqueda en la solución: `spawn_solution_search(scope_root, files, query, options, generation)` y recogida en `update`.
- `F3` y `Shift+F3` en `shortcuts`: `UiAction::FindNext` y `UiAction::FindPrevious`.

### `crates/app/src/theme.rs`

- `FIND_MATCH_BG` (fondo tenue de coincidencia, por ejemplo amarillo/naranja con alfa bajo) y `FIND_CURRENT_BG` (más intenso, por ejemplo naranja o dorado) derivados de la paleta de la especificación 006.

### `crates/app/src/icons.rs`

- Iconos necesarios si no existen: `ChevronUp`/`ChevronDown` ya existen; añadir si hace falta un icono de reemplazo o reutilizar `Refresh`/`Edit`. No se añaden fuentes nuevas.

### Documentación

- `README.md`: descripción del buscador flotante, opciones y ámbito; tabla de atajos con `Shift+F3`.
- `specs/README.md`: fila de la especificación 062.
- `specs/062-buscar-flotante-editor/{spec.md,tasks.md}`: estado y verificación.

## 4. Contratos e interfaces

### Tipos Rust

```rust
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub preserve_case: bool,
}

pub enum FindScope { Document, Solution }

pub struct FindWidget {
    pub open: bool,
    pub replace_visible: bool,
    pub query: String,
    pub replacement: String,
    pub options: FindOptions,
    pub scope: FindScope,
    pub matches: Vec<(usize, usize)>,
    pub current: Option<usize>,
    pub current_global: usize,
    pub message: Option<String>,
    pub generation: u64,
    pub focus: FindFocus, // Search | Replace | Editor
}
```

### Acciones

`FindAction::{Close, Next, Previous, Replace, ReplaceAll, FocusReplace, OpenResult{path, line, col, end_col}}`

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| El widget captura el teclado y el editor deja de escribir cuando no debe | Estado `FindFocus` explícito y `Esc` que siempre devuelve el foco al editor; pruebas manuales de escritura con el widget abierto |
| `regex` no está en el árbol y añadirla rompe «sin dependencias nuevas» | Comprobar `Cargo.lock` antes de implementar; si no está, justificar en este plan o limitar `.*` a un subconjunto documentado |
| La búsqueda en la solución bloquea o devuelve resultados viejos | Hilo de trabajo, canal `mpsc` y descarte por `generation`; límites de 2000 archivos y 5000 coincidencias |
| Los resaltados se desalinean con las lentes de código (061) | Convertir rangos de `char` a línea y columna y usar `RowMap` |
| El widget tapa código en ventanas estrechas | Ancho máximo de 340 px y margen de 8 px; en ventanas estrechas ocupa el ancho disponible |
| Reemplazar todo con `AB` o `$1` deja el documento inconsistente | Cálculo sobre una instantánea y una sola llamada a `Document::replace_all`/`replace_range` para un único paso de deshacer; pruebas unitarias |
| Un archivo cambia entre la búsqueda en la solución y el clic | Comprobar la coincidencia al abrir el archivo y mostrar un mensaje si ya no existe |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias de `Document::find_all` en `crates/core`.
- Pruebas unitarias de `find.rs`: mayúsculas, palabra completa, expresión regular válida e inválida, recuento, salto circular, `AB` y `$1`.
- `cargo check --workspace --all-targets`, `cargo test --workspace`, `scripts\build.ps1 -Configuration Debug`.
- Smoke visual: abrir un archivo C#, `Ctrl+F`, escribir, ver resaltados y «N de M», navegar con `Enter`/`Shift+Enter`/`F3`, abrir `Ctrl+H`, reemplazar, cambiar a **Toda la solución** y abrir un resultado, cerrar con `Esc`.
- Artefactos de entrega (`installers/` y `updates/` con manifiestos) al pasar la especificación a `Verificada`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/062-buscar-flotante-editor/spec.md`
- `specs/062-buscar-flotante-editor/tasks.md`
