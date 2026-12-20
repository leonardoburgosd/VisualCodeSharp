# Especificación 039 — Puntero de texto, cursor parpadeante y alto del caret

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/editor.rs`

## Contexto y requisitos

Al pasar el ratón por un archivo abierto en el editor, el puntero no indicaba
que se puede escribir; además el cursor de texto (caret) no parpadeaba y era un
poco más alto que el texto. El usuario pidió:

- **FR-001:** Sobre el área de edición de código el puntero del ratón toma la
  forma de I latina (`CursorIcon::Text`).
- **FR-002:** El caret del editor parpadea constantemente mientras el editor
  tiene el foco: visible ~530 ms y oculto ~530 ms, con repintados periódicos
  para que el parpadeo continúe sin interacción.
- **FR-003:** Mientras se escribe o se pulsa una tecla, el caret se muestra
  siempre para no perderlo durante el parpadeo.
- **FR-004:** El alto del caret es igual al alto del texto (`row_height` de la
  fuente, sin los 3 px extra de la fila) y queda centrado verticalmente en la
  fila; el ancho se mantiene en 2 px.
- **FR-005:** Sin foco, el contorno del caret mantiene el alto nuevo.
- **FR-006:** El resto del editor (resaltado, guías de sangría, selección,
  autocompletado y atajos) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
