# Especificación 038 — Icono central más grande y oscuro

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

El icono centrado de la pantalla vacía del IDE (spec 036) medía 96 px y se
dibujaba en blanco. El usuario pidió hacerlo 4 veces más grande y cambiar su
color a un tono más oscuro que el fondo.

- **FR-001:** El icono se dibuja con lado 384 px (4 × 96), reducido si el
  espacio disponible es menor (con 16 px de margen mínimo por lado).
- **FR-002:** El icono se tiñe de `#151515`, más oscuro que el fondo del editor
  `#1D1D1D`.
- **FR-003:** Sigue centrado en el espacio disponible y es lo único que se
  muestra en la pantalla vacía.
- **FR-004:** El respaldo vectorial `Icon::VSLogo` se mantiene si falta la
  textura.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
