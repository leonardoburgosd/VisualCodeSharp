# Plan 049 — Más espacio arriba y abajo del texto del menú

## Enfoque técnico

En `show_menu_bar` (`app.rs`): usar una constante `MENU_BAR_HEIGHT = 34.0`
para el panel superior, subir `button_padding` a `(8, 6)` e `interact_size.y`
a 28. En `window_button` añadir un parámetro `height` y en
`window_controls_ui` pasar el alto real del rectángulo de la barra, de modo que
la ventana de inicio conserva 26 px.
