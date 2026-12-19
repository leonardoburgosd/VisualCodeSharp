# Especificación 019 — Quitar «Vista previa» de la cabecera de inicio

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/launch.rs`

## Contexto y requisitos

La cabecera de la ventana de inicio muestra la etiqueta «Vista previa» con fondo
morado entre «Visual Studio Sharp» y la versión. El usuario pidió eliminarla.

- **FR-001:** La cabecera de la ventana de inicio ya no muestra «Vista previa».
- **FR-002:** Se mantienen el logotipo «VCS», el nombre «Visual Studio Sharp» y
  la versión `vX.Y.Z`, alineados a la izquierda.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
