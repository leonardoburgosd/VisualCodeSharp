# Plan 025 — Guías de sangría alineadas en el editor

## Enfoque técnico

En `editor.rs`, antes del bucle de pintado de filas visibles se calcula la
sangría efectiva de cada fila (`guide_indents`): la sangría real de la línea o,
si está en blanco, la de la siguiente línea no vacía (o la anterior). En el
bucle se dibujan guías para `col = 0, 4, 8…` mientras `col < sangría`, en
`text_x + col * char_w + char_w * 0.5`, con color `rgba(136,136,136,0.4)`.
