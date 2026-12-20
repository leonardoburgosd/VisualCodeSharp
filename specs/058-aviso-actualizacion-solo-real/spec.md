# Especificación 058 — Aviso de actualización solo cuando existe una nueva versión y barra inferior «Nueva actualización»

- **Estado:** Verificada
- **Fecha:** 2026-12-20
- **Ámbito:** identificación de la versión instalada y aviso de actualización
  (`crates/app/src/updater.rs`, `crates/app/src/app.rs`, `crates/app/src/launch.rs`,
  `crates/app/build.rs`)
- **Relación con otras especificaciones:** complementa y sustituye los puntos
  afectados de la especificación 018 (`018-actualizaciones-desde-main`) sobre la
  identificación del commit instalado y el diseño del aviso en la ventana de
  inicio. El resto del flujo de descarga, compilación, instalación y reinicio de
  018 se mantiene.

## 1. Contexto y problema

La ventana de inicio muestra siempre el aviso «Hay una versión nueva en GitHub»
aunque la aplicación instalada ya corresponda al último commit de la rama
`main`, como se observa en la imagen de referencia. El aviso aparece en la
columna derecha de acciones y ofrece dos botones, «Actualizar» y «Ahora no».

Las causas principales son:

1. La versión instalada se guarda únicamente en
   `%APPDATA%\VisualCodeSharp\update.json` cuando el usuario actualiza desde la
   propia aplicación. Una instalación nueva desde el MSI (o una compilación
   local) no tiene ese archivo, por lo que `installed_commit` es `None` y
   `update_available(None, remoto)` devuelve `true` siempre.
2. Un `update.json` antiguo puede conservar un commit anterior después de
   instalar una versión más nueva desde el MSI, provocando el mismo falso aviso.
3. El diseño actual no coincide con lo pedido: debe estar en la parte inferior
   de la ventana de inicio, ocupar todo el ancho, mostrar el texto «Nueva
   actualización» y tener un único botón «Instalar».

El usuario quiere que el aviso aparezca solo cuando realmente haya un commit
nuevo en GitHub respecto a la versión instalada, y que su presentación sea una
barra inferior de ancho completo con el texto «Nueva actualización» y un solo
botón «Instalar».

## 2. Objetivos y no objetivos

### Objetivos

- Conocer de forma fiable el commit que corresponde al ejecutable instalado,
  incluso en instalaciones nuevas o sin `update.json`.
- Mostrar el aviso únicamente cuando el commit remoto de `main` sea distinto del
  commit instalado y la comprobación haya terminado correctamente.
- Rediseñar el aviso como una barra en la parte inferior de la ventana de
  inicio, de ancho completo, con el texto «Nueva actualización» y un único botón
  «Instalar».
- Conservar el flujo actual de confirmación, descarga, compilación, instalación,
  copia de seguridad y reinicio.

### Fuera de alcance

- Cambiar el repositorio, la rama `main`, la API de GitHub ni el método de
  descarga/compilación.
- Añadir canales beta/estables, versiones semánticas remotas o GitHub Releases.
- Añadir un botón para ocultar o posponer el aviso.
- Mostrar el aviso dentro del IDE o en otras ventanas distintas de la ventana de
  inicio.
- Cambiar el aviso de ausencia de .NET (`.NET 10`), que mantiene su diseño actual
  en la columna de acciones.

## 3. Historias de usuario

- **US-1:** Como usuario con la última versión instalada quiero abrir la ventana
  de inicio sin ver un aviso falso de actualización.
- **US-2:** Como usuario quiero ver un aviso claro en la parte inferior de la
  ventana de inicio cuando realmente haya una versión nueva en GitHub.
- **US-3:** Como usuario quiero pulsar un único botón «Instalar» para iniciar la
  actualización con el flujo de confirmación y progreso ya existente.

## 4. Requisitos funcionales

### FR-001 — Commit de la versión instalada incrustado en el ejecutable

- Al compilar la aplicación, `crates/app/build.rs` obtiene el commit de Git de
  la copia de trabajo (`git rev-parse HEAD` en la raíz del repositorio) y lo
  incrusta en el binario como variable de compilación (por ejemplo
  `VCS_BUILD_COMMIT`).
- Se permite sobrescribir ese valor con la variable de entorno
  `VCS_BUILD_COMMIT` durante la compilación para empaquetadores o compilaciones
  sin carpeta `.git`.
- Solo se acepta como válido un SHA de 40 o 64 caracteres hexadecimales; si no
  se puede obtener ninguno, el binario se compila sin commit incrustado y se
  aplica el comportamiento de reserva de FR-002.
