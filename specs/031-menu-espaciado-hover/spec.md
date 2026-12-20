# Especificación 031 — Espaciado y fondo al pasar el ratón en el menú

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/theme.rs`

## Contexto y requisitos

Las opciones de la barra de menús del IDE (Archivo, Editar, Ver…) quedaban
muy juntas y al pasar el ratón el fondo gris ocupaba toda la altura de la
barra con esquinas casi rectas. El usuario pidió que se vean como en la imagen
de referencia (estilo VS Code): más espaciado entre opciones y un fondo suave
redondeado solo alrededor de la opción activa.

- **FR-001:** Cada opción de menú tiene un área de 22 px de alto (en vez de
  26 px), centrada verticalmente en la barra, con 8 px de relleno horizontal y
  3 px verticales alrededor del texto.
- **FR-002:** Hay 4 px de separación adicional entre opciones del menú.
- **FR-003:** En reposo, el texto de las opciones es gris tenue
  (`MENU_TEXT = #A8A8A8`) sin fondo.
- **FR-004:** Al pasar el ratón, la opción muestra una píldora redondeada
  (radio 5 px) con fondo `MENU_ITEM_HOVER = #2A2D2E`, sin borde y con el texto
  en claro (`TEXT_BRIGHT`). Al abrir el menú se mantiene el mismo fondo.
- **FR-005:** El resto de botones y menús desplegables de la app no cambian:
  los ajustes visuales se aplican solo al `Ui` de la barra de menús.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
