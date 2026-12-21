# Especificación 065 — Ajuste del ancho del buscador flotante

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/find.rs`
- **Relación con otras especificaciones:** corrige el diseño del widget de la spec 062.

## 1. Contexto y problema

El cuadro del buscador flotante se veía más ancho por el lado derecho que por el
izquierdo. Las filas no llenaban el ancho fijo del marco:

- En la primera fila se reservaban 78 px para el recuento aunque no hubiera
  texto de búsqueda, y el cálculo contaba dos veces el botón de alternar.
- En la fila de reemplazo el ancho reservado para los botones era menor que su
  ancho real (texto más relleno).
- El selector de ámbito tenía un ancho máximo de 150 px y dejaba espacio libre
  a la derecha.

## 2. Objetivos

- Que cada fila del buscador ocupe el ancho interior completo del cuadro.
- Que el margen derecho del cuadro sea igual al izquierdo (8 px) sin cambiar el
  ancho total del cuadro.

### Fuera de alcance

- Cambiar la posición, el tamaño máximo ni los colores del buscador.
- Cambiar la lógica de búsqueda o reemplazo.

## 3. Requisitos funcionales

### FR-001 — Fila de búsqueda

- El campo de búsqueda ocupa el ancho interior menos el botón de alternar, los
  tres iconos de acción, los espacios y el ancho real del recuento solo cuando
  el recuento se muestra.

### FR-002 — Fila de reemplazo

- El campo de reemplazo ocupa el ancho interior menos los botones
  «Reemplazar» y «Todo» con su relleno real y los espacios.

### FR-003 — Fila de opciones

- El selector de ámbito ocupa todo el ancho que queda a la derecha de los
  botones de opciones.

## 4. Criterios de aceptación

- **AC-001:** En el estado vacío (sin recuento), el campo de búsqueda y los iconos llegan hasta el margen derecho de 8 px.
- **AC-002:** Con texto de búsqueda y recuento, el recuento queda junto al borde derecho.
- **AC-003:** Con el reemplazo visible, los botones no se salen del cuadro.
- **AC-004:** `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp` pasan.
- **AC-005:** Los artefactos `0.8.0` se generan y se anotan en `tasks.md`.
