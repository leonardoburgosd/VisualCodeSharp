# Tareas 031 — Espaciado y fondo al pasar el ratón en el menú

- **Especificación:** `specs/031-menu-espaciado-hover/spec.md`
- **Plan:** `specs/031-menu-espaciado-hover/plan.md`

- [x] **T001** Añadir constantes `MENU_ITEM_HOVER` y `MENU_TEXT` en `theme.rs`.
- [x] **T002** Ajustar altura, relleno y colores de las opciones de menú en `show_menu_bar`.
- [x] **T003** Añadir separación entre opciones en `tracked_menu_button`.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del menú | Pendiente de prueba manual del usuario |
