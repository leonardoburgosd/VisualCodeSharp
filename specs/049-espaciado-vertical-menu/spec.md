# Especificación 049 — Más espacio arriba y abajo del texto del menú

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

El usuario pidió que el espacio superior e inferior del texto de la barra de
menús del IDE sea el doble.

- **FR-001:** El relleno vertical de cada opción de menú pasa de 3 a 6 px
  (`button_padding = (8, 6)`).
- **FR-002:** La píldora de cada opción pasa de 22 a 28 px de alto
  (`interact_size.y`).
- **FR-003:** La barra de menús del IDE pasa de 26 a 34 px de alto
  (`MENU_BAR_HEIGHT`) para alojar las opciones con margen arriba y abajo.
- **FR-004:** Los botones de ventana (minimizar, maximizar, cerrar) se adaptan
  al alto de la barra en la que están; en la ventana de inicio mantienen 26 px.
- **FR-005:** El resto de la barra (logotipo, menús desplegables, búsqueda,
  barra de herramientas) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
