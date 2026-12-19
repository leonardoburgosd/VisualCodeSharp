# Especificación 017 — Línea de la barra de título de inicio en #222222

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En la ventana de inicio, debajo de la barra de título se ve una línea separadora
de color morado (`BORDER_SOFT`). El usuario pidió cambiar esa línea al color
`#222222`.

- **FR-001:** La barra de título de la ventana de inicio
  (`show_launch_title_bar`) no dibuja la línea separadora del panel y su marco
  usa `theme::LAUNCH_BG` (`#222222`), de modo que la línea queda del mismo color
  que el fondo.
- **FR-002:** La barra de título del IDE y el resto de paneles no cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
