# Plan 044 — Iconos más pequeños en el Explorador

## Enfoque técnico

Añadir `compact_button` en `icons.rs` (18×18, glifo 11). En `explorer.rs`
sustituir los `small_button` de la cabecera por `compact_button`, reducir el
glifo del menú «Más acciones» a 9,5 px y bajar los tamaños de los iconos de
búsqueda, banner, filas del árbol y chevrons. Ajustar `controls_w` a 78 px.
