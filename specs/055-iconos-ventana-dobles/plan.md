# Plan 055 — Iconos de Minimizar, Maximizar y Cerrar al doble de tamaño

## Enfoque técnico

- En `crates/app/src/app.rs`, `window_button` es el único punto de dibujo de
  los iconos de control de ventana. Se cambia el rectángulo del icono de
  `Vec2::splat(7.2)` a `Vec2::splat(14.4)` y se actualiza el comentario.
- `window_controls_ui` usa `window_button` y es compartido por la barra de
  título del IDE y por `show_launch_title_bar`, por lo que ambos quedan
  cubiertos sin cambios adicionales.
- No se modifican tamaños de botón, barra de título, dependencias ni el resto
  de iconos de la interfaz.

## Verificación

- `cargo check --workspace --all-targets`.
- `cargo test --workspace`.
- Revisión visual de la barra de título (IDE y ventana de inicio).
