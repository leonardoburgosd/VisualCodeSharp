# Tareas 037 — Iconos de Remix Icon desde yesicon.app

- **Especificación:** `specs/037-iconos-remix-yesicon/spec.md`
- **Plan:** `specs/037-iconos-remix-yesicon/plan.md`

- [x] **T001** Descargar `remixicon.ttf` y su licencia a `crates/app/assets/fonts/`.
- [x] **T002** Registrar la fuente como `FONT_ICONS` (Remix Icon) en `theme.rs`.
- [x] **T003** Sustituir los glifos de `Icon` y `FaIcon` por codepoints de Remix Icon.
- [x] **T004** Pintar `paint_fa` con la familia Remix Icon.
- [x] **T005** Eliminar los archivos de Font Awesome y sus referencias.
- [x] **T006** Actualizar `README.md` y `specs/README.md`.
- [x] **T007** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de iconos | Pendiente de prueba manual del usuario |
