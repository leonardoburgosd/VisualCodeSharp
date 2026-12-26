# Plan técnico 075 — Memoria persistente y compresión adaptable del contexto del chat de IA

- **Especificación:** `specs/075-memoria-y-compresion-contexto-chat/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

Toda la lógica nueva vive en `crates/app/src/chat.rs` para no aumentar la
complejidad de `app.rs`. Se separan funciones puras (estimación de tokens,
límite efectivo, ruta de memoria, compresión local y recorte del historial)
de las operaciones de disco y de red, de modo que las primeras se prueban con
pruebas unitarias y las segundas se ejecutan en el hilo de trabajo del chat.

La memoria del espacio de trabajo se guarda en
`<config_dir>/chat/<clave>.json` y se envía al modelo como resumen dentro del
mensaje de sistema. Cuando la conversación supera el umbral, el worker pide
un resumen al modelo; si falla, aplica una compresión local determinista.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Memoria por espacio de trabajo en `config_dir()/chat/` | Un solo archivo global; guardar dentro del proyecto | Evita mezclar conversaciones entre proyectos y mantiene la memoria fuera del repositorio |
| Resumen con el modelo y respaldo local determinista | Solo recorte local; solo resumen con el modelo | El resumen con IA conserva mejor las decisiones; el respaldo garantiza que el chat siga funcionando sin red |
| Estimación `chars / 4` | Contar palabras; tokenizador externo | Sin dependencias, rápida y suficientemente conservadora; se reserva margen del 25 % |
| Límite automático por tabla de modelos con 16 000 por defecto | Pedir el límite al proveedor | La API compatible con OpenAI no lo expone de forma fiable; la tabla cubre los modelos habituales |
| Umbral de compresión al 80 % del espacio disponible | Comprimir siempre; comprimir solo al 100 % | Deja margen para las herramientas y evita errores de contexto |
| Escribir memoria con archivo temporal + `rename` | Escritura directa | Evita dejar un JSON a medias si la app se cierra durante el guardado |
| Botón «Nueva conversación» con confirmación cuando hay mensajes | Sin confirmación | Evita borrar la memoria por un clic accidental |

## 3. Cambios por componente

### `crates/app/src/chat.rs`

- `AiConfig`: nuevo campo `context_limit: u32` (0 = automático), lectura y
  escritura en `ai.json`, y `VCS_AI_CONTEXT_LIMIT` como variable opcional.
- Tipos de memoria: `ChatMemory { version, summary, messages }` con
  serialización `serde_json`; `load_memory(root)` y `save_memory(root, &memory)`
  usando `memory_path(root)` y escritura atómica.
- Funciones puras:
  - `estimate_tokens(text: &str) -> u32`
  - `effective_context_limit(config: &AiConfig) -> u32`
  - `compress_threshold(limit: u32) -> u32`
  - `memory_key(root: &Path) -> String` y `memory_path(root: &Path) -> PathBuf`
  - `history_tokens(messages: &[ChatMessage], summary: &str) -> u32`
  - `local_summary(older: &[ChatMessage]) -> String`
  - `split_for_compression(history: &[ChatMessage], keep_recent: usize) -> (Vec<ChatMessage>, Vec<ChatMessage>)`
- `ChatRequest`: añade `summary: String` y `context_limit: u32`.
- Worker (`run_worker`):
  - Construye el mensaje de sistema con el resumen.
  - Antes de cada ronda comprueba el presupuesto; si supera el umbral, emite
    `ChatEvent::Compacting` y ejecuta `summarize_with_ai` (sin herramientas);
    si falla, usa `local_summary`. Emite `ChatEvent::MemoryUpdated { summary,
    messages }` para que la UI persista la memoria.
  - Recorta el contexto del espacio de trabajo y los resultados de
    herramientas según el presupuesto disponible (`tool_char_limit`).
  - Si el mensaje del usuario no cabe, lo recorta y avisa.
- `ChatState`: `summary`, `memory_notice`, `confirm_new_chat`,
  `context_tokens`, `context_limit`, `context_percent`, `compacting`.
- UI (`show_chat`):
  - Indicador «Contexto: X / Y tokens (Z %)» y «· resumen activo».
  - Campo «Límite de contexto (tokens)» en la configuración con texto
    «Automático» cuando es 0.
  - Botón **Nueva conversación** con confirmación en línea (sin modal nuevo) y
    acción `ChatUiAction::NewConversation`.
  - Estado «Comprimiendo el contexto…» y aviso «Conversación recuperada».
- Pruebas unitarias de todas las funciones puras y de guardado/carga en un
  directorio temporal.

### `crates/app/src/app.rs`

- Al abrir o cambiar de espacio de trabajo, cargar la memoria del nuevo
  espacio en `self.chat` (mensajes, resumen y estado) y recalcular el uso de
  contexto; si no hay espacio, usar la clave `sin-espacio`.
- `send_chat`: pasar `summary` y `context_limit` en `ChatRequest`, y el
  mensaje de usuario recortado si excede el límite.
- Gestionar `ChatEvent::Compacting` y `ChatEvent::MemoryUpdated` para
  actualizar el estado y guardar la memoria.
- Gestionar `ChatUiAction::NewConversation`: limpiar mensajes, propuestas,
  resumen, cancelar el trabajo en curso y borrar el archivo de memoria.
- Guardar la memoria al terminar el trabajo, al cancelar y al cerrar la
  ventana (`on_exit` si ya existe o al completar cada turno).

### Documentación y versión

- `README.md`: describir memoria persistente, límite de contexto y
  compresión.
- `specs/README.md`: añadir la fila 075.
- `Cargo.toml` y `Cargo.lock`: subir a `0.20.0`.

## 4. Contratos e interfaces

### Archivo de memoria (`<config_dir>/chat/<clave>.json`)

```json
{
  "version": 1,
  "summary": "Resumen de la conversación anterior…",
  "messages": [
    { "role": "user", "text": "Crea una clase Persona" },
    { "role": "assistant", "text": "He creado Persona.cs" }
  ]
}
```

### Eventos del worker nuevos

```rust
ChatEvent::Compacting,
ChatEvent::MemoryUpdated { summary: String, messages: Vec<ChatMessage> },
```

### Acción de UI nueva

```rust
ChatUiAction::NewConversation,
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Nombres de archivo inválidos o colisiones entre rutas | Normalización y sustitución de caracteres no seguros; se añade un hash corto de la ruta original |
| Resumen con IA lento o fallido | Límite de salida reducido, cancelable y respaldo local determinista |
| Pérdida de la conversación por escritura interrumpida | Archivo temporal + renombrado y tolerancia a JSON corrupto al cargar |
| Contexto estimado corto y error real de la API | Margen del 25 % para respuesta y umbral al 80 %; recorte adicional si aun así no cabe |
| Fuga de la clave de API en la memoria | El archivo solo guarda rol, texto, resumen y versión; prueba que comprueba los campos |
| Comprimir en exceso y perder detalles recientes | Se conservan intactos los últimos mensajes (mínimo el último par usuario/IA) |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `chat.rs`: estimación, límite automático y manual,
  ruta de memoria, compresión local, división del historial, ida y vuelta de
  guardado/carga y JSON corrupto.
- Smoke de UI: abrir un proyecto, conversar (con un servidor o clave de
  prueba si está disponible), cerrar y reabrir para comprobar la memoria y el
  indicador de contexto.
- Comandos de calidad: `cargo check --workspace --all-targets`,
  `cargo test --workspace` y `scripts\build.ps1 -Configuration Debug`.
- Generación de artefactos `0.20.0` de Windows y Linux y verificación de
  manifiestos.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `updates/README.md` si el formato del manifiesto no cambia no requiere
  cambios
- `specs/075-memoria-y-compresion-contexto-chat/tasks.md`
