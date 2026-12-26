# Tareas 075 — Memoria persistente y compresión adaptable del contexto del chat de IA

- **Especificación:** `specs/075-memoria-y-compresion-contexto-chat/spec.md`
- **Plan:** `specs/075-memoria-y-compresion-contexto-chat/plan.md`

## Fase 1 — Preparación

- [ ] **T001** Revisar `chat.rs`, `app.rs` y la configuración `ai.json` para
  localizar el estado del chat, el envío y el worker.

## Fase 2 — Implementación

- [ ] **T002** Añadir `context_limit` a `AiConfig` y su campo en la
  configuración del chat con opción «Automático».
- [ ] **T003** Implementar `estimate_tokens`, `effective_context_limit`,
  `compress_threshold` y `tool_char_limit` con pruebas unitarias.
- [ ] **T004** Implementar la memoria persistente por espacio de trabajo
  (`ChatMemory`, `memory_key`, `memory_path`, `load_memory`, `save_memory`)
  con escritura atómica y pruebas de ida y vuelta y JSON corrupto.
- [ ] **T005** Implementar la compresión del historial en el worker: resumen
  con IA, respaldo local, fusión con el resumen anterior y eventos
  `Compacting` y `MemoryUpdated`.
- [ ] **T006** Integrar en `app.rs` la carga de memoria al abrir un espacio,
  el guardado al terminar/cancelar y la acción **Nueva conversación**.
- [ ] **T007** Añadir a la pestaña Chat el indicador de contexto, el estado
  de compresión, el aviso de conversación recuperada y la confirmación de
  **Nueva conversación**.
- [ ] **T008** Recortar el contexto del espacio de trabajo y los resultados
  de herramientas según el presupuesto disponible y avisar si el mensaje del
  usuario se recorta.

## Fase 3 — Documentación y versión

- [ ] **T009** Subir la versión a `0.20.0` y actualizar `README.md` y
  `specs/README.md`.

## Fase 4 — Verificación y entrega

- [ ] **T010** `cargo check --workspace --all-targets` sin errores ni avisos.
- [ ] **T011** `cargo test --workspace` en verde.
- [ ] **T012** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T013** Smoke de UI del indicador de contexto y de la recuperación de
  la conversación.
- [ ] **T014** Generar los instaladores y paquetes de actualización `0.20.0`
  de Windows y Linux y anotarlos.
- [ ] **T015** Actualizar el estado de la especificación, hacer commit y subir
  a GitHub (`origin/main`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI | Pendiente |
| Artefactos 0.20.0 | Pendiente |
| Push a GitHub | Pendiente |
