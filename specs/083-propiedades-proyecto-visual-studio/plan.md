# Plan técnico 083 — Ventana de propiedades del proyecto estilo Visual Studio

- **Especificación:** `specs/083-propiedades-proyecto-visual-studio/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

El diálogo actual de la spec 076 (`PropertiesInfo` con `rows: Vec<(String,
String)>`) se queda para la **solución**. Para los proyectos se crea un módulo
nuevo `crates/app/src/properties.rs` con un modelo puro y reducido de páginas
de propiedades y funciones de lectura/escritura del `.csproj` basadas en
`roxmltree` (ya en `Cargo.toml`) y edición de texto XML.

La UI se dibuja en `app.rs` con el mismo `egui::Modal` y la paleta actual:
cabecera con título y búsqueda, cuerpo en dos columnas (árbol izquierdo con
categorías y páginas, panel derecho con secciones y controles) y pie con
**Aceptar**, **Cancelar** y **Aplicar**. La edición es en memoria hasta
guardar.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Módulo nuevo `properties.rs` con modelo y UI separada | Ampliar `PropertiesInfo` en `app.rs` | Modelo, campos y edición del XML son lógica pura y testeable; `app.rs` ya es muy grande |
| `roxmltree` para leer y edición de texto para escribir | Añadir `quick-xml` o un serializador XML | No añade dependencias y conserva comentarios, indentación y orden |
| Diálogo grande en `egui::Modal` con `ScrollArea` en árbol y página | Ventana independiente (`viewport`) | Mantiene la app en una sola ventana, como el resto de modales |
| Tabla estática de páginas y campos | Código repetido por página | Genera páginas, controles, búsqueda y descripciones con una sola tabla |
| Editar solo el primer `<PropertyGroup>` sin `Condition` para escalares | Reescribir todo el XML o evaluar MSBuild | Suficiente y predecible; no rompe condiciones existentes |
| `DefineConstants` por configuración (`Debug`/`Release`) | Un único campo | Es la propiedad condicionada más visible de Visual Studio; dos filas simples |
| Tres controles: texto, lista desplegable y casilla | Listas con Agregar/quitar, Examinar…, área de texto | Cubre las páginas mínimas sin complejidad de edición de listas ni diálogos de archivo |
| Búsqueda en cliente sobre la tabla | Índice aparte | La tabla es pequeña y se filtra en cada tecla |
| Escritura atómica con temporal | Escribir directo | Si falla la escritura, no se pierde el proyecto |

### Definición de campos

Cada `FieldDef` tiene: `id`, `page`, `section`, `label`, `description`,
`msbuild_property`, `control` (`Text`, `Combo { options }`, `Checkbox`) y
`kind` (`Unconditional`, `PerConfiguration("Debug" | "Release")`).

| Página | Campo (elemento MSBuild) | Tipo |
|---|---|---|
| Aplicación → General | `OutputType`, `TargetFramework`, `AssemblyName`, `RootNamespace`, `StartupObject` | Lista/Lista/Texto/Texto/Texto |
| Compilación → General | `DefineConstants` (Debug y Release), `PlatformTarget`, `AllowUnsafeBlocks`, `Optimize`, `DebugType` | Texto/Lista/Casilla/Casilla/Lista |
| Compilación → Errores y advertencias | `WarningLevel`, `TreatWarningsAsErrors` | Lista/Casilla |
| Paquete → General | `PackageId`, `VersionPrefix`, `Authors` | Texto/Texto/Texto |
| Análisis de código | `EnableNETAnalyzers`, `EnforceCodeStyleInBuild` | Casilla/Casilla |

## 3. Cambios por componente

### `crates/app/src/properties.rs` (nuevo)

- `pub struct ProjectProperties`:
  - `path: PathBuf`, `xml: String`, `fields: Vec<PropertyField>`,
  - `error: Option<String>`.
- `pub enum ControlKind { Text, Combo(&'static [&'static str]), Checkbox }`.
- `pub struct PropertyField` con `def: &'static FieldDef`, `value`,
  `original`, `editable` y `note`.
- `pub fn load_project_properties(project: &ProjectInfo) -> ProjectProperties`:
  - Lee el `.csproj` con `roxmltree`.
  - Recorre `PropertyGroup`; guarda valores sin `Condition` y valores por
    configuración (`Condition` con `'Debug'` o `'Release'`).
  - Asigna valores predeterminados desde `ProjectInfo` cuando falta el
    elemento (`OutputType`, `TargetFramework`, `AssemblyName`, nombre del
    `.csproj`).
