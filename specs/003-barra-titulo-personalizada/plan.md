# Plan técnico 003 — Barra de título personalizada con controles en la fila del menú

- **Especificación:** `specs/003-barra-titulo-personalizada/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

Se elimina la decoración nativa de la ventana con
`ViewportBuilder::with_decorations(false)`. La `TopBottomPanel` del menú
(`vcs_menu`, 26 px) reserva 135 px a la derecha para los controles (tres
botones de 45 px) y dibuja la barra de menús en un `Ui` hijo recortado al ancho
restante. La vista de inicio recibe su propia franja superior
(`vcs_launch_titlebar`) con los mismos controles y asa de arrastre, ya que sin
decoraciones nativas también quedaría sin ellos.

El arrastre y el doble clic se gestionan en las zonas realmente vacías de la
fila (hueco entre el último menú y la etiqueta de solución, y entre esta y los
controles). El redimensionado se resuelve con ocho áreas de 5 px en bordes y
esquinas que envían `ViewportCommand::BeginResize`. Los comandos de ventana se
envían con `egui::ViewportCommand`.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `with_decorations(false)` en `main.rs` | `with_titlebar_shown(false)` o quitar solo botones | eframe/egui no permite ocultar solo los botones nativos; sin decoraciones se controla toda la franja |
| Controles en `show_menu_bar` con un `Ui` hijo recortado a la izquierda de los 135 px reservados y `window_controls_ui` con `right_to_left` | Una `TopBottomPanel`/ventana aparte | Misma altura y fila que el menú, como pide la especificación; los menús se recortan antes que solapar los controles |
| `show_launch_title_bar` para la vista de inicio | Dejar la ventana de inicio sin controles | Sin decoración nativa la ventana de inicio también necesita Minimizar, Maximizar/Restaurar, Cerrar, arrastre y doble clic |
| Iconos Segoe Fluent Icons `E921`/`E922`/`E923`/`E8BB` añadidos a `Icon` como `Minimize`, `Maximize`, `Restore` y `WindowClose` | Dibujar vectores nuevos o cambiar `Icon::Close` | Ya se usa la fuente de iconos en `icons.rs`; `Icon::Close` (`E711`) se mantiene para pestañas y diálogos |
| Estado maximizado leído de `ctx.input(\|i\| i.viewport().maximized)` | Campo de estado propio | Evita desincronía con cambios por `Win+↑`, doble clic o barra de tareas |
| Cerrar mediante `UiAction::Exit` con guarda `pending_confirm.is_some()` | Enviar `ViewportCommand::Close` directamente | Reutiliza el flujo existente de «Archivo > Salir» y su confirmación de cambios sin guardar; evita doble cierre con el diálogo abierto |
| Asa de arrastre solo en los huecos libres, calculando `menus_right` con `tracked_menu_button` y el rect de la etiqueta de solución | Arrastre en toda la barra o una única área a pantalla completa | No interfiere con clics en menús, logo, etiqueta ni botones; el doble clic alterna maximizar |
| Redimensionado con 8 `egui::Area` de 5 px en `Order::Foreground` (`fixed_pos`, `constrain(false)`, `Sense::click_and_drag`) que envían `BeginResize` y aplican `on_hover_cursor` | Confiar en el hit-test nativo o una única Area a pantalla completa | Sin decoraciones el hit-test nativo no redimensiona; una única Area tapa los clics/hover de la UI, mientras las 8 áreas pequeñas no interfieren |
| Colores de los botones en `theme.rs` (`TITLE_BUTTON_HOVER`, `TITLE_CLOSE_HOVER`, `TITLE_CLOSE_TEXT`) | Colores literales en `app.rs` | Mantiene la paleta centralizada |

## 3. Cambios por componente

### `crates/app/src/main.rs`
- Añadir `.with_decorations(false)` al `ViewportBuilder`.
- Mantener `with_title`, tamaño inicial 1500×940 y tamaño mínimo 1024×640.

### `crates/app/src/icons.rs`
- Añadir variantes `Minimize`, `Maximize`, `Restore` y `WindowClose` a `Icon`.
- Mapear `Minimize => "\u{e921}"`, `Maximize => "\u{e922}"`,
  `Restore => "\u{e923}"` y `WindowClose => "\u{e8bb}"`.

### `crates/app/src/theme.rs`
- Añadir constantes `TITLE_BUTTON_HOVER`, `TITLE_CLOSE_HOVER` y
  `TITLE_CLOSE_TEXT` para el hover de los controles y el fondo rojo de Cerrar
  con icono blanco.

### `crates/app/src/app.rs`
- `show_menu_bar`: reservar `TITLE_BUTTON_WIDTH * 3.0` a la derecha, recortar la
  barra de menús al resto, dibujar los botones con `window_controls_ui` en orden
  Cerrar, Maximizar/Restaurar, Minimizar (visualmente Minimizar, Maximizar,
  Cerrar) y situar las asas de arrastre en los huecos libres reales.
- `show_launch_title_bar`: franja superior de 26 px con el mismo asa de
  arrastre y los tres controles para la vista de inicio.
- `window_button`: botón fijo de 45×26 px con fondo de hover (rojo en Cerrar),
  icono, cursor de mano y ayuda emergente en español.
- `window_controls_ui`, `send_window_control`, `toggle_maximize`,
  `is_maximized`: icono y ayuda dinámicos según `maximized`; acciones
  `Minimized(true)`, `Maximized(!maximized)` y `UiAction::Exit` (en inicio
  `ViewportCommand::Close` directo).
- `title_drag_zone`, `handle_title_drag`: `Sense::click_and_drag` en los huecos;
  `drag_started()` envía `StartDrag` y `double_clicked()` alterna maximizar.
- `show_resize_borders`: 8 áreas de 5 px en bordes y esquinas con
  `BeginResize(direction)` al pulsar con el botón primario y cursores de
  redimensionado; se omite mientras la ventana está maximizada.
- `UiAction::Exit`: ignorar la acción si ya hay una confirmación pendiente.

## 4. Contratos e interfaces

No hay cambios en JSON-RPC ni en `vcs-core`/`vcs-csharp`. Interfaces nuevas en
la app:

```rust
// icons.rs
enum Icon { /* ... */ Minimize, Maximize, Restore, WindowClose }

