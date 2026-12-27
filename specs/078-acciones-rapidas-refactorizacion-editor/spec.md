# Especificación 078 — Acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas y plegado

- **Estado:** Implementada
- **Fecha:** 2026-12-26
- **Ámbito:** `src-dotnet/RoslynBridge/BridgeService.cs`, `crates/csharp`, `crates/app/src/{app,editor,references,find}.rs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** responde a las «características populares de productividad» de la documentación de Visual Studio (bombilla/acciones rápidas, limpieza de código, refactorización, Peek Definition, jerarquía de llamadas, esquematización de código); amplía el CodeLens de la spec 061 y el buscador de la 062.

## 1. Contexto y problema

La documentación de Visual Studio describe como características de
productividad el subrayado ondulado con **acciones rápidas** (bombilla), la
**limpieza de código**, la **refactorización** (cambiar nombre, extraer
método, variable temporal en línea), **Peek Definition** (`Alt+F12`), la
**jerarquía de llamadas** y la **esquematización de código** (plegado con
líneas discontinuas y botones +/−). Visual Code Sharp tiene diagnósticos,
formato, IntelliSense, CodeLens e ir a definición, pero carece de todas
esas capacidades: no hay forma de aplicar las correcciones de Roslyn, de
refactorizar, de ver una definición incrustada, de consultar quién llama a
un método ni de plegar bloques.

## 2. Objetivos y no objetivos

### Objetivos

- **Acciones rápidas:** bombilla en el canalón sobre líneas con
  diagnósticos y atajo (`Ctrl+.`) con el menú de correcciones de Roslyn
  aplicables.
- **Limpieza de código:** comando único que aplica formato + correcciones
  de estilo/analizadores del documento, en un solo paso de deshacer.
- **Refactorización:** **Cambiar nombre** (F2/bombilla, en toda la
  solución), **Extraer método** (sobre selección) y **Variable temporal en
  línea**.
- **Peek Definition:** `Alt+F12` muestra la definición en un panel
  incrustado dentro del editor.
- **Jerarquía de llamadas:** panel con las llamadas entrantes y salientes
  del símbolo.
- **Plegado de código:** bloques plegables con líneas discontinuas y
  botones +/− en el canalón.

### Fuera de alcance

- Otras refactorizaciones de VS (cambiar orden de parámetros, extraer
  función, convertir bucles…).
- Code Cleanup automático al guardar; acciones rápidas de estilo
  «generar miembro» que requieran escritura en varios archivos (se
  limitan a las que Roslyn resuelve en el documento abierto o con rename).
- Quick Info completo (tooltip de tipos con documentación XML); solo el
  valor en depuración (spec 077).
- Plegado persistente entre sesiones y plegado de regiones `#region` de
  usuarios fuera de lo que tree-sitter detecte.

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver una bombilla junto a un error para
  aplicar la corrección de Roslyn sin escribir nada.
- **US-2:** Como usuario quiero limpiar todo el documento (formato +
  estilo) con una sola acción deshacible.
- **US-3:** Como usuario quiero cambiar el nombre de un símbolo con `F2`
  y que se actualice en toda la solución.
- **US-4:** Como usuario quiero extraer el código seleccionado a un método
  nuevo con un clic.
- **US-5:** Como usuario quiero ver la definición incrustada con `Alt+F12`
  sin perder el sitio en el archivo.
- **US-6:** Como usuario quiero saber qué métodos llaman al actual y a
  quién llama, sin salir del editor.
- **US-7:** Como usuario quiero plegar métodos y bloques para navegar por
  archivos grandes.

## 4. Requisitos funcionales

### FR-001 — Acciones rápidas (bombilla)

- Sobre cada línea con diagnósticos se dibuja una bombilla en el canalón;
  al pulsarla (o `Ctrl+.` en la línea con error) se abre un menú con las
  correcciones disponibles para ese rango.
- Las correcciones provienen de `textDocument/codeAction` en el sidecar
  (diagnostic-based + refactorizaciones sugeridas por Roslyn), con sus
  títulos en el idioma que devuelva Roslyn (se muestran tal cual).
