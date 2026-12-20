# Plan 038 — Icono central más grande y oscuro

## Enfoque técnico

En `show_empty_state` (`app.rs`) cambiar el lado base de 96.0 a 384.0 y el
tinte de la textura de `Color32::WHITE` a `Color32::from_rgb(0x15, 0x15, 0x15)`.
