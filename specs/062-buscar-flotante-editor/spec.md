# Especificación 062 — Buscador flotante del editor estilo VS Code

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/theme.rs`, `crates/app/src/icons.rs` y, si hace falta, un módulo nuevo `crates/app/src/find.rs`
- **Relación con otras especificaciones:** amplía la especificación 002 (búsqueda y reemplazo). Mantiene `Document::find` y `Document::replace_all` de `vcs-core` y las convenciones de la constitución (textos en español, un solo paso de deshacer, sin dependencias nuevas). No cambia el resaltado de sintaxis (059) ni el panel de referencias (061).

## 1. Contexto y problema

Hoy `Ctrl+F` abre el diálogo modal «Buscar y reemplazar» (imagen 1). Ocupa el centro de la pantalla, tapa el código y obliga a buscar a ciegas: no muestra cuántas coincidencias hay, no permite ir a la anterior, no resalta todas las apariciones y no se puede seguir editando mientras está abierto. Además solo busca en el documento activo.

El usuario quiere un buscador flotante en la esquina superior derecha del editor, como el de Visual Studio Code (imágenes 2 y 3): compacto, con recuento de coincidencias, flechas para anterior y siguiente, opciones de búsqueda, selector de ámbito, y una fila de reemplazo que se despliega o pliega.

## 2. Objetivos y no objetivos

### Objetivos

- Sustituir el diálogo modal por un widget flotante anclado a la esquina superior derecha del área del editor.
- Mantener el foco en el editor cuando el widget está abierto: escribir con el foco fuera del campo busca con el texto actual.
- Mostrar el recuento de coincidencias («3 de 12», «Sin resultados») y resaltar todas las apariciones en el editor.
- Navegar con anterior y siguiente (`Enter`, `Shift+Enter`, flechas y `F3` / `Shift+F3`) con salto circular.
- Ofrecer las opciones `Aa` (mayúsculas y minúsculas), `ab` (palabra completa), `.*` (expresión regular) y `AB` (conservar mayúsculas/minúsculas en el reemplazo).
- Ofrecer la fila de reemplazo con **Reemplazar** y **Reemplazar todo**.
- Ofrecer el ámbito **Documento actual** y **Toda la solución** (o la carpeta abierta).
- Mantener los atajos existentes (`Ctrl+F`, `Ctrl+H`, `F3`) y toda la lógica de edición de la especificación 002.

### Fuera de alcance

- Buscar en archivos excluidos por `.gitignore` o fuera de la solución cargada.
- Búsqueda incremental en segundo plano con cancelación por streaming (la búsqueda en la solución se hace al cambiar la consulta o las opciones, con una sola petición).
- Guardar el histórico de búsquedas.
- Reemplazo en la solución completa (solo se permite en el documento activo).
- Cambiar el protocolo del sidecar Roslyn. La búsqueda en la solución se hace en Rust sobre los archivos fuente.

## 3. Historias de usuario

- **US-1:** Como usuario quiero pulsar `Ctrl+F` y ver un campo de búsqueda pequeño en la esquina superior derecha para no tapar el código.
- **US-2:** Como usuario quiero ver «N de M» coincidencias y todas resaltadas en el editor para saber dónde estoy.
- **US-3:** Como usuario quiero ir a la siguiente o a la anterior coincidencia con `Enter`, `Shift+Enter` o las flechas.
- **US-4:** Como usuario quiero buscar con mayúsculas, palabra completa o expresión regular, y reemplazar conservando mayúsculas.
- **US-5:** Como usuario quiero elegir entre el documento actual y toda la solución y abrir los resultados en su archivo.
- **US-6:** Como usuario quiero pulsar `Ctrl+H` para ver también la fila de reemplazo, y plegarla con el botón de alternar.
- **US-7:** Como usuario quiero cerrar el widget con `Esc` o con el botón `×` y volver al editor con el foco intacto.

## 4. Requisitos funcionales

### FR-001 — Widget flotante anclado al editor

- `Ctrl+F` y **Editar → Buscar...** abren el widget de búsqueda en la esquina superior derecha del área del editor, con un margen de 8 px respecto del borde superior y del derecho del editor.
- El widget queda fijo en la esquina superior derecha de la zona visible del editor: al hacer scroll del código (horizontal o vertical) no se mueve en ningún sentido (corrección 0.6.0).
- El widget es un panel flotante por encima del texto (`egui::Area` con orden superior), no modal: no oscurece el fondo ni bloquea el editor.
- El widget tiene como máximo 340 px de ancho y este contenido, de arriba abajo:
  1. Fila de búsqueda: botón de alternar reemplazo (chevron hacia abajo si está plegado, hacia arriba si está desplegado), campo **Buscar...**, botón de opciones (lupa o ajustes si no caben), flecha arriba (anterior), flecha abajo (siguiente) y botón `×` (cerrar). En la fila se muestra el recuento de coincidencias a la derecha del campo: «N de M» o «Sin resultados».
  2. Fila de reemplazo (solo cuando está desplegada): campo **Reemplazar...** y botones **Reemplazar** y **Reemplazar todo** con icono y texto de ayuda (tooltip).
  3. Fila de opciones: botones de alternar `Aa` (Coincidir mayúsculas y minúsculas), `ab` (Solo palabras completas), `.*` (Usar expresión regular), `AB` (Conservar mayúsculas y minúsculas en el reemplazo, solo visible con la fila de reemplazo desplegada) y el selector de ámbito con las opciones **Documento actual** y **Toda la solución** (o **Toda la carpeta** si solo hay carpeta abierta).
- Los botones de alternar activos se ven con el color de acento del tema (`theme::ACCENT`) y fondo tenue; los inactivos con `theme::TEXT_DIM`.
- El widget usa el fondo y borde del tema (`theme::PANEL_BG`, borde `theme::BORDER`, esquinas redondeadas de 4 px) y una sombra suave.
- El widget se oculta por completo al cerrarlo. No deja espacio reservado en el editor.

### FR-002 — Foco y teclado

- Al abrir con `Ctrl+F` o `Ctrl+H`, el foco va al campo **Buscar...** y el texto queda seleccionado si ya tenía contenido.
- Con `Ctrl+H` o **Editar → Reemplazar...**, el widget se abre con la fila de reemplazo desplegada y el foco en **Reemplazar...**, conservando el texto de búsqueda previo (como en la especificación 002).
- Con el foco en el editor y el widget abierto, escribir caracteres imprimibles, `Backspace` o `Supr` actualiza el campo de búsqueda y recalcula las coincidencias; el editor no recibe esas pulsaciones mientras se escribe la consulta. `Esc` en ese estado cierra el widget y devuelve el modo normal de edición.
- Con el foco en **Buscar...**:
  - `Enter` va a la siguiente coincidencia.
  - `Shift+Enter` va a la anterior.
  - `Esc` cierra el widget y devuelve el foco al editor.
- Con el foco en **Reemplazar...**:
  - `Enter` ejecuta **Reemplazar**.
  - `Ctrl+Alt+Enter` ejecuta **Reemplazar todo**.
  - `Esc` cierra el widget y devuelve el foco al editor.
- `F3` y `Shift+F3` con el widget cerrado siguen buscando siguiente y anterior con la última consulta y opciones (comportamiento de la especificación 002 ampliado a la anterior).
- `Ctrl+F` con el widget ya abierto no lo duplica: solo le devuelve el foco y selecciona el texto.
- `Esc` con el widget abierto y el foco en el editor lo cierra sin modificar el documento.

### FR-003 — Coincidencias y resaltado

- Al cambiar la consulta, las opciones o el ámbito, la app recalcula las coincidencias y actualiza el recuento.
- El recuento es «N de M», donde `M` es el total de coincidencias y `N` es la posición de la coincidencia actual (1-based). Si no hay coincidencias se muestra «Sin resultados» en color de aviso. Si la consulta está vacía no se muestra recuento.
- Todas las coincidencias del documento activo se resaltan en el editor con un fondo tenue (`theme::FIND_MATCH_BG`); la coincidencia actual se resalta con un fondo más fuerte (`theme::FIND_CURRENT_BG`). Los colores son distinguibles en el tema oscuro y no tapan la sintaxis.
- La coincidencia actual se selecciona en el editor y la vista se desplaza hasta ella. Al pulsar siguiente o anterior, el cursor pasa a la nueva coincidencia actual y la anterior vuelve al resaltado tenue.
- Si se edita el documento mientras el widget está abierto, las coincidencias se recalculan tras la edición y la coincidencia actual se conserva si sigue siendo válida; si no, pasa a la más cercana a partir del cursor.
- En **Toda la solución**, el editor resalta solo las coincidencias del documento activo; la lista de resultados se muestra en el panel de resultados de búsqueda (FR-006).

### FR-004 — Búsqueda: mayúsculas, palabra completa y expresión regular

- `Aa` activa la comparación exacta de mayúsculas y minúsculas; desactivado compara sin distinguir (valor por defecto: desactivado).
- `ab` exige que la coincidencia no esté precedida ni seguida por un carácter de palabra (letra, dígito o `_`). Las coincidencias que tocan el inicio o el final del documento son válidas.
- `.*` interpreta la consulta como expresión regular (sintaxis de la caja `regex` de Rust si ya está en el árbol de dependencias; si no lo está, se justifica en el plan o se usa un motor propio sencillo). La búsqueda es línea a línea; `^` y `$` se refieren al inicio y al final de cada línea. Las expresiones vacías o inválidas no producen coincidencias y muestran «Expresión regular no válida» en color de aviso; no bloquean la interfaz.
- Las opciones son excluyentes en lo que no tenga sentido: `.*` y `ab` pueden combinarse; `Aa` se aplica también en modo expresión regular (afecta a las clases de caracteres y a las letras literales).
- Las opciones y el ámbito se conservan entre aperturas del widget y durante la sesión.

### FR-005 — Reemplazar y reemplazar todo

- **Reemplazar** con la coincidencia actual seleccionada:
  - si la selección coincide con la consulta y las opciones, la sustituye por el texto de reemplazo y pasa a la siguiente coincidencia;
  - si no coincide, selecciona la siguiente coincidencia sin editar y lo indica en la barra de estado.
- **Reemplazar todo** sustituye todas las coincidencias del documento activo en **un único paso de deshacer** y muestra «N reemplazo(s) realizados» en la barra de estado.
- Con `AB` activo (conservar mayúsculas), el texto insertado adapta la capitalización a cada coincidencia: si la coincidencia está toda en mayúsculas, el reemplazo va en mayúsculas; si empieza con mayúscula, el reemplazo empieza con mayúscula; en el resto, se inserta tal cual. En modo expresión regular, las referencias `$1`, `$2`, ... del reemplazo se sustituyen por el grupo correspondiente y `$$` produce `$`.
- Con expresión regular no válida o consulta vacía no se modifica el documento y se muestra el motivo en la barra de estado.
- La edición invalida el resaltado, cierra el autocompletado, sincroniza con Roslyn y mantiene el widget abierto (como hoy con **Reemplazar** y **Reemplazar todo**).

### FR-006 — Ámbito y búsqueda en la solución

- El selector de ámbito ofrece **Documento actual** (valor por defecto) y **Toda la solución** cuando hay una solución cargada, o **Toda la carpeta** cuando solo hay una carpeta abierta.
- En **Toda la solución** / **Toda la carpeta**, la búsqueda revisa los archivos de texto de la solución o de la carpeta (extensiones de código y texto: `.cs`, `.csproj`, `.sln`, `.razor`, `.xaml`, `.json`, `.xml`, `.md`, `.txt`, `.config`, `.props`, `.targets`, `.css`, `.html`, `.js`, `.ts`), excluyendo `bin`, `obj`, `.git`, `node_modules` y carpetas ocultas.
- Los resultados se agrupan por archivo en un panel de resultados de búsqueda y cada resultado muestra la ruta relativa, la línea y el texto de la línea con la aparición resaltada.
- Al hacer clic en un resultado se abre su archivo, se coloca el cursor y se selecciona la coincidencia, y el widget sigue abierto.
- Si la solución o carpeta tiene más de 2000 archivos o la búsqueda supera 5000 coincidencias, se limita el resultado y se indica «Se muestran los primeros 5000 resultados».
- La búsqueda se ejecuta sin bloquear el hilo de UI (en un hilo de trabajo o en lotes) y los resultados de una consulta anterior se descartan si la consulta cambió.
- **Reemplazar** y **Reemplazar todo** solo están habilitados en **Documento actual**; en la solución se muestran deshabilitados con el texto de ayuda «El reemplazo solo está disponible en el documento actual».
- Si no hay solución ni carpeta abierta, el selector solo ofrece **Documento actual**.

### FR-007 — Cierre y compatibilidad

- El widget se cierra con `Esc`, con el botón `×` y al cerrar el último documento.
- Al cerrarse se quitan los resaltados de coincidencias y el foco vuelve al editor.
- El diálogo modal `Dialog::Find` (`show_find_dialog`) se elimina. `Ctrl+F`, `Ctrl+H`, **Editar → Buscar...** y **Editar → Reemplazar...** usan el widget.
- `F12`, `Shift+F12` y el resto de atajos no cambian.
- El widget no se muestra en la ventana de inicio ni sobre los diálogos modales de la app (por ejemplo ajustes o Git); si se abre un diálogo modal con el widget abierto, el widget se oculta hasta cerrar el diálogo.

### FR-008 — Pruebas y documentación

- Pruebas unitarias de la lógica pura (en `crates/app/src/find.rs` o `crates/core` si se mueve `Document`):
  - coincidencias con mayúsculas, palabra completa y expresión regular (incluidas expresiones inválidas);
  - recuento y posición actual con salto circular;
  - reemplazo con `AB` (mayúsculas, capitalización y resto);
  - sustitución de grupos `$1` en expresión regular.
- Pruebas unitarias de `Document::find_all` en `crates/core` (si se añade) con texto vacío, sin coincidencias y varias en la misma línea.
- `README.md`, la tabla de atajos (`Shift+F3`, etc.) y `specs/README.md` se actualizan al implementar.

## 5. Requisitos no funcionales

- Sin dependencias nuevas sin justificar en el plan; se prefiere reutilizar `regex` si ya está en `Cargo.lock` y, si no, justificar su inclusión o resolver la expresión regular de forma limitada.
- La búsqueda en el documento activo debe responder en el mismo fotograma para documentos de hasta 100 000 líneas. La búsqueda en la solución no bloquea la interfaz.
- Los textos visibles están en español; el código y los archivos mantienen UTF-8 sin BOM.
- El widget respeta el escalado de pantalla y no se sale del área del editor cuando la ventana es estrecha: si el editor mide menos de 360 px, el widget ocupa el ancho disponible menos 8 px por lado.
- El resaltado de coincidencias no altera los índices de `char` del editor ni el mapeo de filas visuales de las lentes de código (061).

## 6. Casos límite y manejo de errores

- **Consulta vacía:** no hay recuento ni resaltados; siguiente y anterior no hacen nada.
- **Sin coincidencias:** «Sin resultados» en color de aviso; el editor no se mueve.
- **Expresión regular inválida:** mensaje «Expresión regular no válida», sin resultados y sin errores rojos en Salida.
- **Coincidencia al final o al inicio del documento:** el salto circular la encuentra.
- **Varias coincidencias en la misma línea:** se cuentan y se resaltan todas.
- **Coincidencias solapadas:** no se solapan; la siguiente empieza al terminar la anterior, salvo en búsqueda con expresión regular, donde las apariciones vacías se ignoran.
- **Documento sin coincidencias y cambio de ámbito a la solución:** se muestran los resultados de la solución.
- **Archivo de un resultado borrado o cambiado antes de hacer clic:** se informa en la barra de estado y se recalcula la búsqueda.
- **Sin documento activo:** el widget se abre igualmente con el campo **Buscar...** enfocado; las coincidencias se calculan en la solución si hay ámbito disponible.
- **Solución grande:** límite de 2000 archivos y 5000 coincidencias con aviso en el resultado.
- **Edición mientras está abierto:** recálculo de coincidencias sin perder el texto de la consulta.
- **Escape con un diálogo modal abierto:** cierra el diálogo modal, no el widget.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `Ctrl+F` abre el widget flotante en la esquina superior derecha del editor con el campo **Buscar...** enfocado; el editor no se oscurece y no se puede arrastrar ni mover. Al hacer scroll del código el widget permanece en el mismo lugar de la pantalla.
- **AC-002:** Al escribir una consulta se ven todas las coincidencias resaltadas, la actual con resaltado fuerte y el recuento «N de M»; `Enter`, `Shift+Enter`, `F3` y `Shift+F3` navegan con salto circular.
- **AC-003:** `Ctrl+H` abre el widget con la fila de reemplazo desplegada y el foco en **Reemplazar...**; **Reemplazar**, **Reemplazar todo** y `AB` funcionan como en la especificación 002, y **Reemplazar todo** es un único paso de deshacer.
- **AC-004:** `Aa`, `ab`, `.*` y el selector de ámbito cambian los resultados; **Toda la solución** muestra los resultados agrupados por archivo y al hacer clic abre el archivo en la coincidencia.
- **AC-005:** `Esc`, el botón `×` y cerrar el documento cierran el widget, quitan los resaltados y devuelven el foco al editor.
- **AC-006:** Hay pruebas unitarias de la lógica de coincidencias, navegación, opciones y reemplazo, y todas pasan.
- **AC-007:** `cargo check --workspace --all-targets`, `cargo test --workspace` y `scripts\build.ps1 -Configuration Debug` terminan sin errores; `README.md`, `specs/README.md` y el estado de la especificación están actualizados.

## 8. Preguntas abiertas

- Ninguna.