- Seleccionar una corrección la aplica y la convierte en **un solo paso de
  deshacer**; si modifica otros archivos se avisa en la barra de estado.
- El menú se cierra con `Esc`; sin correcciones disponibles no se dibuja
  bombilla.

### FR-002 — Limpieza de código

- **Editar → Limpieza de código** (y botón en la barra de herramientas)
  ejecuta en el sidecar `textDocument/cleanup`, que aplica el formato
  (`FormatDocumentAsync`) más las correcciones automáticas de severidad
  «sugerencia/información» configuradas por defecto de Roslyn, y devuelve
  el texto final.
- La aplicación es **un solo paso de deshacer** en el editor.
- Si no hay cambios, se anuncia «Sin cambios que aplicar» en la barra de
  estado.

### FR-003 — Cambiar nombre

- `F2` sobre un símbolo (o bombilla → **Cambiar nombre**) abre un campo
  en línea con el nombre actual seleccionado.
- Envía `textDocument/prepareRename` y `textDocument/rename` al sidecar
  (Roslyn renombra en toda la solución, incluidos otros documentos
  abiertos).
- Los cambios en el documento activo se aplican como **un solo paso de
  deshacer**; los demás archivos se escriben en disco con su propio estado
  de deshacer por archivo (cada archivo no activo se guarda con una
  operación única).
- Si Roslyn indica que el símbolo no se puede renombrar, se muestra el
  motivo en la barra de estado.
- Renombrar un identificador que no sea símbolo (palabra simple) solo
  afecta al documento actual.

### FR-004 — Extraer método

- Con **selección** activa, la bombilla/**Ctrl+.** ofrece **Extraer
  método** (título de Roslyn `Extract method…`).
- Aplica el código action de Roslyn: crea el método nuevo en la clase y
  reemplaza la selección por la llamada, en un solo paso de deshacer.
- No se ofrece si la selección no es extraíble (Roslyn no devuelve la
  acción).

### FR-005 — Variable temporal en línea

- Con el cursor sobre una variable declarada con `var x = …;` y usada una
  sola vez, la bombilla ofrece **Variable temporal en línea** (título de
  Roslyn `Inline temporary variable`).
- Aplica el código action en un solo paso de deshacer.

### FR-006 — Peek Definition

- `Alt+F12` (y entrada **Editar → Ver definición**) sobre un símbolo
  abre un panel incrustado debajo de la línea con el código de la
  definición (reutiliza `textDocument/definition`).
- El panel tiene scroll propio, resaltado de sintaxis y se cierra con
  `Esc` o su botón; no cambia de pestaña ni mueve el caret del documento
  principal.
- Si la definición está en metadatos o no existe, se muestra el aviso
  existente de «Ir a definición».
- Solo un Peek a la vez (abrir otro reemplaza el anterior).

### FR-007 — Jerarquía de llamadas

- **Editar → Jerarquía de llamadas** (atajo `Ctrl+K, Ctrl+T`) o clic
  derecho → **Mostrar jerarquía de llamadas** abre un panel (patrón del
  panel de referencias de la spec 061) con dos pestañas: **Llamadas
  entrantes** (quién llama) y **Llamadas salientes** (a quién llama).
- Los datos vienen del sidecar: `textDocument/incomingCalls` y
  `textDocument/outgoingCalls` (Roslyn `FindCallers`/`FindImplementation`
  o su equivalente), agrupados por archivo con las líneas de código.
- Clic en una fila → salta a esa referencia; grupos plegables; el panel se
  cierra con `Esc` o el botón.
- Se refresca 500 ms después de editar, como el CodeLens.

### FR-008 — Plegado de código

- El editor detecta los rangos plegables con tree-sitter (bloques de
  llaves: métodos, `if`, `for`, `while`, `foreach`, `try`, clases,
  espacios de nombres) — misma gramática ya usada para el resaltado.
- En el canalón se muestran botones **+**/**−** al pasar el puntero sobre
  un rango plegable; las líneas plegables se unen visualmente con líneas
  discontinuas verticales entre llaves coincidentes.
