# Especificación 023 — Quitar el estado de Roslyn de la barra de estado

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En la barra de estado del IDE se muestra el punto de color y el texto del estado
de Roslyn («Roslyn: listo», etc.). El usuario pidió eliminar ese elemento de la
segunda pantalla.

- **FR-001:** La barra de estado del IDE ya no muestra el punto de estado de
  Roslyn ni el texto `Roslyn: …`.
- **FR-002:** El campo interno `sidecar_status` se mantiene para la lógica
  existente; el resto de la barra de estado (C#, Ln/Col, configuración, Git,
  etc.) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
