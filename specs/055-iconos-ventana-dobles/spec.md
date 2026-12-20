# Especificación 055 — Iconos de Minimizar, Maximizar y Cerrar al doble de tamaño

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs` (controles de ventana de la barra de título)

## Contexto y requisitos

El usuario pidió que los iconos de Minimizar, Maximizar/Restaurar y Cerrar se
vean al doble de grandes en todas las ventanas donde se usen. En la barra de
título personalizada se dibujan con un tamaño de 7,2 px (reducido un 40 %
respecto a 12 px).

- **FR-001:** Los iconos de Minimizar, Maximizar/Restaurar y Cerrar se dibujan
  al doble de su tamaño anterior: 14,4 px en lugar de 7,2 px.
- **FR-002:** El cambio aplica a todas las barras de título que usan los
  controles de ventana: la del IDE y la de la ventana de inicio.
- **FR-003:** El tamaño de los botones (ancho 45 px, alto de la barra 26 px),
  el orden, los colores, el hover, las acciones y las ayudas emergentes no
  cambian.

## Criterios de aceptación

- **AC-001:** `window_button` pinta el icono en un rectángulo centrado de
  14,4 × 14,4 px y todas las ventanas usan esa misma función.
- **AC-002:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-003:** `specs/README.md` está actualizado.
