# Plan 031 — Espaciado y fondo al pasar el ratón en el menú

## Enfoque técnico

En `show_menu_bar` (`app.rs`), sobre `bar_ui` (antes de `egui::menu::bar`):
`interact_size.y = 22.0`, `button_padding = (8, 3)` y ajustes locales de
`visuals.widgets` (`inactive` transparente con texto `MENU_TEXT`; `hovered` y
`open` con fondo `MENU_ITEM_HOVER`, radio 5, sin borde y texto claro), con
`override_text_color = None` para que se aplique el color del botón. En
`tracked_menu_button` se añade `ui.add_space(4.0)` antes de cada opción. Se
añaden las constantes `MENU_ITEM_HOVER` y `MENU_TEXT` a `theme.rs`.
