# Tareas 014 — Buscador de la ventana de inicio en #181818

- **Especificación:** `specs/014-buscador-inicio-181818/spec.md`
- **Plan:** `specs/014-buscador-inicio-181818/plan.md`

- [x] **T001** Añadir `theme::LAUNCH_SEARCH_BOX` con `#181818`.
- [x] **T002** Usar el nuevo color en el fondo del buscador de `launch.rs`.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del buscador | Pendiente de prueba manual del usuario |
