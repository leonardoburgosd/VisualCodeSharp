# VisualCodeSharp

IDE ligero para C# y .NET escrito en **Rust + egui**, con **Roslyn** como motor de lenguaje en un proceso auxiliar .NET. Ofrece una experiencia inspirada en **Visual Studio 2026** (ventana de inicio con recientes, menús y barra de herramientas en español, Explorador de soluciones, panel de errores/salida y barra de estado) en un ejecutable mucho más ligero.

Estado actual: **Fase 2 (experiencia Visual Studio 2026)**.

## Lo que ya funciona

### Ventana de inicio
- La ventana se abre un 30 % más pequeña por defecto (1050×658 px) y recupera el tamaño del IDE (1500×940 px) al abrir un proyecto o continuar sin código.
- **Actualizaciones desde GitHub**: al abrir la ventana de inicio (y con **Ayuda → Buscar actualizaciones**) la app detecta cambios en la rama `main` de `leonardoburgosd/VisualCodeSharp` y avisa en la pantalla de inicio. Tras confirmar, cierra los proyectos abiertos y pasa a una pantalla de actualización con dos barras de progreso (descarga e instalación) mientras descarga el código, lo compila en Release e instala los binarios nuevos conservando los recientes. El commit instalado se guarda en `%APPDATA%\VisualCodeSharp\update.json` y los binarios anteriores se respaldan en `%LOCALAPPDATA%\VisualCodeSharp\backup`.
- Página **Introducción** de «Visual Studio Sharp» con el logotipo «VCS» (`icon.png`, `crates/app/assets/launch_logo.png`) en la cabecera, la versión de la compilación junto a «Vista previa» y soluciones recientes agrupadas por fecha (persistentes en `%APPDATA%\VisualCodeSharp\recent.json`).
- Barra de título propia (sin barra nativa de Windows) con Minimizar, Maximizar/Restaurar y Cerrar a la derecha, arrastre desde la barra y doble clic para maximizar/restaurar.
- Búsqueda de recientes con **Alt+U**, navegación con flechas y `Enter`; `Ctrl+N` abre el diálogo de nuevo proyecto.
- Acciones laterales: **Crear proyecto**, **Abrir proyecto o solución**, **Abrir carpeta local**, **Abrir área de trabajo** y **Clonar repositorio**.
- Banner de actualizaciones y botón **Continuar sin código** (abre el IDE vacío).

### Ventana principal
- Paleta de colores basada en el logotipo de la app, con el morado oscuro `#443479` como color principal (fondos, selección, paneles, editor y resaltado de sintaxis).
- Icono propio de la aplicación (`crates/app/assets/icon.png`) en la ventana y la barra de tareas.
- Barra de título personalizada sin barra nativa: controles **Minimizar**, **Maximizar/Restaurar** y **Cerrar** integrados al extremo derecho de la fila de menús (26 px, iconos Segoe Fluent, ayuda emergente en español y hover rojo en Cerrar), arrastre de la ventana desde el hueco libre, doble clic para maximizar/restaurar y redimensionado desde los bordes y esquinas con mínimo 1024×640.
- Barra de menús completa en español: Archivo, Editar, Ver, Git, Proyecto, Compilar, Depurar, Prueba, Analizar, Herramientas, Extensiones, Ventana y Ayuda.
- Barra de herramientas estilo Visual Studio (navegación, guardar, deshacer/rehacer, buscar, compilar, ejecutar/detener, configuración Debug/Release, búsqueda rápida `Ctrl+Q`).
- Pestañas de documentos, ruta de navegación (breadcrumb) y editor con resaltado tree-sitter.
- **Explorador de soluciones** construido directamente desde `.sln`, `.slnx` y `.csproj` (soluciones, proyectos, dependencias, propiedades y archivos), con búsqueda y banner de vulnerabilidades NuGet.
- Panel inferior con pestañas **Lista de errores** y **Salida** (streaming de compilación, ejecución, NuGet, Git, emuladores y Roslyn).
- Barra de estado oscura con información del proyecto/archivo y acciones de Git: **Agregar al control de código fuente**, **Seleccionar repositorio**, rama y estado sucio.
- Atajos de flechas en todos los menús, listas, diálogos y el autocompletado.

