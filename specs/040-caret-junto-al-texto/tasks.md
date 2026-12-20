# Tareas 040 — Caret pegado al texto

- **Especificación:** `specs/040-caret-junto-al-texto/spec.md`
- **Plan:** `specs/040-caret-junto-al-texto/plan.md`

- [x] **T001** Medir `char_w` con 10 «M» usando la fuente del editor.
- [x] **T002** Calcular la X del caret midiendo el prefijo real de la línea.
- [x] **T003** Usar la nueva X para el desplazamiento automático del caret.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del caret junto al texto | Pendiente de prueba manual del usuario |
