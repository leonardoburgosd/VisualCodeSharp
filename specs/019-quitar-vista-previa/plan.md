# Plan 019 — Quitar «Vista previa» de la cabecera de inicio

## Enfoque técnico

Eliminar en `launch.rs` (`top_bar`) el `ui.label` de «Vista previa» y su espacio
anterior. La versión queda después del nombre separada por `ui.add_space(4.0)`.