### Edición y lenguaje
- Editor propio: escritura, selección con ratón/teclado, copiar/cortar/pegar, deshacer/rehacer, navegación, guardado y guardar todo.
- Resaltado de sintaxis C# con tree-sitter (inmediato, local).
- **Diagnósticos** de Roslyn (errores/avisos) con subrayado en el editor y listado clicable en la Lista de errores; también se analizan los diagnósticos de compilación (`MSBuild`).
- **Autocompletado IntelliSense** con Roslyn: se abre al escribir `.` o identificadores, o con `Ctrl+Space`; navegación con flechas, `Enter`/`Tab` para aceptar, `Esc` para cerrar.
- **Buscar y reemplazar** (`Ctrl+F` / `Ctrl+H`) con opción de mayúsculas/minúsculas, **Reemplazar**, **Reemplazar todo** en un solo paso de deshacer y buscar siguiente (`F3`).
- **Ir a definición** (`F12`) con Roslyn: salta al archivo y símbolo de la definición (también entre archivos de la solución) y avisa si el símbolo está en metadatos.
- **Dar formato al documento** (`Ctrl+K, Ctrl+D`) con Roslyn, conservando el cursor y en un solo paso de deshacer.
- Ir a línea (`Ctrl+G`), comentar/descomentar (`Ctrl+/`), duplicar línea (`Ctrl+D`), eliminar línea (`Ctrl+Shift+K`), seleccionar línea (`Ctrl+L`), mover líneas (`Alt+↑`/`Alt+↓`).
- Pestañas: siguiente/anterior (`Ctrl+Tab` / `Ctrl+Shift+Tab` o `Ctrl+PageDown`/`Ctrl+PageUp`).

### Compilar, ejecutar y proyectos
- **Compilar** (`Ctrl+Shift+B`), **Recompilar**, **Limpiar** y **Prueba** desde el menú Compilar/Prueba.
- **Ejecutar** (`F5` o `Ctrl+F5`): guarda, compila y ejecuta el proyecto de inicio encadenando trabajos en segundo plano; **Detener** (`Shift+F5`) mata el árbol de procesos.
- **Crear proyecto** desde la ventana de inicio con plantillas `console`, `classlib`, `webapi`, `blazor`, `webapp`, `maui`, `wpf`, `winforms` y `xunit`, para `net10.0`, `net9.0` o `net8.0` (ejecuta `dotnet new`, crea la solución y agrega el proyecto automáticamente).
- **Clonar repositorio** con `git clone` y apertura automática de la carpeta clonada.
- Ejecución de comandos en segundo plano con salida transmitida en vivo a **Salida**, sin ventanas de consola.

### NuGet, MAUI, Android y Git
- **NuGet**: administrar paquetes, restaurar, buscar actualizaciones y **auditoría de vulnerabilidades** automática al abrir un espacio con paquetes (`dotnet list ... package --vulnerable --include-transitive --format json`). Las vulnerabilidades se muestran en un banner del Explorador de soluciones y en el diálogo de NuGet.
- **MAUI / Android**: instalar la carga de trabajo MAUI, listar/crear/iniciar emuladores Android (AVD) y abrir el diálogo de emulador desde Herramientas.
- **Git**: estado y rama, inicializar repositorio, preparar todo (`git add -A`), confirmar, actualizar (`pull`), insertar (`push`), clonar y diálogo de estado en el menú Git.

## Requisitos

- Rust (probado con 1.99). En este equipo se usa el toolchain GNU porque no hay linker MSVC:
  `rustup override set stable-x86_64-pc-windows-gnu` (ya aplicado en esta carpeta).
- `.NET 10 SDK`. En este equipo está instalado en `%USERPROFILE%\.dotnet` (el IDE lo detecta automáticamente).
- Para compilar las gramáticas C de tree-sitter: un compilador de C. En este equipo se usa `C:\msys64\mingw64\bin\gcc.exe` (los scripts lo añaden al `PATH`).
- Windows 10 u 11: la app usa `Segoe Fluent Icons` (`SegoeIcons.ttf`) si existe; en Windows 10 recurre a `Segoe MDL2 Assets` (`segmdl2.ttf`) y, si faltan ambas, a las fuentes de egui como último recurso para evitar pánicos.

## Compilar y ejecutar

```powershell
# Compila sidecar .NET + app Rust
.\scripts\build.ps1

# Compila (si hace falta) y arranca la app
.\scripts\run.ps1
```

Variables de entorno opcionales:

- `VCS_DOTNET`: ruta al ejecutable `dotnet`.
- `VCS_SIDECAR`: ruta a `RoslynBridge.dll`.

### Primeros pasos en la app

1. Al arrancar verás la ventana de inicio. Haz clic en **Abrir carpeta local** y elige `samples\HelloWorld` (o la raíz del repositorio), o usa **Crear proyecto** con la plantilla «Aplicación de consola».
2. Haz clic en `Program.cs` en el Explorador de soluciones.
3. Escribe `Console.Wri` dentro de `Main`: aparecerá el desplegable con `WriteLine`, etc.
4. Prueba a quitar un `;` o escribir un identificador inexistente para ver los diagnósticos en el editor y en la Lista de errores.
5. Pulsa `F5` para compilar y ejecutar; la salida aparece en el panel **Salida**.
6. `Ctrl+S` guarda el archivo. `Ctrl+Shift+E` / `Ctrl+Shift+U` alternan Lista de errores y Salida.

