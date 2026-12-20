# Especificación 034 — Colores nuevos en los modales de inicio

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/launch.rs`, `crates/app/src/theme.rs`

## Contexto y requisitos

Los modales «Crear un proyecto» y «Clonar un repositorio» de la ventana de
inicio seguían usando la paleta morada antigua (fondo `#2A2348`, campos
`#2D2652`, botones `#4B3F82`). El usuario pidió aplicar los colores nuevos de
la ventana de inicio (grises neutros `#222222` / `#181818`).

- **FR-001:** El fondo del modal es `MODAL_BG = #222222` y el borde
  `MODAL_BORDER = #3B3B3B`.
- **FR-002:** Los campos de texto y el desplegable de plataforma usan
  `MODAL_FIELD_BG = #181818`; el desplegable conserva borde `MODAL_BORDER` y
  hover `MODAL_HOVER_BG`.
- **FR-003:** La plantilla seleccionada usa `MODAL_SELECTED_BG = #303030` y
  conserva la barra lateral y el botón principal en el acento de la app
  (`ACCENT` / `LAUNCH_ACCENT`). La plantilla bajo el ratón usa
  `MODAL_HOVER_BG = #2C2C2C`.
- **FR-004:** Los botones «Examinar…» y «Cancelar» usan `MODAL_BUTTON_BG = #333333`
  con texto `MODAL_TEXT = #F2EEFF`. El texto principal usa `MODAL_TEXT` y el
  secundario `MODAL_TEXT_DIM = #A8A8A8`.
- **FR-005:** Los mismos colores se aplican al modal «Clonar un repositorio» y a
  las etiquetas de campo (`field_label`).
- **FR-006:** El texto, el tamaño, la disposición y el comportamiento de los
  modales no cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
