# Tareas 080 — Color naranja al ejecutar el proyecto como Visual Studio

- **Especificación:** `specs/080-color-naranja-ejecucion/spec.md`
- **Plan:** `specs/080-color-naranja-ejecucion/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar en `app.rs` el contenedor del editor (pestañas, ruta de
      navegación, editor y estado vacío) y `show_status_bar`, y cómo se calcula
      el estado de `debugger` y de `runner` (`JobKind::Run`).
- [x] **T002** Revisar `theme.rs` (paletas oscura y clara de la spec 079) para
      añadir los campos naranjas sin colores literales en la UI.

## Fase 2 — Implementación

- [x] **T003** `theme.rs`: añadir `run_frame`, `run_status_bg`,
      `run_status_border`, `run_status_text` y `run_status_dim` a `Palette` con
      los valores de FR-004 en ambos temas.
- [x] **T004** `app.rs`: `RunIndicator`, `run_indicator_state` y campo
      `run_indicator` recalculado tras `runner.poll()` y `poll_debugger`.
- [x] **T005** Marco naranja de 2 px alrededor del contenedor del editor en la
      vista IDE mientras el proyecto se ejecuta o se depura.
- [x] **T006** Barra de estado naranja con texto «Ejecutando: \<proyecto\>» o
      «Depurando: \<proyecto\>», iconos y enlaces legibles, y retorno al tema
      normal al detener.
- [x] **T007** Pruebas unitarias: `run_indicator_state` y colores naranjas de
      la paleta en tema oscuro y claro.

## Fase 3 — Pruebas y verificación

- [x] **T008** `cargo check --workspace --all-targets` sin errores ni avisos;
      `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T009** Smoke de UI: ejecutar y depurar `samples/HelloWorld` en tema
      oscuro y claro, comprobar marco y barra naranja, detener y verificar el
      retorno al tema normal.
- [x] **T010** Actualizar `README.md` y `specs/README.md`.
- [x] **T011** Subir la versión de `Cargo.toml`/`Cargo.lock` y generar
      instaladores y paquetes de actualización de Windows y Linux con sus
      manifiestos.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (sin errores ni avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 92 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (código 0) |
| Smoke de UI / sidecar | Pendiente (T009): smoke manual de UI |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | OK (versión `0.26.0`, 2026-12-27): `installers/windows/VisualCodeSharp-0.26.0-x64.msi` (13451264 bytes), `updates/windows-x86_64/visualcodesharp-0.26.0-windows-x86_64.zip` + manifiesto (sha256 `a50658f462b73a54ef69bda5e3ade023f6f2351f533afb744f626f9312d8a701`); `installers/linux/visualcodesharp-0.26.0-linux-x86_64.tar.gz`, `installers/linux/VisualCodeSharp-0.26.0-linux-x86_64.run`, `updates/linux-x86_64/visualcodesharp-0.26.0-linux-x86_64.tar.gz` + manifiesto (sha256 `e63eaecbffcea69c66e18682eba8aeaf5cb919d50a6839c59611d0c607000be4`). SHA-256 de ambos paquetes verificado contra su manifiesto; el tar.gz Linux contiene `visualcodesharp` y `sidecar/`. El campo `commit` de los manifiestos apunta a `a580fec` (cambios de la 080 sin commitear) |
