# Especificación 015 — Contenedor de iconos en #181818 y filas de acciones sin fondo

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/launch.rs`

## Contexto y requisitos

En el panel «Comenzar» de la ventana de inicio, el usuario pidió:

- **FR-001:** Aplicar el mismo color del buscador (`theme::LAUNCH_SEARCH_BOX`,
  `#181818`) al contenedor de los iconos de las cinco acciones (el recuadro de
  36×36 que hay detrás de cada icono).
- **FR-002:** Dejar sin color de fondo la fila de la acción «Crear un proyecto»
  (y, en general, todas las filas de acciones) cuando no están seleccionadas.
  Solo se pinta el fondo al pasar el ratón por encima.
- **FR-003:** Los iconos, títulos, subtítulos y la acción de cada fila no
  cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
