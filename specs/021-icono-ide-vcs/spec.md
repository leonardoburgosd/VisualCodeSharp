# Especificación 021 — Logotipo «VCS» en la barra de menús del IDE

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En la segunda pantalla (el IDE), la esquina izquierda de la barra de menús
muestra el logotipo morado vectorial de Visual Studio. El usuario pidió
reemplazarlo por el logotipo «VCS» de `icon.png` (el mismo de la ventana de
inicio).

- **FR-001:** La barra de menús del IDE dibuja la textura `launch_logo`
  (`launch_logo.png`, logotipo «VCS» claro derivado de `icon.png`) en lugar de
  `Icon::VSLogo`.
- **FR-002:** El logotipo se muestra con 18 px de alto y ancho proporcional
  (≈57 px), alineado a la izquierda antes del menú «Archivo».
- **FR-003:** Si la textura no estuviera disponible, se mantiene el dibujo
  vectorial como respaldo. El resto de iconos del IDE no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
