# Plan 045 — Primera pantalla centrada al abrir

## Enfoque técnico

Añadir el campo `center_done` a `App` y el método `center_initial_window`,
llamado en `update` justo después de `apply_view_window_size`. El método espera
a que `viewport().inner_rect` coincida con el tamaño objetivo de la vista,
envía `ViewportCommand::center_on_screen` una sola vez y solicita repintados
mientras espera los datos del monitor.
