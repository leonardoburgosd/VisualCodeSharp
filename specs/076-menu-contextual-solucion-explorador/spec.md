# Especificación 076 — Menú contextual de la solución y de los proyectos en el Explorador

- **Estado:** Implementada
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/explorer.rs`, `crates/app/src/app.rs`, `crates/app/src/platform.rs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** amplía los menús contextuales del Explorador de soluciones introducidos en la spec 002 y ampliados en las specs 073–075; parte de la comparación con la documentación de Visual Studio (`learn.microsoft.com/.../visual-studio-ide`).

## 1. Contexto y problema

Al pulsar el botón derecho sobre la **solución** o sobre un **proyecto** (por
ejemplo una biblioteca de clases) en el Explorador de soluciones solo aparecen
**Expandir todo**, **Contraer todo** y **Actualizar** (más las entradas
existentes de proyecto). Visual Studio muestra en ese punto un menú completo
con acciones de compilación, NuGet, Git, renombrado, terminal, explorador de
archivos y propiedades. El usuario quiere acercar ese menú al de Visual Studio,
incluyendo además las acciones nuevas sencillas que hoy no existen.

## 2. Objetivos y no objetivos

### Objetivos

- Menú contextual completo para el nodo **solución** y para el nodo
  **proyecto**, con las mismas etiquetas en español y el mismo orden
  aproximado que Visual Studio.
- Reutilizar las acciones ya existentes (compilar, NuGet, Git, revelar en el
  explorador) sin duplicar lógica.
- Añadir las acciones nuevas sencillas: **Renombrar**, **Abrir en la
  terminal**, **Copiar ruta completa**, **Propiedades** y **Agregar**
  (archivo/carpeta existente).
- Mantener el menú contextual de archivos y carpetas actuales sin cambios.

### Fuera de alcance

- **Modernize**, **Batch Build…**, **Configuration Manager…**, **New Solution
  Explorer View**, **Sync Namespaces**, **Paste**, **Hide Unloaded Projects**
  y la entrada **Code Cleanup** del menú (la limpieza de código llega con la
  spec 078; si está implementada, se podrá enlazar desde aquí en una iteración
  futura).
- Modificar la solución o el proyecto con herramientas de MSBuild no
  existentes (añadir proyectos, configuraciones de compilación por
  plataforma).
- Cambiar el árbol del Explorador o su render.

## 3. Historias de usuario

- **US-1:** Como usuario quiero clic derecho en la solución para compilar,
  recompilar o limpiar la solución sin ir a los menús de la barra.
- **US-2:** Como usuario quiero clic derecho en una biblioteca de clases para
  compilar solo ese proyecto, administrar sus paquetes NuGet y abrir su
  carpeta en el explorador de archivos o en una terminal.
- **US-3:** Como usuario quiero renombrar la solución o un proyecto desde el
  Explorador con confirmación y sin romper la apertura posterior.
- **US-4:** Como usuario quiero ver las propiedades (ruta, proyectos, marcos
  objetivo) de la solución o del proyecto en un diálogo de solo lectura.
- **US-5:** Como usuario quiero «Agregar → Archivo/Carpeta existente…» para
  copiar un archivo o una carpeta dentro del proyecto y verlo en el árbol.

## 4. Requisitos funcionales

### FR-001 — Menú contextual de la solución

El clic derecho sobre el nodo **solución** muestra, en este orden y con
separadores donde proceda:

1. **Compilar solución** (`Ctrl+Shift+B`), **Recompilar solución**,
   **Limpiar solución**.
2. **Administrar paquetes NuGet…**, **Restaurar paquetes NuGet**.
3. **Crear repositorio Git…** (solo si la carpeta aún no es un repositorio;
   si ya lo es, esta entrada no aparece).
4. **Renombrar** (`F2`), **Copiar ruta completa**, **Abrir en el explorador
   de archivos**, **Abrir en la terminal**.
5. **Expandir todo** / **Contraer todo** (si tiene hijos).
6. **Actualizar**.
7. **Propiedades** (`Alt+Enter`).

