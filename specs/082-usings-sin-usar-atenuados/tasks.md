# Tareas 082 — Directivas `using` sin usar atenuadas en el editor

- **Especificación:** `specs/082-usings-sin-usar-atenuados/spec.md`
- **Plan:** `specs/082-usings-sin-usar-atenuados/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `BridgeService.cs` (diagnósticos, `CleanupDocumentAsync`, `CodeActionsAsync`), el cliente de `crates/csharp` y el pintado de `editor.rs`.
- [x] **T002** Crear un proyecto C# temporal de prueba con un archivo que tenga `using` usado y sin usar, `using static`, alias, método de extensión, duplicado, `global using`, un `using` con error y uno en `#if` inactivo.

## Fase 2 — Sidecar y cliente

- [x] **T003** Añadir en el sidecar los DTO y el método `textDocument/unusedImports` con IDE0005 como criterio principal (etiqueta `Unnecessary`), CS8019 como respaldo y las exclusiones de directivas inactivas o con error.
- [x] **T004** Añadir en `crates/csharp` los tipos `UnusedImport` y `UnusedImportsResult` y el método del cliente para pedir `textDocument/unusedImports`.
- [x] **T005** Probar el método contra el proyecto temporal: comprobar la tabla de criterios con IDE0005 y el respaldo con `CS8019` cuando IDE0005 está desactivado.

## Fase 3 — Editor

- [x] **T006** Implementar `dim_color` y la aplicación de rangos con pruebas unitarias en `crates/app`.
- [x] **T007** Integrar en `editor.rs` los rangos de `using` innecesarios para atenuar solo esos caracteres en ambos temas.
- [x] **T008** Integrar en `app.rs` la consulta en segundo plano al abrir y editar, con espera corta y descarte de respuestas obsoletas.

## Fase 4 — Pruebas y verificación

- [x] **T009** Comprobar en la app el archivo de ejemplo: `using` sin usar atenuado, usado normal, cambio al añadir o quitar un uso y lectura correcta en tema oscuro y claro.
- [x] **T010** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T011** `cargo test --workspace` en verde.
- [x] **T012** `scripts\build.ps1 -Configuration Debug` con código 0.
- [x] **T013** Actualizar `README.md` (característica, criterio IDE0005 con respaldo CS8019 y método `textDocument/unusedImports`) y `specs/README.md`.
- [ ] **T014** Generar instaladores y paquetes de actualización de la versión de `Cargo.toml`, subir `updates/` a `main` y publicar los instaladores con `scripts/publish-release`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Tabla de criterios del sidecar (IDE0005 y respaldo CS8019) | OK (2026-12-31): con IDE0005 se marcan `System.IO` y `System.Text` sin usar, `using static System.Console` y el alias `UnusedAlias` con código `IDE0005`; no se marcan `System`, `System.Linq`, `using static System.Math`, el alias usado `PathAlias`, el `using` con error `NoExiste`, el `global using` usado en otro archivo ni el `using` en `#if false`. Con `dotnet_diagnostic.IDE0005.severity = none` se obtienen los mismos rangos con código `CS8019`. Tras `didChange` con `File.Exists`, `System.IO` deja de devolverse |
| Pruebas unitarias de color y rangos | OK: `highlight::tests::dim_color_fades_toward_background_in_both_themes` y `vcs_csharp::tests::unused_imports_result_parses_ranges_and_code` en verde |
| Smoke de UI en tema oscuro y claro | OK (2026-12-31): capturas de la app con `Program.cs` de ejemplo; en oscuro y claro se ven atenuadas las líneas `using System.IO;`, `using System.Text;`, `using static System.Console;` y `using UnusedAlias = System.IO.File;`, mientras `System`, `System.Linq`, `using static System.Math` y `PathAlias` conservan su color normal |
| `cargo check --workspace --all-targets` | OK (2026-12-31), código 0 sin avisos |
| `cargo test --workspace` | OK (2026-12-31): 20 + 8 + 95 pruebas en verde |
| `scripts\build.ps1 -Configuration Debug` | OK (2026-12-31), código 0 (RoslynBridge y app Rust) |
| Instaladores y paquetes de actualización | Pendiente (T014): no se generaron ni publicaron en esta tanda |
