# Plan 010 — Ventana de inicio un 30 % más pequeña por defecto

## Enfoque técnico

1. Definir en `app.rs` las constantes `IDE_WINDOW_SIZE` (1500×940) y
   `LAUNCH_WINDOW_SIZE` (1050×658, el 70 % de la anterior).
2. En `main.rs`, crear la ventana con `LAUNCH_WINDOW_SIZE`.
3. En `App`, guardar `last_view` y, al principio de `update`, si la vista cambió,
   enviar `ViewportCommand::InnerSize` con el tamaño por defecto de la nueva
   vista. Se omite si la ventana está maximizada.

## Riesgos

- 1050×658 queda justo por encima del mínimo 1024×640: el contenido de inicio
  cabe y el mínimo no cambia.
- Al maximizar, redimensionar podría desmaximizar: se comprueba `maximized`.