- La versión instalada efectiva se calcula con esta prioridad:
  1. El commit incrustado en el ejecutable en ejecución, si es válido.
  2. `installed_commit` de `update.json`, si es válido.
  3. Desconocida.
- El commit incrustado prevalece sobre `update.json` para evitar falsos avisos
  cuando el MSI actualiza los binarios pero queda un `update.json` antiguo.
- Al instalar correctamente una actualización desde la app se sigue escribiendo
  `installed_commit` en `update.json` como hasta ahora, pero la detección no
  depende de ese archivo cuando el ejecutable lleva commit incrustado.

### FR-002 — Detección y visibilidad solo con actualización real

- El aviso de actualización se muestra únicamente si la comprobación remota ha
  terminado correctamente y el SHA remoto de `main` es distinto de la versión
  instalada efectiva (FR-001).
- Si el SHA remoto coincide con la versión instalada efectiva, el estado de
  actualización disponible queda vacío y no se muestra ningún aviso, aunque no
  exista `update.json`, aunque `update.json` contenga un commit antiguo o aunque
  la app se haya instalado desde el MSI.
- Si la comprobación falla por falta de red, tiempo de espera agotado, error de
  la API o de Git, no se muestra el aviso (solo se registra en Salida cuando la
  comprobación es manual), como hasta ahora.
- Si la versión instalada es desconocida (no hay commit incrustado ni
  `installed_commit` válido), la primera comprobación automática guarda el SHA
  remoto como `installed_commit` de referencia y **no** muestra el aviso; una
  comprobación posterior en la que `main` avance sí mostrará el aviso. En una
  comprobación manual con versión desconocida se registra en Salida que no se
  pudo determinar la versión instalada y se aplica el mismo establecimiento de
  referencia.
- Cuando haya una actualización real pendiente, el aviso se mantiene visible
  cada vez que se muestre la ventana de inicio, sin necesidad de pulsar «Ahora
  no» ni de descartarlo.
- El campo `skipped_sha` existente de `update.json` se conserva por
  compatibilidad de lectura, pero no impide mostrar el aviso en la nueva
  interfaz.

### FR-003 — Barra inferior de ancho completo

- En la ventana de inicio, el aviso de actualización se muestra como una barra
  situada en la **parte inferior** de la ventana, por debajo del contenido de
  «Introducción» y de las acciones.
- La barra ocupa **todo el ancho** de la ventana (desde el borde izquierdo hasta
  el derecho, respetando como máximo el margen interior uniforme de la ventana)
  y no queda limitada a la columna derecha de acciones ni al área desplazable de
  recientes.
- La barra es visible en el tamaño por defecto de la ventana de inicio
  (1050×658) y al redimensionarla; el título y el botón permanecen visibles y
  sin desbordamiento horizontal a anchos reducidos.
- El texto principal de la barra es exactamente **«Nueva actualización»**.
- La barra incluye un **único botón** con el texto exacto **«Instalar»**.
- Se eliminan de la barra los textos y botones anteriores «Hay una versión nueva
  en GitHub», «Actualizar» y «Ahora no». El mensaje y SHA del commit siguen
  disponibles en el panel Salida, en el diálogo de confirmación y en la pantalla
  de actualización.
- El estilo de la barra es coherente con el tema oscuro de la app (fondo de
  superficie de inicio, borde o línea superior con el color de acento y texto en
  color de texto principal, botón «Instalar» con el color de acento).

### FR-004 — Acción «Instalar»

- Pulsar «Instalar» inicia el flujo de actualización existente: comprobación de
  que hay actualización pendiente, confirmación al usuario y, si se acepta,
  transición a la pantalla de actualización con descarga, compilación,
  instalación y reinicio.
- Si ya hay una actualización en curso, el botón «Instalar» se muestra
  deshabilitado o con el estado de actualización en curso, sin lanzar una
  segunda actualización.
- Si el usuario cancela la confirmación o vuelve a la ventana de inicio tras un
  error o cancelación, el aviso sigue visible porque la versión instalada aún no
  ha cambiado.
- Al finalizar correctamente la instalación y reiniciar con los binarios nuevos,
  el commit incrustado del nuevo ejecutable coincide con el remoto y el aviso
  desaparece.

### FR-005 — Integración y compatibilidad

- La comprobación automática al abrir la ventana de inicio y **Ayuda → Buscar
  actualizaciones** siguen funcionando en segundo plano sin bloquear la UI.
