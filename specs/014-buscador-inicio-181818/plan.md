# Plan 014 — Buscador de la ventana de inicio en #181818

## Enfoque técnico

Añadir `LAUNCH_SEARCH_BOX = Color32::from_rgb(0x18, 0x18, 0x18)` en
`theme.rs` y usarla en `launch.rs` al pintar el rectángulo del campo de
búsqueda de recientes. El texto y los iconos del buscador no cambian y
mantienen buen contraste sobre `#181818`.
