# Plan 042 — Puntos suspensivos en la búsqueda del Explorador

## Enfoque técnico

En `explorer::show`, antes de crear el `TextEdit` de búsqueda, calcular
`hint = ellipsize(ui, "Buscar en el Explorador de soluciones", &FontId::proportional(11.5), text_rect.width())`
y pasarlo a `hint_text`.
