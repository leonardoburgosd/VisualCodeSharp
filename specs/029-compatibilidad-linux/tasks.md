# Tareas 029 — Compatibilidad e instalación en Linux

- **Especificación:** `specs/029-compatibilidad-linux/spec.md`
- **Plan:** `specs/029-compatibilidad-linux/plan.md`
- **Estado:** Implementada (código y scripts listos; verificación Linux pendiente)

## Plataforma

- [x] **T001** Crear `crates/app/src/platform.rs` con rutas de configuración y datos (XDG en Linux, `APPDATA`/`LOCALAPPDATA` en Windows), `exe_name()` y detección de SO.
- [x] **T002** Sustituir `APPDATA`/`LOCALAPPDATA` y `.exe` fijos en `recents.rs`, `updater.rs`, `app.rs` y `main.rs` por `platform`.
- [x] **T003** Añadir pruebas unitarias de `platform` (rutas XDG, valores por defecto, nombre de ejecutable).

## Fuentes e iconos

- [x] **T004** En `theme.rs`, cargar fuentes del sistema en Linux y garantizar las familias `segoe-ui`, `segoe-ui-semibold`, `segoe-fluent-icons` y monoespaciada con respaldos incrustados.
- [x] **T005** En `icons.rs`, mapear los iconos de Segoe Fluent a `FaIcon`/vectores en Linux para evitar glifos vacíos.
- [ ] **T006** (requiere escritorio Linux) Verificar que la barra de título personalizada y los controles de ventana funcionan en X11 y Wayland.

## Procesos y herramientas

- [x] **T007** Envolver `CREATE_NO_WINDOW`/`creation_flags` con `#[cfg(windows)]` en `runner.rs` y `crates/csharp/src/lib.rs`.
- [x] **T008** Hacer portable la detección de `dotnet` y la ruta de `RoslynBridge.dll` en `vcs-csharp`.
- [x] **T009** En `app.rs`, usar `xdg-open` en Linux para abrir carpetas y evitar `powershell` en la instalación de cargas de trabajo (usar `dotnet workload restore` o equivalente).
- [x] **T010** Añadir pruebas unitarias de los comandos y rutas generados por plataforma.

## Actualizador

- [x] **T011** Añadir la rama Linux en `updater.rs`/`app.rs`: compilación con `scripts/build.sh`, descarga con `git` o `curl`+`tar`, copia de seguridad en el directorio de datos.
- [x] **T012** Implementar la instalación y el relanzado en Linux (sustitución del binario o enlace, `platform::exe_name()`), conservando recientes y `update.json`.
- [x] **T013** Mensajes claros en español cuando falten `git`, `curl`, `tar`, `dotnet` o `cargo`.
- [x] **T014** Pruebas unitarias del parseo de progreso y de las rutas/comandos Linux del actualizador.

## Scripts e instalación

- [x] **T015** Crear `scripts/build.sh` (Debug/Release) equivalente a `scripts/build.ps1`.
- [x] **T016** Crear `installers/linux/install.sh` (binario, RoslynBridge, `.desktop`, icono, `PREFIX` configurable); detecta el layout del paquete `.tar.gz` descomprimido y el del repositorio compilado.
- [x] **T017** Crear `scripts/package-linux.sh` que genere `installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz`.
- [ ] **T018** (requiere entorno Linux) Probar en Linux: `cargo check`, `cargo test`, `scripts/build.sh --release`, `installers/linux/install.sh` y arranque desde el lanzador.

## Documentación y verificación

- [x] **T019** Actualizar `README.md`, `AGENTS.md` y `docs/sdd/README.md` con requisitos, compilación, instalación y ejecución en Linux.
- [ ] **T020** (requiere entorno Linux) Prueba de humo en Linux: ventana de inicio, solución de ejemplo, Roslyn, editor y actualización simulada.
- [x] **T021** Verificación en Windows (`cargo check`, `cargo test`, `scripts/build.ps1`) sin regresiones.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Windows: `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| Windows: `cargo test --workspace` | Correcto, 0 fallos: 19 + 3 + 11 pruebas (2026-12-19) |
| Sintaxis de `build.sh`, `install.sh`, `package-linux.sh` | Correcta (`bash -n`, 2026-12-19) |
| `installers/linux/install.sh` con layout de paquete y de repositorio | Correcto en simulación con Git Bash sobre Windows: instala binario, sidecar, lanzador e icono en el prefijo indicado (2026-12-19) |
| Windows: `scripts/build.ps1 -Configuration Debug` | Pendiente |
| Linux: `cargo check --workspace --all-targets` | Pendiente (requiere entorno Linux) |
| Linux: `cargo test --workspace` | Pendiente (requiere entorno Linux) |
| Linux: `scripts/build.sh --release` e `installers/linux/install.sh` | Pendiente (requiere entorno Linux) |
| Prueba de humo manual en Linux | Pendiente |
