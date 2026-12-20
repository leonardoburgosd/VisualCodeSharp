# Tareas 030 — Cargar todos los proyectos de un archivo .sln

- **Especificación:** `specs/030-cargar-todos-proyectos-sln/spec.md`
- **Plan:** `specs/030-cargar-todos-proyectos-sln/plan.md`

- [x] **T001** Corregir el índice del campo de ruta en `parse_sln` y extraer `sln_csproj_entries`.
- [x] **T002** Quitar BOM inicial y normalizar separadores.
- [x] **T003** Añadir prueba unitaria con varios proyectos y carpeta de solución.
- [x] **T004** Actualizar `specs/README.md`.
- [x] **T005** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Prueba manual con `AntaraSoft.sln` | Pendiente de prueba manual del usuario |
