# Especificación 077 — Depuración con DAP (puntos de interrupción, inspección) y Hot Reload

- **Estado:** Implementada
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/debugger.rs` (nuevo), `crates/app/src/editor.rs`, `crates/app/src/app.rs`, `crates/app/src/runner.rs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** implementa la Fase 4 del roadmap (antes «depuración DAP con `netcoredbg`») descrita en `README.md`; complementa a la spec 074 (ejecución con F5) y a la 078 (acciones rápidas).

## 1. Contexto y problema

Hoy `F5` compila y ejecuta sin depurar y `Shift+F5` detiene el proceso: no
hay puntos de interrupción, ni paso a paso, ni inspección de variables, ni
Hot Reload. La documentación de Visual Studio describe la depuración como
una de las características centrales del IDE (puntos de interrupción `F9`,
`F5` con depuración, ventana de Variables, inspecciones, Hot Reload). El
objetivo es integrar **`netcoredbg`** (adaptador de depuración .NET, Multi
License) como servidor **DAP** (Debug Adapter Protocol) y exponer la
depuración completa en la interfaz.

## 2. Objetivos y no objetivos

### Objetivos

- Detectar `netcoredbg` (PATH o variable `VCS_NETCOREDBG`) y lanzarlo como
  proceso auxiliar por DAP sobre stdio.
- Puntos de interrupción: alternar con `F9` o clic en el canalón, círculo
  rojo dibujado, quitar con clic derecho o `F9`, lista de puntos en un panel.
- `F5` con depuración: compilar, lanzar `netcoredbg` sobre el proyecto de
  inicio y detener en el primer punto; `Shift+F5` termina la sesión.
- Paso a paso: **Paso sobre** (`F10`), **Paso dentro** (`F11`), **Paso
  fuera** (`Shift+F11`), **Continuar** (`F5` durante la pausa), **Detener**
  (`Shift+F5`).
- Ventanas de depuración: **Variables** (locales + propiedades de
  inspección), **Pila de llamadas** y resaltado de la línea en curso.
- Valor de variable al pasar el puntero mientras está detenido.
- **Hot Reload**: aplicar los cambios del editor a la sesión detenida con
  `F10`/botón **Aplicar cambios** cuando el adaptador lo soporte.
- Todo el tráfico DAP y la salida del programa se muestran en **Salida**;
  sin ventanas de consola.

### Fuera de alcance

- Depuración de código nativo, edit y continue sobre C++/IL.
- Ventana de **Autos**, **Requisitos de ejecución** y depuración remota.
- `attach` a un proceso en marcha (solo `launch` del proyecto de inicio).
- Puntos de interrupción condicionales, de función, de datos o de
  excepción (posible iteración futura).
- Cambiar el protocolo con el sidecar Roslyn.

## 3. Historias de usuario

- **US-1:** Como usuario quiero poner un punto de interrupción con `F9`
  para detener la ejecución en una línea y ver el valor de las variables.
- **US-2:** Como usuario quiero avanzar paso a paso (`F10`/`F11`) y
  recorrer la pila de llamadas mientras la app está detenida.
- **US-3:** Como usuario quiero inspeccionar una variable al pasar el
  puntero y añadirla a la ventana Variables.
- **US-4:** Como usuario quiero aplicar mis cambios al programa detenido
  (Hot Reload) sin reiniciar la sesión.
- **US-5:** Como usuario quiero que si `netcoredbg` no está instalado el
  IDE lo diga claramente y siga permitiendo ejecutar sin depurar.

## 4. Requisitos funcionales

### FR-001 — Requisitos y detección del adaptador

- La depuración usa `netcoredbg` localizado en el `PATH` o en la variable
  `VCS_NETCOREDBG`.
- Si no se encuentra, `F5` muestra en **Salida** un mensaje informativo con
  la página de descargas y ejecuta sin depurar como hasta ahora (no es un
  error rojo).
- El adaptador se lanza por stdio con el framing DAP (`Content-Length` +
  cabeceras JSON) en un proceso segundo plano gestionado por `runner.rs`.

### FR-002 — Puntos de interrupción

- `F9` alterna un punto de interrupción en la línea actual del documento
  activo; el clic en el canalón hace lo propio.
- Los puntos se dibujan como círculo rojo en el canalón y la línea se
  resalta levemente.
- Clic derecho sobre el círculo → **Quitar punto de interrupción**;
  **Ver → Quitar todos los puntos de interrupción**.
- Los puntos por archivo persisten en la sesión (y opcionalmente en la
  configuración de la carpeta de trabajo) y se reenvían al adaptador al
  iniciar la depuración.
- Un archivo no guardado al depurar se guarda antes del lanzamiento.

### FR-003 — Sesión de depuración

- `F5` (o **Depurar → Iniciar depuración**): guarda, compila el proyecto de
  inicio, lanza `netcoredbg` con el ejecutable/`dotnet run --no-build`
  resultante y espera a que la sesión esté lista.
- La primera vez que hay un punto, la ejecución se detiene: la línea se
  resalta en amarillo/naranja y se habilita la barra de depuración.
- `Shift+F5` o **Detener** cierra la sesión y el proceso; vuelve al modo
  normal.
- Mientras se depura, `F5` actúa como **Continuar** (hasta el siguiente
  punto) si hay sesión activa.
- Errores de compilación durante el lanzamiento se muestran como hoy.

### FR-004 — Paso a paso y pila de llamadas

