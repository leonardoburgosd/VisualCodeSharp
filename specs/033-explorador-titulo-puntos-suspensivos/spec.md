# Especificación 033 — Título del Explorador con puntos suspensivos

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/explorer.rs`

## Contexto y requisitos

Cuando el panel del Explorador de soluciones es estrecho, el título
«Explorador de soluciones» se dibujaba encima de los botones de la derecha
(contraer, actualizar y más acciones), como se ve en la imagen.

- **FR-001:** Si el título no cabe en el ancho disponible (el panel menos
  88 px reservados para los tres botones de la cabecera), se recorta y termina
  con «…» (tres puntos).
- **FR-002:** El título nunca se dibuja encima de los botones ni amplía la
  cabecera; el texto que no cabe se oculta y el ancho reservado evita el solape.
- **FR-003:** Cuando el título cabe completo, se muestra sin cambios.
- **FR-004:** El resto del Explorador (búsqueda, banner, árbol con
  desplazamiento horizontal, menú contextual) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
