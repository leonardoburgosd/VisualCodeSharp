# Especificación 057 — Apertura de archivos con pestaña de vista previa y pestaña fijada

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** Explorador de soluciones y barra de pestañas del editor
  (`crates/app/src/explorer.rs`, `crates/app/src/app.rs`)

## 1. Contexto y problema

En el Explorador de soluciones, un clic sobre un archivo editable solo lo
selecciona; para abrirlo hay que hacer doble clic. El usuario quiere el
comportamiento habitual de Visual Studio:

- Al hacer **un clic** en un archivo editable, este debe abrirse automáticamente
  como una **pestaña de vista previa** situada en el **lado derecho** de la
  barra de pestañas, como en la imagen de referencia 1.
- Al hacer **doble clic** en ese mismo archivo desde el Explorador de
  soluciones, la pestaña debe quedar **fijada** y situarse en el **lado
  izquierdo** de la barra de pestañas, como en la imagen de referencia 2.

Las imágenes muestran una pestaña de vista previa con el nombre del archivo, un
icono de fijar y el botón de cerrar, y una pestaña fijada/activa resaltada con
borde morado, nombre en negrita, icono de fijar y botón de cerrar.

## 2. Objetivos y no objetivos

### Objetivos

- Abrir automáticamente un archivo editable con un solo clic en el Explorador.
- Diferenciar dos estados de pestaña: **vista previa** (temporal, a la derecha)
  y **fijada** (permanente, a la izquierda).
- Evitar duplicados y pérdida de cambios sin guardar al reemplazar la pestaña
  de vista previa.
- Mantener el resto de la barra de pestañas, el editor, el guardado, el
  deshacer y la integración con Roslyn sin cambios funcionales.

### Fuera de alcance

- Cambiar el comportamiento de expansión de soluciones, proyectos y carpetas.
- Añadir división de editor en dos paneles (split view).
- Cambiar el diseño general de las pestañas, la paleta de colores o los
  atajos de teclado existentes.
- Cambiar cómo se abren archivos desde otros orígenes (diálogo Abrir, línea de
  comandos, búsqueda, errores, Chat, etc.), que seguirán abriéndose como
  pestañas fijadas.

## 3. Historias de usuario

- **US-1:** Como usuario quiero hacer un solo clic en un archivo editable del
  Explorador y verlo abierto de inmediato en una pestaña de vista previa a la
  derecha, para revisar archivos rápidamente sin acumular pestañas.
- **US-2:** Como usuario quiero hacer doble clic en el mismo archivo para
  fijar su pestaña a la izquierda, de modo que permanezca abierta aunque
  después haga clic en otros archivos.
- **US-3:** Como usuario quiero que si edito un archivo abierto en vista previa
  no se pierdan mis cambios al hacer clic en otro archivo.

## 4. Requisitos funcionales

### FR-001 — Apertura automática con un clic

- Un clic simple sobre un archivo editable (`NodeKind::File`) en el árbol del
  Explorador de soluciones lo abre automáticamente en el editor, sin necesidad
  de doble clic.
- Se considera archivo editable todo archivo de texto que la aplicación pueda
  abrir con `Document::open` (incluidos `.cs`, `.csproj`, `.sln`, `.json`,
  `.xml`, `.md`, `.txt`, etc. que ya abre el editor).
- Si el archivo no se puede abrir como texto (binario o error de lectura), no
  se crea pestaña y se mantiene el comportamiento actual de registro/estado de
  error.
- El clic simple sigue seleccionando el nodo en el Explorador y manteniendo el
  foco del árbol.

### FR-002 — Pestaña de vista previa a la derecha

- La pestaña abierta por un clic simple es una **pestaña de vista previa**
  temporal.
- Todas las pestañas de vista previa se muestran al final de la barra de
  pestañas, a la derecha de todas las pestañas fijadas.
- Solo puede existir una pestaña de vista previa a la vez.
- La pestaña de vista previa se distingue visualmente de las fijadas, de forma
  coherente con la imagen de referencia 1: nombre del archivo, indicador de
  vista previa/fijar y botón de cerrar; sin el resaltado de pestaña fijada
  activa.
- La pestaña de vista previa se activa al abrirse y muestra el archivo en el
  editor.
- Si se hace clic simple en otro archivo editable, la vista previa anterior se
  reemplaza por el nuevo archivo en la misma posición derecha, sin dejar una
  pestaña temporal adicional.

### FR-003 — Protección de cambios y fijado automático

- Si la pestaña de vista previa actual tiene cambios sin guardar (`dirty`), no
  se reemplaza ni se cierra al hacer clic en otro archivo: se fija
  automáticamente a la izquierda y se abre el nuevo archivo como nueva vista
  previa a la derecha.
- Editar el contenido de una pestaña de vista previa no la fija por sí solo;
  los cambios pueden guardarse con los comandos existentes.
- Cerrar manualmente la pestaña de vista previa (con la X o con `Ctrl+W`, con
  la confirmación correspondiente si hay cambios) elimina la vista previa.

### FR-004 — Doble clic fija la pestaña a la izquierda

- Al hacer doble clic en un archivo desde el Explorador de soluciones:
  - Si ese archivo ya está abierto en la pestaña de vista previa, esta se
    convierte en pestaña fijada y se mueve al lado izquierdo de la barra de
    pestañas (antes del espacio reservado para la vista previa).
  - Si el archivo no estaba abierto, se abre directamente como pestaña fijada
    en el lado izquierdo.
  - Si ya existía como pestaña fijada, se activa sin crear una copia.
