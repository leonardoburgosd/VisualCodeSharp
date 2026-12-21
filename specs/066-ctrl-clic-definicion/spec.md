# Especificación 066 — Ctrl+clic para ir a la definición

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/editor.rs`, `crates/app/src/app.rs`
- **Relación con otras especificaciones:** usa la solicitud `textDocument/definition` de la spec 002.

## 1. Contexto y problema

Para abrir la definición de una clase o función había que poner el cursor
sobre el símbolo y pulsar F12. El usuario quiere el comportamiento de Visual
Studio: con Ctrl pulsado sobre una clase, función u otro identificador, el
puntero cambia a una mano y un clic abre la pestaña del archivo donde está la
definición.

## 2. Objetivos

- Mostrar el puntero de mano al mantener Ctrl sobre una palabra del código.
- Al hacer Ctrl+clic sobre esa palabra, pedir a Roslyn su definición y abrir el
  archivo en una pestaña, saltando a la línea y columna de la definición.
- No cambiar el puntero ni el comportamiento cuando Ctrl no está pulsado.

### Fuera de alcance

- Resaltar el símbolo bajo el puntero.
- Consultar a Roslyn solo al pasar el ratón (requiere una petición asíncrona por
  cada movimiento).
- Ctrl+clic sobre metadatos o símbolos externos (se informa en la barra de
  estado, como con F12).

## 3. Requisitos funcionales

### FR-001 — Puntero de mano con Ctrl

- Con Ctrl pulsado, si el puntero está sobre un carácter de palabra del área de
  texto (no sobre el margen ni sobre una lente de referencias), se muestra
  `CursorIcon::PointingHand`.
- Sin Ctrl, el puntero sigue siendo el cursor de texto.

### FR-002 — Puntero y clic

- Al hacer Ctrl+clic sobre una palabra, el cursor se coloca al inicio de la
  palabra, se enfoca el editor y la app ejecuta la misma solicitud de
  definición que F12 (`textDocument/definition`).
- La respuesta abre la pestaña del archivo (si ya está abierta, la activa) y
  coloca el cursor y la selección en la definición.
- Ctrl+clic sobre espacio en blanco o signos conserva el comportamiento normal
  de colocar el cursor.

## 4. Criterios de aceptación

- **AC-001:** `word_at` devuelve los límites correctos de un identificador y `None` fuera de él (prueba unitaria en `editor.rs`).
- **AC-002:** `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp` pasan.
- **AC-003:** Los artefactos `0.9.0` se generan y se anotan en `tasks.md`.
