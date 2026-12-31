# Especificación 083 — Ventana de propiedades del proyecto estilo Visual Studio

- **Estado:** Verificada
- **Fecha:** 2026-12-31
- **Ámbito:** `crates/app/src/{app,properties}.rs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** revisa y sustituye la presentación de
  FR-006 de la spec 076 para las propiedades de **proyecto**. Las propiedades
  de **solución** conservan el diálogo actual. Usa la paleta de las specs 079
  y 080.

## 1. Contexto y problema

Al hacer clic derecho en un proyecto del Explorador y elegir **Propiedades**
(o `Alt+Enter`), Visual Code Sharp abre un modal pequeño con una lista de
solo lectura (primera imagen de la petición).

Visual Studio muestra una ventana grande de **páginas de propiedades** (resto
de imágenes): barra de búsqueda arriba, árbol de categorías a la izquierda y,
a la derecha, la página seleccionada con título, secciones, etiquetas en
negrita, descripción en gris y controles. El usuario quiere que la ventana de
propiedades del proyecto se vea y funcione así.

## 2. Objetivos y no objetivos

### Objetivos

- Sustituir el diálogo de propiedades de **proyecto** por una ventana modal
  grande con la distribución de Visual Studio: búsqueda, árbol de
  categorías/páginas a la izquierda y página con secciones a la derecha.
- Mostrar un conjunto reducido de propiedades reales del `.csproj` con
  controles de texto, lista desplegable y casilla.
- Permitir editar esas propiedades y guardarlas en el `.csproj` con
  **Aceptar** y **Aplicar**.
- Mantener el aspecto en tema oscuro y claro y el cierre con `Esc`.

### Fuera de alcance

- Propiedades de la **solución**: siguen con el diálogo actual de la spec 076.
- Páginas informativas o de solo lectura (Depurar, Recursos, TypeScript,
  Linting, Dependencias, Salida, Eventos, Publicar, Nombre seguro, Opciones
  avanzadas, Licencia, Recursos de Win32): se omiten para no añadir
  complejidad sin valor.
- Controles de lista con Agregar/quitar, botones **Examinar…** y áreas de
  texto de varias líneas.
- Valor evaluado de variables MSBuild (`$(...)`) debajo del control.
- Confirmación al descartar cambios: **Cancelar**, `Esc` y la equis cierran
  sin preguntar.
- Otras plataformas de proyecto, NuGet, referencias, recursos `.resx` o copia
  píxel a píxel del diseño de Visual Studio.

## 3. Historias de usuario

- **US-1:** Como usuario quiero la ventana de propiedades con árbol de
  categorías/páginas a la izquierda y página con secciones a la derecha, como
  en Visual Studio.
- **US-2:** Como usuario quiero ver cada propiedad con su nombre en negrita,
  una descripción breve y un control adecuado.
- **US-3:** Como usuario quiero cambiar una propiedad y guardarla en el
  `.csproj` con **Aceptar** o **Aplicar**.
- **US-4:** Como usuario quiero buscar una página o propiedad por nombre.
- **US-5:** Como usuario con tema claro u oscuro quiero que la ventana se vea
  bien en ambos temas.

## 4. Requisitos funcionales

### FR-001 — Estructura y distribución de la ventana

- **Propiedades** en el menú contextual de un **proyecto** (y `Alt+Enter`)
  abre un modal amplio (al menos 1000 × 700 px, sin salirse de la ventana de
  la app) con scroll independiente en el árbol y en la página.
- La ventana tiene:
  - una **barra de título** con el texto «Propiedades de <nombre del
    proyecto>» y el botón de cerrar (equis);
  - un **cuadro de búsqueda** en la parte superior derecha;
  - un **árbol de navegación** a la izquierda con las categorías y sus
    páginas;
  - el **panel de página** a la derecha con el título de la página, una línea
    horizontal, las secciones y los controles;
  - una **fila inferior de botones** alineados a la derecha: **Aceptar**,
    **Cancelar** y **Aplicar**.
- El modal se cierra con `Esc`, la equis o **Cancelar** sin guardar.
- La ventana usa la paleta del tema activo. El árbol marca la página activa
  con el color de selección del tema.

### FR-002 — Árbol de categorías y páginas

- El árbol muestra estas categorías y páginas:
  - **Aplicación**: General.
  - **Compilación**: General, Errores y advertencias.
  - **Paquete**: General.
  - **Análisis de código**.
- Al abrir la ventana se selecciona **Aplicación → General**.
- Al pulsar una página, el panel derecho muestra su contenido.

### FR-003 — Página de propiedades

- Cada página muestra, bajo su título y línea de separación, una o varias
  **secciones**. Cada sección tiene a la izquierda su nombre y a la derecha
  sus propiedades, separadas por una línea horizontal fina.
- Cada propiedad muestra el **nombre** en negrita, una **descripción** breve
  en gris debajo y el **control** de edición.
- Los controles son solo estos:
  - **Texto**: campo de una línea.
  - **Lista desplegable**: campo que abre una lista de opciones.
  - **Casilla**: cuadrado con marca.
- Los textos de nombres y descripciones están en español y siguen la
  terminología de Visual Studio.

### FR-004 — Contenido de las páginas

| Página | Propiedades | Control |
|---|---|---|
| Aplicación → General | Tipo de resultado (`OutputType`), Marco de destino (`TargetFramework`), Nombre del ensamblado (`AssemblyName`), Espacio de nombres predeterminado (`RootNamespace`), Objeto de inicio (`StartupObject`) | Lista, lista, texto, texto, texto |
| Compilación → General | Símbolos de compilación condicional de Debug y Release (`DefineConstants`), Destino de la plataforma (`PlatformTarget`), Código no seguro (`AllowUnsafeBlocks`), Optimizar código (`Optimize`), Símbolos de depuración (`DebugType`) | Texto, lista, casilla, casilla, lista |
| Compilación → Errores y advertencias | Nivel de advertencia (`WarningLevel`), Tratar advertencias como errores (`TreatWarningsAsErrors`) | Lista, casilla |
| Paquete → General | Id. de paquete (`PackageId`), Versión de paquete (`VersionPrefix`), Creadores (`Authors`) | Texto, texto, texto |
| Análisis de código | Ejecutar durante la compilación (`EnableNETAnalyzers`), Aplicar estilo de código en la compilación (`EnforceCodeStyleInBuild`) | Casillas |

- El valor mostrado sale del `.csproj`: si el elemento existe en un
  `<PropertyGroup>` sin `Condition`, se muestra su valor literal; si no
  existe, se muestra el valor predeterminado del proyecto (por ejemplo,
  `TargetFramework` del `.csproj`, `OutputType` deducido, nombre del archivo
  `.csproj`).

### FR-005 — Edición y guardado

- Los controles editables cambian solo el estado de la ventana; el `.csproj`
  no se toca hasta **Aceptar** o **Aplicar**.
- **Aplicar** guarda sin cerrar; **Aceptar** guarda y cierra; **Cancelar**
  descarta. **Aplicar** y **Aceptar** están deshabilitados si no hay cambios.
- Guardar una propiedad escalar:
  - si el elemento ya existe en el primer `<PropertyGroup>` sin `Condition`,
    se reemplaza su valor;
  - si no existe, se añade al primer `<PropertyGroup>` sin `Condition` (o se
    crea ese grupo si no hay ninguno).
- `DefineConstants` se edita en dos filas, Debug y Release: cada valor se
  guarda en el `<PropertyGroup>` con `Condition` de esa configuración; si no
  existe, se crea con `Condition="'$(Configuration)'=='Debug'"` o
  `Condition="'$(Configuration)'=='Release'"`.
- Las listas por texto se guardan como valores separados por `;` sin espacios
  sobrantes.
- Se conservan comentarios, indentación y orden de los elementos existentes.
  El archivo se escribe en UTF-8 sin BOM.
- Tras guardar, se refresca el Explorador y los datos del proyecto, se
  recarga Roslyn si está cargado y se anuncia «Propiedades guardadas» en la
  barra de estado. La ventana de propiedades sigue abierta con los valores
  guardados.
- Si el `.csproj` no se puede escribir o el XML es inválido, no se cambia nada
  en disco, la ventana sigue abierta y el error se muestra en español en la
  barra de estado.

### FR-006 — Búsqueda

- El cuadro de búsqueda filtra el árbol por nombre de categoría, página o
  propiedad, sin distinguir mayúsculas ni acentos.
- Si la página activa no coincide, se muestra la primera página coincidente.
- Si no hay coincidencias se muestra «Sin coincidencias».

### FR-007 — Documentación y flujo SDD

- `README.md` describe la ventana de propiedades del proyecto estilo Visual
  Studio.
- `specs/README.md` incluye esta especificación.
- `specs/076-menu-contextual-solucion-explorador/spec.md` ya indica que las
  propiedades de proyecto se rigen por esta spec y las de solución siguen en
  076.
- Al verificar: subir la versión de `Cargo.toml`, generar instaladores y
  paquetes de actualización y marcarla `Verificada`.

## 5. Requisitos no funcionales

- Textos de UI en español y archivos en UTF-8 sin BOM.
- Sin dependencias nuevas en `Cargo.toml`.
- El diseño se adapta al ancho de la ventana con scroll en ambas columnas.
- El estado y el código nuevos de la página son funciones puras y testeables
  (`properties.rs`) separadas del dibujo.

## 6. Casos límite y manejo de errores

- **Proyecto sin `.csproj` legible o con XML inválido:** la ventana muestra un
  mensaje en español y no permite guardar.
- **Propiedad ausente:** se muestra el valor predeterminado y se crea el
  elemento al guardar solo si el usuario cambia ese valor.
- **Error al guardar:** se conserva el `.csproj` original (escritura atómica
  con archivo temporal), se muestra el mensaje y la ventana sigue abierta.
- **Ventana estrecha:** el árbol conserva un ancho mínimo y el panel derecho
  hace scroll; los botones inferiores siguen visibles.
- **Tema claro y oscuro:** todos los colores salen de `theme::current()`.
- **Solución cerrada o cambiada con la ventana abierta:** la ventana se cierra
  sin guardar.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Clic derecho en un proyecto → **Propiedades** abre un modal
  grande con búsqueda, árbol a la izquierda y página con secciones a la
  derecha, con la estructura de las capturas de Visual Studio.
- **AC-002:** El árbol muestra las categorías y páginas de FR-002 y abre en
  Aplicación → General.
- **AC-003:** Cada propiedad de FR-004 se muestra con nombre en negrita,
  descripción gris y el control indicado; los valores coinciden con el
  `.csproj` o con el valor predeterminado.
- **AC-004:** Cambiar `AssemblyName`, `RootNamespace` y `DefineConstants` y
  pulsar **Aplicar** deja el `.csproj` con los valores nuevos y conserva
  comentarios e indentación; **Aceptar** guarda y cierra; **Cancelar** no toca
  el disco.
- **AC-005:** El cuadro de búsqueda filtra páginas y propiedades y muestra
  «Sin coincidencias» cuando no hay resultados.
- **AC-006:** La ventana se ve correctamente en tema oscuro y en tema claro.
- **AC-007:** Pruebas unitarias de `properties.rs`: lectura, valores
  predeterminados, edición de elemento existente, creación de elemento nuevo,
  conservación de comentarios, `DefineConstants` de Debug/Release, error de
  escritura y búsqueda.
- **AC-008:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  con código 0.
- **AC-009:** Smoke de UI en Windows: abrir Propiedades, recorrer las páginas,
  guardar un cambio y comprobar el `.csproj`.
- **AC-010:** Documentación actualizada (`README.md`, `specs/README.md`) y
  artefactos de la versión de `Cargo.toml` generados.

## 8. Preguntas abiertas

- Ninguna.
