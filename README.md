# VisualCodeSharp

IDE ligero para C# escrito en **Rust + egui**, con **Roslyn** como motor de lenguaje en un proceso auxiliar .NET. El objetivo es ofrecer la experiencia de Visual Studio (IntelliSense, diagnósticos, atajos, gestión de soluciones, NuGet…) en un editor mucho más ligero y multiplataforma.

Estado actual: **Fase 1 (PoC funcional)**.

## Lo que ya funciona

- Ventana nativa con layout tipo IDE: menú, explorador de archivos, pestañas, editor, panel de Problemas/Salida y barra de estado.
- Apertura de una carpeta, solución (`.sln`/`.slnx`) o proyecto (`.csproj`) y carga del workspace con `MSBuildWorkspace`.
- Explorador de archivos con árbol de carpetas (ignora `bin`, `obj`, `.git`, etc.).
- Editor propio: escritura, selección con ratón/teclado, copiar/cortar/pegar, deshacer/rehacer, navegación, guardado.
- Resaltado de sintaxis C# con tree-sitter (inmediato, local).
- **Diagnósticos** de Roslyn (errores/avisos) con subrayado en el editor y listado clicable en el panel de Problemas.
- **Autocompletado IntelliSense** con Roslyn: se abre al escribir `.` o identificadores, o con `Ctrl+Space`; navegación con flechas, `Enter`/`Tab` para aceptar, `Esc` para cerrar.
- Temas y colores inspirados en Visual Studio (oscuro).

## Requisitos

- Rust (probado con 1.99). En este equipo se usa el toolchain GNU porque no hay linker MSVC:
  `rustup override set stable-x86_64-pc-windows-gnu` (ya aplicado en esta carpeta).
- `.NET 10 SDK`. En este equipo está instalado en `%USERPROFILE%\.dotnet` (el IDE lo detecta automáticamente).
- Para compilar las gramáticas C de tree-sitter: un compilador de C. En este equipo se usa `C:\msys64\mingw64\bin\gcc.exe` (los scripts lo añaden al `PATH`).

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

1. `Archivo > Abrir carpeta...` y elige `samples\HelloWorld` (o la raíz del repositorio).
2. Haz clic en `Program.cs` en el explorador.
3. Escribe `Console.Wri` dentro de `Main`: aparecerá el desplegable con `WriteLine`, etc.
4. Prueba a quitar un `;` o escribir un identificador inexistente para ver los diagnósticos y el panel de Problemas.
5. `Ctrl+S` guarda el archivo.

## Atajos de teclado

| Atajo | Acción |
|---|---|
| `Ctrl+O` | Abrir carpeta |
| `Ctrl+Shift+O` | Abrir solución o proyecto |
| `Ctrl+S` / `Ctrl+Shift+S` | Guardar / Guardar todo |
| `Ctrl+W` | Cerrar pestaña |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / Rehacer |
| `Ctrl+Space` | Autocompletar |
| `↑` / `↓` / `Enter` / `Tab` / `Esc` | Navegar / aceptar / cerrar el autocompletado |

## Estructura

```
crates/
  core/    Documento (ropey), cursor/selección, undo/redo, posiciones UTF-16
  csharp/  Cliente JSON-RPC del sidecar, tipos de protocolo, localización de dotnet/sidecar
  app/     UI egui: app.rs, editor.rs, highlight.rs
src-dotnet/
  RoslynBridge/  Sidecar .NET: workspace MSBuild, diagnósticos, autocompletado
samples/
  HelloWorld/    Proyecto C# de ejemplo (net10.0)
scripts/         build.ps1, run.ps1
```

El protocolo entre Rust y el sidecar es JSON-RPC 2.0 con un mensaje JSON por línea a través de stdio. Métodos actuales: `initialize`, `workspace/open`, `textDocument/didOpen`, `textDocument/didChange`, `textDocument/didClose`, `textDocument/completion`, `shutdown`; notificaciones del sidecar: `textDocument/publishDiagnostics`, `window/logMessage`.

## Limitaciones conocidas (Fase 1)

- Sin terminal integrada, NuGet UI, compilar/ejecutar, depuración, ir a definición, hover, renombrar, formato o code actions (fases siguientes).
- Los diagnósticos provienen de `SemanticModel.GetDiagnostics` (sintaxis + semántica); no se ejecutan analizadores del proyecto.
- Los archivos `.cs` que no pertenecen a ningún proyecto cargado se editan y resaltan, pero no tienen IntelliSense.
- El autocompletado sustituye el prefijo de palabra actual por el texto de inserción de Roslyn.
- Un solo cursor; sin búsqueda/reemplazo todavía.

## Roadmap

- **Fase 2**: hover, ir a definición, referencias, renombrar, formato, code actions, buscar/reemplazar, multi-cursor, compilar/ejecutar, terminal, NuGet.
- **Fase 3**: paridad funcional VS (temas, atajos configurables, snippets, pruebas, Git).
- **Fase 4**: depuración DAP (`netcoredbg`).
- **Fase 5**: empaquetado y distribución.
