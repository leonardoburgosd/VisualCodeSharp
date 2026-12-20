# Plan 041 — Quitar «UTF-8 · C#» de la barra de ruta

## Enfoque técnico

En la barra de ruta de `app.rs`, quitar la variable `language` y el bloque
`ui.with_layout(Layout::right_to_left(...))` que pintaba «C#», «·» y «UTF-8».
Marcar `language_label` con `#[allow(dead_code)]` para no dejar avisos.