- **Ayuda → Buscar actualizaciones** con la última versión registra «Ya tienes la
  última versión de main (`sha`)»; con un commit nuevo registra la nueva versión
  y muestra la barra «Nueva actualización».
- El diálogo de confirmación y la pantalla de actualización existentes se
  mantienen sin cambios funcionales.
- **Instalar** debe estar disponible tanto si el aviso procede de la
  comprobación automática como de una comprobación manual.
- El resto de la ventana de inicio (recientes, búsqueda, acciones, aviso de
  .NET) no cambia de comportamiento ni de posición.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`; se reutilizan `std::process`,
  `serde`/`serde_json`, `egui` y el módulo `updater` existentes.
- La obtención del commit en `build.rs` es local (no usa red) y no debe impedir
  la compilación si `git` o `.git` no están disponibles.
- Los textos visibles nuevos están en español y usan la marca «Visual Code
  Sharp» cuando corresponda.
- No se añaden peticiones de red ni se envían datos del usuario.
- La lógica de resolución de la versión instalada es testeable sin interfaz.

## 6. Casos límite y manejo de errores

- **Instalación nueva desde MSI con el último `main`:** el ejecutable lleva el
  commit incrustado; al coincidir con el remoto no aparece la barra.
- **Actualización del MSI conservando `update.json` antiguo:** prevalece el
  commit incrustado y no aparece un falso aviso.
- **`update.json` inexistente, corrupto o con un SHA no válido:** se usa el
  commit incrustado; si tampoco existe, se aplica el comportamiento de versión
  desconocida de FR-002.
- **Compilación sin `.git` y sin `VCS_BUILD_COMMIT`:** no se rompe la
  compilación; la primera comprobación establece la referencia remota sin
  mostrar aviso.
- **`main` avanza mientras la app está abierta:** el aviso aparecerá en la
  siguiente comprobación (al volver a la ventana de inicio o al usar **Buscar
  actualizaciones**).
- **Fallo de red o límite de la API de GitHub:** no aparece la barra; se mantiene
  el comportamiento actual de usar `git ls-remote` como alternativa y registrar
  el error si la comprobación es manual.
- **Ventana de inicio estrecha:** la barra conserva el ancho completo, el texto
  «Nueva actualización» se recorta con puntos suspensivos si hace falta y el
  botón «Instalar» permanece visible.
- **Actualización cancelada o fallida:** la versión instalada no cambia y la
  barra con «Instalar» sigue disponible al volver a la ventana de inicio.
- **Doble clic repetido en «Instalar» o actualización ya en curso:** no se lanza
  una segunda actualización.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Una compilación o instalación nueva cuyo commit coincide con el
  último commit de `main` muestra la ventana de inicio **sin** la barra «Nueva
  actualización», incluso sin `update.json` y con un `update.json` antiguo.
- **AC-002:** Con un commit remoto distinto del commit incrustado, la ventana de
  inicio muestra en la parte inferior una barra de ancho completo con el texto
  «Nueva actualización» y un único botón «Instalar».
- **AC-003:** El aviso no aparece cuando la comprobación falla o cuando la
  versión remota coincide con la instalada; **Ayuda → Buscar actualizaciones**
  sigue informando del resultado en Salida.
- **AC-004:** Pulsar «Instalar» abre la confirmación existente y, al aceptar,
  ejecuta el flujo de descarga, compilación, instalación y reinicio de la
  especificación 018; al reiniciar con la nueva versión el aviso desaparece.
- **AC-005:** Existen pruebas unitarias para la prioridad de la versión
  instalada, el caso de versión desconocida y la detección de actualización.
- **AC-006:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-007:** Se verificó visualmente la ventana de inicio con y sin
  actualización pendiente, a tamaño normal y estrecho, sin textos ni botones
  antiguos.
- **AC-008:** `README.md`, `specs/README.md` y las tareas están actualizados y
  la especificación queda como `Verificada` tras anotar la verificación.

## 8. Preguntas abiertas

- Confirmar que la barra inferior se muestra solo en la ventana de inicio (no
  dentro del IDE), ya que el aviso existente vive en esa ventana y la petición
  se refiere a su diseño. Propuesta inicial: solo en la ventana de inicio.
- Confirmar si el botón «Instalar» debe mantener el diálogo de confirmación
  actual antes de descargar y reemplazar binarios. Propuesta inicial: sí, se
  conserva la confirmación de la especificación 018 para no instalar sin
  confirmar y no cerrar proyectos abiertos por accidente.
