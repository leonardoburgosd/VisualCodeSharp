# Especificación 002 — Búsqueda y reemplazo, Ir a definición, formato de documento y corrección de Git sin repositorio

- **Estado:** Implementada (código, pruebas unitarias, contrato JSON-RPC y parte de UI verificados; smoke completo de UI pendiente)
- **Fecha:** 2026-12-18
- **Ámbito:** `vcs-core`, `vcs-csharp`, sidecar `RoslynBridge`, editor y UI de la app

## 1. Contexto y problema

Tras la iteración 001 (experiencia Visual Studio 2026: ventana de inicio, IDE,
compilar/ejecutar, NuGet, emuladores, Git), el editor sigue limitado en tareas
cotidianas y presenta un ruido visible en Salida:

1. Solo existe **Buscar** (`Ctrl+F` / `F3`), sin reemplazo ni opción de distinguir
   mayúsculas.
2. No hay navegación de código (**Ir a definición**, `F12`) ni **formato de
   documento** con Roslyn (`Ctrl+K, Ctrl+D`).
3. Al abrir una carpeta que no es un repositorio Git (por ejemplo, un proyecto
   recién creado en una carpeta temporal), `git status` termina con código 128 y
   la app muestra en rojo `Estado de Git: finalizó con errores (código 128)`,
   aunque la barra de estado ya ofrezca «Seleccionar repositorio» y «Agregar al
   control de código fuente».

Esta iteración aplica SDD para cubrir esas carencias y el defecto con pruebas y
verificación observables.

## 2. Objetivos y no objetivos

### Objetivos

- Búsqueda y reemplazo en el documento activo con opción de mayúsculas/minúsculas,
  reemplazo individual y reemplazo total en un solo paso de deshacer.
- Ir a definición con Roslyn (`F12`) en el mismo archivo o en otro archivo de la
  solución, con mensajes claros para símbolos de metadatos o posiciones sin símbolo.
- Dar formato al documento C# con Roslyn (`Ctrl+K, Ctrl+D`) conservando el cursor y
  siendo deshacible en un paso.
- Eliminar el error rojo de `git status` en carpetas sin repositorio Git.

### Fuera de alcance

- Expresiones regulares, reemplazo en toda la solución o «Buscar en archivos».
- Peek definition, renombrar símbolo, acciones rápidas o completar código.
- Depuración DAP, terminal integrada y multi-cursor.
- Cambios en la ventana de inicio o en la gestión de paquetes NuGet.

## 3. Historias de usuario

- **US-1:** Como desarrollador quiero buscar y reemplazar texto en el documento
  activo para renombrar identificadores o corregir literales sin salir del editor.
- **US-2:** Como desarrollador quiero pulsar `F12` sobre un símbolo para saltar a su
  definición (en el mismo archivo o en otro de la solución) y entender qué ocurre
  cuando el símbolo vive en metadatos.
- **US-3:** Como desarrollador quiero formatear el documento C# con Roslyn para
  normalizar sangría y espacios con un atajo estándar de Visual Studio.
- **US-4:** Como desarrollador quiero abrir una carpeta sin repositorio Git sin ver
  errores rojos en Salida y con las acciones de control de código fuente visibles
  en la barra de estado.

## 4. Requisitos funcionales

### FR-001 — Búsqueda con opción de mayúsculas

`Document` expone `find(query, from, case_sensitive)` que:

- Devuelve el rango `(inicio, fin)` en índices de `char` de la primera coincidencia
  no vacía a partir de `from` (incluido), con **salto circular** al inicio del
  documento si no hay más coincidencias hacia delante.
- Con `case_sensitive = false` compara sin distinguir mayúsculas/minúsculas; con
  `true` exige coincidencia exacta.
- Devuelve `None` si `query` está vacía o no aparece.
- Se usa en `Buscar siguiente`, `F3`, la búsqueda rápida de la barra de herramientas
  y el nuevo diálogo.

### FR-002 — Diálogo «Buscar y reemplazar»

- `Ctrl+F` (o Editar > Buscar...) abre el diálogo con foco en **Buscar**.
- `Ctrl+H` (o Editar > Reemplazar...) abre el mismo diálogo con foco en
  **Reemplazar con** y conserva el texto de búsqueda previo.
- El diálogo contiene: campo **Buscar**, campo **Reemplazar con**, casilla
  **Coincidir mayúsculas y minúsculas**, información del documento activo, una
  línea de mensaje de la última operación y los botones **Buscar siguiente**,
  **Reemplazar**, **Reemplazar todo** y **Cerrar**.
- `Enter` en el campo Buscar equivale a **Buscar siguiente**; `Esc` o clic fuera
  cierran el diálogo y devuelven el foco al editor.
- **Buscar siguiente** cierra el diálogo, selecciona la siguiente coincidencia y
  muestra su línea/columna en la barra de estado.
