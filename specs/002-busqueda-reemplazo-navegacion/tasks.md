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
- [x] **T015** `scripts\build.ps1 -Configuration Debug` correcto (RoslynBridge +
  app Rust, sin errores).
- [x] **T016** Smoke de UI completado en `AuditApp` con la app compilada:
  diálogo «Buscar y reemplazar» abierto con `Ctrl+H`, **Reemplazar todo**
  cambió `foo foo FOO` por `bar bar bar` (3 reemplazos) y `Ctrl+Z` restauró el
  texto en un único paso; `F12` sobre `Helper.Greet` abrió `Helper.cs` con
  `Definición: Helper.cs (L5, C24)`; `Ctrl+K, Ctrl+D` formateó `Program.cs`
  («Formato aplicado al documento»); al abrir la carpeta sin Git, Salida mostró
  solo mensajes informativos y la barra de estado «Agregar al control de código
  fuente» / «Seleccionar repositorio», sin errores rojos.
- [x] **T017** Actualizar `README.md`, `specs/README.md` y estado de la
  especificación; anotar verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: RoslynBridge (0 avisos, 0 errores) y app Rust, código 0 (2026-12-19) |
| Prueba JSON-RPC del sidecar | Correcto: definición cruzada, definición en el mismo archivo, metadatos, sin símbolo, formato con cambios, formato sin cambios y formato fuera del workspace (2026-12-19) |
| Smoke de UI | Correcto en `AuditApp`: diálogo Buscar y reemplazar, Reemplazar todo (3 reemplazos) + `Ctrl+Z` en un paso, F12 a `Helper.cs`, Ctrl+K Ctrl+D con «Formato aplicado al documento» y Salida sin errores rojos de Git al abrir carpeta sin repositorio (2026-12-19) |
