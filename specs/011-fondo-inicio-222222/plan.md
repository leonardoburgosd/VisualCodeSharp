# Plan 011 — Fondo de la ventana de inicio en #222222

## Enfoque técnico

Cambiar el valor de `LAUNCH_BG` en `crates/app/src/theme.rs` a
`Color32::from_rgb(0x22, 0x22, 0x22)`. La ventana de inicio y su barra de título
ya usan esa constante, así que no hace falta tocar más código.

## Riesgos

- Los textos `LAUNCH_TEXT` y `LAUNCH_DIM` mantienen buen contraste sobre el gris
  oscuro `#222222`.
