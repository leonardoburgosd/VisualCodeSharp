# Plan 048 — Quitar el nombre de la solución de la barra superior

## Enfoque técnico

En `show_menu_bar` (`app.rs`), eliminar el bloque
`ui.with_layout(Layout::right_to_left(...))` que pinta `Solución '…'` y la
variable `solution_rect` con su zona de arrastre asociada. El área de arrastre
de la barra pasa a ocupar todo el hueco entre los menús y los botones de
ventana.
