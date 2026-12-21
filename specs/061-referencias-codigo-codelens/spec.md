# Especificación 061 — Referencias del código con CodeLens y panel de referencias

- **Estado:** Verificada
- **Fecha:** 2026-12-20
- **Ámbito:** `src-dotnet/RoslynBridge/BridgeService.cs`, `crates/csharp/src/lib.rs`, `crates/app/src/editor.rs`, `crates/app/src/app.rs`, `crates/app/src/theme.rs` y, si hace falta, un módulo nuevo `crates/app/src/references.rs`
- **Relación con otras especificaciones:** usa el mismo patrón de petición y respuesta que `textDocument/definition` (especificación 002) y la navegación a una ubicación (`goto_location`). No cambia el resaltado de sintaxis (059) ni el flujo de actualización (060).

## 1. Contexto y problema

Hoy el editor no muestra cuántas veces se usa un tipo o un miembro. Para saberlo, el usuario debe abrir cada archivo o usar la búsqueda de texto, que no entiende de símbolos.

El usuario quiere ver, encima de cada declaración, un texto como «4 referencias» (imagen de ejemplo 1). Al hacer clic en ese texto, la app debe buscar las referencias reales del símbolo con Roslyn y mostrar un panel como el de la imagen de ejemplo 2: agrupadas por archivo, con el número de línea, la línea de código y cada aparición resaltada.

## 2. Objetivos y no objetivos

### Objetivos

- Mostrar encima de las declaraciones del documento activo el número de referencias del símbolo («N referencias»).
- Al hacer clic en el texto, pedir a Roslyn todas las referencias del símbolo en la solución.
- Mostrar un panel anclado a la declaración con las referencias agrupadas por archivo, la línea de código y la aparición resaltada.
- Permitir ir a una referencia con un clic (abrir el archivo, colocar el cursor y seleccionar el identificador).
- Mantener los textos en español y el estilo visual de Visual Studio 2026.

### Fuera de alcance

- Renombrar el símbolo o editar desde el panel de referencias.
- «Ver todas las referencias» en una ventana o panel inferior independiente.
- Búsqueda de referencias de símbolos de metadatos (solo implementación en la solución).
- Resaltar las referencias dentro del propio editor (marcado de palabras relacionadas) cuando el panel está abierto.
- Cambiar el protocolo de los métodos existentes (`completion`, `definition`, `formatting`).

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver encima de una clase o miembro cuántas referencias tiene, sin abrir otra vista.
- **US-2:** Como usuario quiero hacer clic en «N referencias» y ver todas las apariciones agrupadas por archivo, con la línea de código, para entender dónde se usa el símbolo.
- **US-3:** Como usuario quiero hacer clic en una referencia del panel para abrir ese archivo en esa línea con el identificador seleccionado.
- **US-4:** Como usuario quiero cerrar el panel, plegar archivos y actualizar los números cuando edito el código.

## 4. Requisitos funcionales

### FR-001 — Protocolo Roslyn: lentes de código

- `RoslynBridge` atiende el método `textDocument/codeLens` con parámetros `{ "path": "<ruta>", "version": <número opcional> }`.
- La respuesta es `{ "lenses": [ ... ], "reason": "<motivo opcional>" }`.
- Cada lente describe una declaración del documento abierto con:
  ```json
  {
    "symbol": "EmailRequest",
    "kind": "class",
    "references": 4,
    "line": 12,
    "col": 18,
    "endLine": 12,
    "endCol": 30,
    "declarationLine": 11
  }
  ```
  Donde `line`/`col`/`endLine`/`endCol` son la ubicación del identificador de la declaración (UTF-16, base 0) y `declarationLine` es la línea (base 0) encima de la cual se dibuja la lente.
- Se generan lentes para declaraciones con nombre de la solución: clases, estructuras, registros, interfaces, enumeraciones, delegados, métodos, constructores, propiedades, campos, eventos y miembros de enumeración. Se excluyen espacios de nombres, variables locales, parámetros, directivas `using` y símbolos generados por el compilador.
- `references` es el número de apariciones del símbolo en los documentos fuente de la solución, sin contar la propia declaración. Cada aparición es una ubicación (por ejemplo, dos apariciones en la misma línea cuentan dos veces).
- Las declaraciones parciales muestran una sola lente, en su primera declaración fuente.
- Si el archivo no pertenece al proyecto cargado, no hay solución o el documento no está sincronizado, la respuesta no tiene lentes y lleva `reason` (`notInWorkspace`, `noSolution`, `unsupportedLanguage`).
- La respuesta es determinista y ordenada por `declarationLine` ascendente y luego por `col`.

### FR-002 — Protocolo Roslyn: referencias de un símbolo

