# Especificación 056 — Marca visible «Visual Code Sharp» en toda la interfaz

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** textos visibles de la app (`crates/app/src/main.rs`, `crates/app/src/app.rs`)

## Contexto y requisitos

Al pasar el puntero sobre el icono de la barra de tareas, Windows mostraba el
texto «Visual Studio 2026 — Visual Code Sharp». El usuario pidió buscar todos
los lugares donde aparezca «Visual Studio 2026» y cambiarlo por «Visual Code
Sharp».

- **FR-001:** El título de la ventana (que Windows usa en la barra de tareas y
  en su ayuda emergente) es «Visual Code Sharp».
- **FR-002:** Todos los textos visibles de la app que mostraban «Visual Studio
  2026» pasan a mostrar «Visual Code Sharp»: título de ventana, log de inicio,
  «Acerca de», barra de estado, menú Ayuda, pantalla vacía del IDE, cabecera de
  diálogos y pie del panel de Git.
- **FR-003:** Las referencias a Visual Studio 2026 en comentarios, documentos de
  diseño y especificaciones históricas que describen la inspiración visual se
  mantienen, porque no forman parte de la interfaz del programa.

## Criterios de aceptación

- **AC-001:** Ningún texto visible de la app contiene «Visual Studio 2026».
- **AC-002:** La ventana de la app informa el título «Visual Code Sharp» y la
  barra de tareas muestra ese nombre al pasar el puntero.
- **AC-003:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-004:** `specs/README.md` está actualizado y el MSI se regenera con el
  nuevo ejecutable.
