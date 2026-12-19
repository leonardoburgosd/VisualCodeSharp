# Especificación 013 — Explorador de soluciones sin contador de proyectos ni icono de play

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/solution.rs`, `crates/app/src/explorer.rs`

## Contexto y requisitos

En el Explorador de soluciones, la fila de la solución muestra el texto
`N proyecto(s)` a la derecha y el proyecto de inicio muestra un icono de play
verde. El usuario pidió quitar ambos.

- **FR-001:** La fila de la solución ya no muestra el texto `N proyecto(s)`
  (`ExplorerNode::badge` queda en `None`).
- **FR-002:** La fila del proyecto de inicio ya no muestra el icono de play
  verde. El estado de proyecto de inicio y su acción de menú contextual
  («Establecer como proyecto de inicio») se mantienen.
- **FR-003:** Los demás distintivos del árbol (versión de paquetes, etc.) y los
  avisos no cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
