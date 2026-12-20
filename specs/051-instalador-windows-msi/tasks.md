# Tareas 051 — Instalador MSI para Windows y aviso de .NET ausente

- **Especificación:** `specs/051-instalador-windows-msi/spec.md`
- **Plan:** `specs/051-instalador-windows-msi/plan.md`

- [x] **T001** Añadir `installers/windows/VisualCodeSharp.wxs` (WiX perUser, x64, UpgradeCode, accesos directos, icono).
- [x] **T002** Añadir `installers/windows/icon.ico` a partir de `crates/app/assets/icon.ico`.
- [x] **T003** Crear `installers/windows/installer.ps1`: validar herramientas, compilar Release, publicar sidecar, preparar payload, ejecutar WiX y copiar el MSI a `dist/`.
- [x] **T004** Añadir `detect_dotnet()` y `DotnetStatus` en `crates/csharp/src/lib.rs` con pruebas unitarias.
- [x] **T005** Comprobar .NET en segundo plano al arrancar y exponer el estado en `App`.
- [x] **T006** Mostrar la alerta en la ventana de inicio con «Descargar .NET» y «Volver a comprobar».
- [x] **T007** Abrir la URL oficial de descarga con `platform::open_url_command` y desactivar solo lo dependiente del sidecar.
- [x] **T008** Actualizar `README.md` y `specs/README.md`.
- [x] **T009** Verificación (`cargo check`, `cargo test`); MSI y prueba sin .NET quedan pendientes de ejecución manual en Windows.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 19 + 5 + 16 pruebas, 0 fallos (2026-12-19) |
| `installers/windows/installer.ps1` + instalación/desinstalación del MSI | Pendiente de ejecución manual en Windows con WiX v5 |
| Alerta de .NET en primera pantalla sin .NET | Pendiente de prueba manual en equipo sin .NET |
