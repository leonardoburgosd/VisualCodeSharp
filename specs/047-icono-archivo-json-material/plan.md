# Plan 047 — Icono de archivo JSON de Material Icon Theme

## Enfoque técnico

Obtener el SVG de `https://api.iconify.design/material-icon-theme/json.svg`
(un único trazado relleno `#f9a825`, viewBox `0 -960 960 960`). Convertir el
trazado en polígonos con un script temporal en Node (curvas Q/T muestreadas y
triangulación por orejas) y guardar los triángulos normalizados 0..1 en
`json_icon.rs`. Añadir `theme::JSON_YELLOW`, pintar `Icon::JsonFile` con una
malla de triángulos en `icons.rs` y usar ese amarillo en `Icon::tint`.
