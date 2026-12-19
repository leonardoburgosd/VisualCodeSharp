# Tareas 009 — Logotipo «VCS» en la cabecera de la ventana de inicio

- **Especificación:** `specs/009-icono-inicio-vcs/spec.md`
- **Plan:** `specs/009-icono-inicio-vcs/plan.md`

- [x] **T001** Generar `crates/app/assets/launch_logo.png` a partir de `icon.png`.
- [x] **T002** Incrustar `LAUNCH_LOGO_PNG` en `main.rs`.
- [x] **T003** Cargar la textura `vcs_launch_logo` en `App::new` y pasarla a `launch::show`.
- [x] **T004** Dibujar el logotipo en `top_bar` con 28 px de alto y ancho proporcional.
- [x] **T005** Actualizar `README.md` y `specs/README.md`.
- [x] **T006** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de la ventana | Pendiente de prueba manual del usuario |
