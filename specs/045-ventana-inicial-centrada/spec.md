# Especificación 045 — Primera pantalla centrada al abrir

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

Al abrir el programa, la ventana aparecía donde el sistema la colocaba en vez
de quedar siempre centrada en la pantalla. El usuario pidió que la primera
pantalla se muestre siempre en el centro.

- **FR-001:** Al arrancar la app, la ventana se centra en el monitor usando
  `egui::ViewportCommand::center_on_screen(ctx)`.
- **FR-002:** El centrado espera a que el tamaño de la ventana corresponda al de
  la vista inicial (lanzamiento o IDE si se abrió un archivo por argumento),
  con un tiempo máximo de espera de 700 ms, y reintenta hasta unos 2 s si el
  tamaño del monitor aún no está disponible.
- **FR-003:** El centrado se hace una sola vez por arranque; si la ventana está
  maximizada, no se mueve.
- **FR-004:** Cambiar de vista más tarde (lanzamiento ↔ IDE) no vuelve a mover
  la ventana.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
