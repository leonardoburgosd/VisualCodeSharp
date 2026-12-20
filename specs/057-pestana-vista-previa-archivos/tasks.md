# Tareas 057 — Apertura de archivos con pestaña de vista previa y pestaña fijada

- **Especificación:** `specs/057-pestana-vista-previa-archivos/spec.md`
- **Plan:** `specs/057-pestana-vista-previa-archivos/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar el flujo actual de apertura, pestañas y cierre en
  `crates/app/src/app.rs` y `crates/app/src/explorer.rs`.
- [x] **T002** Crear `crates/app/src/tabs.rs` con las funciones puras de
  índices y sus pruebas unitarias; registrar el módulo en `main.rs`.

## Fase 2 — Implementación

- [x] **T003** Añadir `preview_file` a `ExplorerOutput` y diferenciar clic
  simple (vista previa) de doble clic/Enter/menú contextual (fijada) en
  `explorer.rs`.
- [x] **T004** Añadir el estado `preview: Option<PathBuf>` y los helpers de
  pestañas en `app.rs` (vista previa, fijar, reordenar, cerrar, limpiar).
- [x] **T005** Implementar `open_preview`, `open_file_pinned` y la integración
  con `ExplorerOutput`, manteniendo el foco del árbol en el clic simple y la
  protección de cambios sucios.
- [x] **T006** Actualizar la barra de pestañas: vista previa a la derecha con
  pin clicable y cierre; fijada activa con negrita y borde morado; conservar
  tooltips y recorte de nombres.
- [x] **T007** Revisar todas las acciones existentes sobre pestañas (cerrar,
  cerrar las demás, cerrar todas las guardadas, guardar como, `Ctrl+Tab`,
  `Ctrl+Shift+Tab`) para respetar la separación fijadas/vista previa.

## Fase 3 — Pruebas y verificación

- [x] **T008** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T009** Ejecutar `cargo test --workspace`.
- [x] **T010** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [x] **T011** Smoke de UI: clic simple, reemplazo de vista previa, doble clic,
  vista previa sucia, pin desde pestaña y cierre (con capturas).
- [x] **T012** Actualizar `README.md`, `specs/README.md`, estado de la
  especificación y anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores; solo el aviso conocido de `rc.exe` ausente) |
| `cargo test --workspace` | Correcto (4 pruebas de `tabs`, 20 de la app y resto del workspace en verde) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (RoslynBridge y app Rust, código 0) |
| Smoke de UI | Correcto: clic simple abre vista previa a la derecha con pin y cierre; otro clic simple la reemplaza; fijar desde el icono/menú «Fijar pestaña» deja la pestaña a la izquierda con negrita y borde morado; clic simple sobre otro archivo añade la vista previa a la derecha; una vista previa con cambios sin guardar se fija automáticamente a la izquierda y conserva el cambio al abrir otro archivo. La prueba se hizo con una copia temporal de `samples/HelloWorld` con dos archivos `.cs`. |

Notas del smoke:

- El doble clic sintético de la herramienta se entrega como dos clics simples,
  por lo que en la prueba se fijó la pestaña con el menú contextual «Fijar
  pestaña», que comparte el mismo camino de código que el doble clic.
- El clic directo sobre el icono de pin en la pestaña no se pudo confirmar con
  clics sintéticos; conviene comprobarlo con el ratón real.
