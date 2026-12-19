# Tareas 002 — Búsqueda y reemplazo, Ir a definición, formato y Git sin repositorio

- **Especificación:** `specs/002-busqueda-reemplazo-navegacion/spec.md`
- **Plan:** `specs/002-busqueda-reemplazo-navegacion/plan.md`

## Fase 1 — Núcleo (`vcs-core`)

- [x] **T001** Implementar `Document::find`, `Document::selection_matches` y
  `Document::replace_all` con mapeo de cursor y un único paso de deshacer.
- [x] **T002** Añadir pruebas unitarias de búsqueda/reemplazo en `vcs-core`.

## Fase 2 — Sidecar Roslyn y cliente (`vcs-csharp`)

- [x] **T003** Implementar `textDocument/definition` en `BridgeService.cs`
  (`SymbolFinder`/`SemanticModel`, alias, constructor implícito, metadatos).
- [x] **T004** Implementar `textDocument/formatting` en `BridgeService.cs` con
  `Formatter.FormatAsync`.
- [x] **T005** Añadir DTOs y helpers `definition_result`/`format_result` en
  `crates/csharp`, con pruebas de deserialización.
- [x] **T006** Compilar el sidecar y verificar el contrato JSON-RPC con un script
  sobre un proyecto temporal (definición local, cruzada, metadatos y formato).

## Fase 3 — Aplicación (`crates/app`)

- [x] **T007** Ampliar el estado de la app: campos de búsqueda/reemplazo,
  `Pending::{Definition, Format}`, `UiAction::{Replace, GoToDefinition, FormatDocument}`
  y `chord_prefix`.
- [x] **T008** Implementar el diálogo «Buscar y reemplazar» (Ctrl+F / Ctrl+H),
  `replace_next`, `replace_all` y reutilizar `Document::find` en `find_next`.
- [x] **T009** Implementar `go_to_definition`, `goto_location` y el manejo de la
  respuesta `Definition` (abrir/reutilizar pestaña, seleccionar identificador,
  mensajes de metadatos/errores).
- [x] **T010** Implementar `format_document`, el manejo de la respuesta `Format` y
  el atajo `Ctrl+K, Ctrl+D`.
- [x] **T011** Integrar menú Editar, atajos (`Ctrl+H`, `F12`, `Ctrl+K, Ctrl+D`) y
  la ayuda de atajos en Salida.
- [x] **T012** Corregir el ruido de `GitStatus` en carpetas sin repositorio Git
  (FR-009).

## Fase 4 — Pruebas, verificación y documentación

- [x] **T013** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T014** `cargo test --workspace` en verde.
- [ ] **T015** `scripts\build.ps1 -Configuration Debug` correcto (RoslynBridge +
  app Rust, sin errores). Bloqueado: la instancia abierta de la app mantenía
  bloqueado `RoslynBridge\bin\Debug\net10.0\RoslynBridge.dll` (error MSB3027).
  Verificación alternativa: `RoslynBridge.csproj` compiló con 0 avisos y 0
  errores en una salida temporal; el ejecutable `target\debug\visualcodesharp.exe`
  es posterior a todos los fuentes.
- [ ] **T016** Smoke de UI: diálogo Buscar y reemplazar, Reemplazar todo + undo,
  F12, Ctrl+K Ctrl+D, Salida sin error rojo de Git. Verificado solo FR-009 en
  ventana aislada: abrir carpeta sin Git mostró en Salida
  `Abriendo espacio de trabajo` y `Workspace cargado` sin errores rojos, y la barra
  de estado mostró «Agregar al control de código fuente» y «Seleccionar
  repositorio». El resto de interacciones no se pudo automatizar en la ventana
  de prueba (quedó fuera de pantalla).
- [x] **T017** Actualizar `README.md`, `specs/README.md` y estado de la
  especificación (queda en `Implementada` hasta completar el smoke de UI);
  anotar verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Falló por bloqueo de `RoslynBridge.dll` en la instancia abierta (MSB3027). RoslynBridge compilado aparte en salida temporal: 0 avisos, 0 errores |
| Prueba JSON-RPC del sidecar | Correcto: definición cruzada, definición en el mismo archivo, metadatos, sin símbolo, formato con cambios, formato sin cambios y formato fuera del workspace (2026-12-19) |
| Smoke de UI | Parcial: FR-009 verificado en copia aislada con proyecto temporal sin Git. Pendiente automatizar diálogo, undo, F12 y Ctrl+K, Ctrl+D |