- Las pestañas fijadas se muestran a la izquierda de la barra, conservando su
  orden de apertura/fijado.
- La pestaña fijada pasa a ser la pestaña activa y se muestra con el estilo de
  pestaña activa de la imagen de referencia 2 (nombre en negrita y borde o
  resaltado morado).
- Al fijarse, la pestaña deja de ser reemplazable por clics simples en otros
  archivos y permanece abierta hasta que el usuario la cierre.

### FR-005 — Interacción con pestañas existentes

- Un clic simple en un archivo que ya está abierto como pestaña fijada la
  activa; no crea una vista previa ni duplica la pestaña.
- Un clic simple en un archivo que ya está abierto en la vista previa la
  mantiene activa; no duplica la pestaña.
- Un doble clic en un archivo ya abierto en la vista previa lo fija; un doble
  clic en un archivo ya fijado lo activa.
- Las acciones existentes sobre pestañas (cambiar de pestaña, cerrar, cerrar
  las demás, cerrar todas las guardadas, guardar, guardar como, copiar ruta,
  menú contextual, `Ctrl+Tab` y `Ctrl+Shift+Tab`) siguen funcionando y
  respetan la separación entre pestañas fijadas y vista previa.
- Al cerrar todas las pestañas, la vista previa desaparece y el estado vacío
  del editor se comporta como hasta ahora.

### FR-006 — Estilo y controles de la pestaña

- La pestaña de vista previa muestra el icono y nombre del archivo, un
  indicador visual de que es una pestaña temporal/fijable y el botón de
  cerrar, siguiendo el ejemplo de la imagen 1.
- La pestaña fijada activa muestra el nombre en negrita y el resaltado morado
  del ejemplo de la imagen 2; las pestañas fijadas inactivas mantienen el
  estilo actual.
- Las pestañas siguen recortando nombres largos con puntos suspensivos y
  mostrando la ruta completa en tooltip.
- Si el usuario fija la vista previa mediante la interfaz (por ejemplo, el
  icono de fijar de la pestaña), la pestaña se mueve a la izquierda igual que
  con el doble clic del Explorador.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- La apertura y el cambio de pestaña no bloquean el hilo de UI; se reutilizan
  `Document::open`, `send_document` y el resto de flujos existentes.
- Los textos y tooltips nuevos están en español.
- No se pierden cambios sin guardar ni se abren documentos duplicados.
- El comportamiento es consistente en todas las vistas de la app donde se
  muestren pestañas de documentos.

## 6. Casos límite y manejo de errores

- Archivo binario o no legible: no se abre pestaña; se registra el error actual.
- Clic simple en carpeta, solución, proyecto o nodo virtual: mantiene su
  comportamiento actual de selección/expansión y no abre ninguna pestaña.
- Cambio rápido entre varios archivos con clic simple: solo permanece la
  última vista previa si no estaba modificada; si una vista previa estaba
  modificada, se fija antes de abrir la siguiente.
- Vista previa con cambios sin guardar y doble clic en otro archivo: la vista
  previa modificada se fija a la izquierda y el nuevo archivo se abre/fija
  según corresponda.
- Cerrar la pestaña activa de vista previa selecciona la pestaña adyacente
  siguiendo el comportamiento actual.
- La barra con muchas pestañas mantiene el desplazamiento horizontal y la
  vista previa siempre queda al final a la derecha.
- Errores de apertura no dejan una pestaña vacía ni cambian la pestaña activa
  actual.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Un clic simple en un archivo editable del Explorador lo abre
  automáticamente en una pestaña de vista previa situada a la derecha de todas
  las pestañas fijadas.
- **AC-002:** Un clic simple en otro archivo editable reemplaza la vista previa
  anterior sin acumular pestañas temporales; si la vista previa tenía cambios
  sin guardar, se fija automáticamente y no se pierde contenido.
- **AC-003:** Un doble clic en el mismo archivo desde el Explorador convierte
  la pestaña de vista previa en pestaña fijada y la mueve al lado izquierdo de
  la barra de pestañas, quedando activa y resaltada.
- **AC-004:** Un doble clic en un archivo no abierto lo abre directamente como
  pestaña fijada a la izquierda; si ya estaba abierto como vista previa o como
  fijada, no se duplica.
- **AC-005:** Las pestañas de vista previa y fijadas se distinguen visualmente
  según las imágenes de referencia, conservando tooltips, recorte de nombres y
  cierre.
- **AC-006:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-007:** `README.md` y `specs/README.md` están actualizados y la
  especificación queda como `Verificada` tras la prueba manual.

## 8. Preguntas abiertas

- ¿La pestaña fijada debe insertarse siempre al inicio del grupo de pestañas
  fijadas (extremo izquierdo) o al final de ese grupo, inmediatamente antes de
  la vista previa? La propuesta inicial es insertarla al inicio del grupo
  fijado para que quede visiblemente a la izquierda.
- ¿Debe el doble clic del Explorador fijar siempre la pestaña aunque ya se haya
  fijado con el icono de fijar, manteniendo el comportamiento idempotente? La
  propuesta es sí: solo la activa si ya está fijada.
