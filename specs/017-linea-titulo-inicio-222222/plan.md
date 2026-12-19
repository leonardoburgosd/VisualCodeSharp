# Plan 017 — Línea de la barra de título de inicio en #222222

## Enfoque técnico

La línea morada sale de la línea separadora que `egui::TopBottomPanel` dibuja
por defecto. En `show_launch_title_bar` se llama a `.show_separator_line(false)`
y se fija el marco con `fill` y `stroke` en `theme::LAUNCH_BG` (`#222222`).
