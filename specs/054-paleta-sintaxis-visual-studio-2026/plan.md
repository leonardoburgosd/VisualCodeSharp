# Plan 054 — Paleta de sintaxis estilo Visual Studio 2026

## Enfoque técnico

Actualizar las constantes `COL_*` de `highlight.rs` con los colores del tema
oscuro de Visual Studio 2026 para C#. Cambiar `color_for_capture` para recibir
el texto del nodo y así clasificar las palabras clave de control
(`is_control_keyword`) y tratar `type.builtin`, `constant.builtin`,
`string.escape` y `attribute`. Añadir una prueba unitaria de la paleta.
