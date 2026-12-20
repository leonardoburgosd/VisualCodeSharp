# Tareas 053 — Logo de la app en el Administrador de tareas

- **Especificación:** `specs/053-icono-administrador-tareas/spec.md`
- **Plan:** `specs/053-icono-administrador-tareas/plan.md`

- [x] **T001** Generar `icon.ico` multi-tamaño desde `icon.png`.
- [x] **T002** Añadir `icon.rc` y `build.rs` que incruste el icono en Windows (GNU y MSVC).
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`, recurso incrustado en el ejecutable).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Icono extraíble del ejecutable | `ExtractIconEx` devuelve 2 iconos y el logotipo VCS coincide con `icon.png` (2026-12-19) |
| Revisión visual en el Administrador de tareas | Pendiente de prueba manual del usuario |
