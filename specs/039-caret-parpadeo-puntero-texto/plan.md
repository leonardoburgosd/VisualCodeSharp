# Plan 039 — Puntero de texto, cursor parpadeante y alto del caret

## Enfoque técnico

En `editor::show`:

- Añadir `.on_hover_cursor(egui::CursorIcon::Text)` al `ui.interact` del área
  del editor.
- Calcular `caret_h = row_h - 3.0` y centrarlo verticalmente en la fila.
- Usar `ui.input(|i| i.time)` para un ciclo de 1,06 s (0,53 s visible / 0,53 s
  oculto), forzar visible si hay eventos de entrada y pedir repintado cada
  60 ms con `ctx.request_repaint_after`.
