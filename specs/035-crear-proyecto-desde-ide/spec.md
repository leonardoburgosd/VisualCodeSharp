# Especificación 035 — Crear proyecto desde el IDE sin cerrar el actual

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/launch.rs`

## Contexto y requisitos

Al elegir **Nuevo proyecto** en el IDE, la app cambiaba a la ventana de inicio
(cerrando visualmente el proyecto abierto) para mostrar el modal y, al crear,
reemplazaba la solución abierta. El usuario pidió que el modal aparezca sobre
la pantalla actual y que, al crear el proyecto, se abra una segunda instancia
del programa con el proyecto nuevo y su código, manteniendo abierto el
proyecto en el que estaba trabajando.

- **FR-001:** **Nuevo proyecto** en el IDE muestra el modal «Crear un proyecto»
  encima de la pantalla actual, sin cambiar a la vista de inicio ni cerrar la
  solución, los documentos ni el código abierto.
- **FR-002:** Cancelar o cerrar el modal lo oculta y deja la pantalla del IDE
  y el proyecto actual intactos.
- **FR-003:** Al crear el proyecto desde el IDE, la app ejecuta los mismos pasos
  que ya usaba (`dotnet new`, crear solución y agregar el proyecto) sin cambiar
  de vista ni reemplazar la solución actual.
- **FR-004:** Al terminar de crear el proyecto, se lanza una segunda instancia
  del ejecutable con la ruta de la solución (o del `.csproj`) como argumento,
  que abre el proyecto nuevo con su código en su propia ventana.
- **FR-005:** La instalación actual mantiene su solución, sus documentos, su
  pestaña activa y su estado; solo se registra el mensaje en Salida y en la
  barra de estado.
- **FR-006:** Si no se puede lanzar la segunda instancia, se muestra el error en
  Salida y en la barra de estado sin afectar al proyecto actual.
- **FR-007:** Crear un proyecto desde la ventana de inicio conserva el
  comportamiento anterior: abre el proyecto nuevo en esa misma ventana.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
