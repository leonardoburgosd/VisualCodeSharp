# Plan 013 — Explorador de soluciones sin contador de proyectos ni icono de play

## Enfoque técnico

1. En `solution.rs`, `build_solution_tree` crea el nodo de la solución con
   `badge: None`.
2. En `explorer.rs`, eliminar el cálculo de `is_startup` y el bloque que pinta
   `Icon::Play` en verde a la derecha de la fila del proyecto de inicio. El
   parámetro `startup_project` se conserva porque lo usa el menú contextual.