- `F10` **Paso sobre**, `F11` **Paso dentro**, `Shift+F11` **Paso fuera**
  (deshabilitados si no hay sesión detenida).
- Panel **Pila de llamadas** con las filas de `stackTrace`: al hacer clic
  en una fila se abre/salta al archivo y la línea correspondientes.

### FR-005 — Variables e inspección

- Panel **Variables** con las secciones **Locales** (scopes `Locals`/
  `Arguments` del marco actual) y **Inspeciones** (variables añadidas con
  clic derecho → **Agregar inspección**).
- Los valores se actualizan en cada pausa; las estructuras plegables se
  muestran de forma simple (propiedades de primer nivel con expansión bajo
  demanda vía `variables`).
- Al pasar el puntero sobre un identificador mientras la sesión está
  detenida se muestra su valor en una ayuda emergente (petición `evaluate`
  con la función del marco actual, con caché por pausa).

### FR-006 — Hot Reload

- Cuando la sesión está detenida y hay cambios sin guardar, se habilita el
  botón **Aplicar cambios (Hot Reload)** (y su entrada en el menú Depurar).
- Envía los cambios al adaptador (método DAP `hotReload` /
  `applyCodeChanges` si está soportado); si el adaptador no lo soporta, se
  informa en **Salida** que no está disponible y se sugiere reiniciar.
- Tras aplicar, la ejecución continúa desde la misma línea.

### FR-007 — Barra de depuración y estados

- Barra de herramientas de depuración visible solo con sesión activa:
  Continuar, Paso sobre, Paso dentro, Paso fuera, Detener, Hot Reload.
- La barra de estado muestra `Depurando: <proyecto>` mientras hay sesión.
- `Ctrl+Shift+F5` detiene todo (sesión DAP y trabajos de ejecución).

### FR-008 — Documentación, versión y artefactos

- `README.md`: describe la depuración (puntos de interrupción, atajos,
  ventanas, Hot Reload) y actualiza la sección de limitaciones (el punto
  «Sin depuración con puntos de interrupción (DAP)» pasa a roadmap/futuro).
- `specs/README.md` incluye esta especificación.
- Requisito documentado: `netcoredbg` opcional (descarga en la doc).
- Al verificar: subir la versión de `Cargo.toml` y generar instaladores y
  paquetes de actualización de Windows y Linux.

## 5. Requisitos no funcionales

- Sin dependencias Rust nuevas: el cliente DAP se implementa con
  `serde_json` (ya usado) sobre stdio.
- La UI nunca se bloquea: todo el I/O DAP va por el runner en segundo
  plano, con cancelación al cerrar la sesión (constitución §4).
- Textos en español; sin ventanas de consola visibles en Windows.
- Sin riesgo de ejecución destructiva: detener mata el árbol de procesos ya
  existente.
- Rendimiento: las peticiones DAP se serializan por id y se cruzan sin
  bloquear el bucle de `update`.

## 6. Casos límite y manejo de errores

- **`netcoredbg` ausente:** mensaje informativo + ejecución sin depurar.
- **Compilación fallida al depurar:** se muestan los errores y no se
  arranca el adaptador.
- **Punto en archivo no guardado:** se guarda antes de lanzar.
- **Punto en línea que desaparece tras editar:** se eliminan/ajustan los
  puntos al aplicar Hot Reload o se descartan al detectar líneas fuera de
  rango.
- **El proceso depurado termina:** la sesión se cierra, se limpia la barra
  y se registra en **Salida**.
- **Puntos sin sesión:** se guardan en memoria y se reenvían en el próximo
  `launch`.
- **Errores del adaptador (fallo `launch`):** mensaje en **Salida** y
  cierre ordenado de la sesión.
- **Cierre de la app con sesión activa:** se detiene el adaptador y el
  árbol de procesos.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `netcoredbg` detectado en PATH o `VCS_NETCOREDBG`; si falta,
  `F5` avisa en **Salida** y ejecuta sin depurar.
- **AC-002:** `F9` y el clic en el canalón alternan puntos visibles
  (círculo rojo) y la sesión los respeta al iniciar.
- **AC-003:** Con un punto activo, `F5` detiene en la línea, se resalta la
  línea en curso y la barra de depuración aparece.
- **AC-004:** `F10`/`F11`/`Shift+F11`/`F5`/`Shift+F5` funcionan según
  FR-003/FR-004 y la pila de llamadas navega al código.
- **AC-005:** El panel Variables muestra locales e inspecciones y se
  actualiza en cada pausa; el puntero sobre un identificador muestra su
  valor.
- **AC-006:** Con sesión detenida y cambios sin guardar, **Aplicar
  cambios** envía el Hot Reload; si no está soportado, se informa sin
  romper la sesión.
- **AC-007:** Cerrar la app o detener limpia procesos y estado; no quedan
  procesos huérfanos.
- **AC-008:** `cargo check --workspace --all-targets` sin errores ni
  avisos, `cargo test --workspace` en verde y `scripts\build.ps1
  -Configuration Debug` con código 0.
- **AC-009:** Smoke de UI: depurar `samples/HelloWorld` con dos puntos,
  recorrer pasos, inspeccionar una variable y aplicar Hot Reload.
- **AC-010:** Documentación actualizada, artefactos de la versión
  generados y especificación marcada `Verificada`.

## 8. Preguntas abiertas

- **Q-001:** ¿Persistir los puntos de interrupción entre sesiones de la
  app (archivo en la carpeta de configuración) o solo por sesión? Se
  propone por sesión en esta iteración.
