# Plan técnico 003 — Barra de título personalizada con controles en la fila del menú

- **Especificación:** `specs/003-barra-titulo-personalizada/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se elimina la decoración nativa de la ventana con
`ViewportBuilder::with_decorations(false)` y se añaden los tres controles
(Minimizar, Maximizar/Restaurar, Cerrar) al final derecho de la misma
`TopBottomPanel` del menú (`vcs_menu`, altura 26 px). La zona libre de esa fila
se usa como asa de arrastre y para el doble clic de maximizar/restaurar. Los
comandos se envían con `egui::ViewportCommand`.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `with_decorations(false)` en `main.rs` | `with_titlebar_shown(false)` o quitar solo botones | eframe/egui no permite ocultar solo los botones nativos; sin decoraciones se controla toda la franja |
| Botones dentro de `show_menu_bar` alineados con `right_to_left` | Una `TopBottomPanel`/ventana aparte | Misma altura y fila que el menú, como pide la especificación, y sin franjas adicionales |
| Iconos Segoe Fluent Icons `E921`/`E922`/`E923`/`E8BB` añadidos a `Icon` | Dibujar vectores nuevos | Ya se usa la fuente de iconos en `icons.rs`; menos código y trazo coherente con el sistema |
| Estado maximizado leído de `ctx.input(|i| i.viewport().maximized)` | Campo de estado propio | Evita desincronía con cambios por `Win+↑`, doble clic o barra de tareas |
| Cerrar mediante `UiAction::Exit` | Enviar `ViewportCommand::Close` directamente | Reutiliza el flujo existente de «Archivo > Salir» y `Alt+F4` |
| Arrastre con respuesta `Sense::click_and_drag` en el hueco libre + `drag_started` → `ViewportCommand::StartDrag` | Arrastre en toda la barra | No interfiere con clics en menús y botones; el doble clic alterna maximizar |
| Colores de los botones en `theme.rs` (`WINDOW_CLOSE_HOVER`) | Colores literales en `app.rs` | Mantiene la paleta centralizada |

## 3. Cambios por componente

### `crates/app/src/main.rs`
- Añadir `.with_decorations(false)` al `ViewportBuilder`.
- Mantener `with_title`, tamaño inicial y tamaño mínimo.

### `crates/app/src/icons.rs`
- Añadir variantes `Minimize`, `Maximize`, `Restore` a `Icon`.
- Mapear `Minimize => "\u{e921}"`, `Maximize => "\u{e922}"`,
  `Restore => "\u{e923}"` y `Close` para la barra a `"\u{e8bb}"` (o icono
  específico de barra si se prefiere no cambiar el `Close` existente).

### `crates/app/src/theme.rs`
- Añadir constantes para el hover de los controles (`TITLE_BUTTON_HOVER`,
  `TITLE_CLOSE_HOVER`, `TITLE_CLOSE_TEXT`).

### `crates/app/src/app.rs`
- En `show_menu_bar`, tras los menús, reservar el espacio derecho con
  `ui.with_layout(Layout::right_to_left(Align::Center), ...)` y dibujar los
  botones en orden Cerrar, Maximizar/Restaurar, Minimizar (para que queden
  Minimizar, Maximizar, Cerrar de izquierda a derecha).
- Helper `window_button(ui, icon, tooltip, danger) -> Response` con tamaño fijo
  (aprox. 45×22 px), fondo de hover, cursor de mano y ayuda.
- Helper `toggle_maximize(ctx)` y lectura de `maximized` una vez por frame.
- Calcular el rectángulo libre de la fila (entre el último menú y los botones)
  con `Sense::click_and_drag`; `drag_started()` envía
  `ViewportCommand::StartDrag`; `double_clicked()` alterna maximizar.
- Botones: Minimizar → `ViewportCommand::Minimized(true)`; Maximizar/Restaurar →
  `ViewportCommand::Maximized(!maximized)`; Cerrar → `actions.push(UiAction::Exit)`.
- Evitar que el arrastre capture clics de menús o botones (orden de widgets y
  comprobación de `response.clicked()`/interactividad).

## 4. Contratos e interfaces

No hay cambios en JSON-RPC ni en `vcs-core`/`vcs-csharp`. Interfaces nuevas en
la app:

```rust
// icons.rs
enum Icon { /* ... */ Minimize, Maximize, Restore }

// app.rs (helpers privados)
fn window_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, danger: bool) -> egui::Response;
fn toggle_maximize(ctx: &egui::Context);
```

Comandos de egui usados: `ViewportCommand::Minimized(bool)`,
`ViewportCommand::Maximized(bool)`, `ViewportCommand::StartDrag`,
`ViewportCommand::Close` (indirecto mediante `UiAction::Exit`).

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Sin decoraciones, la ventana no se redimensiona desde los bordes | Verificar en Windows con winit; `with_resizable(true)` (por defecto) mantiene el hit-test de bordes. Si falla, evaluar añadir `with_resizable(true)` explícito o una capa de hit-test por bordes |
| El arrastre de la ventana tapa clics en menús o botones | Reservar como asa solo el hueco libre entre menús y controles; usar `Sense::click_and_drag` y comprobar respuestas |
| `view viewport().maximized` no refleja cambios inmediatos | Se lee en cada frame; el icono se actualiza al siguiente repintado. Enviar `ctx.request_repaint()` tras alternar |
| Menús muy anchos en ventanas estrechas | Los controles se dibujan primero con `right_to_left` o se reserva su ancho; los menús se recortan antes de solapar |
| Perder el arrastre por doble clic en la barra | Alternar maximizar con `double_clicked()` en el asa; no usar `drag_started` en el mismo clic |
| Cerrar desde el botón con diálogo de confirmación | Reutilizar `UiAction::Exit`, que ya aplica la confirmación existente |

## 6. Estrategia de pruebas y verificación

- **Compilación:** `cargo check --workspace --all-targets` y
  `cargo test --workspace`.
- **Build completo:** `scripts\build.ps1 -Configuration Debug`.
- **Smoke de UI** (ventana real, captura y clics):
  1. Comprobar que no existe la barra de título nativa.
  2. Comprobar posición y altura de los botones a la derecha del menú.
  3. Minimizar y restaurar desde la barra de tareas.
  4. Maximizar y restaurar con el botón (icono y ayuda cambian).
  5. Arrastrar desde el hueco de la fila del menú y redimensionar desde un borde.
  6. Cerrar con el botón (con y sin cambios sin guardar, según el flujo actual).
- **Documentación:** actualizar `README.md`, `specs/README.md` y `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/003-barra-titulo-personalizada/tasks.md`
