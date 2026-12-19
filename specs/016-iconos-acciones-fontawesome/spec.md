# Especificación 016 — Iconos de un solo color de Font Awesome en las acciones de inicio

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`, `crates/app/src/theme.rs`, `crates/app/src/launch.rs`, `crates/app/assets/fonts/`

## Contexto y requisitos

Las cinco acciones del panel «Comenzar» de la ventana de inicio usan iconos de
varios colores (carpeta amarilla, Git naranja, solución morada, etc.). El
usuario pidió cambiarlos por iconos de un solo color que vengan de Font Awesome.

- **FR-001:** Se incrusta la fuente **Font Awesome Free Solid 6.7.2**
  (`crates/app/assets/fonts/fa-solid-900.ttf`, licencia OFL incluida en
  `fa-LICENSE.txt`) y se registra en egui como familia `fa-solid`.
- **FR-002:** Las cinco acciones de «Comenzar» usan glifos de Font Awesome
  Solid de un solo color (`theme::LAUNCH_ACCENT`):
  - Crear un proyecto: `plus` (`f067`).
  - Abrir un proyecto o solución: `diagram-project` (`f542`).
  - Abrir una carpeta: `folder-open` (`f07c`).
  - Abrir un área de trabajo: `layer-group` (`f5fd`).
  - Clonar un repositorio: `code-branch` (`f126`).
- **FR-003:** El recuadro del icono sigue en `#181818` y la fila sin fondo fijo.
- **FR-004:** El resto de iconos de la app (explorador, barra de herramientas,
  menús) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
