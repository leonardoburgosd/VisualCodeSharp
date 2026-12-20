# Especificación 042 — Puntos suspensivos en la búsqueda del Explorador

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/explorer.rs`

## Contexto y requisitos

Cuando el panel del Explorador de soluciones es estrecho, el texto de ayuda
«Buscar en el Explorador de soluciones» se cortaba a mitad de palabra
(«Buscar en el Explorador de solucio…») sin mostrar puntos suspensivos. El
usuario pidió que también termine en tres puntos cuando no alcanza.

- **FR-001:** El texto de ayuda del campo de búsqueda se recorta con el mismo
  criterio que el título del Explorador (`ellipsize`), usando la fuente del
  campo (11,5 px) y el ancho disponible del texto.
- **FR-002:** Si no cabe, termina en «…» y nunca se corta a mitad de palabra.
- **FR-003:** Si cabe completo, se muestra el texto completo.
- **FR-004:** El valor escrito por el usuario, el icono de búsqueda y el botón
  de limpiar no cambian.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
