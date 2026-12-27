# Especificación 080 — Color naranja al ejecutar el proyecto como Visual Studio

- **Estado:** Implementada (pendiente de smoke de UI)
- **Fecha:** 2026-12-27
- **Ámbito:** `crates/app/src/{theme.rs,app.rs}`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** complementa la depuración con DAP
  (spec 077), la ejecución con F5 según el tipo de proyecto (spec 074) y el tema
  claro/oscuro (spec 079).

## 1. Contexto y problema

Cuando Visual Studio ejecuta o depura un proyecto, la ventana muestra un marco
naranja alrededor del área del editor y la barra de estado inferior cambia a
naranja (ver la imagen de referencia). Así el usuario distingue de un vistazo
que el proyecto abierto está en ejecución o en depuración. Visual Code Sharp
solo muestra el texto «Depurando: \<proyecto\>` en la barra de estado, sin
cambio de color ni marco en el editor.

## 2. Objetivos y no objetivos

### Objetivos

- **Marco naranja en el editor:** mientras el proyecto abierto está en
  ejecución o en depuración, el área del editor (pestañas, ruta de navegación y
  lienzo del editor) se rodea con un borde naranja de 2 px, como en Visual
  Studio.
- **Barra de estado naranja:** en ese mismo estado, el fondo de la barra de
  estado inferior pasa a naranja con texto claro y contraste suficiente.
- El color vuelve al tema normal al detener la ejecución o la depuración, o al
  cerrar la solución.
- El cambio de color funciona con el tema oscuro y con el tema claro
  (spec 079), sin cambiar el resaltado de sintaxis ni el resto de paneles.

### Fuera de alcance

- Reproducir la barra de herramientas de depuración de Visual Studio (los
  botones **Continuar**, **Paso sobre**, **Detener**, etc. ya existen en la
  barra actual).
- Cambiar el color del título de la ventana, de la barra de tareas del sistema
  operativo o del icono de la aplicación.
- Colores naranjas para otros estados (compilando, publicando, ejecutando
  pruebas, etc.).
- Resaltar con naranja las líneas con puntos de interrupción o la línea
  detenida: ya se hace en el editor con los colores de la spec 077.

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver un marco naranja en el editor y la barra de
  estado naranja mientras mi proyecto se ejecuta o se depura, para saber sin
  dudas qué ventana está en ejecución.
- **US-2:** Como usuario quiero que ese color desaparezca al detener la
  ejecución, para volver a la apariencia normal del IDE.

## 4. Requisitos funcionales

### FR-001 — Marco naranja del editor

- Mientras el proyecto abierto está **en ejecución o en depuración**, el
  contenedor del editor (la zona que agrupa las pestañas de documentos, la ruta
  de navegación y el editor) se dibuja con un borde interior naranja de 2 px
  (`#E8912D`), visible en los cuatro lados, sin tapar texto ni controles.
- El borde solo se dibuja cuando hay una vista de editor visible (IDE con una
  solución o carpeta abierta o un archivo abierto). En la ventana de inicio o
  en pantallas de diálogo no se dibuja.
- Con el editor sin documento activo (estado vacío del IDE) el marco también
  aparece si el proyecto está en ejecución o en depuración.
- El resto del editor no cambia: fondo, texto, selección, guías, puntos de
  interrupción, línea detenida y colores de sintaxis se mantienen.

### FR-002 — Barra de estado naranja

- Mientras el proyecto abierto está **en ejecución o en depuración**, la barra
  de estado inferior cambia su fondo a naranja
  (`#D97706` en tema oscuro y `#E8912D` en tema claro), con el texto y los
  iconos de la barra en color claro de alto contraste (`#FFFFFF`), y el borde
  superior en naranja más oscuro (`#B45309`).
- El texto de estado muestra **«Depurando: \<proyecto\>»** durante la depuración
  y **«Ejecutando: \<proyecto\>»** durante la ejecución sin depurador (cuando
  hay un trabajo `Run` activo y no hay sesión de depuración).
- Los iconos y enlaces de Git de la derecha, los trabajos en curso con sus
  botones **Cancelar proceso** y el botón **Abrir carpeta** de la publicación
  siguen siendo legibles y clicables sobre el fondo naranja.
- Al detener la ejecución o la depuración, la barra vuelve a los colores del
  tema activo.

### FR-003 — Cuándo se activa el modo naranja

- El modo naranja está activo cuando se cumple alguna de estas condiciones:
  1. Hay una sesión de depuración activa (`debugger` presente), esté detenida
     en un punto de interrupción o en marcha.
  2. Hay un trabajo de ejecución activo (`JobKind::Run`) y no hay sesión de
     depuración.
