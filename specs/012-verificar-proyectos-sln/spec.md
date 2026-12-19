# Especificación 012 — Al abrir un .sln, revisar que todos los proyectos se abran en el IDE

- **Estado:** Borrador
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/solution.rs`, `crates/app/src/app.rs`, `crates/app/src/explorer.rs`, documentación

## 1. Contexto y problema

Al abrir una solución `.sln` desde la ventana de inicio (o con `Ctrl+Shift+O`,
desde recientes o desde la línea de comandos), la app pasa a la segunda vista
(el IDE) y construye el árbol del Explorador de soluciones. Hoy
`solution::parse_sln` descarta sin avisar los proyectos cuyo `.csproj` no
existe, y no hay una comprobación explícita de que **todos** los proyectos
declarados en el `.sln` se hayan abierto de verdad en esa segunda vista.

El usuario pide una especificación que, al abrir un `.sln`, revise que todos
los proyectos se abran en la segunda vista.

## 2. Objetivos y no objetivos

### Objetivos

- Leer todas las entradas de proyecto declaradas en el `.sln` (no solo las que
  existen en disco).
- Al abrir un `.sln`, pasar a la segunda vista (IDE) y cargar todos los
  proyectos declarados.
- Revisar cada proyecto y avisar de los que no se puedan abrir, indicando
  cuántos se abrieron respecto del total.
- Cubrir el caso con pruebas automáticas y con una solución de ejemplo con
  varios proyectos.

### Fuera de alcance

- Cambiar la vista de inicio (`View::Launch`) ni su diseño.
- Añadir dependencias nuevas.
- Cambiar el protocolo JSON-RPC del sidecar Roslyn.
- Crear automáticamente los `.csproj` que falten.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que, al abrir un `.sln` con varios proyectos,
  la app me lleve al IDE y muestre todos los proyectos en el Explorador.
- **US-2:** Como usuario quiero saber si algún proyecto del `.sln` no se pudo
  abrir, para corregir la solución.

## 4. Requisitos funcionales

### FR-001 — Lectura completa del `.sln`

- `solution::parse_sln` (y `parse_slnx`) devuelve todas las entradas de
  proyecto declaradas, existan o no en disco.
- Las rutas se resuelven respecto a la carpeta del `.sln` y se normalizan igual
  que hoy.
- Las entradas que no terminen en `.csproj` se ignoran como en la actualidad.

### FR-002 — Apertura en la segunda vista

- Abrir un `.sln` (desde la lista de recientes, el diálogo «Abrir proyecto o
  solución», `Ctrl+Shift+O` o un argumento de la línea de comandos) cambia
  `View::Launch` a `View::Ide`.
- La vista IDE se muestra con la solución cargada aunque uno o varios proyectos
  no se puedan abrir; nunca se queda en la pantalla de inicio.

### FR-003 — Revisión de todos los proyectos

- Al abrir el `.sln`, la app comprueba cada proyecto declarado:
  1. El archivo `.csproj` existe en disco.
  2. El archivo se puede leer y analizar (XML válido).
- Cada proyecto correcto se añade a `SolutionInfo::projects`, al árbol del
  Explorador de soluciones y a la lista de proyectos para compilar y depurar.
- Los proyectos que fallen no se añaden como abiertos y se registran en el
  panel **Salida** como aviso, con el nombre y la ruta del `.csproj` que falta
  o no se pudo leer.

### FR-004 — Resultado visible

- Al terminar de abrir, la barra de estado y el panel **Salida** indican
  `N de M proyectos abiertos` (por ejemplo `3 de 4 proyectos abiertos`).
- Si `N == M`, el mensaje es informativo; si `N < M`, se muestra como aviso
  (`theme::WARNING`) sin bloquear el trabajo con los proyectos abiertos.
- Si `M == 0`, se muestra el aviso «La solución no contiene proyectos de C#».

### FR-005 — Proyecto de inicio

- El proyecto de inicio se elige solo entre los proyectos abiertos con éxito
  (el primer ejecutable o, si no hay, el primero de la lista).
- Si el proyecto de inicio guardado en la solución no se pudo abrir, se usa el
  siguiente proyecto abierto.

### FR-006 — Pruebas y documentación

- Pruebas unitarias en `crates/app/src/solution.rs` con un `.sln` temporal de
  varios proyectos: todos abiertos, uno ausente y `.csproj` ilegible.
- Solución de ejemplo con al menos dos proyectos en `samples/` para el smoke
  manual.
- `README.md` y `specs/README.md` describen el comportamiento.

## 5. Requisitos no funcionales

- Sin dependencias nuevas: se usa `std::fs`, `roxmltree` (ya presente) y el
  código existente de `solution.rs`.
- La revisión se hace una sola vez al abrir la solución, en el hilo de UI, y
  solo recorre las entradas del `.sln` (coste despreciable).
- Todos los textos visibles están en español.

## 6. Casos límite y manejo de errores

- `.sln` sin proyectos: se abre el IDE con el aviso correspondiente.
- `.csproj` ausente o con XML inválido: cuenta como no abierto y se avisa.
- Rutas con `\` en el `.sln`: se convierten a separador nativo como hoy.
- Solución con proyectos de otros tipos (por ejemplo VB o solución de
  configuración): se ignoran sin contar como error.
- Windows y Linux/macOS: las rutas se resuelven de forma portable con
  `Path::join` y `normalize`.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde, incluidas las pruebas nuevas de FR-006.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Smoke de UI con la solución de ejemplo multi-proyecto: al abrir
  el `.sln` se muestra la segunda vista (IDE), el Explorador lista todos los
  proyectos y el panel Salida muestra `N de M proyectos abiertos`.
- **AC-004:** Con un `.sln` al que le falte un `.csproj`, la app abre el IDE
  con los demás proyectos, avisa del que falta y el proyecto de inicio es uno
  abierto.
- **AC-005:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
