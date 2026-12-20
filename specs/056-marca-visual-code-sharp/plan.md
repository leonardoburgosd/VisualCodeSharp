# Plan 056 — Marca visible «Visual Code Sharp» en toda la interfaz

## Enfoque técnico

- En `crates/app/src/main.rs`, cambiar `with_title` a «Visual Code Sharp»
  (conservando `with_app_id("VisualCodeSharp")` como identificador técnico).
- En `crates/app/src/app.rs`, sustituir los textos visibles «Visual Studio
  2026» por «Visual Code Sharp» en el log inicial, la acción «Acerca de», la
  barra de estado, el menú Ayuda, la pantalla vacía del IDE, la cabecera de
  diálogos y el pie del panel de Git.
- No tocar comentarios, documentación de diseño ni specs históricas que citan
  Visual Studio 2026 como referencia visual.
- Regenerar el MSI con `scripts/package-windows.ps1`.

## Verificación

- Revisión de todas las cadenas visibles en `crates/app/src` mediante búsqueda.
- `cargo check --workspace --all-targets` y `cargo test --workspace`.
- Arranque de la app y comprobación de `MainWindowTitle`.
