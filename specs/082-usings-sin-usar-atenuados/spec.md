# Especificación 082 — Directivas `using` sin usar atenuadas en el editor

- **Estado:** Implementada
- **Fecha:** 2026-12-31
- **Ámbito:** `crates/app/src/{editor,highlight,app}.rs`, `crates/csharp/src/lib.rs`, `src-dotnet/RoslynBridge/BridgeService.cs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** usa los diagnósticos y la limpieza de código de la spec 078 (que ya quita `using` sin usar con CS8019) y el resaltado de sintaxis de las specs 054 y 059.

## 1. Contexto y problema

Visual Studio muestra las directivas `using` que el código no necesita con
un color más claro (texto atenuado), por ejemplo `using System.IO;` cuando el
archivo no usa nada de ese espacio de nombres. Así el usuario ve de un
vistazo qué líneas sobran, sin abrir la lista de errores ni ejecutar una
acción.

Visual Code Sharp resalta la sintaxis con tree-sitter y muestra diagnósticos
de Roslyn, pero todas las líneas `using` se ven igual (ver segunda imagen de
la petición). La app ya sabe quitar `using` sin usar al limpiar el documento,
pero el editor no marca esas líneas.

## 2. Objetivos y no objetivos

### Objetivos

- Atenuar en el editor las directivas `using` que Roslyn considera
  innecesarias para el archivo abierto, con un color más claro que el texto
  normal y distinto por tema (oscuro y claro).
- Mantener la atenuación alineada con el estado real del código: se
  recalcula al abrir, editar y sincronizar el documento, sin bloquear la UI.
- Reutilizar el análisis semántico de Roslyn: el mismo diagnóstico que usa
  Visual Studio (IDE0005 con la etiqueta `Unnecessary`) y, solo si no está
  disponible, el diagnóstico del compilador CS8019.

### Fuera de alcance

- Atenuar otras construcciones (parámetros sin usar, variables locales sin
  usar, código muerto o ramas `if` constantes).
- Subrayar o mostrar tooltip sobre el `using` atenuado; los diagnósticos y la
  acción rápida «Remove unnecessary using» ya existen en la spec 078.
- Quitar automáticamente los `using` sin usar al guardar o al escribir.
- Añadir ajustes de usuario para activar o desactivar la atenuación (se
  comporta como Visual Studio con la opción por defecto activada).
- Atenuar directivas `using` dentro de `#if` inactivo o en archivos que no
  pertenecen a una solución o proyecto cargado.

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver las directivas `using` sin usar en un
  color más claro, para saber cuáles puedo borrar sin compilar.
- **US-2:** Como usuario quiero que la atenuación cambie al escribir código
  que empieza a usar o deja de usar un espacio de nombres, para confiar en
  lo que veo.
- **US-3:** Como usuario con tema claro u oscuro quiero que la atenuación
  se lea bien en ambos temas.

## 4. Requisitos funcionales

### FR-001 — Criterio de `using` sin usar

- La decisión la toma Roslyn (análisis semántico), no tree-sitter ni una
  búsqueda de texto. El criterio principal es el diagnóstico **IDE0005**
  («Remove unnecessary usings»), el mismo que Visual Studio muestra atenuado
  porque lleva la etiqueta `Unnecessary`. Si IDE0005 no se puede obtener (por
  ejemplo, porque su analizador no está activo o la severidad está en
  `none`), se usa **CS8019** («Unnecessary using directive») como respaldo.
- Diferencia: IDE0005 es un diagnóstico de estilo de Roslyn (analizador de
  importaciones innecesarias) que cubre el criterio de Visual Studio y trae
  la etiqueta `Unnecessary`. CS8019 es un diagnóstico oculto del compilador
  que se obtiene del modelo semántico; se usa en la app para la limpieza y la
  acción rápida (spec 078), pero su cobertura no es idéntica a la de IDE0005
  y no lleva la etiqueta que Visual Studio usa para atenuar. Por eso, si
  IDE0005 está disponible, manda su resultado (aunque sea vacío); CS8019 solo
  se usa cuando IDE0005 no se puede obtener.
- Una directiva `using` está en uso si algún nombre del archivo se resuelve a
  través de ella, aunque su espacio de nombres no aparezca escrito.
- Se consideran en uso, entre otros:
  - `using N;` cuando el archivo usa un tipo, atributo, espacio de nombres
    anidado o método de extensión que Roslyn enlaza a través de `N`.
  - `using static T;` cuando el archivo usa un miembro estático, tipo
    anidado o método de extensión de `T` sin calificarlo con `T`.
  - `using A = B;` cuando el archivo usa el alias `A`.
- Se consideran sin usar: un `using N;` sin símbolos enlazados a `N`, un
  `using static T;` cuyos miembros no se usan, un alias `A` que no se
  referencia (aunque su tipo de destino exista) y un `using` duplicado o
  cubierto por otro `using` del mismo archivo.
- Si el `using` tiene un error de compilación (por ejemplo, el espacio de
  nombres no existe), no se atenúa: se muestra como error, no como
  innecesario.
- Las directivas `global using` se evalúan por su uso en el conjunto de la
  compilación; no se atenúan solo porque el archivo que las declara no las
  use.
- Las directivas que están en una rama `#if` inactiva, o en archivos fuera de
  la solución o proyecto cargado, no se atenúan.

### FR-002 — Petición al sidecar

- El sidecar expone la consulta `textDocument/unusedImports` (JSON-RPC 2.0)
  que recibe la ruta del documento y devuelve los rangos de las directivas
  `using` innecesarias del documento abierto: `startLine`, `startCol`,
  `endLine`, `endCol` (UTF-16, 0-based, en el inicio y fin de la directiva
  `using`, sin comentarios finales) y el código de diagnóstico que lo motiva
  (`IDE0005` o, como respaldo, `CS8019`).
