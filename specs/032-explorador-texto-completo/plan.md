# Plan 032 — Nombres completos en el Explorador de soluciones

## Enfoque técnico

Antes de crear el `ScrollArea`, medir con `ui.fonts(...).layout_no_wrap` la
etiqueta de cada fila visible y calcular `content_w = max(width, text_x +
label_w + reserved + 8)`. Usar `egui::ScrollArea::both()`, asignar
`Vec2::new(content_w, ROW_HEIGHT)` a cada fila y reducir `right_reserved` a
8 px cuando no hay badge ni aviso. Añadir ayuda emergente con el nombre
completo en los nodos que no son archivo.
