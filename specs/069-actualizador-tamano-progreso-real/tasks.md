# Tareas 069 — Actualizador con tamaño y progreso real

- **Especificación:** `specs/069-actualizador-tamano-progreso-real/spec.md`
- **Plan:** `specs/069-actualizador-tamano-progreso-real/plan.md`

## Fase 1 — Lógica y textos

- [x] **T001** Añadir `updater::format_size`, la ruta del paquete y el cálculo de
  progreso por bytes, con pruebas unitarias.
- [x] **T002** Mostrar el tamaño en la barra inferior (`UpdateNotice`), en el
  diálogo de confirmación y en la pantalla de actualización.
- [x] **T003** Sustituir la animación de `update_progress` por el progreso real
  (bytes/total), avance indeterminado cuando no hay tamaño y textos honestos por
  fase; refresco cada 100 ms.
- [x] **T004** Añadir comprobación periódica (10 min), comprobación al recuperar
  el foco (mínimo 60 s) y `Cache-Control: no-cache` con parámetro de versión en
  la URL del manifiesto.
- [x] **T005** Limpiar la descarga parcial al cancelar.

## Fase 2 — Documentación y versión

- [x] **T006** Subir la versión a `0.12.0` y actualizar `README.md`,
  `updates/README.md` y `specs/README.md`.

## Fase 3 — Verificación

- [x] **T007** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T008** `cargo test --workspace` en verde.
- [x] **T009** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T010** Smoke de UI con una actualización simulada: tamaño visible,
  progreso real, cancelación sin restos y detección del aviso. Pendiente de
  verificación manual del usuario con la app abierta.
- [x] **T011** Generar los instaladores y paquetes de actualización `0.12.0` de
  Windows y Linux y anotarlos.
- [x] **T012** Actualizar el estado de la especificación y anotar la verificación.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores, 0 avisos) |
| `cargo test --workspace` | Correcto (47 pruebas en la app, incluidas `format_size` y `download_progress`; 7 en `vcs-csharp`; 20 en `vcs-core`) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke de UI | Pendiente de verificación visual del usuario |
| Artefactos 0.12.0 | Windows: `installers/windows/VisualCodeSharp-0.12.0-x64.msi`, `updates/windows-x86_64/visualcodesharp-0.12.0-windows-x86_64.zip` (18 359 828 bytes, SHA-256 `e23e3507…fb330a8`). Linux: `installers/linux/visualcodesharp-0.12.0-linux-x86_64.tar.gz`, `installers/linux/VisualCodeSharp-0.12.0-linux-x86_64.run`, `updates/linux-x86_64/visualcodesharp-0.12.0-linux-x86_64.tar.gz` (19 723 573 bytes, SHA-256 `d373ba1d…de1ae02`), compilado en Docker con el SDK de .NET 10 |

Notas de la verificación:

- El porcentaje de descarga directa con `curl` se calcula con
  `updater::downloaded_bytes` frente a `size` del manifiesto; sin tamaño, con
  Git o durante la extracción la barra usa un segmento animado sin porcentaje.
- Los scripts `package-windows.ps1` y `publish-update.ps1` eligen el SDK de
  .NET 10 del usuario (`%USERPROFILE%\.dotnet`) cuando el `dotnet` del `PATH`
  es anterior.
- El paquete de Linux se generó dentro de un contenedor Ubuntu 24.04 con .NET 10
  sobre el código de esta versión; el binario `visualcodesharp` resultante es
  ELF x86-64.
