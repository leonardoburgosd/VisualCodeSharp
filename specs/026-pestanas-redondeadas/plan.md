# Plan 026 — Pestañas redondeadas estilo VS Code

## Enfoque técnico

En `show_central` (`app.rs`): pintar cada pestaña con
`egui::CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }`, quitar la línea morada y
los separadores verticales, y usar `TAB_IDLE_BG` para las inactivas,
`theme::HOVER` al pasar el ratón y `TAB_ACTIVE_BG` (igual a `EDITOR_BG`) para
la activa. Añadir `TAB_IDLE_BG = #252525` y cambiar `TAB_ACTIVE_BG` a `#1D1D1D`
en `theme.rs`.
