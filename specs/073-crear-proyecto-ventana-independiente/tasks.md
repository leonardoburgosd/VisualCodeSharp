# Tareas 073 — «Crear un proyecto» desde el inicio en una ventana independiente

- **Especificación:** `specs/073-crear-proyecto-ventana-independiente/spec.md`
- **Plan:** `specs/073-crear-proyecto-ventana-independiente/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `launch::show_create_dialog` y `launch::show`, y
  confirmar el flujo de `CreateProject` hacia `start_project_create`.

## Fase 2 — Implementación

- [x] **T002** Extraer el contenido del diálogo y la validación a
  `create_dialog_content` y `build_create_request`, manteniendo el modal.
- [x] **T003** Añadir `show_create_window` con `ViewportBuilder`,
  `show_viewport_immediate`, cierre por `close_requested`, `Esc`, botones y
  respaldo `Embedded`.
- [x] **T004** Ajustar `launch::show` para dibujar la ventana de inicio detrás,
  ignorar sus atajos mientras `create_open` y devolver la acción de la ventana
  independiente.

## Fase 3 — Documentación y versión

- [x] **T005** Subir la versión a `0.19.0` y actualizar `README.md` y
  `specs/README.md`.

## Fase 4 — Verificación y entrega

- [x] **T006** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T007** `cargo test --workspace` en verde.
- [x] **T008** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T009** Smoke de UI de la ventana independiente desde el inicio y del
  modal desde el IDE.
- [x] **T010** Generar los instaladores y paquetes de actualización `0.19.0`
  de Windows y Linux y anotarlos.
- [x] **T011** Actualizar el estado de la especificación.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores, 0 avisos) |
| `cargo test --workspace` | Correcto (20 pruebas en `vcs-core`, 7 en `vcs-csharp` y 49 en la app, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke de UI | Correcto: `Ctrl+N` en la ventana de inicio abre una ventana del sistema independiente «Crear un proyecto» (876×739 px, barra de título nativa con icono) mientras la ventana principal «Visual Code Sharp» sigue visible; `Esc` cierra solo la ventana de creación. Captura revisada |
| Artefactos 0.19.0 | Compartidos con la spec 074: Windows `installers/windows/VisualCodeSharp-0.19.0-x64.msi` (15 437 824 bytes) y `updates/windows-x86_64/visualcodesharp-0.19.0-windows-x86_64.zip` (18 437 172 bytes, SHA-256 `8367329fcf7d903d53d3cd74b6026ac94ec51fd1cb16844e5b783c3b31738295`). Linux `installers/linux/visualcodesharp-0.19.0-linux-x86_64.tar.gz` (18 978 653 bytes), `installers/linux/VisualCodeSharp-0.19.0-linux-x86_64.run` (18 978 584 bytes) y `updates/linux-x86_64/visualcodesharp-0.19.0-linux-x86_64.tar.gz` (19 757 923 bytes, SHA-256 `1d1f117f8dcaf007f502d77fbe783bb6c7aa7b21fe7d6b33f4a652b535f25299`). Manifiestos comprobados |
| Push a GitHub | No realizado (no solicitado en este mensaje) |
