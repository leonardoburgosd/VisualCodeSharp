# Especificación 026 — Pestañas redondeadas estilo VS Code

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/theme.rs`

## Contexto y requisitos

Las pestañas de archivos del editor tienen un diseño plano con puntas: la
pestaña activa lleva una línea morada arriba y todas usan separadores
verticales rectos. El usuario pidió un diseño suave con esquinas redondeadas
como en la segunda imagen de referencia (VS Code).

- **FR-001:** Cada pestaña se dibuja con las esquinas superiores redondeadas
  (radio 7 px) y las inferiores rectas.
- **FR-002:** La pestaña activa usa el mismo color que el fondo del editor
  (`TAB_ACTIVE_BG = #1D1D1D`) para fundirse con el área de código; se elimina
  la línea morada superior y el separador lateral.
- **FR-003:** Las pestañas inactivas usan un gris ligeramente más claro que la
  barra (`TAB_IDLE_BG = #252525`, nuevo) y al pasar el ratón `HOVER` (`#333333`).
  Se eliminan los separadores verticales entre pestañas.
- **FR-004:** Icono, nombre, indicador de cambios sin guardar, botón de cerrar
  y menú contextual no cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
