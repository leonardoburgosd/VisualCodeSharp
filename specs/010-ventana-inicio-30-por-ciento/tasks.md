# Tareas 010 — Ventana de inicio un 30 % más pequeña por defecto

- **Especificación:** `specs/010-ventana-inicio-30-por-ciento/spec.md`
- **Plan:** `specs/010-ventana-inicio-30-por-ciento/plan.md`

- [x] **T001** Definir `IDE_WINDOW_SIZE` y `LAUNCH_WINDOW_SIZE` en `app.rs`.
- [x] **T002** Crear la ventana en `main.rs` con `LAUNCH_WINDOW_SIZE`.
- [x] **T003** Redimensionar la ventana al cambiar de vista en `App::update`.
- [x] **T004** Actualizar `README.md` y `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la ventana | Pendiente de prueba manual del usuario |
