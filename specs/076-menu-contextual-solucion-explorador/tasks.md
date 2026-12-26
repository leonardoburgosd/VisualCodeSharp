# Tareas 076 — Menú contextual de la solución y de los proyectos en el Explorador

- **Especificación:** `specs/076-menu-contextual-solucion-explorador/spec.md`
- **Plan:** `specs/076-menu-contextual-solucion-explorador/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar el código actual de `explorer.rs` (menús,
      `ContextAction`, `ExplorerOutput`) y los manejadores de `app.rs`
      (`start_build`, `spawn_restore`, `Dialog::NuGet`, `GitInit`,
      `reveal_in_file_explorer`, consola de `spawn_run_job`).
- [x] **T002** Extraer la lógica de apertura de terminal a
      `open_terminal_at(dir)` con `terminal_attempts(dir) -> Vec<(programa,
      args)>` testeable, sin cambiar el comportamiento de la ejecución en
      consola.

## Fase 2 — Implementación

- [x] **T003** Añadir `ExplorerContextAction` y `context_actions` a
      `ExplorerOutput` en `explorer.rs`.
- [x] **T004** Menú de la solución (FR-001): compilar/recompilar/limpiar
      solución, NuGet, Git, renombrar, copiar ruta, explorador, terminal,
      expandir/contraer, actualizar y propiedades.
- [x] **T005** Menú del proyecto (FR-002): con **Recompilar/Limpiar
      proyecto** y submenú **Agregar ▸** (archivo/carpeta existente).
- [x] **T006** Consumo de las acciones en `app.rs`: destinos de build
      apuntados al `.sln`/`.csproj`, NuGet, Git y revelar en explorador.
- [x] **T007** Diálogo **Renombrar** (FR-003): modal con campo de texto,
      validación de nombre, renombrado de `.sln`/`.csproj`, actualización de
      la referencia en el `.sln`, de pestañas abiertas y `refresh_workspace`.
- [x] **T008** **Abrir en la terminal** (FR-004) con `open_terminal_at` en
      Windows y Linux.
- [x] **T009** **Copiar ruta completa** (FR-001) con anuncio en la barra de
      estado.
- [x] **T010** Diálogo **Propiedades** de solo lectura (FR-006) para
      solución y proyecto.
- [x] **T011** **Agregar archivo/carpeta existente** (FR-005): selector
      nativo, confirmación de sobrescritura, copia y refresco.

## Fase 3 — Pruebas y verificación

- [x] **T012** Pruebas unitarias: acciones/rutas por nodo, validación
      de renombrado, `terminal_attempts`, actualización de referencias `.sln`
      y copia recursiva de carpetas.
- [x] **T013** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T014** Smoke de UI en Windows: recorrer los menús de solución y
      proyecto ejecutando cada acción disponible (proyecto temporal en
      `%TEMP%\opencode` para renombrar y agregar).
- [x] **T015** Actualizar `README.md` y `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (0 errores, 0 avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 74 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (`RoslynBridge.dll` 0 advertencias/0 errores + `visualcodesharp` v0.21.0) |
| Smoke de UI / sidecar | Pendiente (prueba manual interactiva en Windows) |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` (`0.21.0`) | Windows generado (`installers/windows/VisualCodeSharp-0.21.0-x64.msi`, `updates/windows-x86_64/visualcodesharp-0.21.0-windows-x86_64.zip` y `manifest.json`). Pendiente Linux (`scripts/package-linux.sh` y `scripts/publish-update.sh` en entorno Linux). |
