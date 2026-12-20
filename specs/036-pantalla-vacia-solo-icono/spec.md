# Especificación 036 — Pantalla vacía del IDE con solo el icono

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En el IDE, cuando no hay ningún archivo abierto, el área central mostraba el
nombre y la ruta de la solución, la lista de proyectos, «Acciones rápidas» y
textos de ayuda. El usuario pidió que en esa pantalla se muestre solo el icono
de la aplicación (`icon.png`) centrado en el espacio disponible y que se
elimine todo lo demás.

- **FR-001:** Sin archivos abiertos, el área central (entre el Explorador y el
  panel inferior) muestra únicamente el icono de la app cargado desde
  `crates/app/assets/icon.png`.
- **FR-002:** El icono queda centrado en el espacio disponible, con un tamaño
  de 96 px y margen mínimo de 16 px respecto a los bordes; se reduce si el
  espacio es menor.
- **FR-003:** No se muestran nombre de solución, ruta, lista de proyectos,
  acciones rápidas ni textos de ayuda.
- **FR-004:** Si la textura no se pudiera cargar, se dibuja el logotipo «VCS»
  vectorial como respaldo.
- **FR-005:** El resto del IDE (pestañas cuando hay archivos abiertos,
  Explorador de soluciones, menús, barra de estado y paneles) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
