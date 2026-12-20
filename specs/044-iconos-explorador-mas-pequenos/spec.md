# Especificación 044 — Iconos más pequeños en el Explorador

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/explorer.rs`, `crates/app/src/icons.rs`

## Contexto y requisitos

El usuario pidió reducir el tamaño de los iconos del Explorador de soluciones
(en la cabecera se ven grandes los botones de contraer, actualizar y más
acciones).

- **FR-001:** Nuevo botón compacto `icons::compact_button`: área de 18×18 px y
  glifo de 11 px, con el mismo comportamiento (clic, hover, tooltip) que
  `small_button`.
- **FR-002:** La cabecera del Explorador usa `compact_button` para «Actualizar»
  y «Contraer todo», y el botón «Más acciones» pinta su glifo de 9,5 px. El
  ancho reservado para los controles baja de 88 a 78 px.
- **FR-003:** Icono de búsqueda 11,5 px (antes 13), botón de limpiar 8 px
  (antes 10), icono de advertencia del banner 12 px (antes 14).
- **FR-004:** En el árbol, chevron 12 px con glifo de 6 px (antes 14 y 10),
  icono de archivo/carpeta/paquete 13,5 px (antes 16) y marca de advertencia
  11,5 px (antes 13).
- **FR-005:** El resto de la interfaz y los tamaños de `small_button` no
  cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