- **Reemplazar** y **Reemplazar todo** mantienen el diálogo abierto para poder
  repetir la operación y muestran el resultado en la línea de mensaje y en la barra
  de estado.

### FR-003 — Reemplazar (individual)

Con un documento activo y una consulta no vacía:

- Si la selección actual coincide exactamente con la consulta (respetando la opción
  de mayúsculas), se reemplaza la selección por el texto de reemplazo en un paso de
  deshacer y se selecciona la siguiente coincidencia (con salto circular) a partir
  del final del texto insertado.
- Si la selección no coincide, se selecciona la siguiente coincidencia sin
  modificar el documento y se informa al usuario de que pulse Reemplazar de nuevo.
- Sin documento activo o con consulta vacía se muestra un mensaje y no se modifica
  nada.

### FR-004 — Reemplazar todo

- Reemplaza todas las coincidencias **no solapadas** de izquierda a derecha en el
  documento activo por el texto de reemplazo, respetando mayúsculas/minúsculas.
- Toda la operación constituye **un único paso de deshacer** (`Ctrl+Z` restaura el
  texto original y `Ctrl+Y` la reaplica).
- Mantiene el cursor dentro del documento (posición mapeada o acotada) y preserva
  los finales de línea y caracteres Unicode existentes.
- Devuelve el número de reemplazos; si es 0 el documento no se marca como sucio ni
  se añade paso de deshacer.
- Tras reemplazar: se invalida el resaltado, se cierra el autocompletado, se
  sincroniza el documento con Roslyn y se muestra «N reemplazo(s) realizados».

### FR-005 — Ir a definición en el editor (`F12`)

- `F12` o Editar > Ir a definición solicitan al sidecar la definición del símbolo
  bajo el cursor del documento activo.
- Si Roslyn devuelve una ubicación en código fuente:
  - Si el archivo destino ya está abierto (aunque tenga cambios sin guardar), se
    cambia a esa pestaña y se usa su contenido actual.
  - Si no está abierto, se abre en una pestaña nueva sin cerrar las existentes.
  - El cursor se coloca al inicio de la definición y, si el rango está en la misma
    línea, se selecciona el identificador; la vista se desplaza hasta él.
  - La barra de estado indica archivo, línea y columna.
- Si el símbolo está definido en metadatos (por ejemplo `Console.WriteLine`), se
  muestra un mensaje informativo con el nombre del símbolo, sin registrar errores
  rojos ni abrir archivos.
- Sin documento activo, con Roslyn no listo, documento no sincronizado, posición
  sin símbolo o error del sidecar se muestra un mensaje claro y no se altera el
  estado del editor.
- Editar > Ir a definición aparece en el menú con el atajo `F12`.

### FR-006 — Soporte Roslyn `textDocument/definition`

- `RoslynBridge` atiende `textDocument/definition` con parámetros
  `{ "path", "line", "character" }` (línea/columna UTF-16 0-based) y responde:
  - `{ "locations": [{ "path", "line", "col", "endLine", "endCol" }], "symbol": "...", "metadata": false, "reason": null }`
    cuando hay definiciones en código fuente (una o varias, p. ej. clases parciales).
  - `{ "locations": [], "symbol": "...", "metadata": true, "reason": "metadata" }`
    cuando el símbolo solo existe en metadatos.
  - `{ "locations": [], "reason": "notInWorkspace" | "noSymbol" }` en los casos
    correspondientes.
- Resuelve alias de espacio de nombres, símbolos declarados e invocados, y usa la
  definición en código fuente de la solución cuando el símbolo proviene de metadatos
  pero tiene implementación en la solución.
- Para constructores implícitos sin ubicación propia, recurre a la ubicación del
  tipo contenedor.
- Errores internos se registran en stderr y se devuelven como respuesta válida
  (no bloquean el sidecar).

### FR-007 — Dar formato al documento (`Ctrl+K, Ctrl+D`)

- La secuencia `Ctrl+K` seguida de `Ctrl+D` (en menos de 3 segundos) y la acción
  Editar > Dar formato al documento solicitan `textDocument/formatting` al sidecar.
- Si el sidecar devuelve texto formateado distinto del actual:
  - Se reemplaza todo el documento en **un solo paso de deshacer**.
  - Se conserva la posición del cursor (línea/columna acotada al nuevo contenido).
  - El documento queda marcado como sucio, se invalida el resaltado, se cierra el
    autocompletado y se sincroniza con Roslyn.
  - La barra de estado indica «Formato aplicado al documento».
- Si el texto ya estaba formateado se informa «El documento ya tiene el formato
  correcto» sin modificar el documento ni añadir paso de deshacer.
- Archivo fuera del proyecto cargado, Roslyn no listo, documento no sincronizado o
  error del sidecar muestran un mensaje claro y no alteran el documento.

