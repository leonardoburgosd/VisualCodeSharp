# Tareas 033 — Título del Explorador con puntos suspensivos

- **Especificación:** `specs/033-explorador-titulo-puntos-suspensivos/spec.md`
- **Plan:** `specs/033-explorador-titulo-puntos-suspensivos/plan.md`

- [x] **T001** Añadir `ellipsize` con medición de fuente y bisección del prefijo.
- [x] **T002** Reservar 88 px para los botones y mostrar el título recortado en la cabecera.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del panel estrecho | Pendiente de prueba manual del usuario |
