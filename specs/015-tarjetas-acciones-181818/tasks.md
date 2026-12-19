# Tareas 015 — Contenedor de iconos en #181818 y filas de acciones sin fondo

- **Especificación:** `specs/015-tarjetas-acciones-181818/spec.md`
- **Plan:** `specs/015-tarjetas-acciones-181818/plan.md`

- [x] **T001** Pintar el contenedor de iconos con `theme::LAUNCH_SEARCH_BOX`.
- [x] **T002** Quitar el fondo fijo de la fila «Crear un proyecto» y de las demás filas.
- [x] **T003** Eliminar el parámetro `primary` sin uso.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del panel | Pendiente de prueba manual del usuario |
