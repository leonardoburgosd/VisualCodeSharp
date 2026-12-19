# Tareas 023 — Quitar el estado de Roslyn de la barra de estado

- **Especificación:** `specs/023-quitar-estado-roslyn-barra/spec.md`
- **Plan:** `specs/023-quitar-estado-roslyn-barra/plan.md`

- [x] **T001** Eliminar el punto y el texto de estado de Roslyn de la barra de estado.
- [x] **T002** Actualizar `specs/README.md`.
- [x] **T003** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la barra de estado | Pendiente de prueba manual del usuario |
