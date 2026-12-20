# Especificación 029 — Compatibilidad e instalación en Linux

- **Estado:** Implementada (verificación Linux pendiente de entorno Linux)
- **Fecha:** 2026-12-19
- **Ámbito:** workspace completo (`crates/*`, `src-dotnet/RoslynBridge`, `scripts/`, empaquetado)

## Contexto

VisualCodeSharp hoy funciona solo en Windows: usa rutas `%APPDATA%` y
`%LOCALAPPDATA%`, fuentes Segoe del sistema, `powershell` para actualizar o
instalar cargas de trabajo, `explorer.exe` y `cmd.exe` para abrir carpetas y
lanzar procesos, `creation_flags` de Windows y `scripts/build.ps1`. La
actualización reemplaza `visualcodesharp.exe` y genera un ZIP de respaldo.

El objetivo es que el proyecto compile, se ejecute y se pueda instalar en
Linux (x86_64, escritorio X11 o Wayland) con la misma experiencia de uso, sin
romper Windows. El alcance es escritorio Linux; macOS queda fuera.

## Requisitos funcionales

### Plataforma y rutas

- **FR-001:** Crear una capa de plataforma (por ejemplo `platform.rs`) que
  centralice rutas de configuración, datos, binarios, separador de rutas,
  nombre del ejecutable y detección del sistema operativo, con
  `#[cfg(target_os = "windows")]` y `#[cfg(not(target_os = "windows"))]`.
- **FR-002:** En Linux, la configuración (`recent.json`, `update.json`) se
  guarda en `$XDG_CONFIG_HOME/VisualCodeSharp/` o, si no está definida,
  `~/.config/VisualCodeSharp/`. Los datos (actualizaciones, copias de
  seguridad) van a `$XDG_DATA_HOME/VisualCodeSharp/` o
  `~/.local/share/VisualCodeSharp/`. Si falta `HOME`, se usa el directorio
  temporal como último recurso, sin pánicos.
- **FR-003:** En Windows se conservan exactamente las rutas actuales
  (`%APPDATA%\VisualCodeSharp` y `%LOCALAPPDATA%\VisualCodeSharp`) y el archivo
  `visualcodesharp.exe`.

### Arranque, fuentes e iconos

- **FR-004:** La app arranca en Linux sin pánicos aunque no existan las fuentes
  Segoe. Las familias `segoe-ui`, `segoe-ui-semibold` y `segoe-fluent-icons`
  se registran siempre con fuentes disponibles: primero las del sistema
  (por ejemplo DejaVu Sans, Noto Sans, Ubuntu, Liberation Sans y la
  monoespaciada del sistema para el editor) y, si faltan, las fuentes
  incrustadas de egui/Font Awesome.
- **FR-005:** Los iconos que hoy usan glifos de Segoe Fluent Icons se dibujan
  en Linux con la fuente Font Awesome Free Solid ya incrustada
  (`fa-solid-900.ttf`) o con vectores propios; ningún icono queda como
  cuadrado vacío. La fuente `fa-solid-900.ttf` y su licencia ya están en el
  repositorio y se mantienen.
- **FR-006:** El editor usa una fuente monoespaciada disponible en Linux
  (por ejemplo la monoespaciada del sistema o una incrustada) sin cambiar la
  métrica del resaltado, el cursor ni las guías de sangría.
- **FR-007:** La barra de título personalizada, el arrastre, el doble clic para
  maximizar, el redimensionado y los botones Minimizar/Maximizar/Cerrar
  funcionan en X11 y Wayland mediante los comandos de viewport de egui.

### Procesos externos y herramientas

- **FR-008:** `runner.rs` y `vcs-csharp` solo aplican
  `CREATE_NO_WINDOW`/`creation_flags` en Windows (`#[cfg(windows)]`); en Linux
  los procesos se lanzan sin consola visible y con la misma transmisión de
  salida y cancelación.
- **FR-009:** La detección de `dotnet` busca `dotnet` en `PATH`,
  `$VCS_DOTNET`, `~/.dotnet/dotnet` y rutas de instalación de Linux, y usa
  `RoslynBridge.dll` con el separador de rutas de la plataforma. El sidecar
  Roslyn (.NET 10) compila y responde igual que en Windows.
- **FR-010:** Las funciones que abren el explorador de archivos usan
  `explorer.exe` en Windows y `xdg-open` en Linux. Las que lanzan scripts o
  cargas de trabajo usan PowerShell en Windows y el script o herramienta
  nativa de Linux en Linux (por ejemplo `dotnet workload restore` sin
  PowerShell).
- **FR-011:** Los comandos de git, curl, tar, dotnet y la compilación de
  Roslyn se ejecutan con los mismos argumentos multiplataforma o con su
  equivalente Linux documentado; nunca se invoca `powershell` en Linux.
- **FR-012:** `scripts/build.sh` compila RoslynBridge y la app Rust en Linux
  (Debug y Release) con las mismas opciones que `scripts/build.ps1`, usando
  `dotnet` y `cargo` disponibles en `PATH`. `scripts/build.ps1` y
  `scripts/run.ps1` siguen funcionando en Windows.

### Actualizador en Linux