**Criterios de aceptación**

- Las tres primeras acciones ejecutan los mismos trabajos que los menús
  Compilar y Git de la barra (mismo `JobKind`, misma salida en **Salida**).
- **Copiar ruta completa** copia al portapapeles la ruta absoluta del `.sln`
  (o de la carpeta si la solución es una carpeta) y lo anuncia en la barra de
  estado.
- **Abrir en la terminal** abre una terminal del sistema con el directorio de
  la solución (misma lógica que la consola de ejecución: `cmd.exe /k` en
  Windows con `cd /d`, emuladores de terminal en Linux).
- Las entradas deshabilitadas o no aplicables según el estado (por ejemplo
  «Crear repositorio Git…» con repo ya creado) no se muestran, no se muestran
  atenuadas.

### FR-002 — Menú contextual del proyecto

El clic derecho sobre un nodo **proyecto** muestra:

1. **Establecer como proyecto de inicio** (ya existe), **Compilar** (ya
   existe), **Recompilar proyecto**, **Limpiar proyecto**.
2. **Administrar paquetes NuGet…**, **Restaurar paquetes NuGet**.
3. **Agregar ▸** con **Archivo existente…** y **Carpeta existente…**.
4. **Renombrar** (`F2`), **Copiar ruta completa**, **Abrir en el explorador
   de archivos**, **Abrir en la terminal**.
5. **Expandir todo** / **Contraer todo** (si tiene hijos).
6. **Actualizar**.
7. **Propiedades** (`Alt+Enter`).

**Criterios de aceptación**

- **Compilar** sigue compilando solo ese proyecto (destino existente
  `build_project`); **Recompilar proyecto** y **Limpiar proyecto** usan el
  mismo destino apuntado al `.csproj`.
- **Propiedades** muestra nombre, ruta del `.csproj`, marcos objetivo,
  tipo de salida, referencias de proyecto y número de paquetes, de solo
  lectura.

### FR-003 — Renombrar

- **Renombrar** abre un diálogo modal con el nombre actual seleccionado.
- En una **solución**: renombra el archivo `.sln` (o la carpeta si la
  solución se abrió como carpeta), refresca el Explorador y vuelve a abrir la
  solución renombrada si estaba abierta.
- En un **proyecto**: renombra el `.csproj` y actualiza la referencia dentro
  del `.sln` (búsqueda y sustitución de la ruta referenciada), refresca el
  árbol y conserva el proyecto de inicio si era el renombrado.
- No se permite renombrar a un nombre vacío, a un nombre que ya exista en el
  directorio, ni con caracteres prohibidos por el sistema (`<>:"/\|?*` en
  Windows).
- Toda operación se realiza en un solo paso de deshacer del sistema de
  archivos no aplica (no es una edición de documento): se confirma con el
  usuario antes de tocar el disco.

**Criterios de aceptación**

- Cancelar o `Esc` no toca el disco.
- Tras renombrar, el árbol, la barra de título y la pestaña abierta (si el
  archivo estaba abierto) muestran el nuevo nombre.
- Si el renombrado falla (permisos, archivo en uso), se muestra el error en
  **Salida** y el nombre original se mantiene.

### FR-004 — Abrir en la terminal

- Abre la terminal por defecto del sistema con el directorio del nodo
  seleccionado (solución → carpeta de la solución; proyecto → carpeta del
  proyecto).
- En Windows usa `cmd.exe /k cd /d <ruta>` en consola visible; en Linux
  prueba `x-terminal-emulator`, `gnome-terminal`, `konsole` y
  `xfce4-terminal` con `--working-directory`.
- Si no hay terminal disponible se avisa en **Salida** con mensaje
  informativo (no error rojo).

### FR-005 — Agregar archivo/carpeta existente

- **Archivo existente…** abre el selector nativo (`rfd`) y **copia** el
  archivo elegido al directorio del proyecto; si ya existe un archivo con ese
  nombre se pide confirmación antes de sobrescribir.
- **Carpeta existente…** copia recursivamente la carpeta elegida dentro del
  proyecto (con la misma regla de confirmación si algo va a sobrescribirse).
