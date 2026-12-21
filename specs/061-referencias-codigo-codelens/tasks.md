# Tareas 061 — Referencias del código con CodeLens y panel de referencias

- **Especificación:** `specs/061-referencias-codigo-codelens/spec.md`
- **Plan:** `specs/061-referencias-codigo-codelens/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `BridgeService.cs`, `crates/csharp/src/lib.rs`, `crates/app/src/editor.rs`, `app.rs`, `theme.rs` y el flujo de `textDocument/definition`.
- [x] **T002** Aprobar `spec.md`, `plan.md` y `tasks.md` de la iteración 061.

## Fase 2 — Sidecar y protocolo

- [x] **T003** Implementar `textDocument/codeLens` en `BridgeService.cs` con recuento de referencias y límite de 200 lentes.
- [x] **T004** Implementar `textDocument/references` agrupado por archivo, con `lineText`, orden, límite de 500 y motivos de error.
- [x] **T005** Calcular lentes y referencias fuera del semáforo `_gate` con una instantánea de `Solution`.
- [x] **T006** Añadir DTO y funciones `code_lens_result` / `references_result` en `crates/csharp/src/lib.rs` con pruebas unitarias.

## Fase 3 — Editor y panel

- [x] **T007** Introducir `RowMap` en `editor.rs` y adaptar texto, selección, caret, clic, diagnósticos y desplazamiento.
- [x] **T008** Dibujar las lentes encima de las declaraciones con estilo de enlace, hover y clic, y exponer `lens_clicked` en `EditorOutput`.
- [x] **T009** Añadir `ReferencesState` y el panel anclado (cabecera, grupos plegables, resaltado de apariciones, «Contraer todo», abrir archivo y cierre con `Esc` o clic fuera).
- [x] **T010** Conectar en `app.rs` las peticiones `textDocument/codeLens` y `textDocument/references`, la pausa de 500 ms, el descarte por versión y la navegación con `goto_location`.
- [x] **T011** Añadir `Shift+F12` y **Editar → Buscar todas las referencias**.

## Fase 4 — Pruebas y documentación

- [x] **T012** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T013** Ejecutar `cargo test --workspace`.
- [x] **T014** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [x] **T015** Comprobar con el sidecar un archivo de prueba con una clase usada varias veces (lentes correctas y grupos de referencias esperados).
- [x] **T016** Actualizar `README.md`, la tabla de atajos, `specs/README.md`, el estado de la especificación y anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe`) |
| `cargo test --workspace` | Correcto: 19 pruebas en core, 7 en csharp y 28 en app |
| `scripts\build.ps1 -Configuration Debug` | Correcto: código 0, versión 0.3.0 |
| Comprobación con el sidecar | Correcto: `EmailRequest` devuelve lente `class` con 5 referencias; `references` devuelve 5 apariciones en 1 grupo, con columnas correctas |
| Smoke visual (lente, clic, plegar, ir a referencia, `Esc`) | No ejecutado: requiere interacción manual |

## Artefactos 0.3.0

Regenerados tras corregir la alineación de los botones de la pantalla de actualización.

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.3.0-x64.msi` | 13 066 240 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.3.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `48d05ccdad8a7c75bbcdea8f7a07edc8090408034440f42ddccd13bbba5dad1a`) | 15 256 955 bytes |
| Linux | `installers/linux/visualcodesharp-0.3.0-linux-x86_64.tar.gz` | 18 882 908 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.3.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `1776aaabce9ca6db35bfa205ef376aeb9c6b804820e0d19f01a940a2e58b9945`) | 18 865 670 bytes |
