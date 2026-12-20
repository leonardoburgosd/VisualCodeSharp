# Tareas 046 — Icono de archivo C# de Tabler en verde

- **Especificación:** `specs/046-icono-archivo-csharp-tabler/spec.md`
- **Plan:** `specs/046-icono-archivo-csharp-tabler/plan.md`

- [x] **T001** Añadir `CSHARP_GREEN` (#00bd16) a `theme.rs`.
- [x] **T002** Dibujar el vector `brand-c-sharp` de Tabler para `Icon::CsFile`.
- [x] **T003** Usar el verde en `paint` y en `Icon::tint`, también en Linux.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual del icono C# | Pendiente de prueba manual del usuario |