## Atajos de teclado

| Atajo | Acción |
|---|---|
| `Ctrl+O` | Abrir archivo |
| `Ctrl+Shift+O` | Abrir proyecto o solución |
| `Ctrl+Alt+O` | Abrir carpeta local |
| `Ctrl+Shift+N` | Nuevo proyecto |
| `Ctrl+S` / `Ctrl+Shift+S` | Guardar / Guardar todo |
| `Ctrl+Alt+S` | Guardar como |
| `Ctrl+W` / `Ctrl+Shift+W` | Cerrar pestaña / Cerrar solución |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Siguiente / anterior pestaña |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / Rehacer |
| `Ctrl+X` / `Ctrl+C` / `Ctrl+V` / `Ctrl+A` | Cortar / Copiar / Pegar / Seleccionar todo |
| `Ctrl+F` / `Ctrl+H` | Buscar y reemplazar / Reemplazar |
| `F3` | Buscar siguiente |
| `F12` | Ir a definición |
| `Ctrl+K, Ctrl+D` | Dar formato al documento |
| `Ctrl+G` | Ir a línea |
| `Ctrl+/` | Comentar o quitar comentario |
| `Ctrl+D` / `Ctrl+Shift+K` | Duplicar línea / Eliminar línea |
| `Alt+↑` / `Alt+↓` | Mover línea o selección |
| `Ctrl+Space` | Autocompletar (IntelliSense) |
| `↑` / `↓` / `Enter` / `Tab` / `Esc` | Navegar / aceptar / cerrar el autocompletado |
| `Ctrl+Shift+B` | Compilar solución |
| `F5` / `Ctrl+F5` | Compilar y ejecutar |
| `Shift+F5` | Detener ejecución |
| `Ctrl+Alt+L` | Ir al Explorador de soluciones |
| `Ctrl+Shift+E` / `Ctrl+Shift+U` | Mostrar Lista de errores / Salida |
| `Ctrl+Q` | Búsqueda rápida |
| `Alt+U` | Buscar en recientes (ventana de inicio) |
| `Alt+F4` | Salir |

## Estructura

```
crates/
  core/    Documento (ropey), cursor/selección, undo/redo, posiciones UTF-16, operaciones de línea
  csharp/  Cliente JSON-RPC del sidecar, tipos de protocolo, localización de dotnet/sidecar
  app/     UI egui: app.rs, launch.rs, explorer.rs, editor.rs, highlight.rs,
           solution.rs, runner.rs, recents.rs, icons.rs, theme.rs, main.rs
src-dotnet/
  RoslynBridge/  Sidecar .NET: workspace MSBuild, diagnósticos, autocompletado
samples/
  HelloWorld/    Proyecto C# de ejemplo (net10.0)
scripts/         build.ps1, run.ps1
```

El protocolo entre Rust y el sidecar es JSON-RPC 2.0 con un mensaje JSON por línea a través de stdio. Métodos actuales: `initialize`, `workspace/open`, `textDocument/didOpen`, `textDocument/didChange`, `textDocument/didClose`, `textDocument/completion`, `textDocument/definition`, `textDocument/formatting`, `shutdown`; notificaciones del sidecar: `textDocument/publishDiagnostics`, `window/logMessage`.

## Limitaciones conocidas

- Sin depuración con puntos de interrupción (DAP) todavía; `F5` compila y ejecuta el proyecto.
- Sin terminal integrada ni multi-cursor.
- Los diagnósticos de Roslyn provienen de `SemanticModel.GetDiagnostics` (sintaxis + semántica); los analizadores del proyecto se reflejan al compilar.
- Los archivos `.cs` que no pertenecen a ningún proyecto cargado se editan y resaltan, pero no tienen IntelliSense.
- El autocompletado sustituye el prefijo de palabra actual por el texto de inserción de Roslyn.
- Las funciones de Git, emuladores Android y cargas de trabajo MAUI requieren las herramientas correspondientes instaladas (`git`, Android SDK, `dotnet workload`).

## Roadmap

- **Fase 3**: paridad funcional VS (temas configurables, atajos configurables, snippets, pruebas integradas, historial de Git).
- **Fase 4**: depuración DAP (`netcoredbg`).
- **Fase 5**: empaquetado y distribución.
