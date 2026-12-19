# Especificación 020 — Icono de la barra de tareas con el logotipo «VCS»

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/assets/icon.png`

## Contexto y requisitos

El usuario pidió cambiar el icono del programa en la barra de tareas
(`crates/app/assets/icon.png`, incrustado en `main.rs` con `APP_ICON_PNG` y
aplicado con `viewport.with_icon`) por el logotipo «VCS» de `icon.png`.

- **FR-001:** `crates/app/assets/icon.png` pasa a ser un PNG RGBA de 256×256
  con el logotipo «VCS» de `icon.png` escalado proporcionalmente (236 px de
  ancho, centrado y con fondo transparente).
- **FR-002:** El trazo usa el color claro `#F2EEFF` (la misma versión del
  logotipo que la cabecera de inicio), porque el azul oscuro original no se
  distingue sobre la barra de tareas oscura de Windows.
- **FR-003:** La cabecera de la ventana de inicio sigue usando
  `launch_logo.png` y no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
