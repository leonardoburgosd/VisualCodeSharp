# Especificación 025 — Guías de sangría alineadas en el editor

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/editor.rs`

## Contexto y requisitos

Al abrir archivos de código, las líneas verticales de sangría del editor se
veían pegadas al texto de cada línea (en la columna exacta de la primera
letra), desplazadas un nivel respecto de la sangría y cortadas en cada línea.
El usuario pidió que se vean alineadas y continuas como en VS Code.

- **FR-001:** Una línea con sangría de `N` columnas muestra una guía vertical en
  cada columna de sangría anterior a `N` (0, 4, 8… siempre que sea menor que
  `N`), nunca en la columna donde empieza su propio texto.
- **FR-002:** Cada guía se dibuja centrada en la celda de la columna
  (`text_x + col * ancho_carácter + ancho_carácter / 2`), de modo que queda
  alineada con las columnas del texto monoespaciado.
- **FR-003:** Los tramos de filas consecutivas se unen formando líneas
  continuas; las líneas en blanco heredan la sangría del bloque siguiente (o
  de la línea anterior si no hay siguiente) para no cortar la guía.
- **FR-004:** Las guías usan un gris neutro tenue
  (`rgba(136, 136, 136, 0.4)`) acorde a los fondos grises del IDE.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
