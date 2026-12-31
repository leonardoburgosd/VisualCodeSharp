# Plan técnico 082 — Directivas `using` sin usar atenuadas en el editor

- **Especificación:** `specs/082-usings-sin-usar-atenuados/spec.md`
- **Estado:** Implementado

## 1. Resumen del enfoque

Visual Studio no decide el color con una regla textual: Roslyn analiza las
importaciones del archivo y marca las innecesarias con el diagnóstico
**IDE0005** («Remove unnecessary usings»), que lleva la etiqueta
`Unnecessary`; el editor de Visual Studio pinta el texto de ese diagnóstico
con estilo atenuado.

El proyecto ya usa **CS8019** («Unnecessary using directive», diagnóstico
oculto del compilador) en la limpieza de código y la acción rápida (spec 078).
CS8019 no es el criterio de Visual Studio: es un diagnóstico del compilador
que se obtiene del modelo semántico, su cobertura de casos no es idéntica a la
de IDE0005 y no lleva la etiqueta `Unnecessary`. Por eso la app pide primero
IDE0005 (analizador de importaciones innecesarias de Roslyn) y solo usa
CS8019 como respaldo si IDE0005 no está disponible (analizador inactivo o
severidad en `none`).

El sidecar añade una consulta que devuelve los rangos de esas directivas
`using` innecesarias y el código que los motiva. La app los pide tras abrir o
editar el documento y, al pintar el editor, mezcla el color de cada carácter
del rango con el fondo del tema. El resto del resaltado no cambia.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Usar IDE0005 como criterio principal y CS8019 como respaldo | Usar solo CS8019, o un analizador propio con tree-sitter o búsqueda de identificadores | IDE0005 es el diagnóstico con etiqueta `Unnecessary` que Visual Studio usa para atenuar; CS8019 es un diagnóstico oculto del compilador con cobertura distinta y sin esa etiqueta. El criterio semántico evita falsos positivos y el respaldo mantiene la atenuación si IDE0005 no está activo |
| Método dedicado `textDocument/unusedImports` | Reutilizar `publishDiagnostics` con severidad oculta | Los diagnósticos ocultos ya se filtran en la UI y llegan con forma de subrayado, no de rango de línea; un método dedicado devuelve solo los `using` y permite descartar respuestas obsoletas |
| Pintar en `editor.rs` al construir el `LayoutJob` | Modificar los runs de `highlight.rs` | `highlight.rs` es local y nunca espera a Roslyn (spec 054); la atenuación es semántica y asíncrona, así que se aplica al pintar con los rangos ya recibidos |
| Mezclar el color con el fondo del tema | Fijar un color gris único | Conserva el tono de palabra clave y espacio de nombres y se adapta a los temas oscuro y claro |
| Sin ajuste de usuario | Opción en Ajustes | Visual Studio lo muestra atenuado por defecto; se evita ampliar la configuración sin pedirlo |

### Criterios de «usado» (los aplica Roslyn)

| Caso | Resultado |
|---|---|
| `using System;` y `Console.WriteLine` | En uso |
| `using System.IO;` sin ninguna referencia | Sin usar |
| `using static System.Math;` y `Abs(x)` | En uso |
| `using static System.Math;` sin miembros de `Math` | Sin usar |
| `using IO = System.IO;` y uso de `IO.Path` | En uso |
| `using IO = System.IO;` sin uso de `IO` | Sin usar |
| `using System.Linq;` y `lista.Select(...)` | En uso (método de extensión) |
| `using System.Text;` y `using System.Text;` repetido | El duplicado, sin usar |
| `using NoExiste;` (error CS0246) | No se atenúa: es error |
| `global using System;` usado en otro archivo | En uso |
| `using` dentro de `#if` inactivo | No se devuelve |

## 3. Cambios por componente

### `src-dotnet/RoslynBridge/BridgeService.cs`

- Nuevos DTO: `UnusedImportDto(int StartLine, int StartCol, int EndLine, int EndCol, string? Code)` y `UnusedImportsResultDto(UnusedImportDto[] Ranges, string? Reason)`.
- Nuevo método `textDocument/unusedImports` en el despacho de peticiones:
  - Recibe `path`.
  - Busca el documento en la solución (`FindDocument`).
  - Obtiene el documento actual con `SemanticModel` y `SyntaxRoot`.
  - Obtiene primero los diagnósticos **IDE0005**: ejecuta el análisis con el
    proveedor de diagnósticos de IDE0005 sobre la compilación del proyecto
    (`project.GetCompilationAsync()` + `CompilationWithAnalyzers`), con la
    configuración de severidad del proyecto, y filtra los que caen en el
    documento. Recoge su ubicación y la etiqueta `Unnecessary`.
  - Si IDE0005 no está disponible (su analizador no se puede ejecutar o está
    desactivado con severidad `none`), usa `model.GetDiagnostics()` y filtra
    `Id == "CS8019"` sobre nodos `UsingDirectiveSyntax` como respaldo. Si
    IDE0005 responde normalmente, su resultado es el único que se usa, aunque
    sea una lista vacía; CS8019 no añade rangos nuevos.
  - Excluye directivas dentro de `#if` inactivo (`IsActive`) y directivas con
    errores propios (por ejemplo `CS0246` en el rango de la directiva).
  - No excluye `global using` si Roslyn lo marca como innecesario en el conjunto de la compilación.
  - Convierte `FullSpan` del nodo (o el span que excluya el comentario final) a línea/columna UTF-16 con `GetLinePosition`, usando `Location.GetLineSpan()`.
  - Cada rango lleva `code = "IDE0005"` o `code = "CS8019"` según el origen.
  - Devuelve `reason = "notInWorkspace"` si el documento no está en la solución.
