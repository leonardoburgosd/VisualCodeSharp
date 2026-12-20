# Especificación 040 — Caret pegado al texto

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/editor.rs`

## Contexto y requisitos

El caret se dibujaba en `text_x + columna * char_w`, con `char_w` tomado de
`glyph_width('M')`, que no coincidía con el avance real del texto dibujado.
Al avanzar la línea, el error se acumulaba y el caret quedaba separado del
final del texto (como en la imagen).

- **FR-001:** El ancho de carácter para columnas, selección, diagnósticos y
  desplazamiento horizontal se obtiene midiendo 10 «M» con la misma fuente del
  editor (`layout_no_wrap`), no con `glyph_width`.
- **FR-002:** La posición X del caret se calcula midiendo el ancho real del
  prefijo de la línea desde la columna 0 hasta la columna del cursor con la
  misma fuente y tamaño, de modo que el caret queda inmediatamente después del
  texto.
- **FR-003:** El desplazamiento automático para mantener visible el caret usa
  esa misma posición X.
- **FR-004:** El resto del editor no cambia (parpadeo, alto del caret, puntero,
  resaltado y guías).

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
