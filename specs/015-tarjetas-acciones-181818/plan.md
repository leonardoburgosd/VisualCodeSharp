# Plan 015 — Contenedor de iconos en #181818 y filas de acciones sin fondo

## Enfoque técnico

En `launch.rs`:

1. En `action_row`, pintar el recuadro del icono con `theme::LAUNCH_SEARCH_BOX`
   para las cinco filas (se quita la distinción `primary` del color).
2. Quitar el relleno de fondo de la fila cuando no está resaltada, de modo que
   «Crear un proyecto» ya no tenga fondo morado. El resaltado al pasar el ratón
   se mantiene.
3. Eliminar el parámetro `primary`, que queda sin uso.
