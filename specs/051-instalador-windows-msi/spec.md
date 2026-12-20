# Especificación 051 — Instalador MSI para Windows y aviso de .NET ausente

- **Estado:** Verificada (código y comprobaciones automáticas; MSI y prueba sin .NET pendientes de verificación manual)
- **Fecha:** 2026-12-19
- **Ámbito:** `installers/windows/installer.ps1`, `installers/windows/` (WiX),
  `crates/app/src/app.rs`, `crates/app/src/launch.rs`,
  `crates/csharp/src/lib.rs`, `crates/app/src/platform.rs`, `README.md`

## Contexto y requisitos

El usuario pidió generar un instalador para Windows en formato `.msi`. El
equipo de destino puede no tener Rust (ni se instalará) y puede no tener .NET
instalado. En ese caso, la primera pantalla (ventana de inicio) debe mostrar una
alerta que lo indique y llevar al sitio oficial de descarga de .NET.

### Instalador MSI

- **FR-001:** Un script `installers/windows/installer.ps1` genera
  `dist/VisualCodeSharp-<versión>-x64.msi` en un equipo de compilación con
  Rust, el SDK de .NET y WiX Toolset v5 (herramienta `wix`). El script
  comprueba las herramientas y muestra un error claro en español si falta
  alguna.
- **FR-002:** El MSI instala la aplicación completa sin requerir Rust en el
  equipo de destino: ejecutable `visualcodesharp.exe` en Release, el sidecar
  Roslyn publicado (`RoslynBridge.dll` y sus dependencias) en `sidecar\`, el
  icono y la licencia/readme. La app no depende de archivos del repositorio ni
  de las fuentes del proyecto.
- **FR-003:** La instalación es por usuario (`Scope="perUser"`) en
  `%LOCALAPPDATA%\Programs\VisualCodeSharp`, sin pedir permisos de
  administrador, con entrada en «Aplicaciones instaladas» (nombre,
  versión, fabricante, icono), acceso directo en el menú Inicio y acceso
  directo opcional en el escritorio.
- **FR-004:** El MSI tiene un `UpgradeCode` estable, versión tomada de
  `Cargo.toml` y arquitectura `x64`; una instalación nueva sustituye a la
  anterior sin dejar dos copias.
- **FR-005:** El MSI incluye desinstalador estándar de Windows Installer y
  elimina accesos directos y archivos instalados; no borra proyectos ni datos
  del usuario.
- **FR-006:** El sidecar se publica como dependiente de .NET 10 (no
  self-contained), para no incrustar el runtime en el MSI; el sitio oficial de
  descarga de .NET se ofrece en la app cuando falta.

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

### Documentación

- **FR-012:** `README.md` documenta cómo generar el MSI, sus requisitos de
  compilación (Rust, SDK .NET, WiX v5) y que el equipo destino no necesita
  Rust; también menciona el aviso y enlace de descarga de .NET.

## Criterios de aceptación

- **AC-001:** `installers/windows/installer.ps1` termina con código 0 en un equipo con las
  herramientas y produce el `.msi` en `dist/`.
- **AC-002:** El MSI se instala en un Windows sin Rust ni .NET, crea accesos
  directos y entrada en «Aplicaciones instaladas», y se desinstala limpiamente.
- **AC-003:** En un Windows sin .NET, la primera pantalla muestra la alerta y el
  botón «Descargar .NET» abre el sitio oficial; con .NET instalado no aparece.
- **AC-004:** `cargo check --workspace --all-targets` y
  `cargo test --workspace` terminan sin errores.
- **AC-005:** `specs/README.md` y `README.md` están actualizados.