- No cambia el comportamiento de `textDocument/cleanup` ni de `textDocument/codeAction`; siguen usando CS8019 como hasta ahora.

### `crates/csharp/src/lib.rs`

- Tipo `UnusedImport { start_line, start_col, end_line, end_col, code }` y `UnusedImportsResult { ranges, reason }` con `serde`.
- Método en el cliente para enviar `textDocument/unusedImports` con `{ path }` y leer la respuesta.

### `crates/app`

- `highlight.rs` o nuevo módulo `unused.rs`: función pura
  `dim_color(color: Color32, background: Color32, light: bool) -> Color32`
  que mezcla el color con el fondo (aproximadamente 55 % de color y 45 % de
  fondo en tema oscuro, y proporción equivalente de contraste en tema claro).
- `editor.rs`: recibe la lista de rangos de `using` innecesarios del
  documento; al construir cada sección de texto, si el rango cae dentro de
  una directiva atenuada aplica `dim_color`. Solo afecta a los caracteres del
  rango; el comentario final y el resto de la línea no cambian.
- `app.rs`: almacena por archivo los rangos y un número de versión de la
  consulta. Al abrir el documento, tras `didOpen`/`didChange` y tras
  actualizar diagnósticos, lanza la consulta en segundo plano con una espera
  corta (por ejemplo 250 ms) y descarta respuestas de una versión anterior.
  Al borrar o cambiar de documento abierto no se conserva la atenuación de
  otro archivo.
- Sin cambios en `crates/core`.

### Documentación

- `README.md`: describe la atenuación de `using` sin usar, indica que el
  criterio es IDE0005 con etiqueta `Unnecessary` y CS8019 como respaldo, y
  añade `textDocument/unusedImports` a la lista de métodos del protocolo.
- `specs/README.md`: fila 082 con estado `Borrador` y fecha `2026-12-31`.

## 4. Contratos e interfaces

### JSON-RPC (sidecar)

```json
// Petición
{ "jsonrpc": "2.0", "id": 12, "method": "textDocument/unusedImports",
  "params": { "path": "C:\\proyecto\\Program.cs" } }

// Respuesta
{ "jsonrpc": "2.0", "id": 12, "result": {
    "ranges": [
      { "startLine": 2, "startCol": 0, "endLine": 2, "endCol": 16,
        "code": "IDE0005" }
    ],
    "reason": null
  } }
```

- Línea y columna son UTF-16 y 0-based, como el resto del protocolo.
- `endCol` es el fin de la directiva `using` incluido el `;`.
- `code` es `IDE0005` cuando IDE0005 está activo y `CS8019` cuando se usó el respaldo.
- Si no hay directivas innecesarias, `ranges` es `[]` y `reason` es `null`.

### Tipos Rust

```rust
pub struct UnusedImport {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub code: Option<String>,
}
pub struct UnusedImportsResult {
    pub ranges: Vec<UnusedImport>,
    pub reason: Option<String>,
}
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Atenuar un `using` necesario por usar solo texto | La decisión es de Roslyn; las pruebas cubren extensiones, alias, `using static` y duplicados |
| Respuesta tardía del sidecar pinta un rango incorrecto | Cada consulta lleva número de versión; se descartan respuestas viejas |
| Colores de selección o fondo del editor se tapan | La atenuación solo cambia el color del texto en `LayoutJob`, no el fondo ni la selección |
| Peticiones excesivas al escribir | Espera corta agrupada y una sola consulta pendiente por documento |
| El método añade carga al sidecar que bloquea otras peticiones | Se ejecuta con el mismo patrón que diagnósticos; el coste es una lectura del modelo semántico actual |
| Diferencia entre IDE0005 y CS8019 | IDE0005 es el criterio principal (etiqueta `Unnecessary`); CS8019 solo se usa como respaldo si IDE0005 no está disponible. Las pruebas comprueban ambos caminos y comparan con la tabla de criterios |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `crates/app`: `dim_color` produce un color más claro
  que el original en tema oscuro y más apagado en tema claro, y la aplicación
  de rangos atenúa solo los caracteres del rango (incluido `using` y `;`, sin
  el comentario final).
- Prueba de integración del sidecar con un proyecto temporal: archivo con
  `using` usado, sin usar, `using static`, alias, extensión, duplicado,
  `global using`, error y `#if` inactivo; comparar con la tabla del plan y
  comprobar que el código es `IDE0005`. Repetir con IDE0005 desactivado
  (`dotnet_diagnostic.IDE0005.severity = none`) y comprobar que responde
  `CS8019`.
- Comprobación manual de UI: abrir el proyecto temporal en la app y ver
  `using System.IO;` atenuado y `using System;` normal; añadir y quitar un
  uso y ver el cambio sin guardar; repetir en tema oscuro y claro.
- Calidad: `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Configuration Debug`.
- Artefactos: versión de `Cargo.toml`, instaladores en `build/installers/`,
  paquetes de actualización en `updates/` y publicación con
  `scripts/publish-release`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/082-usings-sin-usar-atenuados/tasks.md`
