# Plan 022 — Fondos del IDE derivados de #222222

## Enfoque técnico

Para cada color de fondo actual del IDE se calcula su luminancia relativa
(`0.2126R + 0.7152G + 0.0722B`) y se convierte a un gris neutro con la misma
diferencia de luminancia respecto de `PANEL_BG`, que pasa a ser `#222222`.
Se aplican los cambios en las constantes de `theme.rs`, en los valores
inline de `configure` y en las dos líneas decorativas de `editor.rs`.