- El modo naranja se desactiva cuando no se cumple ninguna de las dos
  condiciones, cuando la ejecución termina o se cancela con **Detener**, o al
  cerrar la solución.
- Cambiar entre tema oscuro y tema claro mientras el proyecto se ejecuta
  mantiene el modo naranja con los colores de la nueva paleta.
- Si se ejecuta un proyecto web en el navegador, el modo naranja sigue activo
  mientras el servidor siga ejecutándose como trabajo `Run`.

### FR-004 — Paleta y tema

- Los colores nuevos se definen en `theme.rs` como campos de `Palette`
  paralelos para el tema oscuro y el tema claro; no se usan colores literales
  en los componentes de la interfaz.
- Valores:
  - **Oscuro:** marco y barra `#D97706`, borde `#B45309`, texto `#FFFFFF`.
  - **Claro:** marco y barra `#E8912D`, borde `#B45309`, texto `#FFFFFF`.
- Los colores de sintaxis y el resto de la paleta no cambian.

### FR-005 — Documentación y artefactos

- `README.md` menciona el marco y la barra de estado naranja durante la
  ejecución y la depuración.
- `specs/README.md` incluye esta especificación.
- Al implementar y verificar: subir la versión de `Cargo.toml` y generar los
  instaladores y paquetes de actualización de Windows y Linux con sus
  manifiestos.

## 5. Requisitos no funcionales

- Sin dependencias nuevas; sin llamadas a red.
- Sin bloquear el hilo de UI: el estado se calcula en `update` a partir de los
  campos ya existentes (`debugger` y `runner`).
- El marco se dibuja con primitivas de `egui` (`rect_stroke`) y no altera el
  diseño ni la disposición de los controles.
- Textos en español y UTF-8 sin BOM.

## 6. Casos límite y manejo de errores

- **Ejecución fallida que termina al instante:** al recibir `Finished`, el
  modo naranja se apaga en el mismo frame en que desaparece el trabajo activo.
- **Depuración y ejecución a la vez:** el modo naranja no se duplica; el texto
  de la barra muestra «Depurando» con prioridad.
- **Ventana de inicio abierta con un trabajo activo:** la barra de estado y el
  marco solo existen en la vista IDE; la ventana de inicio no cambia.
- **Tema claro:** el naranja `#E8912D` con texto blanco mantiene contraste
  legible; el borde del editor se ve sobre el fondo `#F5F5F7`.
- **Publicación en curso:** si hay una publicación activa además de una
  ejecución, la barra usa el modo naranja de ejecución y el botón **Abrir
  carpeta** sigue visible y clicable.
- **Archivo abierto sin solución:** no hay proyecto en ejecución, por lo que el
  modo naranja no se activa.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Con una sesión de depuración activa (en marcha o detenida en un
  punto de interrupción), el área del editor muestra un borde naranja de 2 px y
  la barra de estado muestra fondo naranja con texto claro y «Depurando:
  \<proyecto\>».
- **AC-002:** Con un proyecto en ejecución sin depurador (`Run` activo), el
  editor muestra el borde naranja y la barra de estado muestra «Ejecutando:
  \<proyecto\>» sobre fondo naranja.
- **AC-003:** Al detener la ejecución o la depuración, el borde y la barra
  vuelven a los colores del tema activo.
- **AC-004:** El cambio de tema oscuro/claro durante la ejecución mantiene el
  modo naranja con los colores definidos en FR-004 y el resto de la interfaz
  se ve correctamente en ambos temas.
- **AC-005:** Los botones e enlaces de la barra de estado (Git, **Cancelar
  proceso**, **Abrir carpeta**) siguen siendo visibles y clicables en modo
  naranja.
- **AC-006:** Pruebas unitarias de la paleta (colores naranjas en ambos temas)
  y de la función que decide el estado de ejecución (depurando, ejecutando, en
  reposo).
- **AC-007:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  con código 0.
- **AC-008:** Smoke de UI: ejecutar y depurar `samples/HelloWorld` en tema
  oscuro y claro, comprobar el marco y la barra naranja, detener y verificar el
  retorno al tema normal.
- **AC-009:** Documentación actualizada, artefactos de la versión generados y
  especificación marcada `Verificada`.

## 8. Preguntas abiertas

- Ninguna. Se aplica el mismo naranja de la barra de estado y del marco del
  editor en ejecución y en depuración; el texto distingue ambos estados.
