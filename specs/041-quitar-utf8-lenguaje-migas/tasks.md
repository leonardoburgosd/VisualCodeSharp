# Tareas 041 — Quitar «UTF-8 · C#» de la barra de ruta

- **Especificación:** `specs/041-quitar-utf8-lenguaje-migas/spec.md`
- **Plan:** `specs/041-quitar-utf8-lenguaje-migas/plan.md`

- [x] **T001** Eliminar el bloque de codificación y lenguaje de la barra de ruta.
- [x] **T002** Mantener la función `language_label` sin avisos.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la barra de ruta | Pendiente de prueba manual del usuario |
