# Especificación 014 — Buscador de la ventana de inicio en #181818

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/theme.rs`, `crates/app/src/launch.rs`

## Contexto y requisitos

El usuario pidió que el campo de búsqueda de la ventana de inicio («Buscar en
recientes (Alt+U)») tenga el color de fondo `#181818`.

- **FR-001:** Nueva constante `theme::LAUNCH_SEARCH_BOX` con `#181818`, usada
  solo como fondo del campo de búsqueda de la ventana de inicio.
- **FR-002:** `theme::LAUNCH_SEARCH` no cambia, por lo que las tarjetas de
  acciones y los campos de los diálogos conservan su color actual.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
