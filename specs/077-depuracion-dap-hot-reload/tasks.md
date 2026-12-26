# Tareas 077 — Depuración con DAP (puntos de interrupción, inspección) y Hot Reload

- **Especificación:** `specs/077-depuracion-dap-hot-reload/spec.md`
- **Plan:** `specs/077-depuracion-dap-hot-reload/plan.md`

## Fase 1 — Preparación

- [ ] **T001** Revisar `runner.rs` (creación de procesos sin ventana y
      kill) y el flujo de `start_build`/`spawn_run_job` de `app.rs`.
- [ ] **T002** Descargar/verificar `netcoredbg` en el equipo de
      desarrollo (PATH o `VCS_NETCOREDBG`) y comprobar su versión y
      capacidades (`--version`, comandos DAP de Hot Reload).
- [ ] **T003** Decidir la persistencia de puntos (Q-001: por sesión en
      esta iteración) y anotarlo en `spec.md`.

## Fase 2 — Implementación

- [ ] **T004** Módulo `debugger.rs`: framing DAP (`Content-Length`),
      `DapClient` (spawn, `request`, `poll`, `disconnect`) y tipos de
      eventos.
- [ ] **T005** `DebuggerSession` con la máquina de estados y
      `netcoredbg_command()` (PATH / `VCS_NETCOREDBG`).
- [ ] **T006** `runner.rs`: `spawn_debug_adapter` sin ventana de consola
      con tuberías.
- [ ] **T007** Canalón de puntos en `editor.rs`: dibujo del círculo rojo,
      clic para alternar, clic derecho → **Quitar punto de interrupción**,
      resaltado de la línea detenida.
- [ ] **T008** Atajos y menú **Depurar**: `F9`, `F10`, `F11`,
      `Shift+F11`, `Ctrl+Shift+F5`, `F5` como Continuar con sesión,
      **Ver → Quitar todos los puntos**.
- [ ] **T009** `start_debug()` en `app.rs`: guardar → compilar → lanzar →
      `initialize`/`launch`/`setBreakpoints`/`configurationDone`.
- [ ] **T010** Eventos en `update`: `stopped` (resaltado + paneles),
      `terminated` (limpieza), barra de depuración y estado
      `Depurando: …`.
- [ ] **T011** Panel **Variables** (locales + inspecciones) y **Pila de
      llamadas** con navegación a código.
- [ ] **T012** Inspección al puntero (`evaluate` con caché por pausa) y
      **Agregar inspección** con clic derecho.
- [ ] **T013** **Aplicar cambios (Hot Reload)** con degradación
      informativa si el adaptador no lo soporta.
- [ ] **T014** Detección ausente de `netcoredbg`: mensaje informativo en
      **Salida** y ejecución sin depurar.

## Fase 3 — Pruebas y verificación

- [ ] **T015** Pruebas unitarias: framing DAP, correlación de peticiones,
      máquina de estados, `netcoredbg_command`, `gutter_hit` de puntos.
- [ ] **T016** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T017** Smoke de UI: depurar `samples/HelloWorld` con dos puntos,
      `F10`/`F11`/`Shift+F11`, pila de llamadas, inspección al puntero,
      Hot Reload y `Shift+F5`; comprobar que no quedan procesos huérfanos.
- [ ] **T018** Actualizar `README.md` (sección Depuración, atajos,
      limitaciones) y `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI / sidecar | Pendiente |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | Pendiente |
