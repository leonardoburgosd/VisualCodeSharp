# Tareas 060 — Actualización con paquetes precompilados por sistema operativo, integridad y versión

- **Especificación:** `specs/060-actualizacion-paquetes-precompilados/spec.md`
- **Plan:** `specs/060-actualizacion-paquetes-precompilados/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar el flujo actual de actualización en `updater.rs`, `app.rs`,
  `launch.rs`, `platform.rs`, `runner.rs` y los scripts de empaquetado.
- [x] **T002** Escribir `spec.md`, `plan.md` y `tasks.md` de la iteración 060.
- [x] **T003** Subir la versión del workspace a `0.2.0` en `Cargo.toml`.

## Fase 2 — Implementación

- [x] **T004** Implementar SHA-256, validación de integridad, manifiesto,
  versiones, plataforma y URLs en `updater.rs`, con pruebas unitarias.
- [x] **T005** Sustituir `install_build` por `install_package` con copia de
  seguridad y restauración.
- [x] **T006** Cambiar la comprobación de actualizaciones a versión + manifiesto
  con descarga por `curl` y alternativa Git en `app.rs`.
- [x] **T007** Cambiar la instalación a descarga de paquete, verificación
  SHA-256/tamaño, extracción con `tar` e instalación sin compilar.
- [x] **T008** Sustituir el commit por la versión en confirmación, pantalla de
  descarga e instalación y Salida.
- [x] **T009** Quitar funciones de compilación de la actualización de
  `platform.rs` y actualizar la etiqueta de `runner.rs`.
- [x] **T010** Crear `scripts/publish-update.ps1`, `scripts/publish-update.sh`
  y `updates/README.md`; generar el paquete de Windows y su manifiesto.

## Fase 3 — Pruebas y verificación

- [x] **T011** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T012** Ejecutar `cargo test --workspace`.
- [x] **T013** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [x] **T014** Generar y verificar el paquete de Windows con
  `scripts/publish-update.ps1` (ZIP, SHA-256 y manifiesto).
- [x] **T015** Actualizar `README.md`, `specs/README.md`, estado de la
  especificación y anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe` ausente) |
| `cargo test --workspace` | Correcto (25 pruebas de la app, incluidas 7 de `updater`: SHA-256, archivo, manifiesto, versiones, integridad, plataforma/URLs y estado) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Paquete de Windows y manifiesto | Correcto (`updates/windows-x86_64/visualcodesharp-0.2.0-windows-x86_64.zip`, 15 210 516 bytes, SHA-256 `ed98b47d…623f3` coincide con el manifiesto; contiene `visualcodesharp.exe` y `sidecar/RoslynBridge.dll`) |
| Smoke visual / red | No ejecutado: el repositorio no es accesible sin autenticación desde este entorno (`raw.githubusercontent.com` devuelve 404), así que no se probó la descarga real ni la pantalla de actualización con versión. |

Notas de la verificación:

- La comprobación de actualizaciones descarga el manifiesto con `curl` y, si
  falla, usa un clon disperso de Git; la instalación descarga el paquete por
  `curl` o por Git, verifica tamaño y SHA-256 en Rust, extrae con `tar` de
  System32 (Windows) y copia con copia de seguridad.
- El paquete de Linux no se generó en este equipo (Docker no está en marcha);
  se genera en Linux con `./scripts/publish-update.sh`.
- La app ya no ejecuta `cargo`, `dotnet build`, `powershell` ni scripts de
  compilación durante la actualización.
- La versión del workspace y del paquete es `0.2.0`; el aviso y la pantalla de
  instalación muestran la versión en lugar del commit.
