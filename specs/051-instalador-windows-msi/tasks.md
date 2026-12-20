# Tareas 051 — Instalador MSI para Windows y aviso de .NET ausente

- **Especificación:** `specs/051-instalador-windows-msi/spec.md`
- **Plan:** `specs/051-instalador-windows-msi/plan.md`

- [x] **T001** Añadir `installers/windows/VisualCodeSharp.wxs` (WiX perUser, x64, UpgradeCode, accesos directos, icono).
- [x] **T002** Añadir `installers/windows/icon.ico` a partir de `crates/app/assets/icon.ico`.
- [x] **T003** Crear `scripts/package-windows.ps1`: validar herramientas, compilar Release, publicar sidecar, preparar payload, ejecutar WiX y guardar el MSI directamente en `installers/windows/`.
- [x] **T004** Añadir `detect_dotnet()` y `DotnetStatus` en `crates/csharp/src/lib.rs` con pruebas unitarias.
- [x] **T005** Comprobar .NET en segundo plano al arrancar y exponer el estado en `App`.
- [x] **T006** Mostrar la alerta en la ventana de inicio con «Descargar .NET» y «Volver a comprobar».
- [x] **T007** Abrir la URL oficial de descarga con `platform::open_url_command` y desactivar solo lo dependiente del sidecar.
- [x] **T008** Actualizar `README.md` y `specs/README.md`.
- [x] **T009** Verificación (`cargo check`, `cargo test`, MSI final instalado/desinstalado y `F12` desde la instalación).
- [x] **T010** Reintentar el arranque del sidecar y `workspace/open` cuando la comprobación de .NET termine después de abrir el proyecto (`sidecar_start_pending`).
- [x] **T011** Añadir el `bin\x64` del Windows SDK al `PATH` de `scripts/package-windows.ps1` para que `rc.exe` incruste el icono en el `.exe`.
- [x] **T012** Mover el empaquetado Linux a `scripts/package-linux.sh` y guardar el `.tar.gz` en `installers/linux/`.
- [x] **T013** Guardar el MSI en `installers/windows/` y retirar `dist/` como salida de instaladores.
- [x] **T014** Mostrar el nombre «Visual Code Sharp» en el MSI, carpeta de instalación, accesos directos, ventana y ventana de inicio; crear automáticamente los accesos directos del menú Inicio y del escritorio.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 19 + 5 + 16 pruebas, 0 fallos (2026-12-19) |
| `scripts/package-windows.ps1` con WiX 5.0.2 | Correcto; genera directamente `installers/windows/VisualCodeSharp-0.1.0-x64.msi` (13.008.896 bytes; SHA-256 `DC02250CA84CA115AA719E05CD7109B57B55569485E6668F8E7BBB4902214029`, regenerado con los cambios de marca de la spec 056 e iconos de la spec 055) con icono incrustado, sidecar publicado y nombre visible «Visual Code Sharp»; `installers/windows/` no contiene `.ps1` (2026-12-19) |
| Instalación y desinstalación del MSI final | Correcto: el MSI se instala por usuario, crea la carpeta «Visual Code Sharp», accesos directos automáticos en menú Inicio y escritorio, entrada ARP «Visual Code Sharp» con fabricante «Visual Code Sharp», inicia el sidecar y `F12` abre `Helper.cs`; desinstalar elimina archivos, accesos y registro. La prueba de nombre y accesos directos se repitió con una copia aislada del MSI para no interferir con la instancia de la app abierta por el usuario; título de ventana verificado: «Visual Studio 2026 - Visual Code Sharp» (2026-12-19) |
| `scripts/package-linux.sh` e `installers/linux/install.sh` | Sintaxis verificada con `bash -n` (código 0); `install.sh` verificado con layout de paquete y de repositorio en Git Bash; generación del `.tar.gz` en `installers/linux/` pendiente de ejecución en Linux (2026-12-19) |
| AC-006: proyecto abierto antes de terminar la comprobación de .NET | Correcto en la app instalada: .NET detectado a 0,21 s, sidecar iniciado a 0,23 s, inicializado a 0,67 s y workspace cargado a 4,89 s (2026-12-19) |
| Alerta de .NET en primera pantalla sin .NET | Pendiente de prueba manual en equipo sin .NET |