- `RoslynBridge` atiende el método `textDocument/references` con parámetros `{ "path": "<ruta>", "line": <0>, "character": <0> }`.
- La posición (`line`, `character`, UTF-16, base 0) es la del identificador de la declaración sobre la que está la lente o el cursor.
- La respuesta tiene el formato:
  ```json
  {
    "symbol": "EmailRequest",
    "kind": "class",
    "total": 4,
    "declaration": { "path": "<ruta absoluta>", "line": 12, "col": 18, "endLine": 12, "endCol": 30 },
    "groups": [
      {
        "path": "<ruta absoluta>",
        "relativePath": "Services\\NotificationApplication.cs",
        "collapsed": false,
        "references": [
          { "line": 33, "col": 39, "endLine": 33, "endCol": 51, "lineText": "        EmailRequest emailRequest = new EmailRequest();" }
        ]
      }
    ],
    "reason": null
  }
  ```
- `relativePath` es la ruta relativa a la raíz cargada del workspace, con el separador `\` para que el grupo se lea como en Visual Studio.
- Cada referencia es una aparición del identificador (no la línea completa): pueden existir varias referencias en la misma línea.
- `lineText` es el texto completo de la línea del archivo donde aparece la referencia.
- El grupo del documento activo va primero; el resto se ordena por `relativePath` y las referencias por línea y columna.
- El total (`total`) es la suma de referencias de todos los grupos.
- Si no hay símbolo en la posición, el símbolo está en metadatos o el archivo no está en la solución, la respuesta devuelve `groups` vacío y `reason` (`noSymbol`, `metadata`, `notInWorkspace`).
- Las referencias de metadatos generados, comentarios y cadenas de texto no se incluyen.

### FR-003 — Lentes en el editor

- El editor dibuja cada lente en una fila visual propia, encima de la línea de la declaración, alineada con el comienzo del texto de esa línea (no dentro del margen de números).
- El texto de la lente es «1 referencia» para una, «N referencias» para varias y «0 referencias» para ninguna. El estilo es el azul de enlace del tema (`theme::TEXT_LINK` o el color de enlace más cercano del tema) y pasa a subrayado al pasar el ratón.
- Las lentes no forman parte del texto: no se pueden editar, seleccionar, copiar ni mover con el cursor. Las filas visuales de lente no tienen número de línea.
- El resto del editor sigue correcto con las filas de lente: clic, arrastre, doble clic, selección, caret, desplazamiento para ver el cursor, subrayado de diagnósticos, resaltado de sintaxis y guías de sangría usan la fila visual correcta.
- Una altura de fila de lente es un 80 % de la altura de fila del código, para no separar en exceso las declaraciones.
- Las lentes solo se dibujan para las líneas visibles en la ventana del editor.
- Una lente con «0 referencias» se muestra atenuada y no es clicable.
- Si no hay lentes (archivo fuera del workspace, Roslyn no listo o sin declaraciones), el editor se ve igual que hoy.

### FR-004 — Clic en la lente y panel de referencias

- Al hacer clic en una lente con una o más referencias, la app pide `textDocument/references` para la posición de la declaración y muestra el estado «Buscando referencias…» en la barra de estado.
- La app no bloquea la interfaz mientras espera la respuesta.
- Cuando llega la respuesta, se abre un panel anclado justo debajo de la línea de la declaración (estilo «Ver definición» de Visual Studio), dentro del área del editor y por encima del texto.
- El panel muestra:
  - una cabecera con «N referencias» y, debajo, la línea de la declaración con resaltado de sintaxis (como en la imagen 2);
  - un grupo por archivo con la ruta relativa, el número de referencias entre paréntesis y una flecha para plegar o desplegar el grupo;
  - una fila por referencia con el número de línea, la línea de código y cada aparición del identificador resaltada en azul;
  - el enlace «Contraer todo» cuando hay más de un grupo abierto; al pulsarlo se pliegan todos los grupos y el texto cambia a «Expandir todo»;
  - un botón con icono para abrir el archivo del grupo sin seleccionar una referencia concreta.
- El grupo del documento activo empieza desplegado; los demás empiezan desplegados si hay como máximo tres archivos y plegados si hay más.
- Si el panel no cabe en el ancho del editor, las líneas de código se recortan con puntos suspensivos; el panel tiene un ancho máximo y un alto máximo con desplazamiento vertical.
- Las referencias se muestran en el orden de FR-002 y con una sola línea de texto por referencia.
- El panel se cierra con `Esc`, con el botón de cerrar o al hacer clic fuera de él.
- Al hacer clic en una fila de referencia, se abre su archivo, se coloca el cursor en el identificador y se selecciona (mismo comportamiento que `goto_location`) y el panel se cierra.
- El botón de abrir archivo del grupo abre el archivo en la primera referencia del grupo y cierra el panel.
- Si la respuesta llega vacía o con error, no se abre el panel y se informa del motivo en la barra de estado y en Salida (Roslyn), como hace «Ir a definición».
- Si el usuario mueve el cursor, edita o cambia de pestaña mientras el panel está abierto, el panel se cierra. Si llega una respuesta que ya no corresponde al documento o a la posición activa, se descarta.

### FR-005 — Atajo y menú

- `Shift+F12` busca las referencias del símbolo bajo el cursor y abre el mismo panel. Si la posición no es una declaración se usa la misma petición `textDocument/references` (Roslyn resuelve el símbolo bajo el cursor).
- El menú **Editar** incluye «Buscar todas las referencias» con el atajo `Shift+F12`, después de «Ir a definición».
- Los atajos existentes no cambian.

### FR-006 — Actualización de las lentes

- La app pide `textDocument/codeLens` al abrir un archivo C# sincronizado, al enviar un `textDocument/didChange` tras una pausa de 500 ms sin teclado y cuando el sidecar termina `workspace/open`.
- Las peticiones llevan la versión del documento (`version`). Las respuestas de una versión anterior se descartan.
- Mientras llega una respuesta nueva se mantienen las lentes anteriores; si la respuesta trae una lista vacía, se quitan.
- Si la petición falla o Roslyn no está listo, se quitan las lentes del documento sin mostrar un error rojo; el motivo se registra en Salida (Roslyn) una sola vez por archivo.
- Si el archivo no es C# o no está sincronizado, no se piden lentes.

### FR-007 — Pruebas y documentación

- Pruebas unitarias en `crates/csharp` para leer `CodeLensResult` y `ReferencesResult` (incluye referencias en la misma línea, grupos, `relativePath`, `reason` y respuestas vacías).
- Pruebas unitarias en `crates/app` para el mapeo de filas visuales con lentes (línea de documento ↔ fila visual, alto total, acierto de clic) y para el texto «0 referencias», «1 referencia», «N referencias».
- Comprobación de integración con el sidecar: un archivo con una clase usada varias veces devuelve lentes con el recuento correcto y grupos de referencias con las ubicaciones esperadas.
- `README.md`, la tabla de atajos (que incluye `Shift+F12`) y `specs/README.md` se actualizan al implementar.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en Rust ni en .NET: se usa `Microsoft.CodeAnalysis.FindSymbols.SymbolFinder` (ya referenciado por `RoslynBridge`) y egui.
- La búsqueda de lentes y referencias no debe retrasar el autocompletado ni «Ir a definición»: el sidecar toma una instantánea de `Solution` y calcula fuera del semáforo `_gate`.
- Las lentes de un documento se limitan a 200 declaraciones; si hay más, solo se muestran las primeras 200 en orden de línea y se registra el recorte en Salida.
- Los procesos externos siguen el patrón de `runner.rs`; no se añade ninguno nuevo.
- La interfaz y los textos están en español; el código y los archivos mantienen UTF-8 sin BOM.

## 6. Casos límite y manejo de errores

- **Símbolo sin referencias:** lente «0 referencias» atenuada y no clicable.
- **Varias declaraciones parciales del mismo tipo:** una lente en la primera; las referencias se cuentan una sola vez.
- **Referencias dentro de la propia declaración:** no se cuentan como referencias externas (solo las apariciones del símbolo distintas de la declaración).
- **Símbolo de metadatos (por ejemplo `Console.WriteLine`):** no hay lente; en el panel manual se indica que el símbolo está en metadatos.
- **Archivo fuera de la solución:** sin lentes; `Shift+F12` muestra «El archivo no pertenece al proyecto cargado en Roslyn».
- **Solución grande o muchas referencias:** el recorte de 200 lentes y el límite de 500 referencias por símbolo evitan respuestas enormes; si se supera el límite, se indica «Se muestran las primeras 500 referencias».
- **Edición mientras se calculan las referencias:** la respuesta de la versión anterior se descarta.
- **Archivo de una referencia eliminado o movido:** el grupo se omite y se registra en Salida.
- **Respuesta lenta o cancelada:** el panel no se abre si el documento cambió; la interfaz sigue respondiendo.
- **Sin sidecar o sin .NET:** las lentes no aparecen y el editor funciona igual que hoy.

## 7. Criterios de aceptación de la iteración

- **AC-001:** En un archivo C# abierto en la solución, las declaraciones con nombre muestran «N referencias» encima de su línea y el número coincide con las apariciones que devuelve Roslyn.
- **AC-002:** Al hacer clic en una lente se abre el panel con la cabecera «N referencias», la declaración y los grupos por archivo, cada referencia con su línea y la aparición resaltada, como en la imagen 2.
- **AC-003:** «Contraer todo» pliega los grupos, las flechas los pliegan o despliegan por grupo y el panel se cierra con `Esc` o al hacer clic fuera.
- **AC-004:** Al hacer clic en una referencia se abre su archivo en la línea correcta con el identificador seleccionado; `Shift+F12` y **Editar → Buscar todas las referencias** abren el mismo panel.
- **AC-005:** El editor mantiene clic, selección, cursor, diagnósticos y desplazamiento correctos con lentes visibles y después de editar el documento.
- **AC-006:** Hay pruebas unitarias de los DTO y del mapeo de filas, y una comprobación de integración con el sidecar.
- **AC-007:** `cargo check --workspace --all-targets`, `cargo test --workspace` y `scripts\build.ps1 -Configuration Debug` terminan sin errores; `README.md`, `specs/README.md` y el estado de la especificación están actualizados.

## 8. Preguntas abiertas

- Ninguna.
