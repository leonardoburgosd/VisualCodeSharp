# Especificación 074 — Ejecución con F5 según el tipo de proyecto

- **Estado:** Verificada
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/run.rs` (nuevo), `crates/app/src/runner.rs`, `crates/app/src/main.rs`, `README.md`, `specs/README.md` y artefactos de la versión `0.19.0`
- **Relación con otras especificaciones:** amplía la ejecución con F5 ya existente (spec 035/052) sin cambiar la compilación ni el panel Salida.

## 1. Contexto y problema

Al pulsar F5 el IDE compila y ejecuta el proyecto de inicio con `dotnet run`
en un proceso sin ventana y con la salida en el panel Salida. Eso no sirve
para todos los tipos de proyecto:

- Una API o app web no abre el navegador; el usuario debe copiar la URL.
- Un proyecto de consola no permite escribir datos en la entrada porque no
  tiene una consola visible.
- Un proyecto de escritorio (WPF, WinForms, MAUI de escritorio) debe mostrar
  su ventana propia.

El usuario quiere que F5 se comporte según el tipo de proyecto.

## 2. Objetivos y no objetivos

### Objetivos

- **Consola:** ejecutar el programa en una consola visible del sistema.
- **API / web:** iniciar el servidor y abrir el navegador en la documentación
  de la API si existe (`/swagger`, `/scalar/v1` u `/openapi/v1.json`) o en la
  URL raíz / `launchUrl` en el resto de los casos.
- **Escritorio:** iniciar la aplicación para que se abra su ventana propia,
  sin consola visible.
- Mantener el panel Salida, la compilación previa, los estados y **Detener**
  (Shift+F5).
- Sin dependencias nuevas y con pruebas unitarias de las decisiones.

### Fuera de alcance

- Depuración con puntos de interrupción.
- Cambiar la creación de proyectos ni las plantillas.
- Elegir automáticamente otro proyecto de inicio.
- Android/emulador MAUI (se mantiene el aviso actual).

## 3. Historias de usuario

- **US-1:** Como usuario de un proyecto de consola quiero ver y usar la
  consola del sistema al pulsar F5.
- **US-2:** Como usuario de una API quiero que F5 abra el navegador en
  Swagger/Scalar/OpenAPI o en la URL raíz para probarla sin copiar la URL.
- **US-3:** Como usuario de una app WPF/WinForms/MAUI quiero que F5 abra la
  ventana de la aplicación.

## 4. Requisitos funcionales

### FR-001 — Modo de ejecución por tipo de proyecto

- `run::run_mode(project)` clasifica:
  - `Console` → `RunMode::Console`.
  - `WebApi`, `Blazor`, `Razor` → `RunMode::Web`.
  - `Wpf`, `WinForms`, `Maui` → `RunMode::Desktop`.
  - Otros ejecutables: `Desktop` si `OutputType` es `WinExe`; en otro caso
    `Console` si es ejecutable; los no ejecutables siguen el flujo actual.
- La decisión se prueba con pruebas unitarias.

### FR-002 — Proyecto de consola en consola visible

- En Windows, si existe el ejecutable compilado
  (`bin/<Config>/<TFM>/<Nombre>.exe`), F5 lo ejecuta dentro de una ventana de
  consola nueva y persistente (`cmd.exe /k <ruta relativa>` con
  `CREATE_NEW_CONSOLE`), con el directorio del proyecto como carpeta actual.
- La ventana pertenece al trabajo de ejecución: **Shift+F5** y el cierre del
  IDE la detienen con el árbol de procesos.
- En Linux se intenta abrir un emulador de terminal
  (`x-terminal-emulator`, `gnome-terminal`, `konsole` o `xfce4-terminal`) con
  el ejecutable; si no hay ninguno disponible se usa el flujo actual.
- Si el ejecutable no existe todavía, se usa `dotnet run --no-build` como
  respaldo.

### FR-003 — Proyecto web o API en el navegador

- F5 inicia el servidor con `dotnet run` y la salida sigue en el panel Salida.
- Se leen las líneas «Now listening on: http(s)://…» (o «Escuchando en:»)
  del proceso y se reúnen las direcciones; se prefiere `http://` sobre
  `https://` cuando hay varias.
