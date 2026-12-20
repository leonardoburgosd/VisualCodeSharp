# Especificación 028 — Ajustes de la cabecera de inicio y botones de ventana

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/launch.rs`

## Contexto y requisitos

En la ventana de inicio, la barra de título superior se veía separada del
contenido por una línea oscura. Además, el logo «VCS», el nombre «Visual Studio
Sharp» y la versión quedaban demasiado abajo. El usuario pidió:

- **FR-001:** Eliminar la línea oscura que separa la barra de título de la
  ventana de inicio (sin borde ni línea separadora en `show_launch_titlebar`).
- **FR-002:** Subir el logo, el nombre y la versión de la aplicación 14 px
  (margen superior del panel de inicio de 20 a 6 px y espacio tras la cabecera
  de 18 a 32 px).
- **FR-003:** El resto del contenido de la ventana de inicio no se mueve: la
  suma margen superior + cabecera + espacio es la misma que antes (66 px).
- **FR-004:** Los iconos de minimizar, maximizar/restaurar y cerrar son un 40 %
  más pequeños (de 12 a 7,2 px), manteniendo el tamaño de los botones (45×26
  px).

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
