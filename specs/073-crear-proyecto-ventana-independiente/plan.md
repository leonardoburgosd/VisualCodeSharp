# Plan técnico 073 — «Crear un proyecto» desde el inicio en una ventana independiente

- **Especificación:** `specs/073-crear-proyecto-ventana-independiente/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se separa el contenido del diálogo «Crear un proyecto» de su contenedor
(`egui::Modal`). El mismo contenido se usa dentro del modal actual (IDE y
plataformas sin viewports múltiples) y dentro de una ventana nativa nueva
creada con `egui::Context::show_viewport_immediate` y `egui::ViewportBuilder`.

La ventana de inicio se sigue dibujando mientras la ventana de creación está
abierta, pero se ignoran sus atajos y acciones mientras `create_open` sea
`true`.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `show_viewport_immediate` con `ViewportBuilder` | Crear un proceso con `--new-project` | No requiere otro proceso ni canal IPC; comparte el estado y las fuentes del proceso actual |
| `launch::show` sigue devolviendo `Option<LaunchAction>` | Mover el manejo a `app.rs` | Mantiene el flujo actual de `handle_launch_action` y no cambia `app.rs` más allá de lo mínimo |
| Extraer `create_dialog_content` y `build_create_request` | Duplicar el formulario | Una sola fuente de verdad para el contenido y la validación |
| Ventana con decoraciones nativas, 860×700, mínimo 820×640 | Ventana sin bordes con barra propia | El sistema aporta título, cierre, movimiento y redimensionado sin código extra |
| Icono con `eframe::icon_data::from_png_bytes(APP_ICON_PNG)` | Sin icono | Mantiene la identidad de la app en la barra de tareas y en el título |
| Modal como respaldo si `ViewportClass::Embedded` | Solo ventana | Evita que el diálogo desaparezca en backends sin viewports múltiples |

## 3. Cambios por componente

### `crates/app/src/launch.rs`

- Extraer `create_dialog_frame()`, `CreateDialogOutcome`,
  `create_dialog_content(ui, state)` y `build_create_request(state)`.
- `show_create_dialog` (modal) mantiene su firma y comportamiento; ahora usa
  las funciones extraídas.
- Nuevo `pub fn show_create_window(ctx, state) -> Option<LaunchAction>`:
  - Construye `ViewportBuilder` con título «Crear un proyecto», tamaño,
    mínimo, `app_id` e icono.
  - Usa `ViewportId::from_hash_of("vcs_create_project_window")`.
  - Dentro del viewport: detecta `close_requested`, maneja `Esc`, dibuja el
    contenido en un `CentralPanel` con fondo `MODAL_BG` y `ScrollArea`, valida
    con `build_create_request` y, si todo sale bien, cierra el viewport con
    `ViewportCommand::Close` y devuelve `LaunchAction::CreateProject`.
  - Si el `ViewportClass` es `Embedded`, delega en `show_create_dialog`.
- `show`:
  - Ya no devuelve antes de dibujar la vista de inicio cuando `create_open`.
  - Ignora los atajos de teclado de la ventana de inicio mientras
    `create_open` está activo.
  - Al final, si `create_open`, llama a `show_create_window` y devuelve su
    acción.

### Documentación y versión

- `README.md`: indicar que «Crear un proyecto» desde la ventana de inicio se
  abre en una ventana independiente.
- `specs/README.md`: añadir la fila 073.
- `Cargo.toml` y `Cargo.lock`: subir a `0.19.0`.

## 4. Contratos e interfaces

- `pub fn show_create_window(ctx: &egui::Context, state: &mut LaunchState) -> Option<LaunchAction>`
- `LaunchState::create_open` sigue siendo la bandera de apertura/cierre.
- Eventos de vista usados: `ViewportInfo::close_requested`,
  `ViewportCommand::Close`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| El viewport no se cierra al pulsar **Cancelar** | Se envía `ViewportCommand::Close` al context del propio viewport y se limpia `create_open` |
| La ventana de inicio responde a clics/atajos detrás | Se ignoran los atajos y se descarta la acción de la ventana principal mientras `create_open` es `true` |
| Contenido recortado en ventanas pequeñas | `ScrollArea` vertical y tamaño mínimo 820×640 |
| El diálogo del IDE cambia de aspecto | Se conserva el mismo frame y ancho de 780 px en el modal |
| Backend sin viewports múltiples | Respaldo con `show_create_dialog` si `ViewportClass::Embedded` |

## 6. Estrategia de pruebas y verificación

- Pruebas existentes de `launch` y del workspace (no hay lógica pura nueva).
- `cargo check --workspace --all-targets`, `cargo test --workspace` y
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI en Windows: abrir la ventana de inicio, pulsar **Crear un
  proyecto**, comprobar que aparece una segunda ventana con su barra de título
  y que se cierra con **Cancelar**/`Esc`; repetir desde el IDE para comprobar
  que sigue siendo un modal.
- Generar artefactos `0.19.0` de Windows y Linux y verificar los manifiestos.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/073-crear-proyecto-ventana-independiente/tasks.md`