- `pub fn apply_edits(xml: &str, edits: &[(String, String)]) -> Result<String, String>`:
  - Edita o inserta `<Property>` en el primer `PropertyGroup` sin `Condition`;
    crea el grupo si no hay.
  - `DefineConstants`: escribe en el grupo con `Condition` de Debug/Release o
    lo crea con `Condition="'$(Configuration)'=='Debug'"` / `Release`.
  - Conserva el resto del texto (comentarios, indentación y elementos).
- `pub fn save_project_properties(&mut self) -> Result<(), String>`:
  - Construye `new_xml`, valida con `roxmltree::Document::parse`, escribe un
    temporal y renombra; si falla, deja el original intacto.
  - Actualiza `original = value`.
- `pub fn pages_for(properties: &ProjectProperties) -> Vec<PropertyPage>` y
  `pub fn filter_tree(pages: &[PropertyPage], query: &str) -> Vec<PropertyPage>`
  (minúsculas y sin acentos).
- Pruebas unitarias con `.csproj` en memoria: leer valores y
  predeterminados, reemplazar e insertar `AssemblyName`, conservar
  comentarios, `DefineConstants` de Debug/Release, XML inválido, fallo de
  escritura y búsqueda.

### `crates/app/src/app.rs`

- Añadir `mod properties;` en `main.rs` (el binario declara los módulos ahí).
- Conservar `PropertiesInfo` y `show_properties_dialog` solo para
  `NodeKind::Solution`; para `NodeKind::Project` usar
  `properties::ProjectProperties` y `show_project_properties_dialog`.
- Estado de UI: `selected_page`, `search`, `dirty`, `save_error`.
- `show_project_properties_dialog`: modal ancho con cabecera (título y
  búsqueda), `ScrollArea` izquierdo con categorías y páginas (selección con
  `theme::current().selected`) y `ScrollArea` derecho con título, línea,
  secciones y filas. Pie con **Aceptar**, **Cancelar** y **Aplicar**
  deshabilitados si no hay cambios.
- Controles: `TextEdit::singleline`, `egui::ComboBox` y `ui.checkbox` con la
  paleta; descripciones con `RichText` en `text_dim`.
- Al guardar: `save_project_properties`, refrescar el Explorador y
  `SolutionInfo` con la función existente, recargar Roslyn con
  `workspace/open` si está cargado y anunciar «Propiedades guardadas» en la
  barra de estado. Si falla, mostrar el error y no cerrar la ventana.
- `Esc`, la equis y **Cancelar** cierran sin preguntar.
- Al cerrar el workspace o cambiar de solución, limpiar el estado.

### `crates/app/src/solution.rs`

- Sin cambios: `ProjectInfo` ya tiene nombre, ruta, tipo y marcos.

### Documentación

- `README.md`: viñeta sobre la ventana de propiedades del proyecto.
- `specs/README.md`: fila 083 (ya existe; mantener estado).

## 4. Contratos e interfaces

```rust
// properties.rs
pub struct ProjectProperties {
    pub path: PathBuf,
    pub xml: String,
    pub fields: Vec<PropertyField>,
    pub error: Option<String>,
}
pub struct PropertyField {
    pub def: &'static FieldDef,
    pub value: String,
    pub original: String,
    pub editable: bool,
    pub note: Option<String>,
}
pub enum ControlKind { Text, Combo(&'static [&'static str]), Checkbox }
pub struct PropertyPage {
    pub category: &'static str,
    pub title: &'static str,
    pub sections: Vec<PropertySectionView>,
}
```

No hay cambios en JSON-RPC ni en `crates/csharp`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| La edición de texto del XML rompe comentarios o indentación | Probar con `.csproj` con comentarios, CRLF y `Condition`; validar con `roxmltree` antes de escribir |
| Propiedades con la misma clave en varios `PropertyGroup` | Solo se edita el primer grupo sin `Condition`; `DefineConstants` tiene fila propia por configuración |
| El guardado deja Roslyn con datos viejos | Tras guardar, recargar `workspace/open` en segundo plano y refrescar el árbol |
| La ventana no cabe en pantallas pequeñas | Tamaño limitado al rect de la ventana, scroll en ambas columnas y ancho mínimo del árbol |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `properties.rs`: lectura, predeterminados, inserción,
  reemplazo, comentarios, `DefineConstants` Debug/Release, XML inválido, fallo
  de escritura y `filter_tree`.
- Calidad: `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI en Windows con un proyecto temporal (`%TEMP%`): abrir
  Propiedades, recorrer páginas, buscar, cambiar `AssemblyName` y
  `DefineConstants`, **Aplicar**, **Aceptar** y **Cancelar**; tema oscuro y
  claro.
- Artefactos: versión de `Cargo.toml`, instaladores y paquetes de
  actualización.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/083-propiedades-proyecto-visual-studio/tasks.md`
