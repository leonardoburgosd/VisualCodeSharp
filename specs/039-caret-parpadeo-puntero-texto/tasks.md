# Tareas 039 — Puntero de texto, cursor parpadeante y alto del caret

- **Especificación:** `specs/039-caret-parpadeo-puntero-texto/spec.md`
- **Plan:** `specs/039-caret-parpadeo-puntero-texto/plan.md`

- [x] **T001** Poner el puntero `CursorIcon::Text` sobre el editor.
- [x] **T002** Reducir el alto del caret al alto del texto y centrarlo en la fila.
- [x] **T003** Hacer parpadear el caret con repintado periódico y mostrarlo al teclear.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del caret y del puntero | Pendiente de prueba manual del usuario |
