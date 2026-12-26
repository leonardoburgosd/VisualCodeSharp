# Especificación 075 — Memoria persistente y compresión adaptable del contexto del chat de IA

- **Estado:** Verificada
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/chat.rs`, `crates/app/src/app.rs`, `README.md`, `specs/README.md` y artefactos de la versión `0.20.0`
- **Relación con otras especificaciones:** amplía la pestaña **Chat** de la spec 052 sin cambiar los proveedores compatibles con OpenAI ni las herramientas existentes.

## 1. Contexto y problema

El chat de IA guarda la conversación solo en memoria del proceso y envía todo
el historial en cada petición. Al cerrar la app o cambiar de proyecto se pierde
la conversación. En conversaciones largas, el historial y los resultados de las
herramientas crecen hasta superar el límite de contexto del modelo: la API
responde con error o la conversación se vuelve lenta e incoherente.

El usuario quiere que el chat tenga **memoria** (recupere lo hablado y lo
aprendido sobre el proyecto) y que **adapte y comprima el contexto** para que
la conversación siga siendo fluida aunque crezca.

## 2. Objetivos y no objetivos

### Objetivos

- Guardar la conversación y su resumen por espacio de trabajo en la carpeta de
  configuración de la app, fuera del repositorio, y recuperarlas al volver a
  abrir ese espacio.
- Estimar el tamaño del contexto en tokens antes de cada petición.
- Mantener un límite de contexto configurable (o deducido del modelo) con un
  umbral de compresión.
- Comprimir automáticamente los mensajes antiguos en un resumen y conservar
  intactos los mensajes recientes.
- Mostrar el uso del contexto en la pestaña Chat y permitir iniciar una
  conversación nueva (limpiar la memoria del espacio de trabajo).
- No bloquear el hilo de UI, no añadir dependencias y mantener los textos en
  español.

### Fuera de alcance

- Cambiar de proveedor, el formato de la API o las herramientas existentes.
- Sincronizar la memoria entre equipos o guardarla en GitHub.
- Memoria compartida entre espacios de trabajo distintos.
- Búsqueda semántica o vectores; la memoria se basa en mensajes, resumen y
  recorte determinista.
- Añadir dependencias nuevas en `Cargo.toml`.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que el chat recuerde la conversación y el
  resumen del proyecto al cerrar y volver a abrir la app, para no repetir
  contexto.
- **US-2:** Como usuario quiero que las conversaciones largas sigan
  funcionando sin errores por exceso de contexto, para trabajar de forma
  continua.
- **US-3:** Como usuario quiero ver cuánto contexto ocupa la conversación y
  ajustar el límite o empezar de cero cuando lo necesite.

## 4. Requisitos funcionales

### FR-001 — Memoria persistente por espacio de trabajo

- La conversación (mensajes del usuario y de la IA) y su resumen se guardan
  en la carpeta de configuración de la app (`platform::config_dir()/chat/`),
  en un archivo JSON por espacio de trabajo.
- El nombre del archivo se deriva de la ruta raíz del espacio: se normaliza
  en minúsculas las letras de unidad y se sustituyen separadores y caracteres
  no seguros, de forma que dos rutas distintas no colisionen y el nombre sea
  válido en Windows y Linux.
- Al abrir un espacio de trabajo se carga su memoria: se restauran los
  mensajes y el resumen, y se aplica la misma compresión si el contenido
  supera el límite.
- La memoria se guarda tras cada turno terminado correctamente, al cancelar y
  al pulsar **Nueva conversación**. La escritura es atómica (archivo temporal
  y renombrado) y un error de disco se muestra como aviso en la pestaña sin
  interrumpir la conversación.
- La memoria nunca guarda la clave de API, el modelo ni la URL; esos datos
  siguen en `ai.json`.
- Si el archivo está corrupto o no existe, se empieza con una conversación
  vacía sin cerrar la app.

### FR-002 — Memoria en el contexto enviado al modelo

- Toda petición incluye en el mensaje de sistema el resumen acumulado (si
  existe) bajo el encabezado «Resumen de la conversación anterior» y el
  contexto actual del espacio de trabajo.
- El resumen se actualiza al comprimir y se conserva entre turnos y sesiones.
- La memoria del chat se limita a un máximo de 200 mensajes guardados; al
  superarlo se conservan los más recientes y el resumen.

### FR-003 — Límite de contexto configurable y deducido

- `AiConfig` añade `context_limit: u32` (tokens; `0` significa automático).
- Se añade el campo «Límite de contexto (tokens)» en la configuración del
  chat; vacío o `0` muestra «Automático». Se guarda en `ai.json`.
- Modo automático: tabla por modelo para modelos conocidos (por ejemplo
  `gpt-4o` y `gpt-4o-mini`: 128 000; `gpt-4.1`: 1 000 000; `gpt-4-turbo` y
  `gpt-3.5-turbo`: 128 000 y 16 385) y `16 000` por defecto para modelos no
  listados.
- El límite efectivo reserva un margen para la respuesta (25 % del límite,
  con un mínimo de 1 024 tokens) y un umbral de compresión del 80 % del
  espacio disponible.
- El valor configurado se respeta aunque sea pequeño; se exige un mínimo de
  1 024 tokens y se avisa en la configuración si es menor.

### FR-004 — Estimación de tokens

- `estimate_tokens(text)` estima tokens con una regla conservadora y
  determinista sin dependencias: caracteres/4 redondeado hacia arriba, con un
  mínimo de 1 por texto no vacío.
- El presupuesto de una petición suma: mensaje de sistema (incluido contexto
  y resumen), historial, esquema de herramientas y un margen fijo por mensaje.
- La estimación se prueba con textos en español, ASCII y cadenas vacías.

### FR-005 — Compresión automática del historial

- Antes de construir los mensajes de cada ronda se comprueba el presupuesto.
- Si el presupuesto supera el umbral, se comprime:
  1. Se conservan intactos los mensajes más recientes, como mínimo el último
     mensaje del usuario y la última respuesta de la IA (o los últimos 4
     mensajes si caben en el umbral).
  2. Los mensajes anteriores se resumen con una petición al modelo usando un
     mensaje de sistema fijo en español («Resume la conversación para
     conservar decisiones, archivos tocados, errores y tareas pendientes…»),
     sin herramientas y con un límite de salida reducido.
  3. El resumen nuevo se fusiona con el resumen anterior.
  4. Si la petición de resumen falla o se cancela, se aplica una compresión
     local determinista: se recorta cada mensaje antiguo (cabecera y cola
     hasta un máximo por mensaje) y se concatenan en el resumen.
- Si aun así no cabe, se reduce el tamaño del contexto del espacio de trabajo
  (archivo activo y diagnósticos) antes de descartar mensajes recientes.
- Los resultados de herramientas (`read_file`, `list_files`, diagnósticos) se
  recortan a un máximo dependiente del presupuesto disponible en lugar del
  límite fijo actual de 24 000 caracteres.
- La compresión se ejecuta en el hilo de trabajo del chat, es cancelable y no
  bloquea la UI.

### FR-006 — Indicador de contexto y acciones en la UI

- La cabecera o pie de la pestaña Chat muestra «Contexto: X / Y tokens (Z %)»
  con la estimación del historial actual y el límite efectivo; si hay
  resumen, añade «· resumen activo».
- Mientras se comprime, el estado muestra «Comprimiendo el contexto…».
- Botón **Nueva conversación** que pide confirmación si hay mensajes, limpia
  los mensajes, propuestas pendientes y el resumen del espacio actual y
  borra su archivo de memoria.
- La memoria cargada muestra un aviso discreto «Conversación recuperada» en
  el estado de la pestaña.
- Los controles respetan el estilo actual de la pestaña y quedan en español.

### FR-007 — Pruebas

- Pruebas unitarias de:
  - `estimate_tokens` con cadenas vacías, ASCII y español.
  - `effective_context_limit` en modo automático para modelos conocidos y
    desconocidos, y con valor configurado (incluido el mínimo).
  - `memory_path` estable, sin caracteres inválidos y distinto por ruta.
  - `trim_history` / compresión local determinista: conserva los mensajes
    recientes, fusiona el resumen y respeta el umbral.
  - Guardar y cargar memoria en un directorio temporal (ida y vuelta) y
    tolerancia a JSON corrupto.

### FR-008 — Documentación, versión y artefactos

- `README.md` describe la memoria y la compresión del contexto del chat.
- `specs/README.md` incluye esta especificación.
- La versión del espacio de trabajo sube a `0.20.0`.
- Se generan los instaladores y paquetes de actualización `0.20.0` de Windows
  y Linux, y se suben los cambios a GitHub.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- La estimación y la compresión local son rápidas (milisegundos para
  historiales de cientos de mensajes) y deterministas.
- Textos en español, UTF-8 sin BOM.
- La clave de API nunca se escribe en la memoria ni aparece en logs.
- Compilación sin errores ni avisos y pruebas en verde.

## 6. Casos límite y manejo de errores

- **Fallo del resumen por el modelo:** se usa la compresión local y la
  conversación continúa.
- **Cancelación durante la compresión:** se detiene el trabajo, no se
  modifica la memoria y el estado lo indica.
- **Archivo de memoria corrupto, vacío o de otra versión:** se ignora y se
  empieza de cero; un campo `version` permite evolucionar el formato.
- **Sin límite configurado y modelo desconocido:** se usa el valor por
  defecto de 16 000 tokens.
- **Límite configurado demasiado pequeño:** se aplica el mínimo de 1 024
  tokens y se avisa en la configuración.
- **Espacio de trabajo sin ruta (chat general):** se usa una clave fija
  `sin-espacio`.
- **Disco sin permiso de escritura:** el chat sigue funcionando en memoria y
  muestra el aviso de guardado una sola vez.
- **Mensaje del usuario más grande que el límite:** se envía recortado con
  aviso en lugar de provocar un error de contexto.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Al cerrar y reabrir la app con el mismo proyecto, el chat
  muestra los mensajes anteriores y el resumen guardado.
- **AC-002:** En una conversación que supera el umbral, los mensajes antiguos
  se resumen, los recientes se conservan y la petición se envía sin error de
  contexto.
- **AC-003:** La pestaña muestra el uso de contexto y permite cambiar el
  límite en la configuración.
- **AC-004:** **Nueva conversación** limpia mensajes, propuestas y memoria del
  espacio de trabajo tras confirmar.
- **AC-005:** Existen pruebas unitarias de estimación, límite, ruta de
  memoria, compresión local y guardado/carga.
- **AC-006:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-007:** Se genera un smoke de UI que confirma el indicador de contexto y
  la recuperación de la conversación.
- **AC-008:** Se generan los artefactos `0.20.0` de Windows y Linux, se
  actualiza la documentación y la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
