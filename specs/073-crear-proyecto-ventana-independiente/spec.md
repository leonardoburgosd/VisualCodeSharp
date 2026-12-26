# Especificación 073 — «Crear un proyecto» desde el inicio en una ventana independiente

- **Estado:** Verificada
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/launch.rs`, `README.md`, `specs/README.md` y artefactos de la versión `0.19.0`
- **Relación con otras especificaciones:** corrige el diálogo de creación de la spec 035 (que se mantiene igual desde el IDE) y la pestaña de inicio de la spec 052.

## 1. Contexto y problema

Al pulsar **Crear un proyecto** en la ventana de inicio, el diálogo «Crear un
proyecto» se muestra como un modal dentro de esa misma ventana. El usuario
quiere que ese diálogo se abra como una **ventana independiente** del sistema
operativo (con su barra de título, movimiento y cierre propios), dejando la
ventana de inicio visible detrás.

## 2. Objetivos y no objetivos

### Objetivos

- Al pulsar **Crear un proyecto** (o `Ctrl+N`) en la ventana de inicio, abrir
  «Crear un proyecto» en una ventana nativa independiente.
- Mantener el aspecto, los campos, las plantillas, la validación y el resultado
  actuales del diálogo.
- Cerrar la ventana con su botón de cierre, `Esc`, **Cancelar** o la equis, sin
  afectar a la ventana de inicio.
- Al pulsar **Crear**, cerrar la ventana independiente y abrir el proyecto
  nuevo en la ventana principal, como hasta ahora.
- Mantener como modal el diálogo cuando se abre desde el menú del IDE
  (**Archivo → Nuevo proyecto**, `Ctrl+Shift+N`).

### Fuera de alcance

- Cambiar el diálogo modal de **Clonar un repositorio**.
- Cambiar la lógica de creación de proyectos (`dotnet new`, solución, etc.).
- Añadir dependencias nuevas: se usan los viewports de `egui`/`eframe` ya
  incluidos.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que «Crear un proyecto» desde el inicio se abra
  en su propia ventana para moverla, superponerla o cerrarla como cualquier
  ventana del sistema.
- **US-2:** Como usuario quiero que la ventana de inicio siga visible detrás y
  que, al crear el proyecto, la ventana independiente se cierre y el proyecto
  se abra en la ventana principal.

## 4. Requisitos funcionales

### FR-001 — Ventana independiente desde el inicio

- **Crear un proyecto** y `Ctrl+N` en la ventana de inicio abren una ventana
  nativa separada (`egui::ViewportBuilder` + `show_viewport_immediate`) con
  título «Crear un proyecto», icono de la app, tamaño inicial 860×700, tamaño
  mínimo 820×640 y redimensionable.
- La ventana de inicio se sigue dibujando detrás y no responde a los atajos
  de teclado mientras la ventana de creación está abierta.
- En plataformas donde los viewports múltiples no estén disponibles
  (`ViewportClass::Embedded`), se usa el modal actual como alternativa.

### FR-002 — Contenido y comportamiento conservados

- El contenido es el mismo: cabecera con título y botón de cierre, subtítulo,
  lista de plantillas, formulario (nombre del proyecto, ubicación, nombre de
  la solución, casilla de mismo directorio, plataforma de destino), aviso de
  MAUI, errores de validación y pie con nota y botones **Cancelar** y
  **Crear**.
- La validación y la construcción de `CreateProjectRequest` se comparten con
  el modal del IDE mediante una función común (`build_create_request`).

### FR-003 — Cierre y creación

- **Cancelar**, el botón de cerrar, `Esc` o el botón de cierre del sistema
  cierran la ventana independiente y ponen `LaunchState::create_open` en
  `false`, sin tocar la ventana de inicio.
- **Crear** con datos válidos cierra la ventana independiente, devuelve
  `LaunchAction::CreateProject` y la ventana principal abre el proyecto nuevo.
- **Crear** con datos inválidos mantiene la ventana abierta y muestra el error
  en ella.
- `LaunchState::open_create_dialog` sigue reiniciando el formulario al abrir.

### FR-004 — Modal del IDE sin cambios

- Cuando `launch.create_open` se activa desde el IDE, se sigue mostrando
  `launch::show_create_dialog` como modal sobre la vista actual.

### FR-005 — Documentación, versión y artefactos

- `README.md` menciona que «Crear un proyecto» desde la ventana de inicio abre
  una ventana independiente.
- `specs/README.md` incluye esta especificación.
- La versión del espacio de trabajo sube a `0.19.0`.
- Se generan los instaladores y paquetes de actualización `0.19.0` de Windows
  y Linux.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- Textos en español, UTF-8 sin BOM.
- El código compila sin errores ni avisos y las pruebas existentes siguen en
  verde.
- El comportamiento es consistente en Windows y Linux (viewports nativos de
  `egui-winit`).

## 6. Casos límite y manejo de errores

- **Backend sin viewports múltiples:** se recurre al modal actual.
- **Cerrar la ventana con el botón del sistema:** se detecta
  `close_requested`, se limpia `create_open` y se cierra el viewport.
- **Pulsar `Ctrl+N` o interactuar con la ventana de inicio con la ventana de
  creación abierta:** no reinicia el formulario ni lanza otra acción.
- **Ubicación inexistente o nombre inválido:** la ventana permanece abierta
  con el mensaje de error.
- **Error al crear el proyecto:** se gestiona en la ventana principal con el
  flujo existente (`start_project_create`).

## 7. Criterios de aceptación de la iteración

- **AC-001:** En la ventana de inicio, **Crear un proyecto** abre una ventana
  del sistema independiente con el diálogo; la ventana de inicio queda visible
  detrás.
- **AC-002:** La ventana independiente tiene título, icono, se puede mover y
  redimensionar, y se cierra con **Cancelar**, `Esc`, el botón de cerrar o el
  botón de cierre del sistema.
- **AC-003:** Al crear un proyecto válido se cierra la ventana independiente
  y el proyecto se abre en la ventana principal.
- **AC-004:** **Archivo → Nuevo proyecto** en el IDE sigue abriendo el modal
  sobre el IDE.
- **AC-005:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-006:** Smoke de UI: abrir «Crear un proyecto» desde el inicio y
  comprobar que es una ventana separada y que se cierra correctamente.
- **AC-007:** Se generan los artefactos `0.19.0` de Windows y Linux, se
  actualiza la documentación y la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
