# Especificación 082 - Parpadeo estable del caret al hacer scroll

- **Estado:** Implementada (pendiente de artefactos)
- **Fecha:** 2026-12-30
- **Ámbito:** `crates/app/src/editor.rs`
- **Relación con otras especificaciones:** corrige FR-002 y FR-003 de la
  spec 039 (`039-caret-parpadeo-puntero-texto`).

## 1. Contexto y problema

El caret del editor debe parpadear a ritmo constante: unos 530 ms visible y
otros 530 ms oculto. Al mover la rueda del ratón o hacer scroll, sin embargo, el
parpadeo se acelera o titila de forma irregular.

El cálculo de visibilidad usaba `ui.input(|i| !i.events.is_empty())` para
deducir si el usuario estaba escribiendo. Cualquier evento de entrada (rueda del
ratón, movimiento del puntero, foco de ventana, etc.) activaba esa condición y
forzaba el caret visible durante ese fotograma. Como durante el scroll los
eventos llegan de forma intermitente y la fase temporal sigue cambiando entre
fotograma y fotograma, el caret alterna visible/oculto mucho más rápido de lo
normal.

## 2. Objetivos y no objetivos

### Objetivos

- Mantener el ciclo de parpadeo de ~530 ms visible / ~530 ms oculto aunque se
  haga scroll o se mueva el ratón.
- Considerar solo la actividad de teclado o edición de texto como «tecleo».
- Al teclear, reiniciar la fase de parpadeo para que el caret se vea al instante
  y permanezca visible el primer intervalo completo, sin saltos.

### Fuera de alcance

- Cambiar el ritmo de parpadeo, el grosor, el color o el alto del caret.
- Cambiar el comportamiento del caret sin foco.
- Cambiar el scroll, el zoom o los atajos del editor.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que el caret siga parpadeando a ritmo constante
  mientras hago scroll para no perder la noción de dónde está el cursor.
- **US-2:** Como usuario quiero que el caret se muestre de inmediato al escribir
  o pulsar una tecla para seguir mis ediciones sin esperas.

## 4. Requisitos funcionales

### FR-001 - Parpadeo independiente del ratón y del scroll

El ciclo visible/oculto del caret (~530 ms cada fase) no cambia cuando el
usuario hace scroll con la rueda, arrastra la barra de desplazamiento o mueve el
puntero sobre el editor.

**Criterios de aceptación**

- Los eventos `MouseWheel`, `PointerMoved`, `PointerButton`, `Touch`, `Zoom` y
  de foco/ventana no cuentan como actividad de tecleo ni reinician la fase.

### FR-002 - Actividad de teclado y edición

Solo los eventos de teclado o edición de texto (`Text` no vacío, `Paste`,
`Cut`, `Copy` y `Key` con `pressed: true`) cuentan como actividad que mantiene
visible el caret.

**Criterios de aceptación**

- Un evento de teclado con el editor enfocado reinicia la fase de parpadeo.
- Los eventos de ratón/rueda con el editor enfocado no la reinician.

### FR-003 - Reinicio de fase al teclear

Al detectar actividad de teclado o edición con el editor enfocado, la fase de
parpadeo toma ese instante como origen: el caret permanece visible durante
~530 ms y después alterna oculto/visible cada ~530 ms.

**Criterios de aceptación**

- Un tiempo transcurrido desde la última actividad en `[0, 530 ms)` muestra el
  caret; en `[530, 1060 ms)` lo oculta; vuelve a mostrarlo a partir de 1060 ms.
- Sin actividad de teclado registrada, la fase se ancla al tiempo de la
  aplicación como hasta ahora.

### FR-004 - Sin foco

El editor sin foco sigue dibujando el contorno del caret inactivo; no cambian su
posición, alto ni color.

**Criterios de aceptación**

- La lógica de foco y del contorno inactivo no se modifica.

## 5. Requisitos no funcionales

- Sin dependencias nuevas.
- La lógica de decisión se extrae en funciones puras y testeables.
- Se mantiene el repintado periódico (`request_repaint_after(60 ms)`) para que
  el parpadeo continúe sin interacción.

## 6. Casos límite y manejo de errores

- Si el reloj reporta un tiempo anterior a la última actividad, el tiempo
  transcurrido se satura a 0 y el caret permanece visible.
- Si nunca se ha pulsado una tecla, la fase usa el tiempo absoluto como antes.
- El instante de la última actividad es un dato temporal de egui, por lo que no
  se persiste entre ejecuciones.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` termina sin errores.
- **AC-002:** `cargo test --workspace` termina sin errores e incluye pruebas de
  `is_typing_event` y de la fase de visibilidad del caret.
- **AC-003:** `README.md` y `specs/README.md` reflejan la corrección.
- **AC-004:** Artefactos de la versión generados según `AGENTS.md`.

## 8. Preguntas abiertas

- Ninguna.
