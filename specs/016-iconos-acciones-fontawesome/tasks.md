# Tareas 016 — Iconos de un solo color de Font Awesome en las acciones de inicio

- **Especificación:** `specs/016-iconos-acciones-fontawesome/spec.md`
- **Plan:** `specs/016-iconos-acciones-fontawesome/plan.md`

- [x] **T001** Añadir `fa-solid-900.ttf` y su licencia a `crates/app/assets/fonts/`.
- [x] **T002** Registrar la familia `fa-solid` en `theme.rs`.
- [x] **T003** Añadir `FaIcon` y `icons::paint_fa` en `icons.rs`.
- [x] **T004** Usar los iconos de Font Awesome en las cinco acciones de `launch.rs`.
- [x] **T005** Actualizar `specs/README.md`.
- [x] **T006** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de los iconos | Pendiente de prueba manual del usuario |
