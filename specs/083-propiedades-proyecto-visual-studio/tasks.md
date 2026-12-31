# Tareas 083 — Ventana de propiedades del proyecto estilo Visual Studio

- **Especificación:** `specs/083-propiedades-proyecto-visual-studio/spec.md`
- **Plan:** `specs/083-propiedades-proyecto-visual-studio/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `app.rs` (`PropertiesInfo`, `build_properties`, `show_properties_dialog`, `SolutionInfo`/`ProjectInfo`) y el menú contextual de `explorer.rs`.
- [x] **T002** Crear un proyecto C# temporal con un `.csproj` que tenga comentarios, `PropertyGroup` sin condición y grupos `Debug`/`Release`.

## Fase 2 — Modelo y lectura/escritura del `.csproj`

- [x] **T003** Crear `crates/app/src/properties.rs` con las páginas, secciones y campos de FR-004 y los tipos `ProjectProperties`, `PropertyField`, `ControlKind` y `PropertyPage`.
- [x] **T004** Implementar `load_project_properties` con `roxmltree`: valores literales, `DefineConstants` por configuración, valores predeterminados y errores de lectura.
- [x] **T005** Implementar `apply_edits` y `save_project_properties` con edición de texto que conserve comentarios e indentación, validación XML y escritura atómica.
- [x] **T006** Implementar `filter_tree` y las pruebas unitarias de lectura, edición, guardado con error, `DefineConstants` Debug/Release y búsqueda.

## Fase 3 — Interfaz

- [x] **T007** Añadir el estado de la ventana en `app.rs` (página seleccionada, búsqueda, cambios sin guardar y error de guardado).
- [x] **T008** Dibujar el modal grande: cabecera con búsqueda, árbol de categorías/páginas a la izquierda y panel de página con secciones, etiquetas, descripciones y controles a la derecha, con scroll independiente y paleta de ambos temas.
- [x] **T009** Implementar los controles de texto, lista desplegable y casilla.
- [x] **T010** Conectar **Aceptar**, **Cancelar** y **Aplicar** con el guardado, el refresco del Explorador y la recarga de Roslyn.
- [x] **T011** Mantener el diálogo de propiedades de la solución con el comportamiento actual y limpiar el estado al cerrar el workspace.

## Fase 4 — Pruebas y verificación

- [x] **T012** Comprobar en la app el proyecto temporal: árbol y páginas, aspecto en tema oscuro y claro, búsqueda, edición de `AssemblyName` y `DefineConstants`, **Aplicar**, **Aceptar** y **Cancelar**.
- [x] **T013** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T014** `cargo test --workspace` en verde.
- [x] **T015** `scripts\build.ps1 -Configuration Debug` con código 0.
- [x] **T016** Actualizar `README.md` y `specs/README.md`.
- [x] **T017** Generar instaladores y paquetes de actualización de la versión de `Cargo.toml`, subir `updates/` a `main` y publicar los instaladores con `scripts/publish-release`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Pruebas unitarias de `properties.rs` | 11 pruebas en verde (`cargo test --workspace`: 106 en `visualcodesharp`) |
| Smoke de UI en tema oscuro y claro | Correcto: árbol y 5 páginas, búsqueda con «Sin coincidencias», edición de `AssemblyName`/`RootNamespace`/`DefineConstants`, **Aplicar** guarda y mantiene el modal, **Aceptar** guarda y cierra, **Cancelar** y `Esc` descartan; comentarios e indentación conservados en `Demo.csproj` |
| `cargo check --workspace --all-targets` | Correcto, sin errores ni avisos |
| `cargo test --workspace` | Correcto: 106 pruebas de `visualcodesharp`, 0 fallos |
| `scripts\build.ps1 -Configuration Debug` | Correcto, código 0 (RoslynBridge y app compilados) |
| Instaladores y paquetes de actualización | Generados para 0.29.0: MSI y paquetes de actualización de Windows/Linux; publicados en `updates/` y GitHub Release `v0.29.0` |