// app.rs (tipos y helpers privados)
enum WindowControl { Minimize, ToggleMaximize, Close }
fn window_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, danger: bool) -> egui::Response;
fn window_controls_ui(ui: &mut egui::Ui, rect: Rect, maximized: bool) -> Option<WindowControl>;
fn send_window_control(ctx: &egui::Context, control: WindowControl, actions: &mut Vec<UiAction>);
fn handle_title_drag(ctx: &egui::Context, response: &egui::Response);
fn title_drag_zone(ui: &mut egui::Ui, rect: Rect, id: &str) -> egui::Response;
fn tracked_menu_button<R>(/* ... */) -> egui::InnerResponse<Option<R>>;
fn toggle_maximize(ctx: &egui::Context);
fn is_maximized(ctx: &egui::Context) -> bool;
fn show_resize_borders(ctx: &egui::Context);
fn show_launch_title_bar(ctx: &egui::Context);
```

Comandos de egui usados: `ViewportCommand::Minimized(true)`,
`ViewportCommand::Maximized(bool)`, `ViewportCommand::StartDrag`,
`ViewportCommand::BeginResize(ResizeDirection)` y `ViewportCommand::Close`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Sin decoraciones, la ventana no se redimensiona desde los bordes | Implementadas 8 áreas de borde/esquina de 5 px que envían `BeginResize`; verificadas en los 8 puntos y con los cursores `sizewe`, `sizens`, `sizenwse` y `sizenesw` |
| El arrastre de la ventana tapa clics en menús o botones | Asas limitadas a los huecos libres; verificado que arrastrar/clicar en logo, menús, etiqueta de solución, botones o borde de menú abierto no mueve la ventana |
| La ventana de inicio se queda sin controles al quitar la barra nativa | `show_launch_title_bar` añade Minimizar, Maximizar/Restaurar, Cerrar y arrastre también en la vista de inicio |
| `viewport().maximized` no refleja cambios inmediatos | Se lee en cada frame; `toggle_maximize` solicita repintado y el icono/ayuda se recalculan |
| Menús muy anchos en ventanas estrechas | La barra de menús se dibuja en un `Ui` hijo recortado al espacio anterior a los controles; a 1024 px los menús se recortan sin solapar los botones |
| Perder el arrastre por doble clic en la barra | `double_clicked()` alterna maximizar y `drag_started()` inicia el arrastre en el asa; no se usa `drag_started` en botones ni menús |
| Cerrar desde el botón con diálogo de confirmación | Reutiliza `UiAction::Exit` con la confirmación existente y guarda `pending_confirm.is_some()`; el clic con el modal abierto no cierra dos veces |

## 6. Estrategia de pruebas y verificación

- **Compilación:** `cargo check --workspace --all-targets` y
  `cargo test --workspace`.
- **Build completo:** `scripts\build.ps1 -Configuration Debug`.
- **Smoke de UI** (ventana real, capturas y clics):
  1. Comprobar que la ventana no tiene barra de título nativa (rect de ventana
     igual al rect cliente) en inicio e IDE.
  2. Comprobar controles Minimizar, Maximizar/Restaurar y Cerrar a la derecha
     de la fila de 26 px, ayudas en español y hover rojo/blanco en Cerrar.
  3. Minimizar y restaurar; alternar Maximizar/Restaurar con el botón y con
     doble clic, comprobando icono y ayuda dinámicos.
  4. Arrastrar desde el hueco de la fila del menú; comprobar que menús, logo,
     etiqueta, botones y menú abierto no arrastran ni maximizan, y que un menú
     abierto se cierra antes de mover/maximizar.
  5. Redimensionar desde los 8 bordes/esquinas, comprobar cursores y mínimo
     1024×640.
  6. Cerrar con el botón en inicio y en IDE (limpio y con cambios sin guardar:
     Cancelar, No guardar y Guardar); comprobar que Cerrar con el modal abierto
     no cierra dos veces. Conservar `Alt+F4` y `Win+flechas`.
- **Documentación:** actualizar `README.md`, `specs/README.md` y `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/003-barra-titulo-personalizada/tasks.md`
