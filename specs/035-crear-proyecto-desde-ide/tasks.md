# Tareas 035 — Crear proyecto desde el IDE sin cerrar el actual

- **Especificación:** `specs/035-crear-proyecto-desde-ide/spec.md`
- **Plan:** `specs/035-crear-proyecto-desde-ide/plan.md`

- [x] **T001** Exponer `launch::show_create_dialog` y mostrar el modal sobre la vista IDE.
- [x] **T002** Dejar de cambiar a la ventana de inicio al pulsar **Nuevo proyecto**.
- [x] **T003** Añadir `open_in_new_instance` a la cadena de creación y no tocar vista/panel Salida en ese caso.
- [x] **T004** Al terminar, lanzar una segunda instancia con la solución o `.csproj` nuevos y mantener el proyecto actual.
- [x] **T005** Registrar error en Salida/estado si no se puede lanzar la segunda instancia.
- [x] **T006** Actualizar `specs/README.md`.
- [x] **T007** Verificación (`cargo check`, `cargo test`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Prueba manual de crear proyecto desde el IDE | Pendiente de prueba manual del usuario |
