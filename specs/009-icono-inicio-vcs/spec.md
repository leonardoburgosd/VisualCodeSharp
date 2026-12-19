# Especificación 009 — Logotipo «VCS» en la cabecera de la ventana de inicio

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/launch.rs`, `crates/app/src/app.rs`, `crates/app/src/main.rs`, `crates/app/assets/launch_logo.png`

## 1. Contexto y problema

La cabecera de la ventana de inicio (página **Introducción**) muestra a la
izquierda el icono morado de la app (`crates/app/assets/icon.png`). El usuario
quiere sustituir ese icono, solo en esa pantalla, por la imagen `icon.png` de la
raíz del repositorio (logotipo «VCS» entre ángulos, 1494×474).

## 2. Objetivos y no objetivos

### Objetivos

- Mostrar el logotipo «VCS» en la cabecera de la ventana de inicio.
- Mantener la proporción ancha del logotipo (sin deformarlo).
- Conservar el icono morado para la ventana, la barra de tareas y el resto de la app.

### Fuera de alcance

- Cambiar el icono de la ventana o de la barra de tareas.
- Cambiar el logotipo vectorial de la barra de menús del IDE.
- Modificar textos, versiones ni el resto de la ventana de inicio.

## 3. Requisitos funcionales

- **FR-001:** La cabecera de la ventana de inicio muestra el logotipo «VCS» a la
  izquierda de «Visual Studio Sharp».
- **FR-002:** El logotipo se dibuja con 28 px de alto y ancho proporcional
  (≈88 px). Si el PNG no se puede decodificar, la cabecera se dibuja sin
  logotipo y sin pánico.
- **FR-003:** La textura se carga una sola vez en `App::new`.
- **FR-004:** El logotipo original es azul muy oscuro sobre fondo transparente,
  ilegible sobre el fondo morado de la ventana. El recurso incrustado
  (`crates/app/assets/launch_logo.png`) conserva la forma y el canal alfa del
  original, con el trazo en color claro `#F2EEFF`.

## 4. Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` y `README.md` están actualizados.