- La URL a abrir se compone con:
  1. `launchUrl` de `Properties/launchSettings.json` si existe (si es una URL
     absoluta se usa tal cual).
  2. Para APIs (`ProjectKind::WebApi`) sin `launchUrl`, la documentación
     detectada en `Program.cs`, `Startup.cs` o el `.csproj`:
     - Swashbuckle/Swagger → `/swagger`.
     - Scalar → `/scalar/v1`.
     - OpenAPI (`AddOpenApi`/`MapOpenApi`) → `/openapi/v1.json`.
  3. Si no hay documentación ni `launchUrl`, `/`.
- El navegador se abre una sola vez por ejecución, unos 350 ms después de
  leer la dirección de escucha, para reunir todas las direcciones.
- Si el proyecto define `applicationUrl` en `launchSettings.json`, se usa como
  respaldo (a los 2,5 s) cuando no se lee ninguna línea de escucha.
- Se registra en Salida «Abriendo en el navegador: <URL>» y en la barra de
  estado correspondiente.
- Al terminar o cancelar la ejecución, el estado pendiente del navegador se
  limpia.

### FR-004 — Proyecto de escritorio

- F5 sigue ejecutando `dotnet run --no-build` para WPF, WinForms y MAUI de
  escritorio, sin consola visible, para que se abra la ventana de la
  aplicación; se registra en Salida que es una aplicación de escritorio.

### FR-005 — Detener y estados

- **Shift+F5** detiene la ejecución (incluida la consola visible) y limpia
  cualquier apertura pendiente del navegador.
- Los estados «Ejecución finalizada», «Ejecución detenida» y «La aplicación
  finalizó con código …» se mantienen.

### FR-006 — Pruebas

- Pruebas unitarias de:
  - `run_mode` para todos los tipos de proyecto.
  - `listening_url` con líneas reales en inglés y español y texto no válido.
  - `pick_base_url` y `join_url`.
  - `parse_launch_settings` con BOM, varios perfiles, `launchUrl` y URL
    absoluta.
  - `docs_path` con proyectos Swagger, Scalar y OpenAPI en carpetas
    temporales.
  - `web_browser_path`, `relative_executable` y `RunBrowser` (elección de
    URL y respaldo).

### FR-007 — Documentación, versión y artefactos

- `README.md` describe la ejecución con F5 según el tipo de proyecto.
- `specs/README.md` incluye esta especificación.
- La versión del espacio de trabajo sube a `0.19.0`.
- Se generan los instaladores y paquetes de actualización `0.19.0` de Windows
  y Linux.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- La detección de URL y el lanzamiento no bloquean el hilo de UI.
- Textos en español, UTF-8 sin BOM.
- Compilación sin errores ni avisos y pruebas en verde.

## 6. Casos límite y manejo de errores

- **El ejecutable de consola no existe:** se usa `dotnet run --no-build`.
- **No hay emulador de terminal en Linux:** se usa el flujo actual de Salida.
- **El servidor web no imprime la dirección de escucha:** se usa
  `applicationUrl` de `launchSettings.json` como respaldo; si tampoco existe,
  no se abre el navegador.
- **Varias direcciones de escucha (HTTPS y HTTP):** se prefiere HTTP.
- **`launchSettings.json` ausente, corrupto o con BOM:** se ignora sin error.
- **La aplicación web termina antes de abrirse el navegador:** se limpia el
  estado pendiente y no se abre.
- **Proyecto no ejecutable:** se mantiene el aviso/flujo actual.

## 7. Criterios de aceptación de la iteración

- **AC-001:** F5 en un proyecto de consola abre una consola del sistema que
  ejecuta el programa y Shift+F5 la cierra.
- **AC-002:** F5 en una API o app web abre el navegador en la documentación de
  la API si existe, o en la URL raíz/`launchUrl`.
- **AC-003:** F5 en un proyecto WPF/WinForms/MAUI de escritorio abre su
  ventana sin consola visible.
- **AC-004:** Existen pruebas unitarias de las funciones de decisión y análisis.
- **AC-005:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-006:** Smoke de UI: F5 en un proyecto de consola abre la consola y F5
  en una API abre el navegador en la URL de documentación.
- **AC-007:** Se generan los artefactos `0.19.0` de Windows y Linux, se
  actualiza la documentación y la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