### FR-008 — Soporte Roslyn `textDocument/formatting`

- `RoslynBridge` atiende `textDocument/formatting` con `{ "path" }` y responde:
  `{ "ok": true, "changed": bool, "text": "...", "reason": null }`, o
  `{ "ok": false, "changed": false, "text": null, "reason": "notInWorkspace" | <mensaje> }`.
- Usa `Microsoft.CodeAnalysis.Formatting.Formatter` con las opciones del workspace
  Roslyn; no modifica archivos en disco.

### FR-009 — Corrección: carpetas sin repositorio Git

- Al abrir un espacio de trabajo que no es repositorio Git, el trabajo de estado de
  Git no debe escribir en `Salida` la línea roja
  `Estado de Git: finalizó con errores (código 128)` ni errores derivados de
  `fatal: not a git repository`.
- El estado interno del workspace sigue marcando `git_is_repo = false`, por lo que
  la barra de estado muestra «Seleccionar repositorio» y «Agregar al control de
  código fuente» y el diálogo de Git ofrece «Inicializar repositorio».
- Otras rutas de error (por ejemplo, `git` no instalado al lanzar el proceso) siguen
  registrando un mensaje de error.

### FR-010 — Documentación y ayuda de atajos

- `Ayuda > Atajos de teclado` incluye `Ctrl+H`, `F12` y `Ctrl+K, Ctrl+D`.
- `README.md` documenta las nuevas funciones, atajos y limitaciones actualizadas.
- `specs/README.md` refleja la iteración 002 y su estado.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml` ni paquetes NuGet nuevos.
- La UI y los mensajes nuevos están en español y usan los estilos existentes
  (`theme`, `dialog_frame`, `primary_button`, etc.).
- Las operaciones con Roslyn son asíncronas en el sidecar y no bloquean la UI;
  las respuestas se asocian por `Pending` sin bloquear el bucle de eventos.
- El coste de `find`/`replace_all` es lineal en el tamaño del documento.

## 6. Casos límite y manejo de errores

- Consulta vacía: no busca, no reemplaza; mensaje al usuario.
- Consulta que coincide con la selección actual solo si difiere en mayúsculas y la
  casilla está desactivada: se considera coincidencia.
- Reemplazo que contiene la consulta (p. ej. `foo` → `foofoo`): no entra en bucle;
  el reemplazo total recorre el texto original una sola vez.
- Consulta solapada consigo misma (`aa` en `aaaa`): dos reemplazos no solapados.
- Documento vacío o selección al final del documento: `find`/`replace_all` no
  entran en pánico.
- Cursor dentro de una coincidencia reemplazada: se recoloca al inicio del texto
  de reemplazo o se acota al final del documento.
- F12 sobre palabras clave o espacios: el sidecar devuelve `noSymbol` o metadatos y
  la UI muestra un mensaje sin error rojo.
- F12 a un archivo ya abierto y modificado: no se recarga desde disco.
- F12 a un archivo de otra carpeta fuera del workspace: se abre igualmente la
  pestaña con el archivo; Roslyn no lo tendrá sincronizado, pero la navegación
  funciona.
- Formato con archivo vacío o sin cambios: `changed = false`; mensaje informativo.
- `Ctrl+K` seguido de una tecla distinta o tras más de 3 segundos: no formatea; el
  prefijo caduca.
- `git status` con código 128 y texto de «not a git repository» (o salida vacía):
  se trata como carpeta sin repositorio sin error rojo.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Pruebas unitarias en `vcs-core` cubren `find` (dirección, salto
  circular, mayúsculas, Unicode) y `replace_all` (vacío, sensible a mayúsculas,
  no solapado, un solo deshacer/redo, cursor mapeado, contador). `cargo test
  --workspace` pasa.
- **AC-002:** `cargo check --workspace --all-targets` termina sin errores ni avisos
  y `scripts\build.ps1 -Configuration Debug` termina con código 0 y sin errores.
- **AC-003:** Prueba directa JSON-RPC contra `RoslynBridge` sobre un proyecto
  temporal con dos archivos verifica: definición en el mismo archivo, definición
  cruzada entre archivos, símbolo de metadatos y formato de un archivo
  desformateado.
- **AC-004:** Smoke de UI con la app compilada: diálogo Buscar y reemplazar visible;
  Reemplazar todo modifica el documento y `Ctrl+Z` lo restaura; `F12` sobre una
  llamada abre el archivo de definición con el identificador seleccionado;
  `Ctrl+K, Ctrl+D` formatea el documento; abrir una carpeta sin Git no muestra
  errores rojos de Git en Salida.
- **AC-005:** `README.md`, la ayuda de atajos y `specs/README.md` están
  actualizados; `tasks.md` tiene todas las tareas marcadas y la verificación
  anotada; la especificación figura como `Verificada`.
