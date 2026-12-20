# Especificación 050 — Icono de solución `.sln` de vscode-icons

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`, `crates/app/src/sln_icon.rs`, `crates/app/src/main.rs`

## Contexto y requisitos

El usuario pidió que el icono de solución (`.sln`, el que se ve en el
Explorador y en otros lugares con `Icon::Solution`) use el icono
`https://yesicon.app/es/vscode-icons/file-type-sln`.

- **FR-001:** `Icon::Solution` se dibuja con el vector multicolor exacto del
  icono `file-type-sln` de vscode-icons (viewBox 32×32, tonos `#5e438f`,
  `#7252aa`, `#ae7fe2` y `#d59dff`), sin depender de fuentes externas.
- **FR-002:** El trazado se guarda como triángulos normalizados por color en
  `crates/app/src/sln_icon.rs`, generados a partir del SVG de Iconify, y se
  pinta con una malla de egui.
- **FR-003:** El icono se pinta igual en todas las plataformas, incluido
  Linux/Unix.
- **FR-004:** El resto de iconos (proyectos, archivos C#, JSON, etc.) no
  cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