- La consulta usa el documento actual de la solución (incluidos los cambios
  enviados con `textDocument/didOpen` y `textDocument/didChange`) y no
  modifica la solución.
- El resultado puede estar vacío; si el documento no está en la solución,
  vale `[]` con un motivo en el campo `reason`.
- El cliente Rust (`vcs-csharp`) tiene el tipo de resultado para esta
  consulta y la app la pide en segundo plano; la UI no se bloquea esperando
  la respuesta.
- Una respuesta tardía de una versión anterior del documento se descarta: la
  atenuación corresponde siempre al texto visible actual.

### FR-003 — Presentación en el editor

- La atenuación cubre la directiva `using` completa: la palabra `using`, el
  nombre o alias y el `;`. No cubre el comentario final ni el espacio que
  sigue al `;`.
- El color atenuado se obtiene mezclando el color de sintaxis de cada
  carácter con el fondo del editor (o reduciendo su opacidad visual), de modo
  que todas las partes de la línea se vean más claras que una línea en uso y
  sigan conservando el tono de su categoría (palabra clave, espacio de
  nombres).
- La atenuación se aplica en el tema oscuro y en el tema claro, con un
  contraste suficiente para leer el texto.
- La atenuación no cambia la selección, el cursor, el plegado, los
  subrayados de diagnóstico ni la copia de texto; el texto copiado sigue
  igual.
- Si no hay resultado de Roslyn (documento sin proyecto, sidecar no
  disponible o documento recién escrito sin respuesta), el editor muestra el
  `using` con su color normal; nunca inventa una atenuación con
  tree-sitter.

### FR-004 — Actualización

- La atenuación se recalcula al abrir el documento, al cargar la solución, al
  recibir diagnósticos nuevos y tras una edición del texto, con una espera
  corta (agrupación de cambios) para no consultar al sidecar en cada tecla.
- Si el usuario añade o quita el uso de un `using`, la línea cambia de color
  normal a atenuado o al revés sin guardar el archivo.
- Al cambiar de pestaña, cada archivo conserva la atenuación de su propio
  estado.

## 5. Requisitos no funcionales

- Textos de UI y documentación en español, UTF-8 sin BOM.
- Sin dependencias nuevas en Rust ni en .NET: se usa Roslyn y el protocolo
  existente.
- La consulta y el repintado no bloquean el hilo de UI; el coste debe ser
  similar al de publicar diagnósticos tras una edición.
- La lógica de mezcla de color y de rangos es una función pura y testeable en
  `crates/app`.
- El nuevo método JSON-RPC se documenta en `README.md` y en el plan.

## 6. Casos límite y manejo de errores

- **Sidecar no disponible:** no se atenúa nada y la app sigue funcionando
  igual.
- **Archivo suelto sin `.csproj` ni `.sln`:** `textDocument/unusedImports`
  devuelve `[]`; el editor no atenúa.
- **Error de sintaxis en el archivo:** Roslyn puede seguir informando de
  `using` innecesarios; se respeta su resultado, pero no se atenúa una
  directiva que tenga un error propio.
- **Comentario tras el `using`:** el comentario conserva su color y no se
  atenúa.
- **Varias directivas en la misma línea** (separadas por `;`): cada directiva
  se evalúa y se pinta por separado.
- **Alias duplicado o `using` repetido:** se atenúa el que Roslyn considera
  innecesario, no todos.
- **Cambio rápido de texto:** las respuestas obsoletas se ignoran por número
  de versión de la consulta.
- **Tema claro y oscuro:** el color atenuado se calcula con el fondo del tema
  activo.

## 7. Criterios de aceptación de la iteración

- **AC-001:** En un proyecto de ejemplo, un archivo con `using System;`
  usado y `using System.IO;` sin usar muestra `using System.IO;` atenuado y
  `using System;` con su color normal (comprobado en el editor y en la
  prueba del sidecar). El rango devuelto indica `IDE0005`; si se desactiva
  IDE0005, el rango sigue apareciendo con `CS8019` como respaldo.
- **AC-002:** La prueba del sidecar cubre `using` normal usado y sin usar,
  `using static`, alias usado y sin usar, y método de extensión que hace
  necesario su `using`; los resultados coinciden con la tabla del plan y
  usan IDE0005 cuando está disponible.
- **AC-003:** Al añadir código que usa el espacio de nombres, el `using`
  atenuado vuelve a la normalidad al actualizarse; al borrar ese código,
  se atenúa de nuevo.
- **AC-004:** Un `using` con un error de compilación no se atenúa, y un
  `global using` usado en otro archivo del proyecto no se atenúa.
- **AC-005:** Pruebas unitarias en `crates/app` para el color atenuado en
  tema oscuro y claro y para aplicar rangos a un resaltado existente;
  `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde.
- **AC-006:** El smoke de UI muestra la atenuación en el editor con el
  proyecto de ejemplo, en tema oscuro y claro, y el texto no se altera.
- **AC-007:** Documentación actualizada (`README.md` con el método
  `textDocument/unusedImports` y la característica, y `specs/README.md` con
  esta especificación) y artefactos de la versión de `Cargo.toml`
  generados.

## 8. Preguntas abiertas

- Ninguna. Se elige IDE0005 (diagnóstico de Roslyn con etiqueta
  `Unnecessary`, el mismo que usa Visual Studio para atenuar `using`
  innecesarios), con CS8019 solo como respaldo, y no se añade ajuste de
  usuario.
