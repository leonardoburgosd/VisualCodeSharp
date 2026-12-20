# Tareas 054 — Paleta de sintaxis estilo Visual Studio 2026

- **Especificación:** `specs/054-paleta-sintaxis-visual-studio-2026/spec.md`
- **Plan:** `specs/054-paleta-sintaxis-visual-studio-2026/plan.md`

- [x] **T001** Actualizar las constantes `COL_*` con los colores de Visual Studio 2026.
- [x] **T002** Clasificar palabras clave de control, tipos predefinidos, literales, escapes y atributos.
- [x] **T003** Añadir prueba unitaria de la paleta.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 19 + 3 + 16 pruebas, 0 fallos (2026-12-19) |
| Revisión visual de colores en el editor | Pendiente de prueba manual del usuario |