- **FR-013:** En Linux, la descarga usa `git clone --progress --depth 1
  --branch main` o, como respaldo, `curl` + `tar` sobre el ZIP de GitHub, sin
  depender de PowerShell. La compilación se hace con
  `bash scripts/build.sh --release` (o equivalente) y el progreso de descarga
  e instalación se muestra en la misma pantalla de actualización.
- **FR-014:** En Linux la instalación actualiza el ejecutable en ejecución sin
  el renombrado `.old` de Windows (se puede sobrescribir el archivo en uso o
  instalar en un archivo nuevo y cambiar el enlace), conserva una copia de
  seguridad de los binarios anteriores en el directorio de datos y relanza la
  nueva versión al confirmar «Reiniciar ahora».
- **FR-015:** Si falta alguna herramienta (`git`, `curl`, `tar`, `dotnet`,
  `cargo`), el actualizador muestra un mensaje claro en español con la
  herramienta que falta y no deja la app en un estado inconsistente.

### Instalación y empaquetado

- **FR-016:** `installers/linux/install.sh` instala la app compilada en Linux en
  `~/.local/bin/visualcodesharp` (o en `$PREFIX/bin` si se define `PREFIX`),
  instala el sidecar Roslyn y sus dependencias junto a ella en un directorio
  propio de la aplicación (por ejemplo `~/.local/lib/visualcodesharp/`),
  crea el lanzador `.desktop` en
  `~/.local/share/applications/visualcodesharp.desktop` y copia el icono a
  `~/.local/share/icons/hicolor/256x256/apps/visualcodesharp.png`.
- **FR-017:** El lanzador `.desktop` abre `visualcodesharp` con el icono y el
  nombre «Visual Studio Sharp», puede recibir una carpeta, solución o archivo
  como argumento y funciona al hacer clic desde el menú de aplicaciones.
- **FR-018:** `scripts/package-linux.sh` genera en `installers/linux/` un
  archivo `.tar.gz` instalable (con la app, el sidecar, el icono, el `.desktop`
  y un README de instalación) pensado para distribuir la compilación Release.
- **FR-019:** La app documenta y comprueba las dependencias del sistema
  necesarias para ejecutarse (por ejemplo bibliotecas de ventana/OpenGL y
  `xdg-open`) y para compilar (`gcc`, `pkg-config`, `libgtk-3-dev` o el portal
  XDG que requiera `rfd`, según se elija en el plan).

### Documentación y pruebas

- **FR-020:** Actualizar `README.md`, `AGENTS.md` y `docs/sdd/README.md` con
  requisitos, compilación, instalación, ejecución y pruebas en Linux, sin
  quitar las instrucciones de Windows.
- **FR-021:** Añadir pruebas unitarias para la lógica portable (resolución de
  rutas XDG con variables simuladas, detección de `dotnet`, parseo de
  progreso de actualización y comandos) y una prueba de humo documentada en
  Linux (arranque de la ventana de inicio, apertura de una solución de
  ejemplo, compilación con Roslyn y actualización simulada).

## Requisitos no funcionales

- **NFR-001:** No se añaden dependencias Rust nuevas sin justificarlo en el
  plan; se prefiere `std` y lo ya presente (`eframe`, `rfd`, `serde_json`).
- **NFR-002:** Windows sigue compilando y pasando las pruebas sin cambios de
  comportamiento.
- **NFR-003:** Todos los textos nuevos de UI y documentación están en español y
  los archivos en UTF-8 sin BOM.

## Criterios de aceptación

- **AC-001:** En Windows, `cargo check --workspace --all-targets`,
  `cargo test --workspace` y `scripts/build.ps1` terminan sin errores.
- **AC-002:** En Linux (x86_64), `cargo check --workspace --all-targets`,
  `cargo test --workspace`, `dotnet build src-dotnet/RoslynBridge` y
  `scripts/build.sh --release` terminan sin errores.
- **AC-003:** `installers/linux/install.sh` deja la app instalada en `~/.local/bin`, el
  lanzador en el menú de aplicaciones y la app arranca desde el lanzador
  mostrando la ventana de inicio con fuentes e iconos correctos.
- **AC-004:** En Linux se abre una solución de ejemplo, se ven los proyectos,
  se resaltan los archivos C#, el sidecar responde (errores/autocompletado) y
  la barra de título personalizada y el editor funcionan con teclado y ratón.
- **AC-005:** En Linux el actualizador detecta una versión nueva, muestra la
  pantalla con las dos barras, compila con `scripts/build.sh`, instala y
  relanza la versión nueva conservando recientes; si falta una herramienta,
  muestra un error claro.
- **AC-006:** `scripts/package-linux.sh` genera un `.tar.gz` en
  `installers/linux/` que se puede descomprimir e instalar en otra máquina
  Linux con el script incluido.
- **AC-007:** `README.md`, `AGENTS.md`, `docs/sdd/README.md` y
  `specs/README.md` reflejan el soporte Linux.

## Fuera de alcance

- macOS.
- Paquetes nativos `.deb`/`.rpm`/Flatpak/AppImage (se deja como mejora futura;
  el `.tar.gz` e `installers/linux/install.sh` son suficientes para esta iteración).
- Publicación automática en tiendas o repositorios de distribuciones.
