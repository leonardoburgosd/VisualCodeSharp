# Plan técnico 012 — Revisar que todos los proyectos del `.sln` se abran en el IDE

- **Especificación:** `specs/012-verificar-proyectos-sln/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Separar la lista de proyectos **declarados** en el `.sln`/`.slnx` de la lista de
proyectos **abiertos**. Al abrir la solución se recorre la lista declarada y se
comprueba cada `.csproj`; los correctos forman `SolutionInfo::projects` y los
fallidos se devuelven como avisos para el panel Salida y la barra de estado.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| `parse_sln`/`parse_slnx` devuelven todas las rutas `.csproj` declaradas | Filtrar `is_file()` dentro del parser | El parser no debe ocultar entradas; la revisión se hace al abrir y puede avisar |
| Nueva función `SolutionInfo::open_checked(path)` que devuelve `(SolutionInfo, Vec<ProjectError>)` o similar | Cambiar la firma de `discover` | Conserva `discover` para la detección automática de carpeta y deja la revisión explícita para la apertura |
| `ProjectOpenReport { opened: usize, total: usize, missing: Vec<PathBuf> }` | Solo registrar en el log | Permite probar el resultado y mostrarlo en estado y Salida |
| Los proyectos fallidos no entran en `projects` ni en el árbol | Incluirlos marcados en rojo | Mantiene compilación, depuración y proyecto de inicio solo con proyectos utilizables |

## 3. Cambios por componente

### `crates/app/src/solution.rs`

- `parse_sln` y `parse_slnx` dejan de comprobar `path.is_file()`.
- `parse_project` ya devuelve `Option<ProjectInfo>`; se usa en la revisión para
  detectar `.csproj` ilegibles o con XML inválido.
- Nueva estructura `ProjectOpenReport` con `opened`, `total` y `errors`
  (`Vec<(PathBuf, String)>`).
- Nueva función que abre la solución revisando cada proyecto declarado y
  devuelve `(SolutionInfo, ProjectOpenReport)`.
- `startup_project` sigue eligiendo solo entre los proyectos abiertos.
- Pruebas unitarias con archivos temporales.

### `crates/app/src/app.rs`

- En `open_workspace`, cuando la ruta es `.sln`/`.slnx`, usar la apertura con
  revisión.
- Registrar en el panel Salida un aviso por cada proyecto no abierto y el
  resumen `N de M proyectos abiertos`; reflejarlo en la barra de estado.
- Si `M == 0`, avisar «La solución no contiene proyectos de C#».
- Mantener el cambio a `View::Ide` en todos los casos.

### `samples/`

- Añadir una solución de ejemplo con dos proyectos (por ejemplo una biblioteca
  y una consola que la referencia) para el smoke.

### Documentación

- `README.md`: describir la revisión al abrir `.sln`.
- `specs/README.md`: añadir la iteración 012.

## 4. Contratos e interfaces

No cambian JSON-RPC ni `vcs-core`/`vcs-csharp`. `SolutionInfo::discover`
mantiene su firma. Se añade API pública en `solution.rs` para la apertura
revisada y el informe de proyectos.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Cambiar el parser rompe la detección de carpeta | `discover` sigue usando la comprobación de existencia al construir `ProjectInfo` |
| Proyectos no C# en el `.sln` cuentan como error | Solo se consideran entradas `.csproj` |
| Avisos excesivos en soluciones grandes | Un aviso por proyecto fallido y un resumen final |
| El proyecto de inicio apunta a un proyecto ausente | Se elige entre los proyectos abiertos |

## 6. Estrategia de pruebas y verificación

- `cargo check --workspace --all-targets` y `cargo test --workspace`.
- `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI con la solución de ejemplo y con una copia sin uno de los
  `.csproj`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/012-verificar-proyectos-sln/tasks.md`
