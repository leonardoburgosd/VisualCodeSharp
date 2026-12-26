# Tareas 074 — Ejecución con F5 según el tipo de proyecto

- **Especificación:** `specs/074-ejecutar-proyecto-segun-tipo/spec.md`
- **Plan:** `specs/074-ejecutar-proyecto-segun-tipo/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `spawn_run_job`, `handle_job_output`,
  `handle_job_finished`, `stop_run`, `runner.rs` y `ProjectInfo`.

## Fase 2 — Implementación

- [x] **T002** Crear `crates/app/src/run.rs` con los modos de ejecución,
  lectura de `launchSettings.json`, detección de documentación de API, análisis
  de direcciones de escucha, elección de URL y ejecutable relativo.
- [x] **T003** Añadir `Runner::spawn_visible` con consola nueva en Windows y
  flujos heredados.
- [x] **T004** Integrar en `spawn_run_job` los modos consola, web y escritorio.
- [x] **T005** Abrir el navegador al leer la dirección de escucha
  (`poll_run_browser`), con respaldo por `applicationUrl` y limpieza al
  terminar o detener.
- [x] **T006** Añadir pruebas unitarias de `run.rs`.

## Fase 3 — Documentación y versión

- [x] **T007** Subir la versión a `0.19.0` y actualizar `README.md` y
  `specs/README.md`.

## Fase 4 — Verificación y entrega

- [x] **T008** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T009** `cargo test --workspace` en verde.
- [x] **T010** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T011** Smoke de UI: consola visible con F5 y navegador en la
  documentación de la API.
- [x] **T012** Generar los instaladores y paquetes de actualización `0.19.0`
  de Windows y Linux y anotarlos.
- [x] **T013** Actualizar el estado de la especificación.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores, 0 avisos) |
| `cargo test --workspace` | Correcto (20 pruebas en `vcs-core`, 7 en `vcs-csharp` y 58 en la app, incluidas 9 de `run::tests`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke de UI — consola | F5 sobre un proyecto de consola nuevo abrió `cmd.exe /k bin\Debug\net10.0\ConsolaSmoke.exe` en una ventana de consola del sistema (proceso verificado tras compilar y ejecutar) |
| Smoke de UI — API | F5 sobre una API .NET 10 nueva inició Kestrel en `http://localhost:5241`, abrió el navegador en la documentación `/openapi/v1.json` (captura con el documento OpenAPI visible) y la URL respondió HTTP 200 |
| Artefactos 0.19.0 | Windows: `installers/windows/VisualCodeSharp-0.19.0-x64.msi` (15 437 824 bytes) y `updates/windows-x86_64/visualcodesharp-0.19.0-windows-x86_64.zip` (18 437 172 bytes, SHA-256 `8367329fcf7d903d53d3cd74b6026ac94ec51fd1cb16844e5b783c3b31738295`, manifiesto comprobado). Linux: `installers/linux/visualcodesharp-0.19.0-linux-x86_64.tar.gz` (18 978 653 bytes), `installers/linux/VisualCodeSharp-0.19.0-linux-x86_64.run` (18 978 584 bytes) y `updates/linux-x86_64/visualcodesharp-0.19.0-linux-x86_64.tar.gz` (19 757 923 bytes, SHA-256 `1d1f117f8dcaf007f502d77fbe783bb6c7aa7b21fe7d6b33f4a652b535f25299`, manifiesto comprobado), compilado en Docker con .NET 10; binario ELF x86-64 verificado |
| Push a GitHub | No realizado (no solicitado en este mensaje) |
