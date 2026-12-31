# Visual Code Sharp

IDE ligero para C# y .NET escrito en **Rust + egui**, con **Roslyn** como motor de lenguaje en un proceso auxiliar .NET. Ofrece una experiencia inspirada en **Visual Studio 2026** (ventana de inicio con recientes, menús y barra de herramientas en español, Explorador de soluciones, panel de errores/salida y barra de estado) en un ejecutable mucho más ligero.

Estado actual: **Fase 2 (experiencia Visual Studio 2026)**. Versión actual: **0.29.0**.

## Lo que ya funciona

### Ventana de inicio
- La ventana se abre un 30 % más pequeña por defecto (1050×658 px), **centrada en el monitor** la primera vez, con fondo gris `#222222` (el cuadro de búsqueda es `#181818`); recupera el tamaño del IDE (1500×940 px) al abrir un proyecto o continuar sin código.
- **Actualizaciones con paquetes precompilados**: la carpeta `updates/` de la raíz guarda los paquetes ya compilados de Windows (`windows-x86_64`) y Linux (`linux-x86_64`) con un `manifest.json` por plataforma (versión, paquete, tamaño y SHA-256). La app comprueba el manifiesto de su sistema al abrir la ventana de inicio, al recuperar el foco, cada 10 minutos mientras está abierta y con **Ayuda → Buscar actualizaciones**, y solo muestra la **barra inferior de ancho completo** con «Nueva actualización · 15,3 MB» y el botón **Instalar** si la versión del manifiesto es mayor que la instalada (`CARGO_PKG_VERSION`). El diálogo de confirmación y la pantalla de actualización muestran la versión nueva y el tamaño del paquete. La descarga directa con `curl` muestra el progreso real por bytes (`X,X MB de Y,Y MB (NN %)`) y la fase de extracción e instalación usa un avance indeterminado hasta completar; si el manifiesto no incluye tamaño o se usa el clon disperso de Git, la barra es indeterminada sin porcentaje falso. Antes de instalar comprueba el tamaño y el SHA-256, extrae el paquete e instala el ejecutable y el sidecar sin compilar nada en el equipo del usuario. Los binarios anteriores se respaldan en `%LOCALAPPDATA%\VisualCodeSharp\backup` y el estado se guarda en `%APPDATA%\VisualCodeSharp\update.json`. Para publicar una versión nueva se ejecuta `scripts\publish-update.ps1` en Windows o `./scripts/publish-update.sh` en Linux, se suben los manifiestos y paquetes a `main` y se publican los instaladores en GitHub Releases con `scripts\publish-release.ps1` o `./scripts/publish-release.sh` (ver `updates/README.md`).
- Página **Introducción** de «Visual Code Sharp» con el icono nuevo (`icon.png`, `crates/app/assets/launch_logo.png`) en la cabecera, la versión de la compilación junto a «Vista previa» y soluciones recientes agrupadas por fecha (persistentes en `%APPDATA%\VisualCodeSharp\recent.json`).
- Barra de título propia (sin barra nativa de Windows) con Minimizar, Maximizar/Restaurar y Cerrar a la derecha, arrastre desde la barra y doble clic para maximizar/restaurar.
- Búsqueda de recientes con **Alt+U**, navegación con flechas y `Enter`; `Ctrl+N` abre el diálogo de nuevo proyecto. Cada fila de recientes tiene menú contextual con **Abrir**, **Quitar de la lista** y **Abrir carpeta contenedora**.
- Acciones laterales: **Crear proyecto**, **Abrir proyecto o solución**, **Abrir carpeta local**, **Abrir área de trabajo** y **Clonar repositorio**.
- **Crear un proyecto** abre el diálogo en una **ventana independiente** del sistema (con su barra de título, movimiento y cierre propios) y deja la ventana de inicio visible detrás; desde el IDE (**Archivo → Nuevo proyecto**, `Ctrl+Shift+N`) el diálogo sigue abriéndose como modal sobre la vista actual.
- Botón **Continuar sin código** (abre el IDE vacío) y, solo si hay actualización real, barra inferior «Nueva actualización» con **Instalar**.

