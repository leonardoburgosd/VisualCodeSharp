# Plan 029 — Compatibilidad e instalación en Linux

## Resumen

Hacer portable la app con cambios acotados por plataforma: una capa
`platform.rs` en `crates/app`, fuentes e iconos con respaldo incrustado,
comandos de proceso sin APIs exclusivas de Windows, actualizador con rama
Linux, scripts `build.sh`/`package-linux.sh`, `installers/linux/install.sh` y
documentación.
No se añaden crates nuevos: se usa `std`, lo ya presente y `rfd` (que ya se
usa para diálogos de archivo y es multiplataforma).

## Decisiones técnicas

| Tema | Decisión | Motivo |
|---|---|---|
| Rutas de usuario | `platform::config_dir()` y `platform::data_dir()` con XDG en Linux y `APPDATA`/`LOCALAPPDATA` en Windows | Evita permisos de administrador y mantiene compatibilidad |
| Nombre de ejecutable | `platform::exe_name()` devuelve `visualcodesharp.exe` o `visualcodesharp` | El actualizador y el relanzado lo usan |
| Fuentes UI/editor | En Linux buscar fuentes del sistema por rutas conocidas (`/usr/share/fonts`, `~/.local/share/fonts`, `~/.fonts`) con nombres habituales (DejaVu, Noto, Liberation, Ubuntu, Cantarell, monospace); si no hay, usar las fuentes de egui | Evita pánicos y mantiene aspecto cercano |
| Iconos | Mapear los glifos de Segoe Fluent a `FaIcon`/vectores en Linux mediante una tabla de respaldo; en Windows se conserva Segoe Fluent Icons | Reutiliza la fuente Font Awesome ya incrustada y no requiere fuentes propietarias |
| `CREATE_NO_WINDOW` | Envolver con `#[cfg(windows)]` en `runner.rs` y `vcs-csharp`; en Linux no hace falta | Es una API de Windows |
| `explorer.exe` / `cmd.exe` / `powershell` | Ramas `#[cfg(windows)]` y `#[cfg(not(windows))]`: `xdg-open`, `sh -c` solo cuando haga falta, `dotnet workload restore` sin PowerShell | Comandos nativos de Linux |
| Detección de `dotnet` | Buscar `dotnet` en `PATH`, `$VCS_DOTNET`, `~/.dotnet/dotnet`, `/usr/bin/dotnet`, `/usr/share/dotnet/dotnet`, `/usr/local/share/dotnet/dotnet` | Cubre instalaciones manuales y de paquetes |
| Build Linux | `scripts/build.sh` con `set -euo pipefail`: `dotnet build RoslynBridge.csproj -c ...` y `cargo build [--release] -p visualcodesharp` | Equivalente a `build.ps1` |
| Actualizador | Usar `platform` para directorios, nombre de ejecutable, script de compilación y relanzado; en Linux sobrescribir el ejecutable tras copia de seguridad y `exec`/spawn del nuevo binario | En Linux se puede reemplazar un ejecutable en uso |
| Instalación | `installers/linux/install.sh` con prefijo `PREFIX` (por defecto `$HOME/.local`); layout `bin/visualcodesharp`, `lib/visualcodesharp/` (RoslynBridge y runtime config), `share/applications/visualcodesharp.desktop`, `share/icons/hicolor/256x256/apps/visualcodesharp.png` | Instalación por usuario sin sudo, con opción de prefijo del sistema |
| Empaquetado | `scripts/package-linux.sh` crea `installers/linux/visualcodesharp-<version>-linux-x86_64.tar.gz` con `install.sh` y los artefactos | Distribución simple sin nuevas herramientas |
| Dependencias de compilación Linux | Documentar `build-essential`, `pkg-config`, `libgtk-3-dev` o `libxkbcommon`/`libwayland` según lo que pida `eframe`/`rfd`; verificar con `cargo check` en Ubuntu limpio | `rfd` y `eframe` enlazan bibliotecas del sistema |

## Archivos afectados

- `crates/app/src/platform.rs` (nuevo): rutas, SO, nombre de ejecutable, detección de `dotnet`, apertura del explorador, ayuda de procesos.
- `crates/app/src/main.rs`: módulo `platform`, icono y título sin cambios; usar rutas portables si aplica.
- `crates/app/src/theme.rs`: carga de fuentes Linux y respaldo de familias.
- `crates/app/src/icons.rs`: respaldo de glifos con Font Awesome/vectores.
- `crates/app/src/updater.rs`: rutas de `platform`, rama Linux de compilación/instalación/relanzado y detección de herramientas.
- `crates/app/src/app.rs`: comandos de actualización (scripts de plataforma), Android/Maui, abrir carpeta con `platform`.
- `crates/app/src/runner.rs` y `crates/csharp/src/lib.rs`: `#[cfg(windows)]` en flags de creación y detección de `dotnet` portable.
- `scripts/build.sh`, `scripts/package-linux.sh` e `installers/linux/install.sh`.
- `specs/029-compatibilidad-linux/tasks.md` y documentación (`README.md`, `AGENTS.md`, `docs/sdd/README.md`, `specs/README.md`).

## Riesgos y mitigaciones

- **Wayland/X11:** los comandos de egui para arrastrar/redimensionar pueden variar según el compositor. Mitigación: probar en ambos entornos y documentar limitaciones si aparecen.
- **Fuentes del sistema:** nombres/rutas distintas por distribución. Mitigación: lista de candidatos + fuentes incrustadas de egui como último recurso.
- **Actualización en caliente:** sobrescribir el binario en uso puede fallar si está montado o sin permisos. Mitigación: copiar el nuevo binario a un archivo temporal, renombrarlo sobre el destino y mostrar error claro si falla; alternativa por enlace simbólico si la instalación lo usa.
- **Dependencias nativas:** `eframe`/`rfd` pueden requerir paquetes de desarrollo. Mitigación: documentarlas por distribución (Debian/Ubuntu, Fedora, Arch) y validar en un contenedor limpio.
- **No romper Windows:** todo cambio de plataforma queda detrás de `#[cfg]`; verificar con `cargo check` y `cargo test` en Windows tras cada bloque.

## Estrategia de verificación

1. En Windows: `cargo check --workspace --all-targets`, `cargo test --workspace` y `scripts/build.ps1 -Configuration Debug`.
2. En Linux: instalar dependencias del sistema, ejecutar `cargo check`, `cargo test`, `scripts/build.sh --release`, `installers/linux/install.sh` y `scripts/package-linux.sh`.
3. Prueba manual en Linux: ventana de inicio (fuentes/iconos), abrir solución de ejemplo, editar y compilar con Roslyn, abrir carpeta con `xdg-open`, actualización simulada y relanzado.
4. Pruebas unitarias nuevas para `platform` y para la lógica del actualizador con variables de entorno simuladas.
