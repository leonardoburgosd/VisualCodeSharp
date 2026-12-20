# Tareas 055 — Iconos de Minimizar, Maximizar y Cerrar al doble de tamaño

- **Especificación:** `specs/055-iconos-ventana-dobles/spec.md`
- **Plan:** `specs/055-iconos-ventana-dobles/plan.md`

- [x] **T001** Cambiar el tamaño del icono en `window_button` de 7,2 px a 14,4 px.
- [x] **T002** Confirmar que la barra de título del IDE y la ventana de inicio comparten `window_controls_ui`.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test` y revisión visual).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Revisión visual de iconos en ambas ventanas | Correcta: capturas de la ventana de inicio y del IDE confirman iconos al doble de tamaño (2026-12-19) |
| MSI regenerado con el nuevo ejecutable | Correcto: `installers\windows\VisualCodeSharp-0.1.0-x64.msi` actualizado (2026-12-19) |
