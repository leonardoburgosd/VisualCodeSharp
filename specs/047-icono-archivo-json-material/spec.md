# Especificación 047 — Icono de archivo JSON de Material Icon Theme

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`, `crates/app/src/theme.rs`, `crates/app/src/json_icon.rs`, `crates/app/src/main.rs`

## Contexto y requisitos

El usuario pidió que los archivos JSON usen el icono
`https://yesicon.app/es/material-icon-theme/json` en su color amarillo.

- **FR-001:** El icono `Icon::JsonFile` (archivos `.json`) se dibuja con el
  vector exacto del icono `json` de Material Icon Theme (trazo de llaves del
  SVG oficial, viewBox 960×960), sin depender de fuentes externas.
- **FR-002:** El color es `#f9a825`, el amarillo propio de ese icono
  (`theme::JSON_YELLOW`), tanto al pintar como en `Icon::tint`.
- **FR-003:** El trazado se guarda como triángulos normalizados en
  `crates/app/src/json_icon.rs`, generados a partir del SVG de Iconify, y se
  pinta con una malla de egui.
- **FR-004:** En Linux/Unix también usa el vector (ya estaba en la lista de
  iconos vectoriales del respaldo).
- **FR-005:** Los archivos XML mantienen su icono y color actuales
  (`theme::JSON_GOLD`).

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
