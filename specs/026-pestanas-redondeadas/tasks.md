# Tareas 026 — Pestañas redondeadas estilo VS Code

- **Especificación:** `specs/026-pestanas-redondeadas/spec.md`
- **Plan:** `specs/026-pestanas-redondeadas/plan.md`

- [x] **T001** Añadir `TAB_IDLE_BG` y ajustar `TAB_ACTIVE_BG` en `theme.rs`.
- [x] **T002** Dibujar las pestañas con esquinas superiores redondeadas y quitar línea morada y separadores.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de las pestañas | Pendiente de prueba manual del usuario |
