# Especificación 011 — Fondo de la ventana de inicio en #222222

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/theme.rs`

## Contexto y requisitos

El usuario pidió cambiar el color de fondo `#231D3D` por `#222222`.

- **FR-001:** `theme::LAUNCH_BG` pasa de `#231D3D` a `#222222`. Como la ventana
  de inicio usa `LAUNCH_BG` como fondo del panel central y de la barra de
  título, toda la primera pantalla pasa a gris oscuro `#222222`.
- **FR-002:** No cambian los demás colores de la paleta ni el IDE.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
