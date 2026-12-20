# Tareas 045 — Primera pantalla centrada al abrir

- **Especificación:** `specs/045-ventana-inicial-centrada/spec.md`
- **Plan:** `specs/045-ventana-inicial-centrada/plan.md`

- [x] **T001** Añadir `center_done` y `center_initial_window` en `app.rs`.
- [x] **T002** Llamar al centrado tras aplicar el tamaño inicial de la vista.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la posición inicial | Pendiente de prueba manual del usuario |
