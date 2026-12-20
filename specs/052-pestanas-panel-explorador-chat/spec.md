# Especificación 052 — Pestañas en el panel Explorador: Explorador y Chat con IA

- **Estado:** Propuesta
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/explorer.rs`, nuevo módulo de chat en `crates/app/src/` y cliente de IA en un crate o módulo separado

## Contexto y requisitos

El usuario pidió añadir en la parte inferior del panel «Explorador de
soluciones» una barra de pestañas para navegar entre varios tipos de
información. Debe incluir la pestaña del Explorador de soluciones y una
pestaña «Chat» donde la IA genere código y archivos, haga correcciones,
compile y aplique cambios. El texto de las pestañas debe recortarse con «…»
cuando no quepa en el ancho disponible (igual que el título del Explorador).

### Barra de pestañas inferior

- **FR-001:** El panel Explorador muestra en su parte inferior una barra de
  pestañas fija, con el mismo lenguaje visual que la barra de pestañas de
  paneles inferiores (pestaña activa con fondo y borde, separador superior
  fino, texto tenue en reposo y claro al pasar el ratón o estar activa).
- **FR-002:** La barra contiene al menos dos pestañas: «Explorador de
  soluciones» (activa por defecto) y «Chat».
- **FR-003:** Cada etiqueta de pestaña se recorta con «…» cuando no cabe en el
  ancho disponible (`ellipsize`), nunca a mitad de palabra, y muestra el texto
  completo en un tooltip al pasar el ratón. Las pestañas se reparten el ancho
  del panel sin solaparse ni desbordar.
- **FR-004:** Al cambiar de pestaña se conserva el estado de cada una: filtro
  de búsqueda, nodos expandidos, archivos abiertos, scroll del Explorador y
  conversación del Chat. El panel mantiene su ancho y sigue siendo
  redimensionable.
- **FR-005:** El Explorador conserva su cabecera (título recortado, actualizar,
  contraer todo, más acciones), la búsqueda y el árbol con el mismo
  comportamiento actual; la barra de pestañas queda debajo del contenido, en
  el borde inferior del panel.
- **FR-006:** Cuando el panel está estrecho, las pestañas muestran el texto
  recortado («Explorador de…», «Chat») sin montarse sobre los botones ni
  sobre el borde.

### Pestaña Chat con IA

- **FR-007:** La pestaña «Chat» muestra: historial de la conversación con
  mensajes del usuario y de la IA (con desplazamiento), campo de entrada
  multilínea con «Enviar» (Enter envía, Shift+Enter inserta salto de línea),
  botón para detener la respuesta en curso y un indicador de estado
  (pensando, escribiendo, error).
- **FR-008:** La IA recibe como contexto el espacio de trabajo actual: ruta de
  la solución, proyectos, archivo activo y su contenido visible, errores de
  compilación/diagnósticos recientes y los archivos que el usuario adjunte o
  mencione mediante `@`.
- **FR-009:** Desde el chat la IA puede proponer y aplicar acciones sobre el
  proyecto: crear archivos y carpetas, editar archivos existentes, corregir
  errores, aplicar formato, compilar y ejecutar pruebas. Las acciones de
  escritura sobre archivos existentes o de borrado deben mostrarse como una
  propuesta con vista previa del cambio y aplicarse solo tras confirmación del
  usuario; las nuevas creaciones y las lecturas pueden aplicarse directamente.
- **FR-010:** Las ediciones aplicadas por la IA usan las operaciones del
  documento existentes (un solo paso de deshacer por edición masiva) y se
  reflejan de inmediato en las pestañas del editor y en el Explorador.
- **FR-011:** La compilación y las pruebas lanzadas desde el chat usan el
  `runner`/`Sidecar` existentes (sin consola visible, con streaming y
  cancelación) y el resultado se muestra en el chat y en los paneles
  correspondientes.
- **FR-012:** La integración de IA es configurable: proveedor y modelo
  seleccionables, clave guardada en el almacén de credenciales del usuario o
  variable de entorno (nunca en el repositorio ni en logs), y sin conexión o
  sin clave el chat muestra un aviso claro en español y no bloquea el resto
  del IDE.
- **FR-013:** Las peticiones de IA se ejecutan fuera del hilo de UI, se pueden
  cancelar y sus errores se muestran en español sin cerrar la aplicación.
- **FR-014:** La barra de estado y los atajos existentes no cambian; el chat
  añade el atajo para enfocar su campo de entrada cuando la pestaña está
  activa.

## Criterios de aceptación

- **AC-001:** En el panel Explorador aparecen las pestañas «Explorador de
  soluciones» y «Chat» en su parte inferior, con la activa resaltada.
- **AC-002:** Con el panel estrecho, las etiquetas se recortan con «…» y
  muestran el texto completo en un tooltip.
- **AC-003:** Cambiar de pestaña conserva el estado de búsqueda, expansión,
  scroll y conversación.
- **AC-004:** Desde «Chat» se puede pedir crear un archivo, corregir un error
  y compilar; la propuesta de cambio se confirma antes de aplicarse y el
  resultado se refleja en el editor y en los paneles.
- **AC-005:** Sin conexión o sin clave de IA, el chat muestra un aviso y el
  resto del IDE sigue funcionando.
- **AC-006:** `cargo check --workspace --all-targets` y
  `cargo test --workspace` terminan sin errores.
- **AC-007:** `specs/README.md` y `README.md` están actualizados.
