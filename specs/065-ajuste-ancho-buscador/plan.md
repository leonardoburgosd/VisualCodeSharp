# Plan técnico 065 — Ajuste del ancho del buscador flotante

- **Especificación:** `specs/065-ajuste-ancho-buscador/spec.md`
- **Estado:** Verificada

## Enfoque

- Medir el texto con `ui.fonts(...).layout_no_wrap(...)` usando el mismo tamaño
  de fuente que se dibuja.
- Fila 1: restar del ancho interior solo los cuatro botones de 20 px, los
  espacios y el ancho medido del recuento cuando existe.
- Fila 2: restar los botones «Reemplazar» y «Todo» con su relleno de 16 px
  (8 px por lado).
- Fila 3: usar `ui.available_width()` para el selector de ámbito.

## Cambios

- `crates/app/src/find.rs`: cálculo de anchos en las tres filas.
- `Cargo.toml`: versión `0.8.0`.
- `specs/065-ajuste-ancho-buscador/`, `specs/README.md`.