- Al plegar: las líneas del bloque no se pintan, no responden a clics ni
  al scroll de caret, y en su lugar se dibuja una línea con `…` (y el
  símbolo `▶` en el canalón). El texto completo sigue en el `Document`
  (no se modifica el buffer).
- Clic en `…` o en `−` vuelve a desplegar; **Ver → Plegar todo** /
  **Desplegar todo** actúan sobre todos los rangos del documento.
- El plegado se recalcula al cambiar el documento; los rangos que
  desaparecen se pliegan automáticamente.

### FR-009 — Documentación, versión y artefactos

- `README.md` documenta las seis funcionalidades y sus atajos; la tabla de
  atajos gana `Ctrl+.`, `F2`, `Alt+F12` y `Ctrl+K, Ctrl+T`.
- `specs/README.md` incluye esta especificación.
- Al verificar: subir la versión de `Cargo.toml` y generar instaladores y
  paquetes de actualización de Windows y Linux.

## 5. Requisitos no funcionales

- Sin dependencias Rust ni NuGet nuevas: todo se resuelve con Roslyn
  (`Microsoft.CodeAnalysis` ya referenciado) y tree-sitter ya incluido.
- Las operaciones masivas (limpieza, rename en solución) son un único
  paso de deshacer por archivo (constitución §5).
- Textos de la UI en español; los títulos de código action de Roslyn se
  muestran en el idioma del sidecar (no se traducen).
- `cargo check`/`cargo test` en verde; el sidecar sigue sin bloquear la
  UI (peticiones en segundo plano con cancelación).

## 6. Casos límite y manejo de errores

- **Sin sidecar o sin .NET:** las acciones no aparecen; el editor sigue
  funcionando (comportamiento ya establecido).
- **Código action que toca archivos no abiertos:** se escriben en disco y
  se avisa en **Salida**; si un archivo tiene cambios sin guardar, no se
  sobrescribe: se abre en una pestaña con aviso y se omite (evita perder
  trabajo).
- **Rename con errores en el código:** se aplica igualmente lo que Roslyn
  resuelva; los errores se muestran después.
- **Peek en símbolo de metadatos:** mensaje existente, sin panel.
- **Plegado en archivo muy largo:** se limita el número de rangos
  pintados por pantalla (el pintado ya es por viewport).
- **Selección que abarca líneas parciales en Extraer método:** Roslyn
  decide; si no hay acción, no se ofrece.
- **Jerarquía sin símbolo bajo el cursor:** mensaje en la barra de
  estado.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Con un error en una línea aparece la bombilla; `Ctrl+.`
  abre el menú y aplicar la corrección la resuelve en un paso de deshacer.
- **AC-002:** **Limpieza de código** formatea y corrige el documento en un
  paso de deshacer; sin cambios avisa en la barra de estado.
- **AC-003:** `F2` renombra un símbolo en toda la solución (varios
  archivos) y todo se deshace correctamente por archivo.
- **AC-004:** **Extraer método** y **Variable temporal en línea** aparecen
  cuando Roslyn ofrece las acciones y aplican los cambios en un paso de
  deshacer.
- **AC-005:** `Alt+F12` muestra el panel Peek con la definición; `Esc` lo
  cierra sin tocar el caret.
- **AC-006:** `Ctrl+K, Ctrl+T` abre la jerarquía de llamadas con las
  entrantes/salientes y la navegación salta al código.
- **AC-007:** El plegado oculta bloques con `+`/`−`, líneas discontinuas y
  `…`; el caret no entra en el texto plegado; **Plegar/Desplegar todo**
  funcionan.
- **AC-008:** `cargo check --workspace --all-targets` sin errores ni
  avisos, `cargo test --workspace` en verde y `scripts\build.ps1
  -Configuration Debug` con código 0.
- **AC-009:** Smoke de UI: recorrer las seis funcionalidades en un
  proyecto de ejemplo con errores provocados.
- **AC-010:** Documentación actualizada, artefactos de la versión
  generados y especificación marcada `Verificada`.

## 8. Preguntas abiertas

- **Q-001:** Títulos de los code actions: ¿se muestran tal cual los de
  Roslyn (inglés) o se añade una capa de traducción? Se propone mostrarlos
  tal cual.
