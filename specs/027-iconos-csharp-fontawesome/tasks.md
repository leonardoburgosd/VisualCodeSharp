# Tareas 027 — Iconos de C# minimalistas con Font Awesome

- **Especificación:** `specs/027-iconos-csharp-fontawesome/spec.md`
- **Plan:** `specs/027-iconos-csharp-fontawesome/plan.md`

- [x] **T001** Añadir `FaIcon::Code` y `FaIcon::FileCode` con glifos de Font Awesome Free Solid.
- [x] **T002** Usar `FileCode` para archivos `.cs` y `DiagramProject` para proyectos/CSPROJ.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de los iconos | Pendiente de prueba manual del usuario |
