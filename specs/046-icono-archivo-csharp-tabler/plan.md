# Plan 046 — Icono de archivo C# de Tabler en verde

## Enfoque técnico

Añadir `theme::CSHARP_GREEN` (`#00bd16`). Obtener el SVG de
`https://api.iconify.design/tabler/brand-c-sharp.svg`, convertirlo en trazos
(vector de puntos con curvas Bezier muestreadas) en `draw_brand_csharp` dentro
de `icons.rs`, y usarlo en la rama `Icon::CsFile` de `paint`. Cambiar el tinte
de `Icon::CsFile` a verde y añadirlo a la lista de iconos vectoriales del
respaldo no-Windows.
