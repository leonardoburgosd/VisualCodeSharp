# Tareas 025 — Guías de sangría alineadas en el editor

- **Especificación:** `specs/025-guias-sangria-editor/spec.md`
- **Plan:** `specs/025-guias-sangria-editor/plan.md`

- [x] **T001** Calcular la sangría efectiva de las filas visibles (incluidas las líneas en blanco).
- [x] **T002** Dibujar las guías en las columnas anteriores a la sangría, centradas en la celda.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del editor | Pendiente de prueba manual del usuario |