- Tras copiar, se refresca el Explorador y se localiza el elemento nuevo.
- Los proyectos SDK incluyen automáticamente los `.cs` de su carpeta, por lo
  que no se edita el `.csproj`.

### FR-006 — Propiedades

- Diálogo modal **Propiedades** (solo lectura) con los datos indicados en
  FR-001 (solución: nombre, ruta, número de proyectos, lista de proyectos) y
  FR-002 (proyecto).
- Se cierra con `Esc`, la equis o **Cerrar**; no hay botón Aceptar/Aplicar.
- **Nota (spec 083):** la ventana de propiedades de **proyecto** se sustituye
  por las páginas de propiedades estilo Visual Studio definidas en
  `specs/083-propiedades-proyecto-visual-studio/spec.md`. Las propiedades de
  **solución** siguen con este diálogo.

### FR-007 — Documentación y versión

- `README.md` documenta el menú contextual de la solución/proyecto y las
  acciones nuevas.
- `specs/README.md` incluye esta especificación.
- Al verificar: subir la versión en `Cargo.toml` y generar los instaladores y
  paquetes de actualización de Windows y Linux.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml` (`rfd`, `egui` y el runner ya
  existen).
- Textos en español, UTF-8 sin BOM; iconos dibujados con el set existente.
- Los procesos (terminal, compilación) se lanzan en segundo plano sin
  bloquear la UI, según la constitución §4.
- Sin acciones destructivas sin confirmación (constitución §4): renombrar y
  sobrescribir siempre confirman.

## 6. Casos límite y manejo de errores

- **Solución abierta como carpeta** (sin `.sln`): **Renombrar** se ofrece
  sobre la carpeta raíz con las mismas reglas; **Compilar solución** usa la
  compilación existente de la carpeta.
- **Proyecto renombrado con la solución abierta**: se relee el `.sln` tras
  la sustitución; si la sustitución no se encuentra, se avisa en **Salida** y
  no se rompe la solución.
- **Archivo renombrado con pestaña abierta**: se actualiza `doc.path` o se
  cierra la pestaña con aviso si el renombrado falla.
- **Terminal inexistente en Linux**: la lista de intentos termina y se
  registra mensaje informativo.
- **Copiar sobre archivo existente**: diálogo de confirmación antes de
  sobrescribir.
- **Nombre inválido o duplicado**: el diálogo de renombrar permanece abierto
  con el error.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Clic derecho en la solución muestra el menú completo de
  FR-001 en el orden indicado.
- **AC-002:** Clic derecho en un proyecto (biblioteca de clases incluida)
  muestra el menú de FR-002.
- **AC-003:** Compilar/Recompilar/Limpiar desde el menú ejecutan los mismos
  trabajos que la barra de menús y dejan registro en **Salida**.
- **AC-004:** Renombrar solución y renombrar proyecto funcionan con
  confirmación, actualizan el árbol y no dejan referencias rotas.
- **AC-005:** **Abrir en la terminal** abre la terminal en el directorio
  correcto en Windows; en Linux se prueban los emuladores.
- **AC-006:** **Copiar ruta completa** copia la ruta y la anuncia en la barra
  de estado.
- **AC-007:** **Propiedades** muestra los datos del nodo en un diálogo de
  solo lectura.
- **AC-008:** **Agregar archivo/carpeta existente** copia el elemento,
  confirma antes de sobrescribir y refresca el árbol.
- **AC-009:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration
  Debug` con código 0.
- **AC-010:** Smoke de UI: recorrer los menús de solución y proyecto
  ejecutando cada acción disponible.
- **AC-011:** Documentación actualizada, artefactos de la versión generados
  y especificación marcada como `Verificada`.

## 8. Preguntas abiertas

- Ninguna. El alcance quedó fijado con el usuario: «aplicable + nuevas
  sencillas» (se descartan Modernize, Batch Build, Configuration Manager,
  Code Cleanup, New Solution Explorer View, Sync Namespaces, Paste y Hide
  Unloaded Projects).
