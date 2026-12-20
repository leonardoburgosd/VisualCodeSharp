# Especificación 048 — Quitar el nombre de la solución de la barra superior

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En la parte superior derecha de la barra de título del IDE se mostraba
«Solución 'AntaraSoft'» (o la ruta del espacio de trabajo). El usuario pidió
eliminar ese texto.

- **FR-001:** La barra superior del IDE ya no muestra el nombre de la solución
  ni la ruta del espacio de trabajo.
- **FR-002:** El área libre de la barra sigue sirviendo para arrastrar la
  ventana, y los menús y los botones de ventana se mantienen.
- **FR-003:** El nombre de la solución sigue apareciendo en el Explorador y en
  los diálogos donde corresponde.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
