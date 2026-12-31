# Tareas 083 — Ventana de propiedades del proyecto estilo Visual Studio

- **Especificación:** `specs/083-propiedades-proyecto-visual-studio/spec.md`
- **Plan:** `specs/083-propiedades-proyecto-visual-studio/plan.md`

## Fase 1 — Preparación

- [ ] **T001** Revisar `app.rs` (`PropertiesInfo`, `build_properties`, `show_properties_dialog`, `SolutionInfo`/`ProjectInfo`) y el menú contextual de `explorer.rs`.
- [ ] **T002** Crear un proyecto C# temporal con un `.csproj` que tenga comentarios, `PropertyGroup` sin condición y grupos `Debug`/`Release`.

## Fase 2 — Modelo y lectura/escritura del `.csproj`

- [ ] **T003** Crear `crates/app/src/properties.rs` con las páginas, secciones y campos de FR-004 y los tipos `ProjectProperties`, `PropertyField`, `ControlKind` y `PropertyPage`.
- [ ] **T004** Implementar `load_project_properties` con `roxmltree`: valores literales, `DefineConstants` por configuración, valores predeterminados y errores de lectura.
- [ ] **T005** Implementar `apply_edits` y `save_project_properties` con edición de texto que conserve comentarios e indentación, validación XML y escritura atómica.
- [ ] **T006** Implementar `filter_tree` y las pruebas unitarias de lectura, edición, guardado con error, `DefineConstants` Debug/Release y búsqueda.

## Fase 3 — Interfaz

- [ ] **T007** Añadir el estado de la ventana en `app.rs` (página seleccionada, búsqueda, cambios sin guardar y error de guardado).
- [ ] **T008** Dibujar el modal grande: cabecera con búsqueda, árbol de categorías/páginas a la izquierda y panel de página con secciones, etiquetas, descripciones y controles a la derecha, con scroll independiente y paleta de ambos temas.
- [ ] **T009** Implementar los controles de texto, lista desplegable y casilla.
- [ ] **T010** Conectar **Aceptar**, **Cancelar** y **Aplicar** con el guardado, el refresco del Explorador y la recarga de Roslyn.
- [ ] **T011** Mantener el diálogo de propiedades de la solución con el comportamiento actual y limpiar el estado al cerrar el workspace.

## Fase 4 — Pruebas y verificación

- [ ] **T012** Comprobar en la app el proyecto temporal: árbol y páginas, aspecto en tema oscuro y claro, búsqueda, edición de `AssemblyName` y `DefineConstants`, **Aplicar**, **Aceptar** y **Cancelar**.
- [ ] **T013** `cargo check --workspace --all-targets` sin errores ni avisos.
- [ ] **T014** `cargo test --workspace` en verde.
- [ ] **T015** `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T016** Actualizar `README.md` y `specs/README.md`.
- [ ] **T017** Generar instaladores y paquetes de actualización de la versión de `Cargo.toml`, subir `updates/` a `main` y publicar los instaladores con `scripts/publish-release`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Pruebas unitarias de `properties.rs` | Pendiente |
| Smoke de UI en tema oscuro y claro | Pendiente |
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Instaladores y paquetes de actualización | Pendiente |
