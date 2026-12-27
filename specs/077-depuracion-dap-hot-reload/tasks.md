# Tareas 077 — Depuración con DAP (puntos de interrupción, inspección) y Hot Reload

- **Especificación:** `specs/077-depuracion-dap-hot-reload/spec.md`
- **Plan:** `specs/077-depuracion-dap-hot-reload/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `runner.rs` (creación de procesos sin ventana y
      kill) y el flujo de `start_build`/`spawn_run_job` de `app.rs`.
- [ ] **T002** Descargar/verificar `netcoredbg` en el equipo de
      desarrollo (PATH o `VCS_NETCOREDBG`) y comprobar su versión y
      capacidades (`--version`, comandos DAP de Hot Reload). *(No estaba
      instalado en este equipo; la detección y el respaldo sin depurar ya
      están implementados.)*
- [x] **T003** Decidir la persistencia de puntos (Q-001: por sesión en
      esta iteración) y anotarlo en `spec.md`.

## Fase 2 — Implementación

- [x] **T004** Módulo `debugger.rs`: framing DAP (`Content-Length`),
      `DapClient` (spawn, `request`, `poll`, `disconnect`) y tipos de
      eventos.
- [x] **T005** `DebuggerSession` con la máquina de estados y
      `netcoredbg_command()` (PATH / `VCS_NETCOREDBG`).
- [x] **T006** `runner.rs`: `spawn_debug_adapter` sin ventana de consola
      con tuberías.
- [x] **T007** Canalón de puntos en `editor.rs`: dibujo del círculo rojo,
      clic para alternar, clic derecho → **Quitar punto de interrupción**,
      resaltado de la línea detenida.
- [x] **T008** Atajos y menú **Depurar**: `F9`, `F10`, `F11`,
      `Shift+F11`, `Ctrl+Shift+F5`, `F5` como Continuar con sesión,
      **Ver → Quitar todos los puntos**.
- [x] **T009** `start_debug()` en `app.rs`: guardar → compilar → lanzar →
      `initialize`/`launch`/`setBreakpoints`/`configurationDone`.
- [x] **T010** Eventos en `update`: `stopped` (resaltado + paneles),
      `terminated` (limpieza), barra de depuración y estado
      `Depurando: …`.
- [x] **T011** Panel **Variables** (locales + inspecciones) y **Pila de
      llamadas** con navegación a código.
- [x] **T012** Inspección al puntero (`evaluate` con caché por pausa) y
      **Agregar inspección** con clic derecho.
- [x] **T013** **Aplicar cambios (Hot Reload)** con degradación
      informativa si el adaptador no lo soporta.
- [x] **T014** Detección ausente de `netcoredbg`: mensaje informativo en
      **Salida** y ejecución sin depurar.

## Fase 3 — Pruebas y verificación

- [x] **T015** Pruebas unitarias: framing DAP, correlación de peticiones,
      máquina de estados, `netcoredbg_command`, `gutter_hit` de puntos.
- [x] **T016** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T017** Smoke de UI: depurar `samples/HelloWorld` con dos puntos,
      `F10`/`F11`/`Shift+F11`, pila de llamadas, inspección al puntero,
      Hot Reload y `Shift+F5`; comprobar que no quedan procesos huérfanos.
      *(Requiere `netcoredbg` instalado.)*
- [x] **T018** Actualizar `README.md` (sección Depuración, atajos,
      limitaciones) y `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (0 errores, 0 avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 81 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (`RoslynBridge.dll` 0 advertencias/0 errores + `visualcodesharp` v0.22.0) |
| Smoke de UI / sidecar | Pendiente (requiere `netcoredbg` instalado) |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` (`0.22.0`) | Windows generado (`installers/windows/VisualCodeSharp-0.22.0-x64.msi`, `updates/windows-x86_64/visualcodesharp-0.22.0-windows-x86_64.zip` y `manifest.json`). Pendiente Linux (`scripts/package-linux.sh` y `scripts/publish-update.sh` en entorno Linux). |
