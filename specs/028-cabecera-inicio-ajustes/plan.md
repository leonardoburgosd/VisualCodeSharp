# Plan 028 — Ajustes de la cabecera de inicio y botones de ventana

## Enfoque técnico

- `show_launch_title_bar` (`app.rs`): quitar el `stroke` del `Frame` y dejar
  solo el fondo `LAUNCH_BG`, manteniendo `show_separator_line(false)`.
- `window_button` (`app.rs`): cambiar el tamaño del rectángulo del icono de
  12,0 a 7,2 px.
- `launch::show` (`launch.rs`): margen superior 6 px en vez de 20 px y espacio
  tras `top_bar` de 32 px en vez de 18 px para conservar la posición del resto
  del contenido.
