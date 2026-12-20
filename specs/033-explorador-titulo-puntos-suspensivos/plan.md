# Plan 033 — Título del Explorador con puntos suspensivos

## Enfoque técnico

Añadir `ellipsize(ui, text, font, max_width)` en `explorer.rs`: mide con
`layout_no_wrap` y, si no cabe, busca por bisección el mayor prefijo que quepa
junto a «…». En la cabecera se reservan 88 px para los botones y se pasa el
título recortado a un `Label` no seleccionable.