### Ventana principal
- Paleta de colores derivada del antiguo logotipo, con el morado oscuro `#443479` como color principal (fondos, selección, paneles, editor y resaltado de sintaxis) sobre grises oscuros: `#1C1C1C` el fondo del IDE, `#222222` paneles y modales, `#181818` campos de texto y barra de estado.
- **Tema oscuro/claro** desde **Herramientas → Tema** (con marca de la opción activa) y desde el botón **Tema** de la ventana de inicio. El cambio se aplica al instante en toda la interfaz sin reiniciar (ventana de inicio, diálogos, menús, Explorador, editor y chat). El tema claro usa fondo `#F5F5F7`, paneles y campos blancos, barra de estado `#ECECEF`, texto `#1B1B1F`, texto atenuado `#5A5A63` y selección `#D9D2FF`; se mantienen los colores de sintaxis del editor. La preferencia se guarda en `settings.json` dentro de la carpeta de configuración (`%APPDATA%\\VisualCodeSharp` en Windows, `~/.config/VisualCodeSharp` en Linux); sin archivo o con el archivo corrupto se usa el tema oscuro.
- **Modo naranja al ejecutar o depurar:** mientras el proyecto abierto está en ejecución o en depuración (como en Visual Studio), el área del editor (pestañas, ruta de navegación y editor) se rodea con un marco naranja de 2 px y la barra de estado inferior pasa a fondo naranja con texto claro y «Ejecutando: \<proyecto\>» o «Depurando: \<proyecto\>» (la depuración tiene prioridad). El color vuelve al tema normal al detener la ejecución o la depuración, o al cerrar la solución; funciona con el tema oscuro (`#D97706`) y con el tema claro (`#E8912D`), y los botones **Cancelar proceso** y **Abrir carpeta** y los enlaces de Git siguen siendo legibles y clicables.
- Icono propio de la aplicación (`crates/app/assets/icon.png`): cuadro blanco redondeado con cintas de colores, recortado a ese cuadro y con las esquinas transparentes, en la ventana, la barra de tareas, el Administrador de tareas y el instalador. El estado vacío del editor usa su variante oscura (`crates/app/assets/empty_logo.png`): cuadro negro redondeado con cintas gris claro, atenuada un 70 % (alfa 77) para que el color sea más sutil.
- Barra de título personalizada sin barra nativa: controles **Minimizar**, **Maximizar/Restaurar** y **Cerrar** integrados al extremo derecho de la fila de menús (26 px, iconos Segoe Fluent, ayuda emergente en español y hover rojo en Cerrar), arrastre de la ventana desde el hueco libre, doble clic para maximizar/restaurar y redimensionado desde los bordes y esquinas con mínimo 1024×640.
- Barra de menús completa en español: Archivo, Editar, Ver, Git, Proyecto, Compilar, Depurar, Prueba, Analizar, Herramientas, Extensiones, Ventana y Ayuda. **Ver** alterna el Explorador (`Ctrl+Alt+L`), la Lista de errores, la Salida, **Limpiar salida** y **Ventana de inicio** (para volver a la pantalla de inicio); **Ventana** agrupa **Ventana de inicio**, **Siguiente documento**/**Documento anterior** (`Ctrl+Tab`) y **Cerrar solución**; **Ayuda** incluye **Buscar actualizaciones**, **Atajos de teclado** (vuelca un resumen de los atajos en el panel **Salida** y lo anuncia en la barra de estado) y **Acerca de Visual Code Sharp**; **Extensiones** es todavía un marcador de posición con las entradas deshabilitadas.
- **Ayuda → Acerca de Visual Code Sharp** abre un diálogo con la versión instalada, el repositorio en GitHub (`https://github.com/leonardoburgosd/VisualCodeSharp`), el autor **Leonardo Burgos Diaz** enlazado a `https://www.leonardoburgos.site` y una lista de otros proyectos Open Source con enlaces externos (aliceQL → `https://github.com/leonardoburgosd/aliceql`, Auth0rize, Antara y Akamika).
- Barra de herramientas estilo Visual Studio (navegación, guardar, deshacer/rehacer, buscar, compilar, ejecutar/detener, configuración Debug/Release, búsqueda rápida `Ctrl+Q`).
- Pestañas de documentos **redondeadas estilo VS Code**, ruta de navegación (breadcrumb) y editor con resaltado tree-sitter. El **clic central** cierra una pestaña y su menú contextual ofrece **Fijar pestaña**, **Guardar**, **Guardar como…**, **Cerrar**, **Cerrar las demás** y **Cerrar todas las guardadas**; al pasar el ratón se muestra la ruta del archivo. En el Explorador de soluciones, un clic simple abre el archivo en una pestaña de **vista previa** temporal a la derecha (se reemplaza al hacer clic en otro archivo y se fija sola si tiene cambios sin guardar); el doble clic o el icono de fijar la convierten en pestaña **fijada** a la izquierda.
- **Explorador de soluciones** construido directamente desde `.sln`, `.slnx` y `.csproj` (soluciones, proyectos, dependencias, propiedades y archivos), con búsqueda, iconos propios por tipo (carpeta, `.cs` en verde, `.razor`, `.xaml`, `.json`, `.xml`, `.sln`, imágenes, configuración y elementos de Git) y banner de vulnerabilidades NuGet; no muestra contador de proyectos ni botón de ejecución. Su menú contextual ofrece, en archivos, **Abrir**, **Abrir carpeta contenedora** y **Copiar ruta de acceso**; en carpetas, **Expandir todo**, **Contraer todo** y **Abrir carpeta contenedora** (en paquetes NuGet aparecen además **Ver vulnerabilidades** y **Administrar paquetes NuGet**); en la **solución**, **Compilar solución**, **Recompilar solución**, **Limpiar solución**, **Administrar paquetes NuGet…**, **Restaurar paquetes NuGet**, **Crear repositorio Git…** (solo si aún no es un repositorio), **Renombrar (`F2`)**, **Copiar ruta completa**, **Abrir en el explorador de archivos**, **Abrir en la terminal**, **Expandir todo** / **Contraer todo** y **Propiedades (`Alt+Enter`)**; y en **proyectos**, **Establecer como proyecto de inicio**, **Compilar**, **Recompilar proyecto**, **Limpiar proyecto**, **Administrar paquetes NuGet…**, **Restaurar paquetes NuGet**, **Agregar ▸** (**Archivo existente…** y **Carpeta existente…** con confirmación antes de sobrescribir), **Renombrar (`F2`)** (actualiza la referencia en el `.sln`), **Copiar ruta completa**, **Abrir en el explorador de archivos**, **Abrir en la terminal**, **Expandir todo** / **Contraer todo** y **Propiedades (`Alt+Enter`)**. Todos los menús incluyen **Actualizar**. En la parte inferior del panel hay pestañas **Explorador de soluciones** y **Chat**, con texto recortado con «…» cuando no cabe.
- **Ventana de propiedades del proyecto estilo Visual Studio**: al elegir **Propiedades** (`Alt+Enter`) en un proyecto del Explorador se abre un modal grande con búsqueda arriba, árbol de categorías y páginas a la izquierda (Aplicación → General, Compilación → General, Errores y advertencias, Paquete → General y Análisis de código) y, a la derecha, la página con título, secciones, etiquetas en negrita, descripción gris y controles de texto, lista desplegable o casilla. Muestra los valores reales del `.csproj` (con predeterminados si faltan) y **DefineConstants** por configuración Debug/Release; **Aplicar** guarda sin cerrar, **Aceptar** guarda y cierra, y **Cancelar**, `Esc` o la equis descartan los cambios. Al guardar se conservan comentarios, indentación y orden del `.csproj` (UTF-8 sin BOM, escritura atómica), se refresca el Explorador, se recarga Roslyn y se anuncia «Propiedades guardadas»; si el XML es inválido o falla la escritura se muestra el error en español y no se modifica el archivo. La búsqueda filtra sin distinguir mayúsculas ni acentos y funciona en tema oscuro y claro. Las propiedades de la **solución** mantienen el diálogo de solo lectura anterior.
- **Directivas `using` sin usar atenuadas**: el editor muestra en un color más claro las directivas `using` que Roslyn considera innecesarias, como Visual Studio. El criterio principal es el diagnóstico IDE0005 con la etiqueta `Unnecessary`; si IDE0005 no está activo se usa CS8019 como respaldo. La atenuación cubre la directiva completa (`using`, nombre y `;`), se recalcula al abrir o editar el documento y funciona en tema oscuro y claro.
- **Chat con IA** en la pestaña del panel derecho: asistente configurable con API compatible con OpenAI (`VCS_AI_BASE_URL`, `VCS_AI_MODEL`, `VCS_AI_API_KEY` o la configuración de la app fuera del repositorio). Puede leer/crear archivos y proponer ediciones con vista previa para confirmar, además de compilar y ejecutar pruebas. Las ediciones confirmadas se aplican en un solo paso de deshacer. Recuerda la conversación y su resumen por espacio de trabajo en la carpeta de configuración de la app (se recuperan al volver a abrir el proyecto con el aviso «Conversación recuperada»), muestra el uso con «Contexto: X / Y tokens (Z %)» y «· resumen activo», permite fijar el límite de contexto en Configuración y comprime automáticamente los mensajes antiguos en un resumen (con respaldo local determinista) cuando se supera el 80 % del espacio disponible; **Nueva conversación** borra la memoria del espacio tras confirmar. `Ctrl+Alt+C` enfoca la entrada del chat.
- Panel inferior con pestañas **Lista de errores** y **Salida** (streaming de compilación, ejecución, NuGet, Git, emuladores y Roslyn). El panel se puede plegar a una fila de pestañas sobre la barra de estado; un clic en **Lista de errores** muestra u oculta su panel.
- Barra de estado oscura: a la izquierda el icono de la app y **Listo** cuando terminan las comprobaciones en segundo plano; a la derecha solo las acciones de Git: la rama actual (`main`) si el proyecto es un repositorio, o **Agregar al control de código fuente** y **Seleccionar repositorio**.
- Atajos de flechas en todos los menús, listas, diálogos y el autocompletado.

### Edición y lenguaje
- Editor propio: escritura, selección con ratón/teclado, copiar/cortar/pegar, deshacer/rehacer, navegación, guardado y guardar todo. El **caret** parpadea a ritmo constante (~530 ms visible y ~530 ms oculto), también mientras se hace scroll o se mueve el ratón, va pegado al texto (su columna se calcula con el ancho real del prefijo de la línea), mide la altura de la fila y se mantiene visible mientras se escribe; además hay **guías de sangría** alineadas a las columnas de sangría de cada línea.
- Resaltado de sintaxis C# con tree-sitter (inmediato, local) con colores diferenciados estilo Visual Studio 2026: palabras clave azules, flujo de control lavanda, tipos y atributos verde azulado, métodos y llamadas encadenadas amarillas, variables y parámetros azul claro, propiedades y campos neutros, espacios de nombres de `using`/`namespace` separados, cadenas naranjas, números verdes y comentarios verdes. Las capturas específicas prevalecen siempre sobre el color genérico de variable.
- **Diagnósticos** de Roslyn (errores/avisos) con subrayado en el editor y listado clicable en la Lista de errores; también se analizan los diagnósticos de compilación (`MSBuild`).
- **Autocompletado IntelliSense** con Roslyn: se abre al escribir `.` o identificadores, o con `Ctrl+Space`; navegación con flechas, `Enter`/`Tab` para aceptar, `Esc` para cerrar.
- **Buscador flotante** (`Ctrl+F` / `Ctrl+H`) en la esquina superior derecha del editor, como VS Code (fijo: no se mueve al hacer scroll): campo de búsqueda con recuento «N de M» o «Sin resultados», flechas de anterior y siguiente, fila de reemplazo plegable (**Reemplazar** y **Todo** en un solo paso de deshacer), opciones `Aa` (mayúsculas), `ab` (palabra completa), `.*` (expresión regular) y `AB` (conservar mayúsculas en el reemplazo), y ámbito **Documento actual** o **Toda la solución** / **Toda la carpeta** con resultados agrupados por archivo. Todas las coincidencias se resaltan en el editor; `Enter`, `Shift+Enter`, `F3` y `Shift+F3` navegan con salto circular y `Esc` cierra el buscador.
- **Ir a definición** (`F12` o **Ctrl+clic**) con Roslyn: al mantener Ctrl sobre una clase, función u otro identificador el puntero cambia a una mano, y el clic abre la pestaña del archivo y salta al símbolo de la definición (también entre archivos de la solución). Avisa si el símbolo está en metadatos.
- **Referencias del código (CodeLens)** con Roslyn: encima de cada declaración del documento activo se muestra «N referencias» en azul de enlace, alineado con la sangría de la declaración; al hacer clic (o con **Shift+F12** / **Editar → Buscar todas las referencias**) se abre un panel anclado a la declaración con las referencias agrupadas por archivo, la línea de código y cada aparición resaltada en azul. Las filas del panel permiten ir a la referencia, los grupos se abren desplegados, se pliegan con las flechas y «Contraer todo»/«Expandir todo»; el panel se cierra con `Esc`, con el botón de cerrar o al hacer clic fuera. Los recuentos se actualizan 500 ms después de editar.
- **Dar formato al documento** (`Ctrl+K, Ctrl+D`) con Roslyn, conservando el cursor y en un solo paso de deshacer.
- **Acciones rápidas (bombilla)** (`Ctrl+.` o clic en la bombilla del canalón): correcciones de Roslyn (por ejemplo añadir `;` faltante o quitar `using` sin usar), **Extraer método** (sobre selección de sentencias) y **Variable temporal en línea**, aplicadas en un solo paso de deshacer.
- **Limpieza de código** (**Editar → Limpieza de código** o botón de la bombilla en la barra de herramientas): aplica formato y elimina directivas `using` sin usar (`CS8019`) en un solo paso de deshacer.
- **Cambiar nombre de símbolo** (`F2` o **Editar → Cambiar nombre…**): usa `Renamer.RenameSymbolAsync` en toda la solución; los archivos abiertos se actualizan en un paso de deshacer y los cerrados se escriben en disco con aviso en **Salida** (omite archivos abiertos con cambios sin guardar).
- **Peek Definition** (`Alt+F12` o **Editar → Ver definición (Peek)**): panel modal con la vista previa de la definición, resaltado de sintaxis y scroll propio, y botón para ir al archivo sin perder el cursor principal; se cierra con `Esc`.
- **Jerarquía de llamadas** (`Ctrl+K, Ctrl+T`, **Editar → Jerarquía de llamadas** o clic derecho → **Mostrar jerarquía de llamadas**): pestaña **Jerarquía** en el panel inferior con **Llamadas entrantes** y **Llamadas salientes** agrupadas por archivo en grupos plegables y clicables para saltar al código; se refresca 500 ms después de editar y se cierra con `Esc`.
- **Plegado de código**: bloques `{ ... }` multilínea con botones `−`/`▶` en el canalón, líneas discontinuas entre llaves coincidentes, marcador `…` (clic para desplegar) y **Ver → Plegar todo** / **Desplegar todo**, sin modificar el texto del documento.
- Ir a línea (`Ctrl+G`), comentar/descomentar (`Ctrl+/`), duplicar línea (`Ctrl+D`), eliminar línea (`Ctrl+Shift+K`), seleccionar línea (`Ctrl+L`), mover líneas (`Alt+↑`/`Alt+↓`).
- Pestañas: siguiente/anterior (`Ctrl+Tab` / `Ctrl+Shift+Tab` o `Ctrl+PageDown`/`Ctrl+PageUp`).

### Compilar, ejecutar y proyectos
- **Compilar** (`Ctrl+Shift+B`), **Recompilar**, **Limpiar** y **Prueba** desde el menú Compilar/Prueba.
- **Publicar solución** (**Compilar → Publicar solución**, `Ctrl+Shift+P` o el botón de publicar de la barra de herramientas): ejecuta `dotnet publish -c Release` en segundo plano sobre el proyecto de inicio, con la etiqueta «Publicar», salida en **Salida** y cancelación con **Detener**. Al terminar muestra la carpeta de salida en **Salida** y en la barra de estado (con el botón **Abrir carpeta**), y los errores se listan en la **Lista de errores**. Si no hay proyecto de inicio se avisa en la barra de estado.
- **Ejecutar** (`F5` o `Ctrl+F5`): guarda, compila y ejecuta el proyecto de inicio encadenando trabajos en segundo plano; **Detener** (`Shift+F5`) mata el árbol de procesos. La ejecución se adapta al tipo de proyecto: los proyectos de consola se abren en una consola del sistema (en Linux, en un emulador de terminal); las API y apps web inician el servidor y abren el navegador en la documentación detectada (`launchUrl`, `/swagger`, `/scalar/v1` u `/openapi/v1.json`) o en la URL raíz; WPF, WinForms y MAUI de escritorio abren su propia ventana. La API .NET 10 con `MapOpenApi` abre `/openapi/v1.json`.
- **Depuración con DAP (`netcoredbg`)**: cliente DAP ligero sobre stdio (sin dependencias nuevas). Detecta `netcoredbg` en el `PATH` o en la variable `VCS_NETCOREDBG`; si no está instalado, `F5` muestra un aviso informativo en **Salida** con el enlace de descarga y ejecuta sin depurar. Permite alternar puntos de interrupción con `F9` o haciendo clic en el canalón (círculo rojo y clic derecho para quitarlos; **Ver → Quitar todos los puntos de interrupción**), depurar con `F5` (resaltado de la línea detenida en ámbar), continuar (`F5`), avanzar paso a paso (`F10` paso sobre, `F11` paso dentro, `Shift+F11` paso fuera), detener (`Shift+F5`) o detener todo (`Ctrl+Shift+F5`). Cuando hay una sesión activa se muestra una barra de depuración y `Depurando: <proyecto>` en la barra de estado, junto con las pestañas **Variables** (locales expandibles e inspecciones) y **Pila de llamadas** en el panel inferior. Al detenerse, pasar el puntero sobre un identificador muestra su valor evaluado (`evaluate`) con caché por pausa y el clic derecho ofrece **Agregar inspección**. **Aplicar cambios (Hot Reload)** se habilita si hay cambios sin guardar y se degrada con aviso informativo si la versión de `netcoredbg` no lo soporta.
- **Crear proyecto** desde la ventana de inicio con plantillas `console`, `classlib`, `webapi`, `blazor`, `webapp`, `maui`, `wpf`, `winforms` y `xunit`, para `net10.0`, `net9.0` o `net8.0` (ejecuta `dotnet new`, crea la solución y agrega el proyecto automáticamente).
- **Clonar repositorio** con `git clone` y apertura automática de la carpeta clonada.
- Ejecución de comandos en segundo plano con salida transmitida en vivo a **Salida**, sin ventanas de consola.

### NuGet, MAUI, Android y Git
- **NuGet**: administrar paquetes, restaurar, buscar actualizaciones y **auditoría de vulnerabilidades** automática al abrir un espacio con paquetes (`dotnet list ... package --vulnerable --include-transitive --format json`). Las vulnerabilidades se muestran en un banner del Explorador de soluciones y en el diálogo de NuGet.
- **MAUI / Android**: instalar la carga de trabajo MAUI, **instalar las herramientas de Android (SDK)**, listar/crear/iniciar emuladores Android (AVD) y abrir el diálogo de emulador desde Herramientas.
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
- `VCS_NETCOREDBG`: ruta al adaptador de depuración `netcoredbg` (opcional; si no se define se busca en `PATH`).
- `VCS_AI_API_KEY`, `VCS_AI_BASE_URL`, `VCS_AI_MODEL`, `VCS_AI_CONTEXT_LIMIT`: configuración de la IA del chat (alternativa a la pestaña «Configuración» del chat). `VCS_AI_CONTEXT_LIMIT` fija el límite de contexto en tokens (vacío o `0` usa el límite automático según el modelo; mínimo 1 024). La clave se guarda en la carpeta de configuración de la app, nunca en el proyecto.
- `VCS_UPDATES_BASE_URL`: cambia la base de donde se descargan los manifiestos y paquetes de actualización (para pruebas o espejos); por defecto apunta a la carpeta `updates/` de `main` en GitHub.
- `VCS_BUILD_COMMIT`: inyecta el identificador del commit en el binario durante la compilación (`crates/app/build.rs`); los scripts de empaquetado la fijan automáticamente.

Verificación del código (misma que usa el flujo SDD):

```powershell
cargo check --workspace --all-targets   # sin errores ni avisos
cargo test --workspace                  # pruebas de vcs-core, vcs-csharp y la app
```

## Instaladores

La carpeta `updates/` contiene los paquetes de actualización precompilados por sistema operativo (ver `updates/README.md`). Los instaladores para Windows y Linux se publican como assets de GitHub Releases en `https://github.com/leonardoburgosd/VisualCodeSharp/releases` y no se guardan en el repositorio: las fuentes de empaquetado están en `packaging/` y los instaladores generados localmente quedan en `build/installers/`, ignorada por `.gitignore`.

### Windows (MSI)

En un equipo de compilación con Rust, el SDK de .NET 10 y WiX Toolset v5
(`dotnet tool install --global wix --version "5.*"`) se genera un instalador
completo para Windows sin requerir Rust en el equipo destino:

```powershell
.\scripts\package-windows.ps1
# Resultado: build\installers\windows\VisualCodeSharp-<versión>-x64.msi
```

El instalador se guarda localmente en `build\installers\windows\` (ignorada
por `.gitignore`, así que no se sube a Git); las fuentes de empaquetado
(`VisualCodeSharp.wxs` e `icon.ico`) están en `packaging\windows\`. Se
publica en GitHub Releases con
`scripts\publish-release.ps1` (ver más abajo). El MSI instala la
app y el sidecar Roslyn en
`%LOCALAPPDATA%\Programs\Visual Code Sharp`, crea automáticamente accesos
directos «Visual Code Sharp» en el menú Inicio y el escritorio (ese también es
el nombre visible en «Aplicaciones instaladas» y en la ventana de la app), y se
desinstala de forma estándar.

Si el equipo destino no tiene .NET 10, la primera pantalla muestra una alerta
en español con el botón «Descargar .NET», que abre
`https://dotnet.microsoft.com/es-es/download/dotnet/10.0`. La app sigue
permitiendo abrir y editar archivos sin .NET; solo se desactiva lo que depende
del sidecar (IntelliSense, diagnósticos, compilación) y se indica en la barra
de estado.

### Linux (instalador .run y tar.gz)

En un equipo de compilación con Rust y el SDK de .NET 10 se generan en
`build/installers/linux/` un instalador ejecutable y un paquete tar.gz con la app y el
sidecar Roslyn:

```bash
./scripts/package-linux.sh
# Resultados:
#   build/installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run
#   build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz
```

En el equipo destino, el instalador `.run` se ejecuta con doble clic (en KDE o
GNOME elige «Ejecutar») o desde la terminal:

```bash
chmod +x VisualCodeSharp-<versión>-linux-x86_64.run
./VisualCodeSharp-<versión>-linux-x86_64.run
```

Instala la app, el sidecar, el lanzador `visualcodesharp.desktop` en el menú de
aplicaciones y el icono de la barra de tareas por usuario en `~/.local`, sin
contraseña. Funciona en cualquier distribución x86_64 (Ubuntu, Fedora, Arch,
Garuda, etc.). Se puede cambiar el prefijo con `--prefix` (por ejemplo,
`--prefix /usr/local` con `sudo`).

También se puede instalar desde el tar.gz:

```bash
tar -xzf build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz
cd visualcodesharp-<versión>-linux-x86_64
./install.sh
```

La app usa el identificador de ventana `visualcodesharp`, igual al lanzador, para
que Wayland/KDE muestre su icono propio. Además, al abrirse crea el lanzador y
el icono en `~/.local/share` aunque se ejecute el binario descomprimido sin
instalar (el icono aparece tras reiniciar la app o el panel).

### Linux

La app es portable a Linux (x86_64, X11 o Wayland) con las mismas funciones:
configuración en `$XDG_CONFIG_HOME/VisualCodeSharp` (o `~/.config/VisualCodeSharp`),
datos de actualización en `$XDG_DATA_HOME/VisualCodeSharp` (o
`~/.local/share/VisualCodeSharp`), fuentes del sistema con respaldo y iconos
Remix Icon (`https://yesicon.app/ri`). Requiere `.NET 10` y, para compilar, Rust, `gcc`, `pkg-config` y
las bibliotecas de desarrollo de ventana/OpenGL de la distribución (por ejemplo
en Debian/Ubuntu: `sudo apt install build-essential pkg-config libgtk-3-dev`).

```bash
# Compila sidecar .NET + app Rust (Debug; añade --release para Release)
./scripts/build.sh --release

# Instala por usuario en ~/.local (bin, lib, lanzador .desktop e icono)
./packaging/linux/install.sh

# Genera build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz
./scripts/package-linux.sh
```

La actualización desde la app descarga el paquete de `updates/linux-x86_64/` y no necesita Rust ni el SDK de .NET en el equipo destino; para publicar una versión nueva se ejecuta `./scripts/publish-update.sh` en un equipo de compilación. En Linux, el ejecutable y el sidecar se instalan con un archivo temporal y un renombrado, de modo que la actualización funciona aunque la app esté abierta (el proceso en marcha sigue usando el ejecutable anterior hasta reiniciar).

### Actualizaciones

Los paquetes de actualización se guardan en `updates/<plataforma>/` con su
`manifest.json`. La app descarga el paquete de su sistema, comprueba el SHA-256
y lo instala sin compilar. Para publicar una versión nueva, sube la versión en
`Cargo.toml`, ejecuta `scripts\publish-update.ps1` (Windows) y
`./scripts/publish-update.sh` (Linux), confirma y sube `updates/` a `main`, y
publica los instaladores en el GitHub Release `v<versión>` (se generan en
`build/installers/`, ignorada por `.gitignore`, y no se suben a Git):

```powershell
.\scripts\publish-release.ps1
```

```bash
./scripts/publish-release.sh
```

El script crea el release si no existe y reemplaza los assets con el mismo
nombre; requiere GitHub CLI (`gh`) autenticado (`gh auth login`). Los
instaladores se descargan en
`https://github.com/leonardoburgosd/VisualCodeSharp/releases`. Más detalles en
`updates/README.md`.

### Primeros pasos en la app

1. Al arrancar verás la ventana de inicio. Haz clic en **Abrir carpeta local** y elige `samples\HelloWorld` (o la raíz del repositorio), o usa **Crear proyecto** con la plantilla «Aplicación de consola».
2. Haz clic en `Program.cs` en el Explorador de soluciones: se abre como pestaña de vista previa a la derecha. Haz doble clic para fijarla a la izquierda.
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
| `F3` / `Shift+F3` | Buscar siguiente / anterior |
| `Enter` / `Shift+Enter` (buscador) | Siguiente / anterior coincidencia |
| `Ctrl+Alt+Enter` (reemplazo) | Reemplazar todo |
| `F12` | Ir a definición |
| `Alt+F12` | Ver definición (Peek) |
| `Shift+F12` | Buscar todas las referencias |
| `Ctrl+.` | Acciones rápidas (bombilla) |
| `F2` | Cambiar nombre de símbolo |
| `Ctrl+K, Ctrl+D` | Dar formato al documento |
| `Ctrl+K, Ctrl+T` | Jerarquía de llamadas |
| `Ctrl+G` | Ir a línea |
| `Ctrl+/` | Comentar o quitar comentario |
| `Ctrl+D` / `Ctrl+Shift+K` | Duplicar línea / Eliminar línea |
| `Ctrl+L` | Seleccionar línea |
| `Alt+↑` / `Alt+↓` | Mover línea o selección |
| `Ctrl+Space` | Autocompletar (IntelliSense) |
| `↑` / `↓` / `Enter` / `Tab` / `Esc` | Navegar / aceptar / cerrar el autocompletado |
| `Ctrl+Shift+B` | Compilar solución |
| `Ctrl+Shift+P` | Publicar solución |
| `F5` / `Ctrl+F5` | Iniciar depuración (o Continuar si está detenida) / Iniciar sin depurar |
| `Shift+F5` / `Ctrl+Shift+F5` | Detener depuración o ejecución / Detener todo |
| `F9` | Alternar punto de interrupción |
| `F10` / `F11` / `Shift+F11` | Paso sobre / Paso dentro / Paso fuera |
| `Ctrl+Alt+L` | Ir al Explorador de soluciones |
| `Ctrl+Shift+E` / `Ctrl+Shift+U` | Mostrar Lista de errores / Salida |
| `Ctrl+Q` | Búsqueda rápida |
| `Ctrl+Alt+C` | Enfocar la entrada del chat (pestaña Chat activa) |
| `Alt+U` | Buscar en recientes (ventana de inicio) |
| `Alt+F4` | Salir |

## Estructura

```
crates/
  core/    Documento (ropey), cursor/selección, undo/redo, posiciones UTF-16, operaciones de línea
  csharp/  Cliente JSON-RPC del sidecar, tipos de protocolo, localización de dotnet/sidecar
  app/     UI egui:
             app.rs       ventana principal, menús, diálogos, acciones y atajos
             launch.rs    ventana de inicio (recientes, acciones, búsqueda)
             explorer.rs  Explorador de soluciones, búsqueda y menús contextuales
             editor.rs    texto, selección, caret, guías de sangría, diagnósticos
             find.rs      buscador/reemplazo flotante
             references.rs panel de referencias (CodeLens)
             chat.rs      chat con IA, memoria y compresión del contexto
             debugger.rs  cliente DAP para netcoredbg, sesión, marcos e inspecciones
             run.rs       ejecución según el tipo de proyecto
             runner.rs    trabajos en segundo plano (compilar, ejecutar, NuGet, Git)
             solution.rs  estructura .sln/.slnx/.csproj
             properties.rs ventana de propiedades del proyecto y edición del .csproj
             updater.rs   comprobación, descarga e instalación de actualizaciones
             about.rs     diálogo «Acerca de» (repositorio, autor, proyectos)
             recents.rs   soluciones recientes persistentes
             tabs.rs      pestañas (fijadas/vista previa)
             highlight.rs resaltado tree-sitter y paleta de sintaxis
             icons.rs     iconos dibujados (explorador, archivos, marca)
             json_icon.rs, sln_icon.rs  geometría de los iconos .json y .sln
             theme.rs     paleta de colores
             platform.rs  comandos del sistema (abrir, emulador, ejecutable)
             desktop.rs   integración de escritorio (id de app, icono)
             main.rs      punto de entrada
src-dotnet/
  RoslynBridge/  Sidecar .NET: workspace MSBuild, diagnósticos, autocompletado
samples/
  HelloWorld/    Proyecto C# de ejemplo (net10.0)
scripts/         build.ps1, run.ps1, package-windows.ps1, publish-update.ps1, publish-release.ps1 (Windows)
                 build.sh, package-linux.sh, publish-update.sh, publish-release.sh (Linux)
specs/           Especificaciones SDD (specs/NNN-slug con spec.md, plan.md y tasks.md)
docs/sdd/        Constitución, flujo SDD y plantillas
packaging/       Fuentes de empaquetado (VisualCodeSharp.wxs, icono, install.sh)
build/           Salidas de compilación y empaquetado (ignorada por Git); los instaladores generados se publican en GitHub Releases
updates/         Paquetes precompilados por sistema operativo y manifiestos de actualización
AGENTS.md        Guía para agentes y colaboradores (flujo SDD obligatorio)
```

El protocolo entre Rust y el sidecar es JSON-RPC 2.0 con un mensaje JSON por línea a través de stdio. Métodos actuales: `initialize`, `workspace/open`, `textDocument/didOpen`, `textDocument/didChange`, `textDocument/didClose`, `textDocument/completion`, `textDocument/definition`, `textDocument/codeLens`, `textDocument/unusedImports`, `textDocument/references`, `textDocument/formatting`, `shutdown`; (y los de acciones rápidas, limpieza, renombrado y jerarquía de llamadas). notificaciones del sidecar: `textDocument/publishDiagnostics`, `window/logMessage`.

## Desarrollo (SDD)

Toda funcionalidad nueva o corrección relevante sigue el flujo de
**Spec-Driven Development**: leer `docs/sdd/constitution.md`, crear o actualizar
`specs/NNN-slug/` (`spec.md` con requisitos `FR-xxx` y criterios `AC-xxx`,
`plan.md` y `tasks.md`), implementar marcando las casillas, verificar con los
comandos de arriba y, al cerrar, generar los instaladores y paquetes de
actualización de la versión de `Cargo.toml` antes de marcar la spec como
`Verificada`. El índice de todas las especificaciones y su estado está en
`specs/README.md` y la guía completa en `AGENTS.md` y `docs/sdd/README.md`.

## Limitaciones conocidas

- La depuración DAP requiere tener `netcoredbg` instalado en el `PATH` o configurado con `VCS_NETCOREDBG`; sin él, `F5` avisa y ejecuta sin depurar. Los puntos de interrupción se guardan solo por sesión.
- Sin terminal integrada ni multi-cursor.
- Los diagnósticos de Roslyn provienen de `SemanticModel.GetDiagnostics` (sintaxis + semántica); los analizadores del proyecto se reflejan al compilar.
- Los archivos `.cs` que no pertenecen a ningún proyecto cargado se editan y resaltan, pero no tienen IntelliSense.
- El autocompletado sustituye el prefijo de palabra actual por el texto de inserción de Roslyn.
- Las funciones de Git, emuladores Android y cargas de trabajo MAUI requieren las herramientas correspondientes instaladas (`git`, Android SDK, `dotnet workload`).
- El menú **Extensiones** solo tiene las entradas «Administrar extensiones…» y «Buscar extensiones…» deshabilitadas: todavía no hay sistema de extensiones.

## Roadmap

- **Fase 3**: paridad funcional VS (temas configurables, atajos configurables, snippets, pruebas integradas, historial de Git).
- **Fase 4**: depuración DAP (`netcoredbg`).
- **Fase 5**: empaquetado y distribución.
