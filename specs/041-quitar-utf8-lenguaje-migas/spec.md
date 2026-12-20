# Especificación 041 — Quitar «UTF-8 · C#» de la barra de ruta

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

Al abrir un archivo, a la derecha de la barra de ruta (breadcrumb) se mostraba
el texto «UTF-8 · C#». El usuario pidió eliminarlo.

- **FR-001:** La barra de ruta del archivo abierto ya no muestra la codificación
  («UTF-8»), el separador «·» ni el lenguaje («C#» u otro).
- **FR-002:** Se mantienen el icono del archivo y las partes de la ruta con sus
  separadores «›».
- **FR-003:** El resto del editor no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
