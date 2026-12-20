# Plan técnico 057 — Apertura de archivos con pestaña de vista previa y pestaña fijada

- **Especificación:** `specs/057-pestana-vista-previa-archivos/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

- El estado de pestañas sigue usando `docs: Vec<Document>` en `App`, con el
  invariante de que las pestañas **fijadas** ocupan el principio del vector y
  la **vista previa** (si existe) es siempre el último elemento. El campo nuevo
  `preview: Option<PathBuf>` identifica el documento que está en vista previa.
- El Explorador distingue clic simple y doble clic en filas de archivo:
  - clic simple → `ExplorerOutput::preview_file` → `App::open_preview`;
  - doble clic, tecla Enter/Espacio y menú contextual **Abrir** →
    `ExplorerOutput::open_file` → `App::open_file_pinned_left`.
- La apertura con un clic crea o reemplaza la vista previa al final de la
  barra; si la vista previa actual está sucia, se fija automáticamente a la
  izquierda antes de abrir la nueva. Los errores de apertura no alteran la vista
  previa ni la pestaña activa.
- La barra de pestañas renderiza las fijadas a la izquierda y la vista previa a
  la derecha. La vista previa muestra un botón de pin (fijar) y el botón de
  cerrar; la pestaña fijada activa usa tipografía semibold y un borde/resaltado
  morado (`theme::ACCENT`). Las pestañas fijadas inactivas mantienen su estilo.
- La lógica pura de índices (eliminar pestaña, mover vista previa al inicio,
  calcular la posición de inserción de una fijada) se extrae a
  `crates/app/src/tabs.rs` con pruebas unitarias.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `docs` ordenado como fijadas + vista previa al final, `preview: Option<PathBuf>` | Añadir un flag `is_preview` a cada `Document` en `vcs-core` | No cambia el modelo de documentos ni el sidecar; el estado de presentación queda en la UI y es fácil de mantener |
| Identificar la vista previa por ruta normalizada (`path_key`) | Guardar el índice numérico | Los índices cambian al cerrar/reordenar; la ruta clave es estable y reutiliza `solution::path_key` |
| Insertar una pestaña fijada nueva desde el Explorador en el extremo izquierdo (`insert(0, …)`) | Insertar al final del grupo fijado | Responde a la pregunta abierta de la spec: el doble clic y el pin dejan la pestaña visiblemente a la izquierda, antes del resto de fijadas y de la vista previa |
| Otras aperturas (`open_file` desde diálogos, errores, Chat, etc.) insertan la fijada al final del grupo fijado (antes de la vista previa) | Insertar siempre al inicio | Conserva el orden de apertura existente y cumple que las fijadas queden a la izquierda de la vista previa |
| Doble clic sobre una pestaña ya fijada solo la activa | Reordenarla | Comportamiento idempotente esperado y sin duplicados |
| Vista previa sucia se fija automáticamente al inicio al abrir otra vista previa | Cerrarla con confirmación o impedir abrir la nueva | Evita pérdida de cambios y mantiene una única vista previa |
| El clic simple no roba el foco al editor | Enfocar el editor al abrir | FR-001 exige conservar el foco del árbol del Explorador; el doble clic y las aperturas explícitas mantienen el foco del editor como hasta ahora |
| Botón de pin solo en la pestaña de vista previa | Icono decorativo sin acción | FR-006 pide que el icono de fijar funcione igual que el doble clic |
| `tabs.rs` con funciones puras y pruebas unitarias | Probar directamente `App` con contexto egui | La lógica de índices es testeable sin UI y evita regresiones al reordenar/cerrar |

## 3. Cambios por componente

### `crates/core`
- Sin cambios. Se reutilizan `Document::open`, `Document::from_text`, `dirty`,
  `save`, etc.

### `src-dotnet/RoslynBridge` y `crates/csharp`
- Sin cambios. `send_document` y el ciclo de vida de documentos abiertos se
  mantienen; al reemplazar una vista previa limpia se elimina su clave de
  `synced` y se hace `didChange`/`didOpen` normal para la nueva.

### `crates/app`
- **`explorer.rs`**
  - Nuevo campo `ExplorerOutput::preview_file: Option<PathBuf>`.
  - En la fila de archivo:
    - `double_clicked()` → seleccionar, enfocar árbol y
      `activate_node(..., false)`/`output.open_file = Some(path)` (fijada).
    - `clicked()` (cuando no es doble clic) → seleccionar, enfocar árbol y
      `output.preview_file = Some(path)` si es `NodeKind::File`.
  - Mantener Enter/Espacio y menú contextual **Abrir** como apertura fijada.
- **`tabs.rs`** (nuevo módulo en `main.rs`)
  - `active_after_remove(active, removed, new_len)`.
  - `active_after_move_to_front(active, moved)`.
  - `pinned_insert_index(len, preview_index, to_front)`.
  - Pruebas unitarias de todos los casos de índices.
- **`app.rs`**
  - Campo `preview: Option<PathBuf>` inicializado a `None`.
  - Helpers `preview_index()`, `is_preview_doc(idx)`, `pin_doc(idx, to_front)`,
    `active_after_remove`/`active_after_move_to_front` usando `tabs`.
  - `open_preview(path, ctx)`:
    - Si el archivo ya está abierto, solo lo activa.
    - Abre el documento primero; si falla, registra el error actual sin tocar
      la vista previa ni la pestaña activa.
    - Si había vista previa sucia, la fija al inicio; si estaba limpia, la
      elimina y limpia su `synced`.
    - Añade el nuevo documento al final, lo marca como vista previa, lo activa,
      actualiza resaltado/completado/scroll, envía `send_document` y revela en
      el Explorador sin pedir foco al editor.
  - `open_file_pinned(path, ctx, to_front)`:
    - Si el archivo ya está abierto como vista previa, la fija (al inicio si
      `to_front`, sin mover si no) y la activa.
    - Si ya está fijado, solo lo activa.
    - Si es nuevo, lo inserta en la posición calculada por
      `pinned_insert_index`, lo activa, envía al sidecar y enfoca el editor.
  - `open_file` existente se mantiene como fachada `to_front = false`;
    `open_file_pinned_left` usa `to_front = true` para el Explorador.
  - Al cerrar pestaña (`close_tab_now`) se limpia `preview` si corresponde; en
    `close_all_docs` se pone a `None`; `save_as` actualiza `preview` si la
    pestaña era vista previa.
  - En `show_central`:
    - Calcular `preview = is_preview_doc(i)` para cada pestaña.
    - Estilo de vista previa: sin borde morado ni negrita; icono de pin
      clicable (`pin_tab`) + botón cerrar; tooltip con ruta y texto de ayuda de
      vista previa.
    - Estilo de fijada activa: fuente `theme::semibold(12.0)`, texto
      `TEXT_BRIGHT` y borde/resaltado `theme::ACCENT`; fijadas inactivas con el
      estilo actual.
    - Ajustar el ancho de la pestaña para incluir el botón de pin cuando sea
      vista previa; conservar recorte con `fit_text` y tooltip de ruta.
    - Procesar `pin_tab` llamando a `pin_doc(i, true)` y activando la pestaña.
  - Al recibir `ExplorerOutput`: procesar `preview_file` con `open_preview` y
    `open_file` con `open_file_pinned_left`.
- **`main.rs`**
  - Registrar `mod tabs;`.
- **`README.md`**
  - Documentar en la sección del Explorador/editor la apertura con un clic
    como vista previa a la derecha y el doble clic como pestaña fijada a la
    izquierda.

## 4. Contratos e interfaces

### JSON-RPC (sidecar)
Sin cambios.

### Tipos Rust / C#
- `ExplorerOutput` incorpora `preview_file: Option<PathBuf>`.
- `App` incorpora `preview: Option<PathBuf>`.
- `tabs.rs` expone funciones puras de índices para la UI.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| El doble clic dispara primero `clicked()` y luego `double_clicked()` | La primera apertura es vista previa; el segundo evento fija esa misma vista previa a la izquierda, produciendo el resultado esperado sin duplicar |
| Índices `active` desincronizados al mover/eliminar pestañas | Usar helpers puros testeables y recalcular `active` en todas las operaciones; pruebas unitarias |
| Pérdida de cambios de una vista previa sucia al hacer clic en otro archivo | Se fija antes de abrir la nueva vista previa; si la apertura falla no se modifica nada |
| La vista previa se queda con una clave antigua tras Guardar como | Actualizar `preview` con la ruta destino en `save_as` |
| Foco robado al Explorador con clic simple | `open_preview` no solicita foco al editor; el árbol mantiene el foco |
| Nombres largos/desbordamiento con el botón de pin | Mantener `fit_text` con ancho máximo 190 px y calcular el ancho total con el pin incluido |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias: `tabs.rs` para eliminación, movimiento al inicio y
  posición de inserción con/sin vista previa.
- Pruebas existentes del workspace: no deben romperse.
- Smoke de UI: abrir `samples\HelloWorld` o proyecto temporal, verificar clic
  simple (vista previa a la derecha), clic en otro archivo (reemplazo), doble
  clic (fijada a la izquierda activa y con borde morado), archivo ya fijado,
  edición de vista previa y clic en otro archivo (se fija y conserva cambios),
  pin desde la pestaña, cierre y `Ctrl+Tab`.
- Capturas de pantalla con la librería de UI de `%TEMP%\opencode` si está
  disponible.
- Comandos de calidad:
  - `cargo check --workspace --all-targets`
  - `cargo test --workspace`
  - `powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Configuration Debug`

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/057-pestana-vista-previa-archivos/spec.md` (estado final)
- `specs/057-pestana-vista-previa-archivos/tasks.md`
