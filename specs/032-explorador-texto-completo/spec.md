# Especificación 032 — Nombres completos en el Explorador de soluciones

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/explorer.rs`

## Contexto y requisitos

En el Explorador de soluciones los nombres de proyectos y archivos largos se
cortaban a mitad de palabra (por ejemplo «AntaraSoft.D…», «appsettings…») sin
puntos suspensivos ni forma de verlos completos: la lista solo tenía desplazamiento
vertical y cada fila se limitaba al ancho del panel reservando 72 px a la derecha
aunque no hubiera badge.

- **FR-001:** El árbol del explorador permite desplazamiento horizontal y
  vertical (`ScrollArea::both`).
- **FR-002:** El ancho del contenido es el mayor entre el ancho del panel y la
  fila más larga (sangría + chevron + icono + texto medido + badge), de modo que
  los nombres completos se pueden ver desplazándose en horizontal.
- **FR-003:** Cada fila ocupa todo el ancho del contenido para que la selección
  y el hover cubran la fila completa.
- **FR-004:** Solo se reservan 72 px a la derecha cuando la fila tiene badge o
  aviso; en el resto basta con 8 px.
- **FR-005:** Al pasar el ratón por cualquier nodo se muestra su nombre completo
  como ayuda emergente (en archivos se mantiene la ruta completa).
- **FR-006:** El resto de la ventana (cabecera, búsqueda, banner, menú
  contextual) no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
