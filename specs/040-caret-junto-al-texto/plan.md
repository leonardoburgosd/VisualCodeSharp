# Plan 040 — Caret pegado al texto

## Enfoque técnico

En `editor::show`: calcular `char_w` como el ancho de `layout_no_wrap` de
«MMMMMMMMMM» dividido entre 10; antes de pintar el caret, medir el prefijo de
la línea hasta `cursor_col` con `layout_no_wrap` usando el mismo `FontId` del
editor y situar el caret en `text_x + ancho_prefijo`. Reutilizar esa posición
para el desplazamiento del caret.
