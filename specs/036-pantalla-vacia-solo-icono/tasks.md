# Tareas 036 — Pantalla vacía del IDE con solo el icono

- **Especificación:** `specs/036-pantalla-vacia-solo-icono/spec.md`
- **Plan:** `specs/036-pantalla-vacia-solo-icono/plan.md`

- [x] **T001** Cargar `icon.png` como textura `vcs_app_icon` en `App::new`.
- [x] **T002** Mostrar solo el icono centrado en `show_empty_state` y retirar textos, proyectos y acciones rápidas.
- [x] **T003** Añadir respaldo vectorial si falta la textura.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la pantalla vacía | Pendiente de prueba manual del usuario |
