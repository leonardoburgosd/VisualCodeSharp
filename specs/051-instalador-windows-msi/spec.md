# Especificación 051 — Instalador MSI para Windows y aviso de .NET ausente

- **Estado:** Verificada (MSI 0.1.0 en `installers/windows/` generado con `scripts/package-windows.ps1`, con nombre visible «Visual Code Sharp» y accesos directos automáticos; instalado y desinstalado en Windows con WiX 5.0.2; `scripts/package-linux.sh` actualizado y pendiente de ejecución en Linux; la alerta sin .NET queda pendiente de prueba manual en un equipo sin .NET)
- **Fecha:** 2026-12-19
- **Ámbito:** `scripts/package-windows.ps1`, `scripts/package-linux.sh`,
  `installers/windows/` (WiX, icono y `.msi`), `installers/linux/` (paquete e
  `install.sh`), `crates/app/src/app.rs`, `crates/app/src/launch.rs`,
  `crates/csharp/src/lib.rs`, `crates/app/src/platform.rs`, `README.md`

## Contexto y requisitos

El usuario pidió generar un instalador para Windows en formato `.msi`, guardado
dentro de `installers/windows/` (o `.exe` si se adopta ese formato), no en
`dist/`. Para Linux, el instalador debe guardarse dentro de `installers/linux/`.
El equipo de destino puede no tener Rust (ni se instalará) y puede no tener .NET
instalado. En ese caso, la primera pantalla (ventana de inicio) debe mostrar una
alerta que lo indique y llevar al sitio oficial de descarga de .NET.

### Instalador MSI

- **FR-001:** `scripts/package-windows.ps1` genera directamente
  `installers/windows/VisualCodeSharp-<versión>-x64.msi` en un equipo de
  compilación con Rust, el SDK de .NET y WiX Toolset v5 (herramienta `wix`). El
  script comprueba las herramientas y muestra un error claro en español si
  falta alguna. El instalador es un `.msi` (o `.exe` si se adopta ese formato);
  en `installers/windows/` no se guarda ningún script `.ps1`.
- **FR-002:** El MSI instala la aplicación completa sin requerir Rust en el
  equipo de destino: ejecutable `visualcodesharp.exe` en Release, el sidecar
  Roslyn publicado (`RoslynBridge.dll` y sus dependencias) en `sidecar\`, el
  icono y la licencia/readme. La app no depende de archivos del repositorio ni
  de las fuentes del proyecto.
- **FR-003:** La instalación es por usuario (`Scope="perUser"`) en
  `%LOCALAPPDATA%\Programs\Visual Code Sharp`, sin pedir permisos de
  administrador, con entrada en «Aplicaciones instaladas» (nombre,
  versión, fabricante, icono), y crea automáticamente accesos directos en el
  menú Inicio y en el escritorio.
- **FR-015:** El nombre visible del producto es «Visual Code Sharp» (con
  espacios): aparece así en «Aplicaciones instaladas», en la carpeta del menú
  Inicio, en los accesos directos del menú Inicio y del escritorio, en el
  título de la ventana y en la cabecera de la ventana de inicio. Los
  identificadores técnicos (`visualcodesharp.exe`, `VisualCodeSharp` como app
  id y carpetas de configuración) se mantienen para no romper actualizaciones
  ni datos existentes.
- **FR-004:** El MSI tiene un `UpgradeCode` estable, versión tomada de
  `Cargo.toml` y arquitectura `x64`; una instalación nueva sustituye a la
  anterior sin dejar dos copias.
- **FR-005:** El MSI incluye desinstalador estándar de Windows Installer y
  elimina accesos directos y archivos instalados; no borra proyectos ni datos
  del usuario.
- **FR-006:** El sidecar se publica como dependiente de .NET 10 (no
  self-contained), para no incrustar el runtime en el MSI; el sitio oficial de
  descarga de .NET se ofrece en la app cuando falta.
- **FR-014:** Los instaladores se guardan en la carpeta de su plataforma:
  `installers/windows/` para Windows (`.msi` o `.exe`) e `installers/linux/`
  para Linux (paquete `.tar.gz` e `install.sh`). Los scripts de empaquetado
  viven en `scripts/`; `installers/windows/` no contiene scripts `.ps1` y
  `dist/` deja de usarse como salida de instaladores.

### Aviso de .NET en la primera pantalla

- **FR-007:** Al arrancar, la app comprueba si hay un `.NET` utilizable (host
  `dotnet` localizable y runtime/.NET 10 disponible mediante
  `dotnet --list-runtimes`, o el que use el sidecar). La comprobación no bloquea
  el hilo de UI ni muestra consola.
- **FR-008:** Si no hay .NET utilizable, la primera pantalla (ventana de inicio)
  muestra una alerta visual en español: indica que .NET no está instalado (o no
  es compatible), explica que se necesita para IntelliSense/compilación y ofrece
  un botón «Descargar .NET» que abre el sitio oficial
  `https://dotnet.microsoft.com/es-es/download/dotnet/10.0` en el navegador
  predeterminado con `platform::open_url_command`.
- **FR-009:** La alerta también ofrece «Volver a comprobar»; si el usuario
  instala .NET y pulsa, la alerta desaparece sin reiniciar la app.
- **FR-010:** La app sigue permitiendo abrir archivos y usar el editor sin
  .NET; solo se desactiva lo que depende del sidecar (IntelliSense,
  diagnósticos, compilación) y se indica en la barra de estado.
- **FR-011:** Si .NET está instalado, la primera pantalla no muestra ninguna
  alerta.
- **FR-013:** Si un proyecto se abre desde la línea de comandos antes de que
  termine la comprobación de .NET, al completarse esta se inicia el sidecar y se
  carga el espacio de trabajo, sin dejar la app sin Roslyn hasta una acción
  posterior.

### Documentación

- **FR-012:** `README.md` documenta cómo generar el MSI, sus requisitos de
  compilación (Rust, SDK .NET, WiX v5), que el instalador se guarda en
  `installers/windows/` (y el paquete Linux en `installers/linux/`) y que el
  equipo destino no necesita Rust; también menciona el aviso y enlace de
  descarga de .NET.

## Criterios de aceptación

- **AC-001:** `scripts/package-windows.ps1` termina con código 0 en un equipo
  con las herramientas y produce el instalador de Windows
  (`VisualCodeSharp-<versión>-x64.msi`) en `installers/windows/`; esa carpeta
  no contiene ningún `.ps1`.
- **AC-002:** El MSI se instala en un Windows sin Rust ni .NET, crea accesos
  directos y entrada en «Aplicaciones instaladas», y se desinstala limpiamente.
- **AC-003:** En un Windows sin .NET, la primera pantalla muestra la alerta y el
  botón «Descargar .NET» abre el sitio oficial; con .NET instalado no aparece.
- **AC-004:** `cargo check --workspace --all-targets` y
  `cargo test --workspace` terminan sin errores.
- **AC-005:** `specs/README.md` y `README.md` están actualizados.
- **AC-006:** Abrir un proyecto con el ejecutable instalado antes de terminar la
  comprobación de .NET acaba iniciando el sidecar y cargando la solución.
- **AC-007:** `scripts/package-linux.sh` genera en Linux
  `installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz`; los
  instaladores no se guardan en `dist/`.
- **AC-008:** Tras instalar el MSI, «Aplicaciones instaladas» muestra
  «Visual Code Sharp», se crean automáticamente el acceso directo del menú
  Inicio y el del escritorio con ese nombre, la app se instala en
  `%LOCALAPPDATA%\Programs\Visual Code Sharp` y su ventana muestra «Visual Code
  Sharp».
